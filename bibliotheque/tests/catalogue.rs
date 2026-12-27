use cap_bibliotheque::catalogue::{Lecture::*, admettre, consulter, initialiser};
use serde_json::{Value, json};
use std::fs;
use tempfile::tempdir;
use uuid::Uuid;
fn fiche(id: Uuid, revision: u32, titre: &str) -> Value {
    json!({"id":id,"revision":revision,"titre":titre,"texte":"Océan, cœur en verre et Æther."})
}
#[test]
fn reprise_renommage_et_retrait() {
    let t = tempdir().unwrap();
    let d = t.path().canonicalize().unwrap().join("copies");
    initialiser(&d).unwrap();
    assert!(initialiser(&d).is_err());
    let lot = t.path().join("lot.json");
    let importer = |f: Vec<Value>, r: Vec<Uuid>| {
        fs::write(
            &lot,
            json!({"format":1,"fiches":f,"retraits":r}).to_string(),
        )
        .unwrap();
        admettre(&d, &lot).unwrap()
    };
    let a = Uuid::new_v4();
    let b = Uuid::new_v4();
    let f = fiche(a, 1, "Phare");
    let g = fiche(b, 1, "Jardin");
    assert_eq!(importer(vec![f.clone()], vec![])["changements"], 1);
    let inv = t.path().join("attendus");
    fs::write(
        &inv,
        json!({"format":1,"attendus":[{"id":a,"revision":1},{"id":b,"revision":1}]}).to_string(),
    )
    .unwrap();
    let bilan = || consulter(&d, Verifier(&inv)).unwrap()["resultat"]["ecarts"].clone();
    assert_eq!(bilan()[0]["id"], json!(b));
    assert_eq!(importer(vec![f.clone(), g], vec![])["identiques"], 1);
    assert_eq!(bilan(), json!([]));
    let chercher = |s: &str| {
        consulter(&d, Chercher(s)).unwrap()["resultat"]["fiches"]
            .as_array()
            .unwrap()
            .len()
    };
    assert_eq!(chercher("coeur ocean aether"), 2);
    assert_eq!(chercher("Phare OR Jardin"), 0);
    assert_eq!(chercher("() * :"), 0);
    assert_eq!(
        importer(vec![fiche(a, 3, "Futur")], vec![])["conflits"],
        json!([a])
    );
    assert_eq!(
        importer(vec![fiche(a, 1, "Autre")], vec![])["conflits"],
        json!([a])
    );
    let mut revision = fiche(a, 2, "Archives");
    assert_eq!(
        importer(vec![revision.clone()], vec![])["conflits"],
        json!([a])
    );
    revision["parent"] =
        consulter(&d, Fiche(&a.to_string())).unwrap()["resultat"]["empreinte"].clone();
    assert_eq!(importer(vec![revision], vec![])["generation"], 3);
    assert_eq!(importer(vec![f.clone()], vec![])["anciens"], json!([a]));
    assert_eq!(chercher("phare"), 0);
    assert_eq!(chercher("archives"), 1);
    let base = d.join("catalogue.sqlite");
    let avant = fs::read(&base).unwrap();
    assert_eq!(
        importer(vec![fiche(a, 3, "Annuaire")], vec![a])["exclus"],
        json!([a])
    );
    assert_eq!(importer(vec![f], vec![])["generation"], 4);
    assert!(consulter(&d, Fiche(&a.to_string())).is_err());
    assert_eq!(chercher("archives"), 0);
    assert_eq!(chercher("ocean"), 1);
    fs::write(base, avant).unwrap();
    assert!(consulter(&d, Liste).is_err());
    assert!(consulter(&d, Chercher("archives")).is_err());
    assert!(admettre(&d, &lot).is_err());
}

