//! Tests isolés, sans pilote, WebView, ordre système ou service.
use cap::{
    Erreur, Resultat,
    continuite::Registre,
    mission::{self, Commande, Continuite},
    sql::{self, Acces},
    systeme,
};
use rusqlite::Connection;
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    sync::Barrier,
    thread,
};
use tempfile::TempDir;

fn destination() -> (TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap().join("demo");
    for destination in [&dir, &systeme::registre(&dir)] {
        systeme::creer_prive(destination).unwrap();
    }
    let path = dir.join("essai.sqlite");
    (temp, path)
}

fn registre(path: &Path) -> Registre<'_> {
    Registre {
        dir: path.parent().unwrap(),
    }
}
fn initialiser(path: &Path) {
    let db = Connection::open(path).unwrap();
    for ligne in cap_coeur::sql::SCHEMA_V1.lines() {
        db.execute(ligne, []).unwrap();
    }
    db.execute(
        "INSERT INTO mission VALUES('demo',1,'consultation',1,1)",
        [],
    )
    .unwrap();
    db.execute(
        "INSERT INTO journal VALUES(1,'DEMO-C01','admission','Mac local',NULL,'t','t')",
        [],
    )
    .unwrap();
    systeme::inscrire(
        &systeme::registre(path.parent().unwrap()).join("origine"),
        "1",
    )
    .unwrap();
    registre(path).reserver(&db, 1).unwrap();
}

fn etat(db: &Connection) -> (String, u64, u64) {
    db.query_one(
        "SELECT etat,revision,(SELECT count(*) FROM journal) FROM mission",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
    .unwrap()
}

fn commande(action: &str, base: u64) -> Commande<'_> {
    Commande {
        action,
        base,
        emission: 100,
        canal: "terminal",
    }
}

fn course(path: &Path, revision: u64) {
    let barriere = Barrier::new(2);
    let mut a = sql::ouvrir(path, Acces::Ecriture).unwrap();
    let mut b = sql::ouvrir(path, Acces::Ecriture).unwrap();
    let tenter = |db: &mut Connection| -> Resultat<mission::Issue> {
        assert_eq!(etat(db).1, revision);
        barriere.wait();
        mission::appliquer(
            db,
            commande("pause", revision),
            &registre(path),
            || (100, 0),
            || false,
        )
    };
    let resultats = thread::scope(|s| {
        let premier = s.spawn(|| tenter(&mut a));
        let second = s.spawn(|| tenter(&mut b));
        [premier.join().unwrap(), second.join().unwrap()]
    });
    assert_eq!(resultats.iter().filter(|r| r.is_ok()).count(), 1);
    assert_eq!(
        resultats
            .iter()
            .filter(|r| matches!(r, Err(Erreur::Conflit)))
            .count(),
        1
    );
    assert_eq!(etat(&a), ("pause".into(), revision + 1, revision + 1));
    assert_eq!(etat(&b), etat(&a));
}

#[test]
fn deux_connexions_une_seule_transition() {
    let (_temp, path) = destination();
    initialiser(&path);
    course(&path, 1);
}

#[test]
fn un_arret_tardif_annule_aussi_le_journal() {
    let (_temp, path) = destination();
    initialiser(&path);
    let mut db = sql::ouvrir(&path, Acces::Ecriture).unwrap();
    let second = Cell::new(false);
    let resultat = mission::appliquer(
        &mut db,
        commande("pause", 1),
        &registre(&path),
        || (100, 0),
        || second.replace(true),
    );
    assert!(matches!(
        resultat,
        Err(Erreur::Refus("Ordre d’arrêt prioritaire"))
    ));
    drop(db);
    let apres = sql::ouvrir(&path, Acces::Lecture).unwrap();
    assert_eq!(etat(&apres), ("consultation".into(), 1, 1));
}

#[test]
fn aucun_fichier_cree_ni_migre_et_lecture_stricte() {
    let (_temp, path) = destination();
    for mode in [Acces::Lecture, Acces::Ecriture] {
        assert!(sql::ouvrir(&path, mode).is_err());
        assert!(!path.exists());
    }
    initialiser(&path);
    let db = sql::ouvrir(&path, Acces::Lecture).unwrap();
    assert!(db.execute("UPDATE mission SET revision=2", []).is_err());
    let trusted: bool = db
        .pragma_query_value(None, "trusted_schema", |r| r.get(0))
        .unwrap();
    assert!(!trusted);
    drop(db);
    Connection::open(&path)
        .unwrap()
        .pragma_update(None, "user_version", 42)
        .unwrap();
    let avant = fs::read(&path).unwrap();
    assert!(matches!(
        sql::ouvrir(&path, Acces::Ecriture),
        Err(Erreur::Refus(_))
    ));
    assert_eq!(avant, fs::read(path).unwrap());
}

