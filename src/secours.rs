//! Instantané portable du lot 1. Le fichier fait foi seulement après comparaison
//! avec une empreinte lue par l'opérateur dans le journal indépendant.
use crate::{
    Resultat, empreinte,
    operations::{self, Bilan, Effet},
    sql::{self, Acces},
    systeme::*,
};
use cap_coeur::sauvegarde::{ENTETE, MAX, Manifeste, SUIVI, Traces, decoder, integrite};
use rusqlite::{
    Connection,
    backup::{Backup, StepResult},
};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

fn creer(p: &Path) -> Resultat<()> {
    creer_prive(p)?;
    Ok(())
}
fn ecrire(p: &Path, segments: &[&[u8]]) -> Resultat<()> {
    let mut f = creer_fichier(p)?;
    for segment in segments {
        f.write_all(segment)?;
    }
    f.sync_all()?;
    Ok(())
}
fn octets(p: &Path) -> Resultat<Vec<u8>> {
    let (f, taille) = ouvrir_fichier(p)?;
    if taille > MAX {
        return Err("Fichier de secours non admissible".into());
    }
    let mut data = Vec::with_capacity(taille as usize);
    f.take(MAX + 1).read_to_end(&mut data)?;
    if data.len() as u64 > MAX {
        return Err("Fichier trop volumineux".into());
    }
    Ok(data)
}
fn ajouter(t: &mut Traces, chemin: &Path, key: String) -> Resultat<()> {
    if interdit(chemin) {
        let s = lire(chemin)?;
        if s.len() > 4096 || t.len() >= 16000 {
            return Err("Trop de preuves pour ce format".into());
        }
        t.insert(key, s);
    }
    Ok(())
}
fn inventaire(dir: &Path) -> Resultat<(Traces, Traces)> {
    prive(dir)?;
    let mut traces = Traces::new();
    for nom in SUIVI {
        ajouter(&mut traces, &dir.join(nom), nom.into())?
    }
    let mut preuves = Traces::new();
    let restauration = restaure(dir);
    if restauration {
        let local = crate::habilitation::racine(dir);
        prive(&local)?;
        for f in fs::read_dir(&local)? {
            let nom = f?.file_name().into_string().map_err(|_| "Nom illisible")?;
            if nom.starts_with(".cap-") {
                continue;
            }
            if !matches!(
                nom.as_str(),
                "accord" | "validation" | "empreinte" | "origine"
            ) && !nom.starts_with("etat-")
                && !nom.starts_with("valide-")
            {
                return Err("Preuve locale inconnue".into());
            }
            ajouter(&mut preuves, &local.join(&nom), format!("local/{nom}"))?;
        }
    }
    let reg = registre(dir);
    if interdit(&reg) {
        prive(&reg)?;
        for f in fs::read_dir(&reg)? {
            let nom = f?
                .file_name()
                .into_string()
                .map_err(|_| "Nom de preuve invalide")?;
            if nom.starts_with(".cap-")
                || (restauration && matches!(nom.as_str(), "installation" | "lecture-seule"))
            {
                continue;
            }
            if nom == "historique" {
                let h = reg.join("historique");
                prive(&h)?;
                for n in ["suivi-g1", "fin-suivi-g1", "arret-suivi-g1"] {
                    ajouter(&mut preuves, &h.join(n), format!("historique/{n}"))?;
                }
                continue;
            }
            if !matches!(nom.as_str(), "arret-g1" | "arret-suivi-g1" | "origine")
                && !["etat-", "valide-"].iter().any(|prefixe| {
                    nom.strip_prefix(prefixe)
                        .is_some_and(|s| s.parse::<u64>().is_ok())
                })
            {
                return Err("Élément du registre non reconnu".into());
            }
            ajouter(&mut preuves, &reg.join(&nom), nom)?;
        }
    }
    Ok((traces, preuves))
}

