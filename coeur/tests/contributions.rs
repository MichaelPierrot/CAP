use cap_coeur::{Erreur, contributions::*, empreinte};
use serde_json::{Value, json};

fn origine() -> Origine {
    Origine {
        fournisseur: "slack".into(),
        application: "slack".into(),
        compte: "prive-a".into(),
        espace: "equipe-a".into(),
        fil: "canal-1".into(),
        objet: "100.001".into(),
    }
}
fn cadre(o: &Origine) -> Cadre {
    Cadre {
        execution: "session-a".into(),
        mission: "atlas".into(),
        acces: [o.clone()].into(),
        retraits: Default::default(),
    }
}
fn fiche(o: &Origine) -> Value {
    json!({"format":1,"mission":"atlas","origine":o,"revision":1,"parent":null,
        "auteur_declare":{"nom":"Grok Bot","fournisseur":"SpaceXSI","application":"Grok Bot","role":"Lecture"},
        "expediteur_affiche":"Compte commun","relais_affiches":["Build"],"resultat":"Comparer les sources.",
        "references":["DOI-1"],"pieces_absentes":["planche.pdf"],"couverture":"partielle"})
}
fn ajouter(r: &mut Registre, o: &Origine, f: &Value) -> String {
    match r.importer(o, f.to_string().as_bytes()).unwrap() {
        Admission::Ajout(s) => s,
        _ => panic!("ajout attendu"),
    }
}
fn lier(c: &Cadre, versions: Vec<String>) -> Attribution {
    Attribution {
        controle: c.repere().unwrap(),
        travail: "comparaison".into(),
        agent: "agent-a".into(),
        preuve: "recu-42".into(),
        versions,
    }
}
#[test]
fn application_auteur_relais_et_canal_distincts() {
    let o = origine();
    let c = cadre(&o);
    let mut r = Registre::nouveau(&c).unwrap();
    ajouter(&mut r, &o, &fiche(&o));
    let v = r.vue(&[]).unwrap();
    assert!(v[0].agent.is_none());
    let f = v[0].traces[0].fiche;
    assert_eq!(
        f.auteur_declare.as_ref().unwrap().application.as_deref(),
        Some("Grok Bot")
    );
    assert_eq!(f.relais_affiches, ["Build"]);
    assert_eq!(f.origine.application, "slack");
    assert_eq!(f.expediteur_affiche.as_deref(), Some("Compte commun"));
}
#[test]
fn meme_texte_meme_nom_meme_reference_sept_origines_distinctes() {
    let a = origine();
    let mut c = cadre(&a);
    for champ in [
        "compte",
        "espace",
        "fil",
        "objet",
        "fournisseur",
        "application",
    ] {
        let mut b = serde_json::to_value(&a).unwrap();
        b[champ] = json!("autre");
        c.acces.insert(serde_json::from_value(b).unwrap());
    }
    let mut r = Registre::nouveau(&c).unwrap();
    for o in &c.acces {
        ajouter(&mut r, o, &fiche(o));
    }
    let v = r.vue(&[]).unwrap();
    assert_eq!(v.len(), 7);
    assert!(v.iter().all(|l| l.agent.is_none() && l.traces.len() == 1));
}
#[test]
fn droits_et_destination_imposes_hors_de_la_fiche() {
    let a = origine();
    let mut b = a.clone();
    b.compte = "prive-b".into();
    let c = cadre(&a);
    let mut r = Registre::nouveau(&c).unwrap();
    assert!(r.importer(&a, fiche(&b).to_string().as_bytes()).is_err());
    assert!(r.importer(&b, fiche(&b).to_string().as_bytes()).is_err());
    for (cle, val) in [
        ("mission", json!("ailleurs")),
        ("agent", json!("usurpe")),
        ("format", json!(2)),
        ("commande", json!("agir")),
        ("couverture", json!("inconnue")),
        ("couverture", json!("complete")),
        ("references", json!([""])),
        ("resultat", json!("  ")),
        ("resultat", json!("x".repeat(8193))),
    ] {
        let mut f = fiche(&a);
        f[cle] = val;
        assert!(r.importer(&a, f.to_string().as_bytes()).is_err());
    }
    assert!(r.importer(&a, &vec![b' '; 16385]).is_err());
    let double = fiche(&a).to_string().replacen('{', "{\"format\":1,", 1);
    assert!(r.importer(&a, double.as_bytes()).is_err());
    assert!(r.vue(&[]).unwrap().is_empty());
}
#[test]
fn retour_perdu_ancienne_revision_et_conflit_sans_ecrasement() {
    let o = origine();
    let c = cadre(&o);
    let mut r = Registre::nouveau(&c).unwrap();
    let mut f = fiche(&o);
    let v1 = ajouter(&mut r, &o, &f);
    f["resultat"] = json!("Seconde version");
    let avant = r.sauvegarder().unwrap();
    for (revision, parent) in [(1, Value::Null), (2, json!("a".repeat(64))), (3, json!(v1))] {
        f["revision"] = json!(revision);
        f["parent"] = parent;
        assert!(matches!(
            r.importer(&o, f.to_string().as_bytes()),
            Err(Erreur::Conflit)
        ));
        assert_eq!(avant, r.sauvegarder().unwrap());
    }
    f["revision"] = json!(2);
    f["parent"] = json!(v1);
    let v2 = ajouter(&mut r, &o, &f);
    let copie = r.sauvegarder().unwrap();
    for deja in [fiche(&o), f] {
        assert_eq!(
            r.importer(&o, &serde_json::to_vec_pretty(&deja).unwrap())
                .unwrap(),
            Admission::DejaVue
        );
    }
    assert_eq!(copie, r.sauvegarder().unwrap());
    assert!(r.vue(&[lier(&c, vec![v1])]).is_err());
    assert_eq!(r.vue(&[]).unwrap()[0].traces[0].empreinte, v2);
    let restaure = Registre::restaurer(&c, &copie, &empreinte(&copie)).unwrap();
    assert_eq!(copie, restaure.sauvegarder().unwrap());
}
#[test]
fn un_travail_deux_traces_uniquement_sur_decision_locale() {
    let a = origine();
    let mut b = a.clone();
    b.application = "grok-bot".into();
    b.fournisseur = "spacexsi".into();
    let mut c = cadre(&a);
    c.acces.insert(b.clone());
    let mut r = Registre::nouveau(&c).unwrap();
    let x = ajouter(&mut r, &a, &fiche(&a));
    let y = ajouter(&mut r, &b, &fiche(&b));
    assert_eq!(r.vue(&[]).unwrap().len(), 2);
    let mut lien = lier(&c, vec![x.clone(), y.clone()]);
    let v = r.vue(std::slice::from_ref(&lien)).unwrap();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].traces.len(), 2);
    assert_eq!(v[0].agent, Some("agent-a"));
    lien.preuve.clear();
    assert!(r.vue(&[lien]).is_err());
    assert!(r.vue(&[lier(&c, vec![x.clone(), x.clone()])]).is_err());
    let mut autre = lier(&c, vec![x.clone()]);
    autre.travail = "bis".into();
    autre.preuve = "autre-preuve".into();
    assert!(
        r.vue(&[lier(&c, vec![x.clone(), y.clone()]), autre])
            .is_err()
    );
    assert!(r.vue(&[lier(&c, vec![x]), lier(&c, vec![y])]).is_err());
    assert_eq!(r.vue(&[]).unwrap().len(), 2);
}
#[test]
fn ancienne_copie_retrait_prioritaire_et_absence_de_reactivation() {
    let a = origine();
    let mut b = a.clone();
    b.espace = "equipe-b".into();
    let mut c = cadre(&a);
    c.acces.insert(b.clone());
    let mut r = Registre::nouveau(&c).unwrap();
    let x = ajouter(&mut r, &a, &fiche(&a));
    let mut autre = fiche(&b);
    autre["pieces_absentes"] = json!([]);
    let y = ajouter(&mut r, &b, &autre);
    let copie = r.sauvegarder().unwrap();
    let h = empreinte(&copie);
    assert!(Registre::restaurer(&cadre(&a), &copie, &h).is_err());
    c.retraits.insert(a.clone());
    let mut r = Registre::restaurer(&c, &copie, &h).unwrap();
    assert!(r.importer(&a, fiche(&a).to_string().as_bytes()).is_err());
    assert!(r.vue(&[lier(&c, vec![x, y])]).is_err());
    let v = r.vue(&[]).unwrap();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].traces[0].fiche.origine, b);
    assert!(
        !String::from_utf8(r.sauvegarder().unwrap())
            .unwrap()
            .contains("planche.pdf")
    );
}
#[test]
fn restauration_refuse_corruption_doublon_et_mauvaise_mission() {
    let o = origine();
    let mut c = cadre(&o);
    let mut r = Registre::nouveau(&c).unwrap();
    ajouter(&mut r, &o, &fiche(&o));
    let copie = r.sauvegarder().unwrap();
    assert!(Registre::restaurer(&c, &copie, &"0".repeat(64)).is_err());
    let double =
        json!({"format":1,"mission":"atlas","historique":[fiche(&o),fiche(&o)]}).to_string();
    assert!(Registre::restaurer(&c, double.as_bytes(), &empreinte(double.as_bytes())).is_err());
    c.mission = "autre".into();
    assert!(Registre::restaurer(&c, &copie, &empreinte(&copie)).is_err());
}
#[test]
fn saturation_ne_bloque_pas_un_rejeu_identique() {
    let o = origine();
    let c = cadre(&o);
    let mut r = Registre::nouveau(&c).unwrap();
    let mut f = fiche(&o);
    for i in 1..=1024 {
        let h = ajouter(&mut r, &o, &f);
        f["parent"] = json!(h);
        f["revision"] = json!(i + 1);
    }
    assert!(r.importer(&o, f.to_string().as_bytes()).is_err());
    assert_eq!(
        r.importer(&o, fiche(&o).to_string().as_bytes()).unwrap(),
        Admission::DejaVue
    );
    assert_eq!(r.vue(&[]).unwrap()[0].traces[0].fiche.revision, 1024);
}