#[cfg(unix)]
#[test]
fn le_fichier_de_base_ne_peut_pas_etre_un_lien() {
    let (_temp, path) = destination();
    initialiser(&path);
    let lien = path.with_extension("lien");
    std::os::unix::fs::symlink(&path, &lien).unwrap();
    assert!(sql::ouvrir(&lien, Acces::Lecture).is_err());
    assert!(sql::ouvrir(&lien, Acces::Ecriture).is_err());
}

#[test]
fn echec_du_journal_annule_la_modification() {
    let (_temp, path) = destination();
    initialiser(&path);
    let mut db = sql::ouvrir(&path, Acces::Ecriture).unwrap();
    db.execute(
        "CREATE TRIGGER refus BEFORE INSERT ON journal BEGIN SELECT RAISE(ABORT,'arrêt'); END",
        [],
    )
    .unwrap();
    assert!(matches!(
        mission::appliquer(
            &mut db,
            commande("pause", 1),
            &registre(&path),
            || (100, 0),
            || false
        ),
        Err(Erreur::Base(_))
    ));
    assert_eq!(etat(&db), ("consultation".into(), 1, 1));
}

fn vue(db: &mut Connection) -> serde_json::Value {
    serde_json::to_value(mission::lire(db, String::new(), false, || false).unwrap()).unwrap()
}

#[test]
#[ignore = "Nécessite la sauvegarde fermée du lot 1, révision 3. Seule une copie temporaire est ouverte par SQLite."]
fn compatibilite_sur_copie_du_lot_1() {
    let source = PathBuf::from(
        std::env::var_os("CAP_SAUVEGARDE_TEST").expect("CAP_SAUVEGARDE_TEST requise"),
    );
    let original = fs::read(&source).unwrap();
    let (_temp, path) = destination();
    fs::write(&path, &original).unwrap();
    let mut db = sql::ouvrir(&path, Acces::Ecriture).unwrap();
    let avant = vue(&mut db);
    assert_eq!(avant["revision"], 3);
    assert_eq!(avant["recu"]["operation"], "DEMO-DOC-01");
    assert_eq!(avant["sources"].as_array().unwrap().len(), 4);
    systeme::inscrire(
        &systeme::registre(path.parent().unwrap()).join("origine"),
        "3",
    )
    .unwrap();
    registre(&path).reserver(&db, 3).unwrap();
    course(&path, 3);
    let reprise = || commande("reprendre", 4);
    let appels = Cell::new(0);
    let doute = || {
        let i = appels.get();
        appels.set(i + 1);
        if i == 2 { (131, 1000) } else { (100, 0) }
    };
    assert!(matches!(
        mission::appliquer(&mut db, reprise(), &registre(&path), doute, || false),
        Err(Erreur::Refus("Validité à reconfirmer"))
    ));
    assert_eq!(etat(&db), ("pause".into(), 4, 4));
    mission::appliquer(&mut db, reprise(), &registre(&path), || (100, 0), || false).unwrap();
    let apres = vue(&mut db);
    assert_eq!(apres["revision"], 5);
    assert_eq!(apres["etat"], "consultation");
    for champ in ["recu", "dossier", "sources", "rapport"] {
        assert!(avant[champ] == apres[champ], "Écart sur {champ}");
    }
    let arret =
        serde_json::to_value(mission::lire(&mut db, String::new(), false, || true).unwrap())
            .unwrap();
    assert_eq!(arret["etat"], "arrêt");
    for incident in [
        "UPDATE pieces SET contenu='altéré' WHERE nom='rapport.md'",
        "UPDATE recu SET effet='inconnu'",
        "UPDATE recu SET effet='2026-12-25T23:51:49+00:00'",
        "UPDATE recu SET empreinte='incompatible'",
        "UPDATE mission SET revision=6",
        "UPDATE intention SET inventaire='incompatible'",
        "UPDATE pieces SET contenu='{}', empreinte=?1 WHERE nom='S1.json'",
    ] {
        let avant_incident = fs::read(&path).unwrap();
        let (_dossier, cible) = destination();
        fs::write(&cible, avant_incident).unwrap();
        let mut essai = sql::ouvrir(&cible, Acces::Ecriture).unwrap();
        if incident.contains("?1") {
            essai.execute(incident, [cap::empreinte(b"{}")]).unwrap();
        } else {
            essai.execute(incident, []).unwrap();
        }
        assert!(
            mission::lire(&mut essai, String::new(), false, || false).is_err(),
            "Incident non détecté"
        );
    }
    assert!(fs::read(source).unwrap() == original);
}

