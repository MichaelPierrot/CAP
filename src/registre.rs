//! Persistance des observations de l’hôte. Validation commune dans cap-coeur.
use crate::{Resultat, empreinte, systeme::*};
pub use cap_coeur::observations::{Identite, Ligne, Observation, Synthese, sha};
use cap_coeur::observations::{MAX, analyser};
use std::{fs, path::Path};
fn nom(i: usize) -> String {
    format!("{:06}.json", i + 1)
}
fn lire_textes(dir: &Path) -> Resultat<Vec<String>> {
    let base = dir.with_file_name("Operations");
    if !interdit(&base) {
        return Ok(vec![]);
    }
    prive(&base)?;
    let mut fichiers = Vec::new();
    for e in fs::read_dir(&base)? {
        let n = e?.file_name().into_string().map_err(|_| "Nom illisible")?;
        if !n.starts_with(".cap-") {
            fichiers.push(n);
        }
        if fichiers.len() > MAX {
            return Err("Journal trop grand".into());
        }
    }
    fichiers.sort_unstable();
    let mut textes = Vec::with_capacity(fichiers.len());
    for (i, n) in fichiers.iter().enumerate() {
        if *n != nom(i) {
            return Err("Observation manquante ou inconnue".into());
        }
        let t = lire(&base.join(n))?;
        if t.len() > 4096 {
            return Err("Observation trop longue".into());
        }
        textes.push(t);
    }
    Ok(textes)
}
pub(crate) fn charger_index(dir: &Path) -> Resultat<(Vec<String>, Synthese)> {
    let textes = lire_textes(dir)?;
    let index = analyser(&textes)?;
    Ok((textes, index))
}
pub fn charger(dir: &Path) -> Resultat<Vec<String>> {
    Ok(charger_index(dir)?.0)
}
pub fn lire_index(dir: &Path) -> Resultat<Synthese> {
    Ok(charger_index(dir)?.1)
}
pub(crate) fn restaurer(dir: &Path, textes: &[String]) -> Resultat<()> {
    analyser(textes)?;
    if !textes.is_empty() {
        let base = dir.with_file_name("Operations");
        creer_prive(&base)?;
        for (i, t) in textes.iter().enumerate() {
            inscrire(&base.join(nom(i)), t)?;
        }
    }
    Ok(())
}
pub fn ajouter(dir: &Path, texte: &str, reference: &str) -> Resultat<Synthese> {
    prive(dir)?;
    // Sérialiser les ajouts avec les décisions de commande et d’habilitation.
    let mut db = crate::sql::ouvrir(&dir.join("missions.sqlite"), crate::sql::Acces::Ecriture)?;
    let _garde = db.transaction_with_behavior(rusqlite::TransactionBehavior::Exclusive)?;
    let root = dir.parent().ok_or("Racine absente")?;
    prive(root)?;
    if empreinte(texte.as_bytes()) != reference {
        return Err("Référence indépendante discordante".into());
    }
    let base = dir.with_file_name("Operations");
    if !interdit(&base) {
        creer_prive(&base)?;
        synchroniser(root)?;
    }
    prive(&base)?;
    let mut textes = lire_textes(dir)?;
    if textes.iter().any(|e| e == texte) {
        return analyser(&textes);
    }
    let path = base.join(nom(textes.len()));
    textes.push(texte.into());
    let apres = analyser(&textes)?;
    inscrire(&path, texte)?;
    if lire(&path)? != texte {
        return Err("Publication à contrôler".into());
    }
    Ok(apres)
}
