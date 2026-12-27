use cap_bibliotheque::{
    Fiche,
    depot::{Veille, candidats},
    recherche::{Erreur, Recherche},
};
use std::fs;
use std::time::{Duration, Instant};
use tempfile::tempdir;
use uuid::Uuid;

fn fiche(titre: &str) -> Fiche {
    Fiche::nouvelle(titre.to_owned(), "Énergie du large".into())
}

#[test]
fn rattrapage_sans_veille_ni_notification() {
    let depot = tempdir().unwrap();
    let racine = depot.path().canonicalize().unwrap();
    assert!(candidats(&racine).unwrap().is_empty());
    let entree = racine.join("arrivee.cap.json");
    fs::write(&entree, serde_json::to_vec(&fiche("Nord")).unwrap()).unwrap();
    assert_eq!(candidats(&racine).unwrap(), [entree]);
}

#[test]
fn un_retrait_bloque_les_revisions_tardives_de_la_session() {
    let mut index = Recherche::nouvelle().unwrap();
    let f = fiche("Atlantique");
    index.appliquer(&[], &[f.id]).unwrap();
    index.appliquer(&[f], &[]).unwrap();
    assert!(index.chercher("Atlantique").unwrap().is_empty());
}

#[test]
fn un_conflit_ne_doit_pas_exposer_une_fiche_retiree() {
    let mut index = Recherche::nouvelle().unwrap();
    let f = fiche("Atlantique");
    index.appliquer(std::slice::from_ref(&f), &[]).unwrap();
    let a = fiche("A");
    let mut b = fiche("B");
    b.id = a.id;
    assert!(index.appliquer(&[a, b], &[f.id]).is_err());
    if let Ok(ids) = index.chercher("Atlantique") {
        assert!(ids.is_empty());
    }
}

#[test]
fn identite_conservee_entre_producteurs() {
    let a = fiche("Étude");
    assert_eq!(a.id.get_version_num(), 4);
    assert_ne!(a.id, fiche("Étude").id);
    let mut b: Fiche = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
    b.titre = "Océan".into();
    assert_eq!(a.id, b.id);
    assert!(serde_json::from_str::<Fiche>(r#"{"titre":"A","texte":"B"}"#).is_err());
}

#[test]
fn filtrage_independant_du_profil_et_des_regles_du_depot() {
    let d = tempdir().unwrap();
    let racine = d.path().canonicalize().unwrap();
    for dir in ["travail", ".prive", "target", "node_modules"] {
        fs::create_dir(racine.join(dir)).unwrap();
        fs::write(racine.join(dir).join("A.cap.json"), b"").unwrap();
    }
    for f in [".cache.cap.json", "b.cap.json.part", "c.json", "a.txt"] {
        fs::write(racine.join(f), b"").unwrap();
    }
    fs::write(racine.join(".ignore"), "travail/\n").unwrap();
    assert_eq!(
        candidats(&racine).unwrap(),
        [racine.join("travail/A.cap.json")]
    );
    assert!(candidats(&racine.join("c.json")).is_err());
    assert!(candidats(&racine.join("absent")).is_err());
}

#[cfg(unix)]
#[test]
fn aucune_traversee_des_liens() {
    use std::os::unix::fs::symlink;
    let d = tempdir().unwrap();
    let ailleurs = tempdir().unwrap();
    let fichier = ailleurs.path().join("autre.cap.json");
    fs::write(&fichier, b"").unwrap();
    symlink(ailleurs.path(), d.path().join("autre")).unwrap();
    symlink(&fichier, d.path().join("lien.cap.json")).unwrap();
    assert!(candidats(d.path()).unwrap().is_empty());
    assert!(candidats(&d.path().join("autre")).is_err());
}

#[test]
fn notification_et_rattrapage_sur_copie_fictive() {
    let d = tempdir().unwrap();
    let racine = d.path().canonicalize().unwrap();
    let veille = Veille::ouvrir(&racine).unwrap();
    assert!(veille.prendre_signal());
    assert!(candidats(&racine).unwrap().is_empty());
    let f = fiche("Atlantique");
    let temp = racine.join("publication.part");
    fs::write(&temp, serde_json::to_vec(&f).unwrap()).unwrap();
    fs::rename(temp, racine.join("fiche.cap.json")).unwrap();
    let depart = Instant::now();
    while !veille.prendre_signal() {
        assert!(
            depart.elapsed() < Duration::from_secs(8),
            "Aucun signal du système"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // Le signal a été consommé. Le rattrapage explicite reste possible.
    let fichiers = candidats(&racine).unwrap();
    assert_eq!(fichiers.len(), 1);
    let copie: Fiche = serde_json::from_slice(&fs::read(&fichiers[0]).unwrap()).unwrap();
    let mut index = Recherche::nouvelle().unwrap();
    index.appliquer(&[copie], &[]).unwrap();
    assert_eq!(index.chercher("Atlantique").unwrap(), [f.id]);
}

#[test]
fn recherche_francaise_litterale() {
    let mut index = Recherche::nouvelle().unwrap();
    let f = fiche("Au cœur de l’océan, œuvre sur la Côte-d’Azur");
    let id = f.id;
    index.appliquer(&[f], &[]).unwrap();
    for q in [
        "oeuvre",
        "œuvre",
        "cœur",
        "COEUR",
        "ocean",
        "OCÉAN",
        "cote d'azur",
        "énergie coeur",
        "cœur du large",
    ] {
        assert_eq!(index.chercher(q).unwrap(), [id], "{q}");
    }
    for q in ["", "  ", "*", "!!!", "océan volcan", "coeur OR volcan"] {
        assert!(index.chercher(q).unwrap().is_empty(), "{q}");
    }
}

#[test]
fn renommage_repetition_et_retrait_prioritaire() {
    let mut index = Recherche::nouvelle().unwrap();
    let mut f = fiche("Atlantique");
    let autre = fiche("Atlantique");
    let id = f.id;
    let id_autre = autre.id;
    index.appliquer(std::slice::from_ref(&f), &[]).unwrap();
    index.appliquer(&[autre], &[]).unwrap();
    assert_eq!(index.chercher("Atlantique").unwrap().len(), 2);
    f.titre = "Pacifique".into();
    for _ in 0..2 {
        index.appliquer(std::slice::from_ref(&f), &[]).unwrap();
        assert_eq!(index.chercher("Pacifique").unwrap(), [id]);
        assert_eq!(index.chercher("Atlantique").unwrap(), [id_autre]);
    }
    index.appliquer(&[f], &[id]).unwrap();
    assert!(index.chercher("Pacifique").unwrap().is_empty());
    assert_eq!(index.chercher("large").unwrap(), [id_autre]);
}

#[test]
fn lot_ambigu_refuse_avant_ecriture() {
    let mut index = Recherche::nouvelle().unwrap();
    let a = fiche("A");
    let mut b = fiche("B");
    b.id = a.id;
    assert!(matches!(
        index.appliquer(&[a, b], &[]),
        Err(Erreur::Conflit)
    ));
    let mut c = fiche("C");
    c.id = Uuid::nil();
    assert!(matches!(
        index.appliquer(&[c], &[]),
        Err(Erreur::Identifiant)
    ));
    assert!(index.chercher("large").unwrap().is_empty());
}
