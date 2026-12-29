//! Liens explicites d'une conversation. Les textes restent chez l'appelant.
use std::collections::BTreeMap;

pub struct Message<'a> {
    /// Identifiant opaque, comparé tel quel.
    pub id: &'a str,
    /// Seul None désigne une racine.
    pub parent: Option<&'a str>,
    pub texte: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Erreur {
    IdentifiantVide,
    Doublon,
    ParentAbsent,
    Cycle,
    ActifInconnu,
}

pub struct Branches<'a> {
    messages: BTreeMap<&'a str, &'a Message<'a>>,
    racines: Vec<&'a str>,
    enfants: BTreeMap<&'a str, Vec<&'a str>>,
    actif: Option<&'a str>,
}

impl<'a> Branches<'a> {
    /// Toute sélection doit nommer un message existant, feuille ou non.
    /// Les racines et les enfants suivent l'ordre lexical des identifiants.
    pub fn construire(messages: &'a [Message<'a>], actif: Option<&str>) -> Result<Self, Erreur> {
        let mut index = BTreeMap::new();
        for m in messages {
            if m.id.is_empty() {
                return Err(Erreur::IdentifiantVide);
            }
            if index.insert(m.id, m).is_some() {
                return Err(Erreur::Doublon);
            }
        }

        let mut racines = Vec::new();
        let mut enfants: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for m in index.values() {
            if let Some(parent) = m.parent {
                if !index.contains_key(parent) {
                    return Err(Erreur::ParentAbsent);
                }
                enfants.entry(parent).or_default().push(m.id);
            } else {
                racines.push(m.id);
            }
        }

        // Chaque message a au plus un parent. Les parcours issus des racines
        // sont donc disjoints et tout composant inaccessible contient un cycle.
        let mut pile = racines.clone();
        let mut visites = 0;
        while let Some(id) = pile.pop() {
            visites += 1;
            if let Some(suite) = enfants.get(id) {
                pile.extend(suite.iter().copied());
            }
        }
        if visites != index.len() {
            return Err(Erreur::Cycle);
        }

        let actif = match actif {
            Some(id) => Some(index.get(id).ok_or(Erreur::ActifInconnu)?.id),
            None => None,
        };
        Ok(Self {
            messages: index,
            racines,
            enfants,
            actif,
        })
    }

    pub fn racines(&self) -> &[&'a str] {
        &self.racines
    }

    pub fn message(&self, id: &str) -> Option<&'a Message<'a>> {
        self.messages.get(id).copied()
    }

    /// Une feuille donne une liste vide, un identifiant inconnu donne None.
    pub fn enfants(&self, id: &str) -> Option<&[&'a str]> {
        self.message(id)?;
        Some(self.enfants.get(id).map_or(&[], Vec::as_slice))
    }

    pub fn actif(&self) -> Option<&'a str> {
        self.actif
    }
}
