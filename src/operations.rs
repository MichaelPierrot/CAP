//! Rapprochement sans écriture. Un reçu intact établit un effet documentaire,
//! jamais un droit à le reproduire. Le doute sur les commandes reste distinct.
use crate::{
    Livraison, Preuve, Resultat, continuite::Registre, document, empreinte, livraison, mission,
    sql, systeme::*,
};
use rusqlite::Connection;
use serde::Deserialize;
use std::{path::Path, time::Instant};

use cap_coeur::bilan::orpheline;
pub use cap_coeur::bilan::{Autorite, Bilan, Effet};
fn inconnu(dir: &Path) -> Bilan {
    Bilan::inconnu(bloque(dir), restaure(dir))
}
pub fn actualiser_freins(bilan: &mut Bilan, dir: &Path) {
    bilan.appliquer_freins(bloque(dir), restaure(dir));
    if bilan.autorite == Autorite::Restauration
        && let Ok(s) = lire(&registre(dir).join("incertitude-source"))
        && let Ok(a) = serde_json::from_str::<Autorite>(&s)
        && a.incertaine()
    {
        bilan.autorite = a;
    }
}
pub fn examiner(db: &Connection, dir: &Path) -> Resultat<Bilan> {
    Ok(diagnostic(db, dir)?.0)
}

// Une seule preuve SQL par instantané. Une intention isolée n'a pas de vue,
// mais doit également posséder une preuve pour figurer dans un secours.
pub(crate) fn bilan_et_repere(db: &Connection, dir: &Path) -> Resultat<(Bilan, String)> {
    let (bilan, preuve) = diagnostic(db, dir)?;
    let repere = match preuve {
        Some(p) => p,
        None if bilan.effet == Effet::IntentionSeule => Registre { dir }.preuve(db)?,
        None => return Err("Repère de secours indisponible".into()),
    };
    Ok((bilan, repere))
}

fn diagnostic(db: &Connection, dir: &Path) -> Resultat<(Bilan, Option<String>)> {
    let mut bilan = inconnu(dir);
    if orpheline(db)?.is_some() {
        bilan.effet = Effet::IntentionSeule;
        return Ok((bilan, None));
    }
    let Ok(v) = mission::instantane(db, String::new(), false, || bloque(dir)) else {
        return Ok((bilan, None));
    };
    let preuve = Registre { dir }.preuve(db).ok();
    Ok((classer(dir, bilan, v.revision, preuve.as_deref()), preuve))
}

/// Lier le bilan à la vue vérifiée dans la même transaction de lecture.
/// Aucun résultat de validation ne survit à la transaction.
pub fn consulter(
    tx: &rusqlite::Transaction<'_>,
    dir: &Path,
    suivi: bool,
) -> Resultat<(mission::Vue, Bilan, Option<String>)> {
    let vue = mission::instantane(tx, String::new(), suivi, || bloque(dir))?;
    let preuve = Registre { dir }.preuve(tx).ok();
    let bilan = classer(dir, inconnu(dir), vue.revision, preuve.as_deref());
    Ok((vue, bilan, preuve))
}

fn classer(dir: &Path, mut bilan: Bilan, r: u64, preuve: Option<&str>) -> Bilan {
    bilan.revision = Some(r);
    bilan.effet = Effet::Rattache;
    let reg = crate::habilitation::racine(dir);
    bilan.autorite = if preuve.is_some_and(|p| Registre { dir }.verifier_preuve(p, r).is_ok()) {
        if bilan.restauration {
            Autorite::Retablie
        } else {
            Autorite::Concordante
        }
    } else if r
        .checked_add(1)
        .is_some_and(|n| interdit(&reg.join(format!("etat-{n}"))))
    {
        Autorite::Reservation
    } else if lire(&reg.join("origine"))
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .is_some_and(|o| r > o)
        && interdit(&reg.join(format!("etat-{r}")))
        && !interdit(&reg.join(format!("valide-{r}")))
    {
        Autorite::SansConfirmation
    } else {
        Autorite::Discordante
    };
    actualiser_freins(&mut bilan, dir);
    bilan
}

pub fn lire_bilan(dir: &Path) -> Bilan {
    lire_bilan_depuis(dir, Instant::now())
}

pub fn lire_bilan_depuis(dir: &Path, debut: Instant) -> Bilan {
    let verifier = || -> Resultat<Bilan> {
        prive(dir)?;
        let mut db = sql::lecture_depuis(&dir.join("missions.sqlite"), debut)?;
        let tx = db.transaction()?;
        let b = examiner(&tx, dir)?;
        tx.commit()?;
        Ok(b)
    };
    let mut b = verifier().unwrap_or_else(|_| inconnu(dir));
    actualiser_freins(&mut b, dir);
    b
}

/// Relecture d'une attestation externe identifiée par une empreinte de
/// confiance obtenue séparément. N'accorde aucun droit ni nouvelle tentative.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cloture {
    mission: String,
    generation: u64,
    operation: String,
    tentative: String,
    inventaire: String,
    destination: String,
    absence_apres_cloture: bool,
    executant_clos: bool,
    relais_clos: bool,
    files_vides: bool,
    programmations_closes: bool,
}
pub fn rapprocher(db: &Connection, dir: &Path, texte: &str, reference: &str) -> Resultat<Bilan> {
    if empreinte(texte.as_bytes()) != reference {
        return Err("Attestation non concordante".into());
    }
    let c: Cloture = serde_json::from_str(texte)?;
    let mut b = examiner(db, dir)?;
    if c.mission != "demo"
        || c.generation != 1
        || c.operation != b.operation
        || c.tentative != b.tentative
        || c.destination != "demo/missions.sqlite"
    {
        return Err("Identité non concordante".into());
    }
    if b.effet == Effet::Rattache {
        let (_, recu) = document::verifier(db)?;
        if recu.inventaire != c.inventaire || c.absence_apres_cloture {
            return Err("Attestation contradictoire avec le reçu".into());
        }
        return Ok(b);
    }
    if orpheline(db)?.as_deref() != Some(&c.inventaire) {
        return Err("Intention non concordante".into());
    }
    let chaine = [
        c.executant_clos,
        c.relais_clos,
        c.files_vides,
        c.programmations_closes,
    ]
    .map(Some);
    if c.absence_apres_cloture
        && livraison(Preuve::AbsenceApresCloture, &chaine) == Livraison::Reexaminer
        && !b.arret
        && !b.restauration
        && !interdit(&registre(dir))
    {
        b.effet = Effet::Reexamen;
    }
    actualiser_freins(&mut b, dir);
    if b.arret || b.restauration || interdit(&registre(dir)) {
        b.effet = Effet::IntentionSeule
    }
    Ok(b)
}