#[test]
fn recu_ancien_et_changement_de_perimetre() {
    let a = origine();
    let mut b = a.clone();
    b.objet = "autre".into();
    let mut c = cadre(&a);
    c.acces.insert(b.clone());
    let mut r = Registre::nouveau(&c).unwrap();
    let x = ajouter(&mut r, &a, &fiche(&a));
    ajouter(&mut r, &b, &fiche(&b));
    let lien = [lier(&c, vec![x])];
    assert!(r.vue(&lien).is_ok());
    let copie = r.sauvegarder().unwrap();
    let h = empreinte(&copie);
    let mut change = cadre(&a);
    let mut suivant = cadre(&a);
    suivant.acces.insert(b.clone());
    suivant.execution = "session-b".into();
    let meme_cadre = Registre::restaurer(&suivant, &copie, &h).unwrap();
    assert!(meme_cadre.vue(&lien).is_err());
    assert!(Registre::restaurer(&change, &copie, &h).is_err());
    assert_eq!(copie, r.sauvegarder().unwrap());
    change.retraits.insert(b.clone());
    let reprise = Registre::restaurer(&change, &copie, &h).unwrap();
    assert!(reprise.vue(&lien).is_err());
    let nouvelle = reprise.sauvegarder().unwrap();
    let mut relu = Registre::restaurer(&change, &nouvelle, &empreinte(&nouvelle)).unwrap();
    assert_eq!(relu.vue(&[]).unwrap().len(), 1);
    assert!(relu.importer(&b, fiche(&b).to_string().as_bytes()).is_err());
}

