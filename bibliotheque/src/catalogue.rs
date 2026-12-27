//! Les lots sont admis explicitement par l'opérateur. Aucun droit de mission.
use cap_systeme::{creer_fichier, creer_prive, lire, prive};
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    io,
    path::{Path, PathBuf},
};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum Erreur {
    #[error("Fichier inaccessible")]
    Fichier(#[from] io::Error),
    #[error("Catalogue indisponible")]
    Sql(#[from] rusqlite::Error),
    #[error("Format de transmission invalide")]
    Json(#[from] serde_json::Error),
    #[error("Demande ou données invalides")]
    Format,
    #[error("État à contrôler avant consultation")]
    Repere,
}
type Resultat<T> = Result<T, Erreur>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lot {
    format: u32,
    fiches: Vec<Document>,
    retraits: Vec<Uuid>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    id: Uuid,
    revision: u32,
    titre: String,
    texte: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parent: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Inventaire {
    format: u32,
    attendus: Vec<Attendu>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Attendu {
    id: Uuid,
    revision: u32,
}

fn verifier(ok: bool) -> Resultat<()> {
    if ok { Ok(()) } else { Err(Erreur::Format) }
}
fn valide(id: &Uuid) -> bool {
    id.get_version_num() == 4 && id.get_variant() == uuid::Variant::RFC4122
}
pub fn identifiant(s: &str) -> bool {
    Uuid::parse_str(s).is_ok_and(|id| valide(&id) && id.to_string() == s)
}
pub(crate) fn plier(t: &str) -> String {
    t.replace('œ', "oe")
        .replace('Œ', "OE")
        .replace('æ', "ae")
        .replace('Æ', "AE")
}

const BASE: &str = "catalogue.sqlite";
fn reperes(d: &Path) -> Resultat<PathBuf> {
    let mut nom = d.file_name().ok_or(Erreur::Format)?.to_owned();
    nom.push(".reperes");
    Ok(d.with_file_name(nom))
}
fn connexion(d: &Path, ecriture: bool) -> Resultat<Connection> {
    prive(d)?;
    prive(&reperes(d)?)?;
    let fichier = d.join(BASE);
    verifier(fichier.symlink_metadata()?.is_file())?;
    let mode = if ecriture {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let c = Connection::open_with_flags(fichier, mode | OpenFlags::SQLITE_OPEN_NOFOLLOW)?;
    c.busy_timeout(std::time::Duration::from_secs(2))?;
    c.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA temp_store=MEMORY;")?;
    if ecriture {
        c.execute_batch("PRAGMA secure_delete=ON; PRAGMA synchronous=FULL;")?;
    }
    Ok(c)
}
// Un repère par base, deux seulement pendant le passage à la génération suivante.
// Ne jamais valider un témoin ancien à côté d'un témoin plus récent.
fn controler(c: &Connection, d: &Path, lot: Option<&str>) -> Resultat<(i64, String)> {
    let (n, jeton): (i64, String) = c.query_row(
        "SELECT generation,jeton FROM etat WHERE format=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if !(0..i64::MAX).contains(&n)
        || jeton.len() != 64
        || !jeton.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(Erreur::Repere);
    }
    let dir = reperes(d)?;
    let mut courant = false;
    let mut attente = false;
    let suivant =
        lot.map(|preuve| cap_coeur::empreinte_segments(&[jeton.as_bytes(), preuve.as_bytes()]));
    for entree in std::fs::read_dir(&dir)? {
        let entree = entree?;
        let nom = entree.file_name();
        // Un jeton déplacé sous un nom de métadonnée reste suspect.
        // Une publication interrompue peut aussi laisser un temporaire complet.
        if nom.to_str().is_some_and(|s| {
            matches!(s, ".DS_Store" | ".localized") || s.starts_with("._") || s.starts_with(".cap-")
        }) && entree.file_type()?.is_file()
            && entree.metadata()?.len() != 64
        {
            continue;
        }
        if nom == n.to_string().as_str() && lire(&entree.path())? == jeton {
            courant = true;
        } else if let Some(ref prochain) = suivant
            && nom == (n + 1).to_string().as_str()
            && lire(&entree.path())? == *prochain
        {
            attente = true;
        } else {
            return Err(Erreur::Repere);
        }
    }
    if !courant && !attente {
        return Err(Erreur::Repere);
    }
    Ok((n, suivant.unwrap_or(jeton)))
}
fn publier(c: &Connection, d: &Path, n: i64, jeton: &str) -> Resultat<()> {
    c.execute(
        "INSERT OR REPLACE INTO etat VALUES(1,?1,?2)",
        params![n, jeton],
    )?;
    let dir = reperes(d)?;
    if cap_systeme::inscrire_une_fois(&dir.join(n.to_string()), jeton)? != jeton {
        return Err(Erreur::Repere);
    }
    if n > 0 {
        match std::fs::remove_file(dir.join((n - 1).to_string())) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
        cap_systeme::synchroniser(&dir)?;
    }
    controler(c, d, None)?;
    Ok(())
}
pub fn verifier_emplacement(d: &Path) -> Resultat<()> {
    let mut c = connexion(d, false)?;
    let tx = c.transaction()?;
    controler(&tx, d, None)?;
    tx.prepare("SELECT cle,id,revision,titre,texte,empreinte FROM fiches LIMIT 0")?;
    Ok(())
}
pub fn initialiser(d: &Path) -> Resultat<()> {
    let dossier = reperes(d)?;
    creer_prive(d)?;
    creer_prive(&dossier)?;
    creer_fichier(&d.join(BASE))?;
    let mut c = connexion(d, true)?;
    let tx = c.transaction()?;
    tx.execute_batch("
    CREATE TABLE etat(format INTEGER PRIMARY KEY, generation INTEGER NOT NULL, jeton TEXT NOT NULL);
    CREATE TABLE fiches(cle INTEGER PRIMARY KEY AUTOINCREMENT, id TEXT UNIQUE NOT NULL, revision INTEGER NOT NULL, titre TEXT NOT NULL, texte TEXT NOT NULL, empreinte TEXT NOT NULL);
    CREATE TABLE recus(generation INTEGER PRIMARY KEY, lot TEXT NOT NULL, changements INTEGER NOT NULL, retraits INTEGER NOT NULL);
    CREATE TABLE retraits(id TEXT PRIMARY KEY NOT NULL);
    CREATE VIRTUAL TABLE mots USING fts5(titre,texte,tokenize='unicode61 remove_diacritics 2');
    INSERT INTO mots(mots,rank) VALUES('secure-delete',1);")?;
    publier(&tx, d, 0, &cap_coeur::empreinte(Uuid::new_v4().as_bytes()))?;
    tx.commit()?;
    Ok(())
}

fn retirer(c: &Connection, id: &str) -> Resultat<()> {
    c.execute(
        "DELETE FROM mots WHERE rowid=(SELECT cle FROM fiches WHERE id=?1)",
        [id],
    )?;
    c.execute("DELETE FROM fiches WHERE id=?1", [id])?;
    Ok(())
}
pub fn admettre(d: &Path, source: &Path) -> Resultat<Value> {
    let contenu = lire(source)?;
    let lot: Lot = serde_json::from_str(&contenu)?;
    let preuve = cap_coeur::empreinte(contenu.as_bytes());
    let mut ids = HashSet::new();
    verifier(
        lot.format == 1
            && lot.retraits.iter().all(valide)
            && lot.fiches.iter().all(|f| {
                valide(&f.id)
                    && ids.insert(f.id)
                    && f.revision > 0
                    && f.parent
                        .as_ref()
                        .is_none_or(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
                    && f.titre.len() <= 240
                    && !f.titre.trim().is_empty()
                    && !f.titre.chars().any(char::is_control)
                    && f.texte.len() <= 65_536
                    && !f.texte.contains('\0')
            }),
    )?;
    let mut c = connexion(d, true)?;
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (mut generation, suivant) = controler(&tx, d, Some(&preuve))?;
    let (mut changements, mut retraits, mut identiques) = (0, 0, 0);
    let (mut conflits, mut exclus, mut anciens) = (vec![], vec![], vec![]);
    for id in lot.retraits {
        let id = id.to_string();
        if tx.execute("INSERT OR IGNORE INTO retraits VALUES(?1)", [&id])? == 1 {
            retirer(&tx, &id)?;
            retraits += 1;
        }
    }
    for f in lot.fiches {
        let id = f.id.to_string();
        if tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM retraits WHERE id=?1)",
            [&id],
            |r| r.get::<_, bool>(0),
        )? {
            exclus.push(id);
            continue;
        }
        let empreinte = cap_coeur::empreinte(&serde_json::to_vec(&f)?);
        let ancien = tx
            .query_row(
                "SELECT revision,empreinte FROM fiches WHERE id=?1",
                [&id],
                |r| Ok((r.get::<_, u32>(0)?, r.get::<_, String>(1)?)),
            )
            .optional()?;
        let revision = ancien.as_ref().map_or(0, |a| a.0);
        let parent = ancien.as_ref().map(|a| &a.1);
        if f.revision < revision {
            anciens.push(id);
            continue;
        }
        if f.revision == revision && parent == Some(&empreinte) {
            identiques += 1;
            continue;
        }
        if revision.checked_add(1) != Some(f.revision) || parent != f.parent.as_ref() {
            conflits.push(id);
            continue;
        }
        if ancien.is_some() {
            retirer(&tx, &id)?;
        }
        tx.execute(
            "INSERT INTO fiches(id,revision,titre,texte,empreinte) VALUES(?1,?2,?3,?4,?5)",
            params![id, f.revision, f.titre, f.texte, empreinte],
        )?;
        tx.execute(
            "INSERT INTO mots(rowid,titre,texte) VALUES(?1,?2,?3)",
            params![tx.last_insert_rowid(), plier(&f.titre), plier(&f.texte)],
        )?;
        changements += 1;
    }
    if changements + retraits > 0 {
        generation += 1;
        tx.execute(
            "INSERT INTO recus VALUES(?1,?2,?3,?4)",
            params![generation, preuve, changements, retraits],
        )?;
        publier(&tx, d, generation, &suivant)?;
    }
    tx.commit()?;
    Ok(
        json!({"lot":preuve,"generation":generation,"changements":changements,
        "retraits":retraits,"identiques":identiques,"conflits":conflits,"exclus":exclus,"anciens":anciens}),
    )
}

fn comparer(c: &Connection, source: &Path) -> Resultat<Value> {
    let inv: Inventaire = serde_json::from_str(&lire(source)?)?;
    let mut ids = HashSet::new();
    verifier(inv.format == 1 && !inv.attendus.is_empty())?;
    let mut ecarts = Vec::new();
    for a in inv.attendus {
        verifier(valide(&a.id) && ids.insert(a.id) && a.revision > 0)?;
        let revision: Option<u32> = c
            .query_row(
                "SELECT revision FROM fiches WHERE id=?1",
                [a.id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        if revision != Some(a.revision) {
            ecarts.push(json!({"id":a.id,"attendue":a.revision,"locale":revision}));
        }
    }
    let mut autres = 0;
    let mut requete = c.prepare("SELECT id FROM fiches")?;
    for id in requete.query_map([], |r| r.get::<_, String>(0))? {
        let id = Uuid::parse_str(&id?).map_err(|_| Erreur::Format)?;
        if !ids.contains(&id) {
            autres += 1;
        }
    }
    Ok(json!({"attendus":ids.len(),"ecarts":ecarts,"horsInventaire":autres}))
}

fn resume(r: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    let id: String = r.get(0)?;
    let revision: u32 = r.get(1)?;
    let titre: String = r.get(2)?;
    Ok(json!({"id":id,"revision":revision,"titre":titre}))
}
pub enum Lecture<'a> {
    Liste,
    Chercher(&'a str),
    Fiche(&'a str),
    Verifier(&'a Path),
}
pub fn consulter(d: &Path, lecture: Lecture<'_>) -> Resultat<Value> {
    let mut c = connexion(d, false)?;
    let tx = c.transaction()?;
    let (generation, _) = controler(&tx, d, None)?;
    let resultat = match lecture {
        Lecture::Liste | Lecture::Chercher(_) => {
            let (sql, limite, mots) =
                match lecture {
                    Lecture::Chercher(q) => {
                        verifier(q.len() <= 96)?;
                        let mots = plier(q)
                            .split(|c: char| !c.is_alphanumeric())
                            .filter(|t| !t.is_empty())
                            .map(|t| format!("\"{t}\""))
                            .collect::<Vec<_>>()
                            .join(" AND ");
                        ("SELECT id,revision,fiches.titre FROM mots JOIN fiches ON cle=mots.rowid
                      WHERE mots MATCH ?2 ORDER BY rank LIMIT ?1",20,Some(mots))
                    }
                    _ => (
                        "SELECT id,revision,titre FROM fiches ORDER BY cle DESC LIMIT ?1",
                        1000,
                        None,
                    ),
                };
            let mut s = tx.prepare(sql)?;
            let mut lignes = match mots {
                Some(q) if q.is_empty() => Vec::new(),
                Some(q) => s
                    .query_map(params![limite + 1, q], resume)?
                    .collect::<Result<Vec<_>, _>>()?,
                None => s
                    .query_map([limite + 1], resume)?
                    .collect::<Result<Vec<_>, _>>()?,
            };
            let tronque = lignes.len() > limite;
            lignes.truncate(limite);
            json!({"fiches":lignes,"tronque":tronque})
        }
        Lecture::Fiche(id) => {
            verifier(identifiant(id))?;
            tx.query_row("SELECT revision,titre,texte,empreinte FROM fiches WHERE id=?1",[id],|r|Ok(json!({"id":id,"revision":r.get::<_,u32>(0)?,"titre":r.get::<_,String>(1)?,"texte":r.get::<_,String>(2)?,"empreinte":r.get::<_,String>(3)?})))?
        }
        Lecture::Verifier(source) => comparer(&tx, source)?,
    };
    controler(&tx, d, None)?;
    Ok(json!({"generation":generation,"resultat":resultat}))
}