fn verifier_publication(
    p: Publication,
    preuve: impl FnOnce() -> serde_json::Value,
) -> Resultat<()> {
    match p {
        Publication::Confirmee => Ok(()),
        Publication::DurabiliteInconnue => {
            let mut constat = preuve();
            constat["publie"] = true.into();
            constat["durabiliteConfirmee"] = false.into();
            constat["relance"] = false.into();
            Err(crate::Erreur::PublicationIncertaine(constat))
        }
    }
}
fn version(db: &Connection) -> Resultat<i64> {
    Ok(db.pragma_query_value(None, "data_version", |r| r.get(0))?)
}
/// Seule la copie SQLite exige un verrou continu. Les vérifications lourdes
/// et l’écriture du fichier de secours ont lieu après sa libération.
fn copier(db: &mut Connection, copie: &Path) -> Resultat<(i64, u64)> {
    let tx = db.transaction()?;
    let debut = version(&tx)?;
    let capture = maintenant();
    let mut destination = Connection::open(copie)?;
    let etape = Backup::new(&tx, &mut destination)?.step(-1)?;
    if etape != StepResult::Done {
        return Err("Copie SQLite incomplète".into());
    }
    tx.commit()?;
    Ok((debut, capture))
}
fn verifier_version(db: &Connection, debut: i64) -> Resultat<()> {
    if version(db)? != debut {
        return Err("Base modifiée pendant la capture".into());
    }
    Ok(())
}
/// Le fichier est créé au seul emplacement choisi, jamais par remplacement.
pub fn exporter(dir: &Path, cible: &Path) -> Resultat<String> {
    exporter_avec(dir, cible, publier_dossier)
}
fn exporter_avec(
    dir: &Path,
    cible: &Path,
    publier: impl FnOnce(&Path, &Path) -> std::io::Result<Publication>,
) -> Resultat<String> {
    if restaure(dir) && !interdit(&crate::habilitation::racine(dir).join("validation")) {
        return Err("Conserver le secours d’origine après restauration".into());
    }
    let observations = crate::registre::charger(dir)?;
    let (traces, registre) = inventaire(dir)?;
    let mut db = sql::ouvrir(&dir.join("missions.sqlite"), Acces::Lecture)?;
    let tmp = chemin_temporaire(cible)?;
    creer(&tmp)?;
    let copie = tmp.join("instantane.sqlite");
    let kit = tmp.join("lot.cap");
    let _temporaires = Temporaires {
        dossier: &tmp,
        copie: &copie,
        kit: &kit,
    };
    let (debut, capture) = copier(&mut db, &copie)?;
    let copie_db = sql::ouvrir(
        &tmp.canonicalize()?.join("instantane.sqlite"),
        Acces::Lecture,
    )?;
    integrite(&copie_db)?;
    let (bilan, repere) = operations::bilan_et_repere(&copie_db, dir)?;
    drop(copie_db);
    let base = octets(&copie)?;
    let preuve = Manifeste {
        version: 2,
        observations,
        mission: "demo".into(),
        generation: 1,
        capture,
        sha256_sqlite: empreinte(&base),
        bilan,
        repere,
        traces,
        registre,
    };
    let json = serde_json::to_vec(&preuve)?;
    // Écrire et vérifier les mêmes tranches sans dupliquer la copie SQLite en RAM.
    let taille = (json.len() as u64).to_le_bytes();
    let segments: &[&[u8]] = &[ENTETE, &taille, &json, &base];
    if segments.iter().map(|s| s.len() as u64).sum::<u64>() > MAX {
        return Err("Limite de taille du secours dépassée".into());
    }

    ecrire(&kit, segments)?;
    let tx = db.transaction()?;
    verifier_version(&tx, debut)?;
    let (t, r) = inventaire(dir)?;
    if t != preuve.traces
        || r != preuve.registre
        || crate::registre::charger(dir)? != preuve.observations
        || operations::examiner(&tx, dir)? != preuve.bilan
    {
        return Err("État modifié pendant la capture".into());
    }
    tx.commit()?;
    let sha = crate::empreinte_segments(segments);
    verifier_publication(
        publier(&kit, cible)?,
        || serde_json::json!({"sha256":sha,"version":env!("CARGO_PKG_VERSION")}),
    )?;
    Ok(sha)
}
// Ne retirer que nos deux fichiers temporaires, jamais le résultat publié.
struct Temporaires<'a> {
    dossier: &'a Path,
    copie: &'a Path,
    kit: &'a Path,
}
impl Drop for Temporaires<'_> {
    fn drop(&mut self) {
        for p in [self.kit, self.copie] {
            let _ = fs::remove_file(p);
        }
        let _ = fs::remove_dir(self.dossier);
    }
}
// Uniquement le répertoire privé neuf de cet appel, jamais la destination.
pub(crate) struct Preparation<'a>(&'a Path);
impl<'a> Preparation<'a> {
    pub(crate) fn creer(tmp: &'a Path) -> Resultat<Self> {
        creer(tmp)?;
        Ok(Self(tmp))
    }
    pub(crate) fn publier(self, cible: &Path) -> Resultat<Publication> {
        let etat = publier_dossier(self.0, cible)?;
        // Même sans confirmation de durabilité, le renommage a eu lieu.
        std::mem::forget(self);
        Ok(etat)
    }
}
impl Drop for Preparation<'_> {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.0);
    }
}
fn chemin_temporaire(cible: &Path) -> Resultat<PathBuf> {
    if interdit(cible) {
        return Err("Destination existante, aucun remplacement".into());
    }
    let parent = cible.parent().ok_or("Destination absente")?;
    let tmp = parent.join(format!(".cap-secours-{}-{}", std::process::id(), continu()));
    Ok(tmp)
}
/// Essai intégral sans écriture dans le dossier utilisateur de Cap.
pub fn tester(cible: &Path, fichier: &Path, reference: &str) -> Resultat<serde_json::Value> {
    let root = std::env::temp_dir().canonicalize()?.join(format!(
        ".cap-essai-{}-{}",
        std::process::id(),
        continu()
    ));
    creer(&root)?;
    let resultat = (|| {
        let essai = root.join("Cap");
        let bilan = restaurer(&essai, fichier, reference).map_err(|e| match e {
            crate::Erreur::PublicationIncertaine(_) => {
                crate::Erreur::Refus("Durabilité de l’essai non confirmée")
            }
            autre => autre,
        })?;
        let dir = essai.join("demo");
        if !bilan.restauration || bilan.relance || bilan != operations::lire_bilan(&dir) {
            return Err("Essai non vérifiable".into());
        }
        let operations = crate::registre::lire_index(&dir)?;
        let parent = cible.parent().ok_or("Parent absent")?;
        Ok(
            serde_json::json!({"bilan":bilan,"observations":operations.observations,
            "destinationLibre":parent.is_dir()&&!interdit(cible),"architecture":std::env::consts::ARCH,
            "version":env!("CARGO_PKG_VERSION"),"sha256":reference}),
        )
    })();
    // Seule la racine aléatoire créée par cet appel est retirée.
    fs::remove_dir_all(&root)?;
    resultat
}
/// Une copie incomplète peut être consultée, jamais servir à rétablir les droits.
pub(crate) fn comparer_origine(
    dir: &Path,
    reference: &str,
    r: u64,
    h: &str,
    observations: &[String],
) -> Resultat<()> {
    let data = octets(&dir.with_file_name("Recuperation.cap"))?;
    let (m, _) = decoder(&data, reference)?;
    if m.repere != h
        || m.bilan.revision != Some(r)
        || m.bilan.arret
        || !matches!(
            m.bilan.autorite,
            crate::operations::Autorite::Concordante | crate::operations::Autorite::Retablie
        )
        || m.bilan.effet != Effet::Rattache
        || !observations.starts_with(&m.observations)
    {
        return Err("Historique incomplet ou non concordant".into());
    }
    for (n, v) in m.traces {
        if !SUIVI.contains(&n.as_str()) || lire(&dir.join(n))? != v {
            return Err("Trace de suivi divergente".into());
        }
    }
    for n in [
        "arret-suivi-g1",
        "historique/suivi-g1",
        "historique/fin-suivi-g1",
        "historique/arret-suivi-g1",
    ] {
        if let Some(v) = m.registre.get(n)
            && &lire(&registre(dir).join(n))? != v
        {
            return Err("Restriction non concordante".into());
        }
    }
    Ok(())
}
/// Seuls des noms constants sont matérialisés. Les anciens droits de commande
/// restent dans le fichier scellé, jamais dans le registre du nouveau Mac.
pub fn restaurer(cible: &Path, fichier: &Path, reference: &str) -> Resultat<Bilan> {
    let data = octets(fichier)?;
    let (m, base) = decoder(&data, reference)?;
    let tmp = chemin_temporaire(cible)?;
    let preparation = Preparation::creer(&tmp)?;
    let dir = tmp.join("demo");
    let reg = registre(&dir);
    creer(&dir)?;
    creer(&reg)?;
    for d in [&dir, &reg] {
        inscrire(&d.join("lecture-seule"), reference)?;
    }
    // Un diagnostic historique ne vaut jamais permission locale.
    if !m.bilan.arret && m.bilan.autorite.incertaine() {
        inscrire(
            &reg.join("incertitude-source"),
            &serde_json::to_string(&m.bilan.autorite)?,
        )?;
    }
    crate::habilitation::nouvelle_installation(&dir)?;
    crate::registre::restaurer(&dir, &m.observations)?;
    let path = dir.join("missions.sqlite");
    ecrire(&path, &[base])?;
    for nom in SUIVI {
        if let Some(s) = m.traces.get(nom) {
            inscrire(&dir.join(nom), s)?;
        }
    }
    for nom in ["arret-g1", "arret-suivi-g1"] {
        if let Some(s) = m.registre.get(nom) {
            inscrire(&reg.join(nom), s)?;
        }
    }
    let historique = reg.join("historique");
    creer(&historique)?;
    for nom in ["suivi-g1", "fin-suivi-g1", "arret-suivi-g1"] {
        if let Some(s) = m.registre.get(&format!("historique/{nom}")) {
            inscrire(&historique.join(nom), s)?;
        }
    }
    ecrire(&tmp.join("Recuperation.cap"), &[&data])?;
    let mut db = sql::ouvrir(&path, Acces::Lecture)?;
    let tx = db.transaction()?;
    integrite(&tx)?;
    let (b, h) = operations::bilan_et_repere(&tx, &dir)?;
    if m.repere != h
        || (m.bilan.autorite.incertaine() && !b.arret && m.bilan.autorite != b.autorite)
        || m.bilan.revision != b.revision
        || m.bilan.operation != b.operation
        || m.bilan.tentative != b.tentative
        || m.bilan.effet != b.effet
        || b.effet == Effet::Incertain
        || !b.restauration
        || m.bilan.arret != b.arret
    {
        return Err("Contenu du secours incohérent. Conserver les preuves.".into());
    }
    tx.commit()?;
    drop(db);
    for p in [&historique, &reg, &dir, &tmp] {
        synchroniser(p)?
    }
    verifier_publication(
        preparation.publier(cible)?,
        || serde_json::json!({"bilan":b,"sha256":reference}),
    )?;
    Ok(b)
}

