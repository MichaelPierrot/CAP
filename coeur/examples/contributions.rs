//! Atelier fictif hors connexion. Produit trois vues de la même mission.
use cap_coeur::{Resultat, contributions::*, empreinte};
use serde_json::json;

fn main() -> Resultat<()> {
    let mut cadre = Cadre {
        execution: "session-a".into(),
        mission: "atlas".into(),
        acces: Default::default(),
        retraits: Default::default(),
    };
    let mut fiches = Vec::new();
    for (nom, role, fournisseur, application, resultat, reference) in [
        (
            "Muse",
            "Cartographie",
            "Meta",
            "Muse",
            "Les contours de 1929 et 1954 sont superposés.",
            "planche-1929",
        ),
        (
            "Claude",
            "Analyse",
            "Anthropic",
            "Claude",
            "La légende de 1954 reste à contrôler sur la carte originale.",
            "notice-54",
        ),
        (
            "Grok Bot",
            "Relecture",
            "SpaceXSI",
            "Grok Bot",
            "La pointe nord a changé de nom entre les deux éditions.",
            "notice-54",
        ),
        (
            "Codex",
            "Synthèse",
            "OpenAI",
            "Codex",
            "La comparaison est prête pour une lecture contradictoire.",
            "synthese-v1",
        ),
    ] {
        let origine = Origine {
            fournisseur: fournisseur.to_lowercase(),
            application: application.to_lowercase().replace(' ', "-"),
            compte: "compte-a".into(),
            espace: "littoraux".into(),
            fil: "rivages".into(),
            objet: "message-1".into(),
        };
        let partiel = application == "Claude";
        let f = Fiche {
            format: 1,
            mission: cadre.mission.clone(),
            origine,
            revision: 1,
            parent: None,
            auteur_declare: Some(Declaration {
                nom: nom.into(),
                fournisseur: fournisseur.into(),
                application: Some(application.into()),
                modele: None,
                role: role.into(),
            }),
            expediteur_affiche: None,
            relais_affiches: vec![],
            resultat: resultat.into(),
            references: vec![reference.into()],
            pieces_absentes: if partiel {
                vec!["carte-1954.pdf".into()]
            } else {
                vec![]
            },
            suite: None,
            couverture: if partiel {
                Couverture::Partielle
            } else {
                Couverture::Inconnue
            },
        };
        fiches.push(f);
    }
    let mut relais = fiches[2].clone();
    relais.origine = Origine {
        fournisseur: "slack".into(),
        application: "slack".into(),
        compte: "compte-partage".into(),
        espace: "atelier".into(),
        fil: "cartes".into(),
        objet: "100.001".into(),
    };
    relais.expediteur_affiche = Some("Compte commun".into());
    relais.relais_affiches.push("Grok Build".into());
    fiches.push(relais);
    for f in &fiches {
        cadre.acces.insert(f.origine.clone());
    }
    let mut registre = Registre::nouveau(&cadre)?;
    let mut versions = Vec::new();
    for f in &fiches {
        let texte = serde_json::to_vec(f)?;
        let Admission::Ajout(h) = registre.importer(&f.origine, &texte)? else {
            return Err("Ajout attendu".into());
        };
        versions.push(h);
        assert_eq!(registre.importer(&f.origine, &texte)?, Admission::DejaVue);
    }
    let brut = serde_json::to_value(registre.vue(&[])?)?;
    let lien = [Attribution {
        controle: cadre.repere()?,
        travail: "toponymie".into(),
        agent: "agent-03".into(),
        preuve: "recu-fictif-42".into(),
        versions: vec![versions[2].clone(), versions[4].clone()],
    }];
    let lie = serde_json::to_value(registre.vue(&lien)?)?;
    let copie = registre.sauvegarder()?;
    let h = empreinte(&copie);
    cadre.retraits.insert(fiches[4].origine.clone());
    let reprise = Registre::restaurer(&cadre, &copie, &h)?;
    assert!(reprise.vue(&lien).is_err());
    let apres = reprise.vue(&[])?;
    assert_eq!(apres.len(), 4);
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"traces":brut,"rapprochement":lie,"reprise":apres}))?
    );
    Ok(())
}
