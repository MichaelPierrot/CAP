//! Journal d'observations. Aucun adaptateur d'envoi et aucune répétition.
//! La chaîne ordonnée est sauvegardée telle quelle, jamais reconstruite à partir du dernier état.
use crate::{Resultat, empreinte};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, btree_map::Entry};
pub const MAX: usize = 2048;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct Identite {
    pub mission: String,
    pub generation: u64,
    pub destination: String,
    pub operation: String,
    pub tentative: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, tag = "type", rename_all = "snake_case")]
pub enum Observation {
    Intention,
    Incertaine,
    Recu {
        empreinte: String,
    },
    Cloture {
        executant: bool,
        relais: bool,
        files_vides: bool,
        programmations: bool,
        absence_apres_cloture: bool,
    },
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entree {
    id: Identite,
    inventaire: String,
    precedent: Option<String>,
    observation: Observation,
}
#[derive(Serialize)]
pub struct Ligne {
    pub id: Identite,
    pub inventaire: String,
    pub etat: &'static str,
    pub preuve: String,
    pub relance: bool,
}
#[derive(Serialize)]
pub struct Synthese {
    pub lignes: Vec<Ligne>,
    pub empreinte: String,
    pub observations: usize,
}
fn valide(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 96
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
        && !matches!(s, "." | "..")
}
pub fn sha(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}
// Sérialisation identique à la liste JSON d'origine, bornée à une entrée en mémoire.
pub fn empreinte_journal(textes: &[String]) -> Resultat<String> {
    let mut h = Sha256::new();
    h.update(b"[");
    let mut tampon = Vec::new();
    for (i, texte) in textes.iter().enumerate() {
        if i != 0 {
            h.update(b",");
        }
        tampon.clear();
        serde_json::to_writer(&mut tampon, texte)?;
        h.update(&tampon);
    }
    h.update(b"]");
    Ok(crate::hexadecimal(h))
}

#[test]
fn format_historique_avec_echappements() {
    let e = ["é\n\"\\\0".to_owned(), "x".repeat(4096), String::new()];
    for n in 0..=e.len() {
        assert_eq!(
            empreinte_journal(&e[..n]).unwrap(),
            empreinte(&serde_json::to_vec(&e[..n]).unwrap())
        );
    }
}

pub fn analyser(textes: &[String]) -> Resultat<Synthese> {
    if textes.len() > MAX {
        return Err("Journal saturé".into());
    }
    struct Etat {
        inventaire: String,
        etat: &'static str,
        preuve: String,
    }
    let mut index: BTreeMap<Identite, Etat> = BTreeMap::new();
    for texte in textes {
        if texte.len() > 4096 {
            return Err("Observation trop longue".into());
        }
        let Entree {
            id,
            inventaire,
            precedent,
            observation,
        } = serde_json::from_str(texte)?;
        if id.generation == 0
            || ![&id.mission, &id.operation, &id.tentative, &id.destination]
                .iter()
                .all(|x| valide(x))
            || !sha(&inventaire)
        {
            return Err("Identité ou empreinte invalide".into());
        }
        // L'admission historique est lue directement en SQLite et demeure réservée.
        if id.mission == "demo" && id.generation == 1 && id.operation == "DEMO-DOC-01" {
            return Err("Opération gérée par le reçu SQLite".into());
        }
        let entree = index.entry(id);
        let avant = match &entree {
            Entry::Occupied(o) => Some(o.get()),
            Entry::Vacant(_) => None,
        };
        if precedent.as_ref() != avant.map(|x| &x.preuve)
            || avant.is_some_and(|x| x.inventaire != inventaire || x.etat == "rattache")
            || (avant.is_none() != matches!(observation, Observation::Intention))
        {
            return Err("Chaîne rompue, doublon ou résultat déjà rattaché".into());
        }
        let etat = match observation {
            Observation::Intention => "intention_seule",
            Observation::Incertaine => "incertain",
            Observation::Recu { empreinte: h } if sha(&h) => "rattache",
            Observation::Recu { .. } => return Err("Référence du reçu invalide".into()),
            Observation::Cloture {
                executant,
                relais,
                files_vides,
                programmations,
                absence_apres_cloture,
            } => {
                if executant && relais && files_vides && programmations && absence_apres_cloture {
                    "reexamen"
                } else {
                    "incertain"
                }
            }
        };
        entree.insert_entry(Etat {
            inventaire,
            etat,
            preuve: empreinte(texte.as_bytes()),
        });
    }
    Ok(Synthese {
        lignes: index
            .into_iter()
            .map(|(id, e)| Ligne {
                id,
                inventaire: e.inventaire,
                etat: e.etat,
                preuve: e.preuve,
                relance: false,
            })
            .collect(),
        empreinte: empreinte_journal(textes)?,
        observations: textes.len(),
    })
}