#[test]
fn commande_pendant_traitement_de_la_copie() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().canonicalize().unwrap();
    let p = root.join("source");
    let copie = root.join("copie");
    let initial = Connection::open(&p).unwrap();
    for l in cap_coeur::sql::SCHEMA_V1.lines() {
        initial.execute(l, []).unwrap();
    }
    initial
        .execute(
            "INSERT INTO mission VALUES('demo',1,'consultation',1,1)",
            [],
        )
        .unwrap();
    drop(initial);
    let mut lecture = sql::ouvrir(&p, Acces::Lecture).unwrap();
    let (debut, _) = copier(&mut lecture, &copie).unwrap();
    let mut concurrent = sql::ouvrir(&p, Acces::Ecriture).unwrap();
    concurrent.busy_timeout(std::time::Duration::ZERO).unwrap();
    let tx = concurrent
        .transaction_with_behavior(rusqlite::TransactionBehavior::Exclusive)
        .unwrap();
    tx.execute("UPDATE mission SET etat='pause',revision=2", [])
        .unwrap();
    tx.commit().unwrap();
    assert!(verifier_version(&lecture, debut).is_err());
    let revision = |c: &Connection| {
        c.query_one("SELECT revision FROM mission", [], |r| r.get::<_, u64>(0))
            .unwrap()
    };
    assert_eq!(revision(&lecture), 2);
    assert_eq!(revision(&Connection::open(copie).unwrap()), 1);
}

