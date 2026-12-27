//! Format v1 conservé. Le champ ancien_mac_revoque fait partie des anciennes preuves.
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Demande {
    pub mission: String,
    pub generation: u64,
    pub revision: u64,
    pub dossier: String,
    pub repere: String,
    pub restauration: String,
    pub registre: String,
    pub observations: usize,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accord {
    pub demande: Demande,
    decision: String,
    pub debut: u64,
    pub fin: u64,
    ancien_mac_revoque: bool,
    decisions_rapprochees: bool,
    livraisons_closes: bool,
    autoriser_pause_reprise: bool,
}
pub fn conditions(a: &Accord) -> bool {
    a.ancien_mac_revoque
        && a.decisions_rapprochees
        && a.livraisons_closes
        && a.autoriser_pause_reprise
        && a.decision == "pause-reprise-locale"
        && a.fin > a.debut
        && a.fin - a.debut <= 900
}
pub fn valide(a: &Accord, n: u64) -> bool {
    conditions(a) && a.debut < n && n.saturating_add(1) < a.fin
}
