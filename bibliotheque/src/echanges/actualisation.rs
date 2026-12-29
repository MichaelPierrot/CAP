//! Admission supervisée sur une nouvelle génération. Le lot et son inventaire
//! indépendant portent uniquement sur les sources explicitement sélectionnées.
use super::*;
use cap_coeur::observations::sha;
use rusqlite::OptionalExtension;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InventaireDelta {
    format: u32,
    lot: String,
    attendus: Vec<Attendu>,
    retraits: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Attendu {
    source: String,
    avant: Option<String>,
    apres: String,
}
fn retrait(source: &str) -> String {
    format!("retrait/{}", empreinte(source.as_bytes()))
}
pub(super) fn interdit(c: &Connection, source: &str) -> R<bool> {
    Ok(c.query_row(
        "SELECT EXISTS(SELECT 1 FROM lot WHERE empreinte=?)",
        [retrait(source)],
        |r| r.get(0),
    )?)
}
fn connu(c: &Connection, source: &str) -> R<Option<String>> {
    Ok(
        c.query_row("SELECT id FROM fil WHERE source=?", [source], |r| r.get(0))
            .optional()?,
    )
}
fn charger(c: &Connection, fid: &str) -> R<(Fil, HashMap<String, String>)> {
    let mut f = c.query_row(
        "SELECT source,titre,domaine,origine,creation,date,courant,partiel FROM fil WHERE id=?",
        [fid],
        |r| {
            Ok(Fil {
                source: r.get(0)?,
                titre: r.get(1)?,
                domaine: r.get(2)?,
                origine: r.get(3)?,
                creation: r.get(4)?,
                date: r.get(5)?,
                courant: r.get(6)?,
                partiel: r.get(7)?,
                noeuds: Vec::new(),
            })
        },
    )?;
    let mut ids = HashMap::new();
    let mut q = c.prepare("SELECT id,source,donnees FROM noeud WHERE fil=? ORDER BY rowid")?;
    let mut lignes = q.query([fid])?;
    while let Some(l) = lignes.next()? {
        let n: Noeud = serde_json::from_str(l.get_ref(2)?.as_str()?)?;
        exiger(
            n.source == l.get_ref(1)?.as_str()?
                && ids.insert(n.source.clone(), l.get(0)?).is_none(),
        )?;
        f.noeuds.push(n);
    }
    Ok((f, ids))
}
// Les documents prévalidés localement sont hors de l'inventaire du texte source.
fn version(f: &mut Fil) -> R<String> {
    let docs: Vec<_> = f
        .noeuds
        .iter_mut()
        .map(|n| std::mem::take(&mut n.documents))
        .collect();
    let h = empreinte(&serde_json::to_vec(f)?);
    for (n, d) in f.noeuds.iter_mut().zip(docs) {
        n.documents = d
    }
    Ok(h)
}
pub(super) fn bilan(c: &Connection) -> R<Value> {
    let (total, partiels): (usize, usize) = c.query_row(
        "SELECT count(*),coalesce(sum(partiel),0) FROM fil",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let retraits: usize = c.query_row(
        "SELECT count(*) FROM lot WHERE empreinte GLOB 'retrait/*'",
        [],
        |r| r.get(0),
    )?;
    let date: String = c.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| {
        r.get(0)
    })?;
    Ok(json!({"total":total,"partiels":partiels,"retraits":retraits,"date":date}))
}
fn detacher(c: &Connection, id: &str) -> R<()> {
    c.execute("DELETE FROM mots WHERE fil=?", [id])?;
    c.execute("DELETE FROM noeud WHERE fil=?", [id])?;
    exiger(c.execute("DELETE FROM fil WHERE id=?", [id])? == 1)
}
fn remplacer(c: &Connection, mut f: Fil, a: &Attendu) -> R<bool> {
    let actifs: HashSet<String> = valider(&f)?.into_iter().map(str::to_owned).collect();
    exiger(!interdit(c, &f.source)? && version(&mut f)? == a.apres)?;
    let (fid, ids) = match connu(c, &f.source)? {
        None => {
            exiger(a.avant.is_none())?;
            (id(), HashMap::new())
        }
        Some(fid) => {
            let (mut avant, ids) = charger(c, &fid)?;
            let h = version(&mut avant)?;
            if h == a.apres {
                return Ok(false);
            }
            exiger(
                a.avant.as_deref() == Some(h.as_str())
                    && f.creation == avant.creation
                    && f.origine == avant.origine
                    && f.date >= avant.date
                    && (!f.partiel || avant.partiel),
            )?;
            let mut nouveaux: HashMap<_, _> =
                f.noeuds.iter_mut().map(|n| (n.source.clone(), n)).collect();
            for mut ancien in avant.noeuds {
                let n = nouveaux.remove(&ancien.source).ok_or("Passage manquant")?;
                exiger(
                    n.message == ancien.message
                        && n.role == ancien.role
                        && n.parent == ancien.parent,
                )?;
                if !ancien.documents.is_empty() {
                    let docs = std::mem::take(&mut ancien.documents);
                    exiger(serde_json::to_vec(&ancien)? == serde_json::to_vec(&n)?)?;
                    n.documents = docs;
                }
            }
            detacher(c, &fid)?;
            (fid, ids)
        }
    };
    c.execute(
        "INSERT INTO fil VALUES (?,?,?,?,?,?,?,?,?)",
        params![
            fid, f.source, f.titre, f.domaine, f.date, f.courant, f.partiel, f.origine, f.creation
        ],
    )?;
    c.execute(
        "INSERT INTO mots VALUES (?,'',?)",
        params![fid, projection(&f.titre)],
    )?;
    for n in f.noeuds {
        let uid = ids.get(&n.source).cloned().unwrap_or_else(id);
        c.execute(
            "INSERT INTO noeud VALUES (?,?,?,?,?,?)",
            params![
                uid,
                fid,
                n.source,
                n.parent,
                actifs.contains(&n.source),
                serde_json::to_string(&n)?
            ],
        )?;
        if !n.parties.is_empty() {
            c.execute(
                "INSERT INTO mots VALUES (?,?,?)",
                params![fid, uid, projection(&n.texte())],
            )?;
        }
    }
    let (mut relu, _) = charger(c, &fid)?;
    exiger(version(&mut relu)? == a.apres)?;
    Ok(true)
}
/// SHA-256 du fil canonique dans le même ordre de nœuds que l'export source.
pub fn empreintes(octets: &[u8], attendu: &str) -> R<Value> {
    let lot = parser(octets, attendu, 750)?;
    let mut valeurs = Vec::new();
    for mut f in lot {
        valeurs.push(json!({"source":f.source,"empreinte":version(&mut f)?}));
    }
    Ok(json!(valeurs))
}
pub fn actualiser(
    source: &Path,
    reference: &str,
    dest: &Path,
    lot: &[u8],
    inventaire: &[u8],
    attendu: &str,
) -> R<Value> {
    exiger(sha(attendu) && inventaire.len() <= 1024 * 1024 && empreinte(inventaire) == attendu)?;
    let inv: InventaireDelta = serde_json::from_slice(inventaire)?;
    exiger(inv.format == 1 && (1..=750).contains(&(inv.attendus.len() + inv.retraits.len())))?;
    let mut ids = HashSet::new();
    for s in &inv.retraits {
        exiger(Uuid::parse_str(s)?.to_string() == *s && ids.insert(s))?
    }
    // Une liste de retraits contrôlée est traitée seule. Aucun ajout
    // de ce lot ne peut la bloquer, ni s'y mêler, même en cas de rejeu.
    let mut attendus = HashMap::new();
    let mut fils: Vec<Fil> = Vec::new();
    let retraits_seuls = !inv.retraits.is_empty();
    if !retraits_seuls {
        exiger(lot.len() <= MAX_LOT && inv.lot == empreinte(lot))?;
        for a in &inv.attendus {
            exiger(sha(&a.apres) && a.avant.as_deref().is_none_or(sha) && ids.insert(&a.source))?;
            attendus.insert(&a.source, a);
        }
        fils = serde_json::from_slice(lot)?;
        exiger(fils.len() == attendus.len())?;
    }
    exiger(dest.is_absolute() && !dest.try_exists()? && sha(reference))?;
    sans_annexe(dest)?;
    let parent = dest.parent().ok_or("Dossier absent")?.canonicalize()?;
    let dest = parent.join(dest.file_name().ok_or("Nom absent")?);
    let dest = dest.as_path();
    let mut tmp = tempfile::NamedTempFile::new_in(&parent)?;
    controler(source, reference, tmp.as_file_mut())?;
    tmp.as_file_mut().flush()?;
    let mut c = Connection::open_with_flags(
        tmp.path(),
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    c.execute_batch("PRAGMA foreign_keys=ON;PRAGMA temp_store=MEMORY;PRAGMA trusted_schema=OFF;PRAGMA secure_delete=ON;PRAGMA max_page_count=131072;")?;
    let t = c.transaction()?;
    exiger(t.query_row(
        "SELECT count(*)>0 AND min(version)=1 AND max(version)=1 FROM lot",
        [],
        |r| r.get(0),
    )?)?;
    let mut retraits = 0;
    for s in &inv.retraits {
        if let Some(fid) = connu(&t, s)? {
            detacher(&t, &fid)?
        }
        retraits += t.execute("INSERT OR IGNORE INTO lot VALUES (?,1)", [retrait(s)])?;
    }
    let mut modifies = 0;
    for f in fils {
        let a = attendus
            .remove(&f.source)
            .ok_or("Hors inventaire ou doublon")?;
        if remplacer(&t, f, a)? {
            modifies += 1
        }
    }
    exiger(attendus.is_empty())?;
    let mut recu = bilan(&t)?;
    exiger(recu["total"].as_u64().is_some_and(|n| n <= MAX_FILS as u64))?;
    recu["source"] = json!(reference);
    recu["inventaire"] = json!(attendu);
    recu["retraitsSeuls"] = json!(retraits_seuls);
    recu["differes"] = json!(if retraits_seuls {
        inv.attendus.len()
    } else {
        0
    });
    recu["controles"] = json!(ids.len());
    recu["modifies"] = json!(modifies);
    recu["nouveauxRetraits"] = json!(retraits);
    if modifies + retraits == 0 {
        recu["publication"] = json!(false);
        return Ok(recu);
    }
    exiger(
        t.execute(
            "INSERT INTO lot VALUES (?,1)",
            [format!("actualisation/{attendu}")],
        )? == 1,
    )?;
    reprendre_marqueurs(&t)?;
    t.execute_batch("INSERT INTO mots(mots,rank) VALUES('integrity-check',1);")?;
    exiger(!t.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_foreign_key_check)",
        [],
        |r| r.get(0),
    )?)?;
    t.commit()?;
    exiger(c.query_row("PRAGMA integrity_check(1)", [], |r| r.get::<_, String>(0))? == "ok")?;
    c.close().map_err(|(_, e)| e)?;
    fichier(tmp.path())?;
    sans_annexe(tmp.path())?;
    tmp.as_file().sync_all()?;
    recu["sha256"] = json!(calculer(tmp.path(), std::io::sink())?);
    sans_annexe(dest)?;
    let publie = tmp.persist_noclobber(dest)?;
    drop(publie);
    recu["publication"] = json!(true);
    recu["durable"] =
        json!(cap_systeme::synchroniser(dest.parent().ok_or("Dossier absent")?).is_ok());
    Ok(recu)
}