#[test]
fn pause_reaffirmee_invalide_ancienne_reprise() {
    let (_temp, path) = destination();
    initialiser(&path);
    let mut db = sql::ouvrir(&path, Acces::Ecriture).unwrap();
    for r in 1..=2 {
        mission::appliquer(
            &mut db,
            commande("pause", r),
            &registre(&path),
            || (100, 0),
            || false,
        )
        .unwrap();
    }
    assert_eq!(etat(&db), ("pause".into(), 3, 3));
    assert!(matches!(
        mission::appliquer(
            &mut db,
            commande("reprendre", 2),
            &registre(&path),
            || (100, 0),
            || false
        ),
        Err(Erreur::Conflit)
    ));
}
#[test]
fn refus_restauration_meme_apres_perte_de_la_base() {
    let (_temp, path) = destination();
    initialiser(&path);
    let ancien = fs::read(&path).unwrap();
    let reg = registre(&path);
    let mut db = sql::ouvrir(&path, Acces::Ecriture).unwrap();
    mission::appliquer(&mut db, commande("pause", 1), &reg, || (100, 0), || false).unwrap();
    drop(db);
    fs::write(&path, ancien).unwrap();
    let mut db = sql::ouvrir(&path, Acces::Ecriture).unwrap();
    assert!(
        mission::appliquer(&mut db, commande("pause", 1), &reg, || (100, 0), || false).is_err()
    );
    assert_eq!(etat(&db), ("consultation".into(), 1, 1));
}
#[test]
fn interruption_apres_reservation_sans_reutilisation() {
    let (_temp, path) = destination();
    initialiser(&path);
    let reg = registre(&path);
    let mut db = sql::ouvrir(&path, Acces::Ecriture).unwrap();
    let stop = || systeme::registre(reg.dir).join("etat-2").exists();
    assert!(mission::appliquer(&mut db, commande("pause", 1), &reg, || (100, 0), stop).is_err());
    assert_eq!(etat(&db), ("consultation".into(), 1, 1));
    assert!(reg.verifier(&db, 1).is_err());
}
#[test]
fn arret_pendant_lecteur_concurrent() {
    use std::{
        io::{BufRead, BufReader, Write},
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    if let Some(copie) = std::env::var_os("CAP_LECTEUR_TEST") {
        let lecteur = sql::ouvrir(Path::new(&copie), Acces::Lecture).unwrap();
        lecteur.execute_batch("BEGIN").unwrap();
        assert_eq!(etat(&lecteur).1, 2);
        println!("LECTEUR_PRET");
        let mut ligne = String::new();
        std::io::stdin().read_line(&mut ligne).unwrap();
        assert_eq!(etat(&lecteur).1, 2);
        lecteur.execute_batch("ROLLBACK").unwrap();
        return;
    }
    let (_temp, path) = destination();
    initialiser(&path);
    let reg = registre(&path);
    let mut db = sql::ouvrir(&path, Acces::Ecriture).unwrap();
    mission::appliquer(&mut db, commande("pause", 1), &reg, || (100, 0), || false).unwrap();
    let sonde = sql::ouvrir(&path, Acces::Ecriture).unwrap();
    sonde.busy_timeout(Duration::ZERO).unwrap();
    let mut lecteur = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "arret_pendant_lecteur_concurrent", "--nocapture"])
        .env("CAP_LECTEUR_TEST", &path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lignes = BufReader::new(lecteur.stdout.take().unwrap()).lines();
    assert!(lignes.any(|s| s.unwrap().contains("LECTEUR_PRET")));
    thread::scope(|s| {
        let ecriture = s.spawn(|| {
            mission::appliquer(
                &mut db,
                commande("reprendre", 2),
                &reg,
                || (100, 0),
                || systeme::bloque(reg.dir),
            )
        });
        let debut = Instant::now();
        loop {
            if let Err(e) =
                sonde.query_one("SELECT revision FROM mission", [], |r| r.get::<_, u64>(0))
            {
                assert_eq!(
                    e.sqlite_error_code(),
                    Some(rusqlite::ErrorCode::DatabaseBusy)
                );
                break;
            }
            assert!(debut.elapsed() < Duration::from_millis(850));
            thread::yield_now()
        }
        systeme::inscrire(
            &reg.dir.join("arret-g1"),
            "arret-g1 100 +00:00 (secondes Unix)\n",
        )
        .unwrap();
        writeln!(lecteur.stdin.as_mut().unwrap(), "fin").unwrap();
        assert!(lecteur.wait().unwrap().success());
        assert!(matches!(
            ecriture.join().unwrap(),
            Err(Erreur::Refus("Génération arrêtée"))
        ));
    });
    assert_eq!(etat(&db), ("pause".into(), 2, 2));
    assert!(!systeme::registre(reg.dir).join("etat-3").exists());
}
