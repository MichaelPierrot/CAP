//! Bibliothèque de consultation locale, indépendante des commandes de mission.
#![forbid(unsafe_code)]

pub mod catalogue;
pub mod depot;
pub mod echanges;
pub mod intervenants;
#[cfg(feature = "moteur-tantivy")]
pub mod recherche;
pub mod suivi;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Projection pour la recherche. Un changement de titre conserve l'identité.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fiche {
    pub id: Uuid,
    pub titre: String,
    pub texte: String,
}

impl Fiche {
    /// Réservé à la création. Une fiche reçue doit déjà porter son identifiant.
    pub fn nouvelle(titre: String, texte: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            titre,
            texte,
        }
    }
}