#[test]
fn homonymes_rejeu_et_publication_interrompue() {
    let temp = tempdir().unwrap();
    let p = temp.path().canonicalize().unwrap();
    let d = p.join("base");
    initialiser(&d).unwrap();
    let lot = p.join("lot");
    let fiches: Vec<_> = (0..23)
        .map(|_| fiche(Uuid::new_v4(), 1, "Même titre"))
        .collect();
    fs::write(
        &lot,
        json!({"format":1,"fiches":fiches,"retraits":[]}).to_string(),
    )
    .unwrap();
    for nom in [".DS_Store", ".localized", "._1"] {
        fs::write(p.join("base.reperes").join(nom), "vue").unwrap();
    }
    fs::write(p.join("base.reperes/.cap-1-2"), "partiel").unwrap();
    let premier = admettre(&d, &lot).unwrap();
    assert_eq!(premier["changements"], 23);
    let second = admettre(&d, &lot).unwrap();
    assert_eq!(second["identiques"], 23);
    assert_eq!(second["generation"], premier["generation"]);
    let liste = consulter(&d, Liste).unwrap();
    assert_eq!(liste["resultat"]["fiches"].as_array().unwrap().len(), 23);
    let trouve = consulter(&d, Chercher("meme")).unwrap();
    assert_eq!(trouve["resultat"]["tronque"], true);
    assert_eq!(trouve["resultat"]["fiches"].as_array().unwrap().len(), 20);
    let repere = p.join("base.reperes/1");
    let preuve = fs::read(&repere).unwrap();
    fs::write(&repere, "incorrect").unwrap();
    assert!(consulter(&d, Liste).is_err());
    fs::write(repere, preuve).unwrap();
    fs::write(p.join("base.reperes/2"), "interruption").unwrap();
    assert!(consulter(&d, Liste).is_err());
    assert!(admettre(&d, &lot).is_err());
}
#[test]
fn lots_non_admissibles() {
    let temp = tempdir().unwrap();
    let p = temp.path().canonicalize().unwrap();
    let d = p.join("base");
    let lot = p.join("lot");
    initialiser(&d).unwrap();
    let id = Uuid::new_v4();
    for fiches in [
        vec![fiche(id, 0, "A")],
        vec![fiche(id, 1, "A"), fiche(id, 1, "B")],
        vec![fiche(Uuid::nil(), 1, "A")],
        vec![fiche(id, 1, "")],
        vec![fiche(id, 1, "titre\n")],
    ] {
        fs::write(
            &lot,
            json!({"format":1,"fiches":fiches,"retraits":[]}).to_string(),
        )
        .unwrap();
        assert!(admettre(&d, &lot).is_err());
    }
    fs::write(&lot, " ".repeat(1_000_001)).unwrap();
    assert!(admettre(&d, &lot).is_err());
    fs::write(
        &lot,
        r#"{"format":1,"fiches":[],"retraits":[],"ordre":"pause"}"#,
    )
    .unwrap();
    assert!(admettre(&d, &lot).is_err());
    #[cfg(unix)]
    {
        fs::write(&lot, r#"{"format":1,"fiches":[],"retraits":[]}"#).unwrap();
        let lien = p.join("lien");
        std::os::unix::fs::symlink(&lot, &lien).unwrap();
        assert!(admettre(&d, &lien).is_err());
    }
    assert_eq!(consulter(&d, Liste).unwrap()["generation"], 0);
}

#[test]
fn retour_de_plusieurs_generations_avec_ancien_repere() {
    let temp = tempdir().unwrap();
    let p = temp.path().canonicalize().unwrap();
    let d = p.join("base");
    initialiser(&d).unwrap();
    let lot = p.join("lot");
    let a = Uuid::new_v4();
    let envoyer = |id: Uuid, retraits: Vec<Uuid>| {
        fs::write(
            &lot,
            json!({"format":1,"fiches":[fiche(id,1,"Dossier")],"retraits":retraits}).to_string(),
        )
        .unwrap();
        admettre(&d, &lot).unwrap();
    };
    envoyer(a, vec![]);
    let base = d.join("catalogue.sqlite");
    let repere = p.join("base.reperes/1");
    let ancien = fs::read(&base).unwrap();
    let temoin = fs::read(&repere).unwrap();
    envoyer(Uuid::new_v4(), vec![a]);
    envoyer(Uuid::new_v4(), vec![]);
    fs::write(base, ancien).unwrap();
    fs::write(repere, temoin).unwrap();
    assert!(consulter(&d, Liste).is_err());
    assert!(admettre(&d, &lot).is_err());
    let recent = p.join("base.reperes/3");
    for masque in [".3", ".localized", ".DS_Store", "._3", ".cap-1-2"] {
        let autre = p.join("base.reperes").join(masque);
        fs::rename(&recent, &autre).unwrap();
        assert!(consulter(&d, Liste).is_err(), "témoin masqué sous {masque}");
        assert!(admettre(&d, &lot).is_err());
        fs::rename(&autre, &recent).unwrap();
    }
}

#[test]
fn interruption_entre_temoin_et_commit() {
    for deux in [true, false] {
        let temp = tempdir().unwrap();
        let p = temp.path().canonicalize().unwrap();
        let d = p.join("base");
        initialiser(&d).unwrap();
        let lot = p.join("lot");
        let a = Uuid::new_v4();
        fs::write(
            &lot,
            json!({"format":1,"fiches":[fiche(a,1,"Mer")],"retraits":[]}).to_string(),
        )
        .unwrap();
        admettre(&d, &lot).unwrap();
        let base = d.join("catalogue.sqlite");
        let repere = p.join("base.reperes/1");
        let ancien = fs::read(&base).unwrap();
        let temoin = fs::read(&repere).unwrap();
        let retrait = p.join("retrait");
        fs::write(
            &retrait,
            json!({"format":1,"fiches":[],"retraits":[a]}).to_string(),
        )
        .unwrap();
        admettre(&d, &retrait).unwrap();
        fs::write(&base, ancien).unwrap();
        if deux {
            fs::write(&repere, temoin).unwrap();
        }
        assert!(consulter(&d, Liste).is_err());
        assert!(admettre(&d, &lot).is_err());
        assert_eq!(admettre(&d, &retrait).unwrap()["generation"], 2);
        assert_eq!(
            consulter(&d, Liste).unwrap()["resultat"]["fiches"],
            json!([])
        );
        assert_eq!(admettre(&d, &retrait).unwrap()["retraits"], 0);
    }
}
