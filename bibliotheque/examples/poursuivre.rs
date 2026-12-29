//! Exercice local, sans transfert. Un dépôt privé temporaire, une fiche
//! sélectionnée sur stdin et une réponse simulée qui omet un manque.
use cap_bibliotheque::intervenants::{Decision::*, creer, passation, reprendre, temoin};
use cap_coeur::{
    Resultat,
    contributions::{Origine, import::manuelle},
};
use serde_json::{Value, json};
use std::io::Read;
use uuid::Uuid;
fn main() -> Resultat<()> {
    let mut b = Vec::new();
    std::io::stdin().take(16385).read_to_end(&mut b)?;
    let o = Origine {
        fournisseur: "local".into(),
        application: "collage".into(),
        compte: "essai".into(),
        espace: "exemples".into(),
        fil: "atlas".into(),
        objet: "exercice-1".into(),
    };
    let a = manuelle("atlas", &o, &b)?;
    let fiche = serde_json::to_vec(&a.fiche)?;
    let tmp = tempfile::tempdir()?;
    let racine = tmp.path().canonicalize()?.join("prive");
    cap_systeme::creer_prive(&racine)?;
    let dir = racine.join("actif");
    let g = racine.join("garde");
    let cible = Uuid::new_v4();
    temoin::initialiser(&g, &dir, &creer(&dir, "atlas")?)?;
    for d in [
        Inscrire {
            agent: cible,
            nom: "Claude",
        },
        Ouvrir(&o),
        Importer {
            origine: &o,
            fiche: &fiche,
        },
    ] {
        temoin::modifier(&g, &dir, d)?;
    }
    let bis = temoin::modifier(
        &g,
        &dir,
        Importer {
            origine: &o,
            fiche: &fiche,
        },
    )?;
    let v = temoin::vue(&g, &dir)?;
    let h = v["contributions"][0]["traces"][0]["empreinte"]
        .as_str()
        .ok_or("Trace absente")?;
    let p = passation::poursuivre(&g, &dir, cible, &[h.into()])?;
    let (t, r) = p.relire(&g, &dir, cible)?;
    let paquet: Value = serde_json::from_slice(t)?;
    let reponse = serde_json::to_vec(&json!({"format":1,"envoi":paquet["envoi"],"paquet":r,
        "lecture_declaree":false,"manques_signales":a.fiche.pieces_absentes.len().saturating_sub(1)}))?;
    let bilan = p.accuser(&g, &dir, cible, &reponse)?;
    let copie = racine.join("copie");
    let neuf = racine.join("reprise");
    let (controle, donnees) = temoin::figer(&g, &dir, &copie)?;
    reprendre(&neuf, &copie, &controle, &copie, &donnees)?;
    let identique = temoin::vue(&g, &neuf)? == temoin::vue(&g, &dir)?;
    let rejeu_refuse = p.accuser(&g, &neuf, cible, &reponse).is_err();
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"exercice":"local_sans_envoi",
        "empreinte_source":a.source_sha256,"doublon_ignore":!bis,"paquet":paquet,"bilan_simule":bilan,
        "restauration_identique":identique,"rejeu_refuse":rejeu_refuse}))?
    );
    Ok(())
}