#[test]
fn fiche_manuelle_application_inconnue_et_trois_manques() {
    let o = origine();
    let t = json!({"repere_essai":"essai-1",
     "auteur_declare":{"nom":"Grok Bot","fournisseur":"Exemple","application":null,"modele":"annonce","role":"Lecture"},
     "resultat":"Impossible de vérifier le lieu.","references":["carte"],
     "pieces_absentes":["plan","catalogue","editions"],"suite":"Retrouver les pièces.","couverture":"partielle"});
    let octets = serde_json::to_vec_pretty(&t).unwrap();
    let a = import::manuelle("atlas", &o, &octets).unwrap();
    assert_eq!(a.source_sha256, empreinte(&octets));
    assert_eq!(a.repere_declare.as_deref(), Some("essai-1"));
    assert_eq!(a.fiche.origine, o);
    assert_eq!(a.fiche.pieces_absentes.len(), 3);
    assert!(a.fiche.auteur_declare.unwrap().application.is_none());
    for champ in [
        "origine",
        "agent",
        "preuve",
        "mission",
        "commande",
        "relais_affiches",
    ] {
        let mut faux = t.clone();
        faux[champ] = json!("autre");
        assert!(import::manuelle("atlas", &o, faux.to_string().as_bytes()).is_err());
    }
    let mut faux = t.clone();
    faux["couverture"] = json!("complete");
    assert!(import::manuelle("atlas", &o, faux.to_string().as_bytes()).is_err());
    assert!(import::manuelle("atlas", &o, &vec![0; 16385]).is_err());
}
#[test]
fn hermes_compte_les_lignes_et_les_omissions() {
    let s = r#"{"id":"s1","messages":[{"role":"system","content":"interne"},{"role":"user","content":"question"},{"role":"assistant","content":"réponse"},{"role":"tool","content":"sortie"},{"role":"assistant","content":[{"type":"image"}]}],"timings":[]}"#;
    let lot = import::hermes(format!("{s}\r\n{s}\n").as_bytes()).unwrap();
    assert_eq!(lot.len(), 2);
    assert_eq!(lot[1].ligne, 2);
    assert_eq!(lot[0].non_repris, 3);
    assert_eq!(lot[0].messages.len(), 2);
    assert_eq!(lot[0].messages[1].rang, 3);
    assert_eq!(lot[0].messages[1].contenu, "réponse");
    assert!(import::hermes(format!("{s}\n{{\n{s}").as_bytes()).is_err());
    assert!(import::hermes(br#"{"user_prompt":"extrait"}"#).is_err());
}
#[test]
fn document_et_message_meme_texte_aucune_fusion() {
    let mut c = cadre(&origine());
    let mut liste = Vec::new();
    for app in ["notion", "slack", "zotero", "lm-studio", "grok-bot"] {
        let mut o = origine();
        o.application = app.into();
        c.acces.insert(o.clone());
        liste.push(import::extrait("atlas", &o, "Conforme", "notice-54").unwrap());
    }
    let mut r = Registre::nouveau(&c).unwrap();
    for a in liste {
        assert!(a.fiche.auteur_declare.is_none());
        let octets = serde_json::to_vec(&a.fiche).unwrap();
        r.importer(&a.fiche.origine, &octets).unwrap();
        assert_eq!(
            r.importer(&a.fiche.origine, &octets).unwrap(),
            Admission::DejaVue
        );
    }
    assert_eq!(r.vue(&[]).unwrap().len(), 5);
}
