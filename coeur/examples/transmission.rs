//! Lit un bloc fictif sur l'entrée standard. Aucun fichier ni compte ouvert.
use cap_coeur::{
    Resultat,
    contributions::{Cadre, Origine, Registre, import::manuelle},
    empreinte,
};
use std::io::Read;
fn main() -> Resultat<()> {
    let mut source = Vec::new();
    std::io::stdin().take(16385).read_to_end(&mut source)?;
    let o = Origine {
        fournisseur: "local".into(),
        application: "collage".into(),
        compte: "essai".into(),
        espace: "exemples".into(),
        fil: "atlas".into(),
        objet: "exercice-1".into(),
    };
    let c = Cadre {
        execution: "exemple".into(),
        mission: "atlas".into(),
        acces: [o.clone()].into(),
        retraits: Default::default(),
    };
    let a = manuelle(&c.mission, &o, &source)?;
    let mut r = Registre::nouveau(&c)?;
    let f = serde_json::to_vec(&a.fiche)?;
    r.importer(&o, &f)?;
    let deux = r.importer(&o, &f)?;
    let copie = r.sauvegarder()?;
    let restaure = Registre::restaurer(&c, &copie, &empreinte(&copie))?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "empreinte_source":a.source_sha256,"repere_declare":a.repere_declare,
            "deuxieme_import":format!("{deux:?}"),"restauration_identique":copie==restaure.sauvegarder()?,
            "vue":restaure.vue(&[])?
        }))?
    );
    Ok(())
}
