//! Rétablir uniquement pause et reprise locale après examen humain.
//! La référence de l'accord doit être lue hors du kit. Le compte Mac est de confiance.
use crate::{
    Resultat,
    continuite::Registre,
    empreinte, mission, registre, secours,
    sql::{self, Acces},
    systeme::*,
};
pub use cap_coeur::accord::Demande;
use cap_coeur::accord::{Accord, conditions, valide};
use rusqlite::{Connection, TransactionBehavior};
use std::path::{Path, PathBuf};

pub fn racine(dir: &Path) -> PathBuf {
    if restaure(dir) {
        dir.with_file_name("Commandes-locales")
    } else {
        registre(dir)
    }
}
pub(crate) fn nouvelle_installation(dir: &Path) -> Resultat<()> {
    let mut alea = [0u8; 32];
    aleatoire(&mut alea)?;
    inscrire(&registre(dir).join("installation"), &empreinte(&alea))?;
    Ok(())
}
fn identite(dir: &Path) -> Resultat<(String, String)> {
    prive(dir)?;
    prive(&registre(dir))?;
    let reference = lire(&dir.join("lecture-seule"))?;
    let id = lire(&registre(dir).join("installation"))?;
    if !registre::sha(&id)
        || !registre::sha(&reference)
        || reference != lire(&registre(dir).join("lecture-seule"))?
        || bloque(dir)
    {
        return Err("Restauration ou frein à vérifier".into());
    }
    Ok((reference, id))
}
fn contexte(dir: &Path, db: &Connection) -> Resultat<Demande> {
    let (dossier, restauration) = identite(dir)?;
    let v = mission::instantane(db, String::new(), false, || bloque(dir))?;
    let repere = Registre { dir }.preuve(db)?;
    let (textes, index) = registre::charger_index(dir)?;
    if index
        .lignes
        .iter()
        .any(|l| l.id.mission == "demo" && l.etat != "rattache")
    {
        return Err("Opération non résolue pour cette mission".into());
    }
    secours::comparer_origine(dir, &dossier, v.revision, &repere, &textes)?;
    Ok(Demande {
        mission: "demo".into(),
        generation: 1,
        revision: v.revision,
        dossier,
        repere,
        restauration,
        registre: index.empreinte,
        observations: index.observations,
    })
}
pub fn demander(dir: &Path) -> Resultat<Demande> {
    if !restaure(dir) || interdit(&racine(dir)) {
        return Err("Demande réservée à une récupération sans droits".into());
    }
    let mut db = sql::ouvrir(&dir.join("missions.sqlite"), Acces::Lecture)?;
    let tx = db.transaction()?;
    contexte(dir, &tx)
}
pub fn autoriser(dir: &Path, texte: &str, sha: &str) -> Resultat<()> {
    if empreinte(texte.as_bytes()) != sha || !restaure(dir) || interdit(&racine(dir)) {
        return Err("Accord absent, consommé ou non concordant".into());
    }
    let a: Accord = serde_json::from_str(texte)?;
    let debut = maintenant();
    if !valide(&a, debut) {
        return Err("Décision incomplète ou périmée".into());
    }
    let mut db = sql::ouvrir(&dir.join("missions.sqlite"), Acces::Ecriture)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Exclusive)?;
    if a.demande != contexte(dir, &tx)? {
        return Err("Décision ou copie non concordante".into());
    }
    let tmp = dir.with_file_name(format!(".cap-droits-{}-{}", std::process::id(), continu()));
    let preparation = secours::Preparation::creer(&tmp)?;
    let r = a.demande.revision;
    inscrire(&tmp.join("origine"), &r.to_string())?;
    inscrire(&tmp.join(format!("etat-{r}")), &a.demande.repere)?;
    inscrire(&tmp.join("accord"), texte)?;
    inscrire(&tmp.join("empreinte"), sha)?;
    let conforme = a.demande == contexte(dir, &tx)?;
    let fin = maintenant();
    if !conforme || fin < debut || !valide(&a, fin) || bloque(dir) {
        return Err("Réexamen nécessaire".into());
    }
    apres_publication(dir, preparation.publier(&racine(dir))?, || {
        if bloque(dir) || !valide(&a, maintenant()) {
            return Err("Arrêt prioritaire ou accord périmé".into());
        }
        inscrire(&racine(dir).join("validation"), sha)?;
        tx.commit()?;
        if bloque(dir) {
            return Err("Autorisation supplantée par un arrêt".into());
        }
        Ok(())
    })
}