#[test]
fn export_publie_sans_confirmation_restitue_lempreinte() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().canonicalize().unwrap();
    let d = root.join("demo");
    creer(&d).unwrap();
    let db = Connection::open(d.join("missions.sqlite")).unwrap();
    for l in cap_coeur::sql::SCHEMA_V1.lines() {
        db.execute(l, []).unwrap();
    }
    db.execute(
        "INSERT INTO mission VALUES('demo',1,'consultation',1,0)",
        [],
    )
    .unwrap();
    db.execute("INSERT INTO intention VALUES('DEMO-DOC-01','DEMO-T01','Cap lot 1, dossier local privé',?1,1,0,100,'cap-pilote',strftime('%FT%T+00:00','now'))",["a".repeat(64)]).unwrap();
    drop(db);
    let p = root.join("temoin.cap");
    let resultat = exporter_avec(&d, &p, |de, vers| {
        assert_eq!(publier_dossier(de, vers)?, Publication::Confirmee);
        Ok(Publication::DurabiliteInconnue)
    });
    let Err(crate::Erreur::PublicationIncertaine(v)) = resultat else {
        panic!("Publication non reconnue")
    };
    let sha = empreinte(&fs::read(&p).unwrap());
    assert_eq!(v["sha256"], sha);
    assert_eq!(v["publie"], true);
    assert_eq!(v["relance"], false);
    assert_eq!(v["durabiliteConfirmee"], false);
    assert!(exporter(&d, &p).is_err());
    assert_eq!(empreinte(&fs::read(&p).unwrap()), sha);
}

#[test]
fn format_du_secours_identique_en_segments() {
    let a = tempfile::tempdir().unwrap();
    let path = a.path().join("segments");
    let contenu = vec![37u8; 8193];
    let segments: &[&[u8]] = &[ENTETE, &[], b"\0\x01", &contenu];
    let attendu = segments.concat();
    ecrire(&path, segments).unwrap();
    assert_eq!(fs::read(&path).unwrap(), attendu);
    assert_eq!(crate::empreinte_segments(segments), empreinte(&attendu));
    assert!(ecrire(&path, &[b"autre"]).is_err());
}
