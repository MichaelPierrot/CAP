//! État d’une opération, sans accès aux dossiers ni au système.
use crate::Resultat;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effet {
    Rattache,
    IntentionSeule,
    Incertain,
    Reexamen,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Autorite {
    Concordante,
    Retablie,
    Reservation,
    SansConfirmation,
    Discordante,
    Arret,
    Restauration,
}
impl Autorite {
    pub fn incertaine(self) -> bool {
        matches!(self, Self::Reservation | Self::SansConfirmation)
    }
}
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bilan {
    pub operation: String,
    pub tentative: String,
    pub revision: Option<u64>,
    pub effet: Effet,
    pub autorite: Autorite,
    pub relance: bool,
    pub arret: bool,
    pub restauration: bool,
}
impl Bilan {
    pub fn inconnu(arret: bool, restauration: bool) -> Self {
        Self {
            operation: "DEMO-DOC-01".into(),
            tentative: "DEMO-T01".into(),
            revision: None,
            effet: Effet::Incertain,
            relance: false,
            arret,
            restauration,
            autorite: if arret {
                Autorite::Arret
            } else if restauration {
                Autorite::Restauration
            } else {
                Autorite::Discordante
            },
        }
    }
    pub fn appliquer_freins(&mut self, arret: bool, restauration: bool) {
        self.arret |= arret;
        self.restauration |= restauration;
        if self.arret {
            self.autorite = Autorite::Arret
        } else if self.restauration
            && !matches!(
                self.autorite,
                Autorite::Retablie | Autorite::Reservation | Autorite::SansConfirmation
            )
        {
            self.autorite = Autorite::Restauration
        }
    }
}
/// Une intention seule est conservée au redémarrage. L'absence du reçu,
/// même après expiration, ne prouve ni l'absence d'effet ni la fin d'un transit.
pub fn orpheline(db: &Connection) -> Resultat<Option<String>> {
    use rusqlite::OptionalExtension;
    let h:Option<String>=db.query_row("SELECT inventaire FROM intention JOIN mission ON mission.generation=intention.generation
      WHERE mission.id='demo' AND mission.version=0 AND mission.revision=1 AND mission.generation=1
      AND mission.etat='consultation' AND (SELECT count(*) FROM mission)=1
      AND mandat='Cap lot 1, dossier local privé' AND fin>0 AND unixepoch(enregistrement) IS NOT NULL
      AND operation='DEMO-DOC-01' AND essai='DEMO-T01' AND base=0 AND executant='cap-pilote'
      AND (SELECT count(*) FROM intention)=1 AND NOT EXISTS(SELECT 1 FROM recu)
      AND NOT EXISTS(SELECT 1 FROM pieces) AND NOT EXISTS(SELECT 1 FROM journal)",[],|r|r.get(0)).optional()?;
    Ok(h.filter(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit())))
}