// Le renommage est acquis. Ne jamais présenter la suite comme un simple refus
// ni déduire d’une erreur de synchronisation que le fichier est absent.
fn apres_publication(
    dir: &Path,
    publication: Publication,
    confirmer: impl FnOnce() -> Resultat<()>,
) -> Resultat<()> {
    let phase = match publication {
        Publication::DurabiliteInconnue => {
            drop(confirmer); // libérer la transaction exclusive avant de relire
            "registre"
        }
        Publication::Confirmee => match confirmer() {
            Ok(()) => return Ok(()),
            Err(_) => "validation",
        },
    };
    Err(crate::Erreur::PublicationIncertaine(serde_json::json!({
        "publie": true, "operation": "autoriser", "phase": phase,
        "durabiliteConfirmee": false, "relance": false,
        "bilan": crate::operations::lire_bilan(dir)
    })))
}

pub fn session(dir: &Path) -> Resultat<String> {
    session_et_index(dir).map(|(id, _)| id)
}
pub fn session_et_index(dir: &Path) -> Resultat<(String, registre::Synthese)> {
    let (ref_cap, id) = identite(dir)?;
    let base = racine(dir);
    prive(&base)?;
    let texte = lire(&base.join("accord"))?;
    let sha = empreinte(texte.as_bytes());
    let a: Accord = serde_json::from_str(&texte)?;
    let d = &a.demande;
    let (textes, journal) = registre::charger_index(dir)?;
    let prefixe = textes
        .get(..d.observations)
        .ok_or("Observations antérieures absentes")?;
    let concordance = if prefixe.len() == textes.len() {
        journal.empreinte == d.registre
    } else {
        cap_coeur::observations::empreinte_journal(prefixe)? == d.registre
    };
    if !conditions(&a)
        || !concordance
        || d.mission != "demo"
        || d.generation != 1
        || ref_cap != d.dossier
        || id != d.restauration
        || sha != lire(&base.join("empreinte"))?
        || sha != lire(&base.join("validation"))?
        || d.revision.to_string() != lire(&base.join("origine"))?
        || d.repere != lire(&base.join(format!("etat-{}", d.revision)))?
        || journal
            .lignes
            .iter()
            .any(|l| l.id.mission == "demo" && l.etat != "rattache")
        || bloque(dir)
    {
        return Err("Droits locaux non établis".into());
    }
    Ok((id[..24].to_owned(), journal))
}

#[test]
fn registre_publie_sans_confirmation_reste_inactif() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("demo");
    std::fs::create_dir(&dir).unwrap();
    inscrire(&dir.join("lecture-seule"), "copie").unwrap();
    let tmp = t.path().join("temporaire");
    let preparation = secours::Preparation::creer(&tmp).unwrap();
    inscrire(&tmp.join("accord"), "accord").unwrap();
    assert_eq!(
        preparation.publier(&racine(&dir)).unwrap(),
        Publication::Confirmee
    );

    let resultat = apres_publication(&dir, Publication::DurabiliteInconnue, || {
        panic!("Validation interdite après une publication incertaine")
    });
    let Err(crate::Erreur::PublicationIncertaine(v)) = resultat else {
        panic!("Publication ignorée")
    };
    assert_eq!(v["phase"], "registre");
    assert_eq!(v["publie"], true);
    assert_eq!(v["relance"], false);
    assert_eq!(v["bilan"]["autorite"], "restauration");
    assert!(!racine(&dir).join("validation").exists());
    assert!(session(&dir).is_err());
    assert!(demander(&dir).is_err());
    assert!(autoriser(&dir, "accord", &empreinte(b"accord")).is_err());
    assert_eq!(lire(&racine(&dir).join("accord")).unwrap(), "accord");
}

#[test]
fn echec_apres_ecriture_de_validation_ne_signifie_pas_absence() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("demo");
    let trace = t.path().join("validation");
    let resultat = apres_publication(&dir, Publication::Confirmee, || {
        inscrire(&trace, "trace")?;
        Err("Défaut simulé après publication".into())
    });
    let Err(crate::Erreur::PublicationIncertaine(v)) = resultat else {
        panic!("Résultat incertain attendu")
    };
    assert_eq!(v["phase"], "validation");
    assert_eq!(v["relance"], false);
    assert_eq!(lire(&trace).unwrap(), "trace");
}
