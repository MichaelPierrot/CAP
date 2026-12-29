//! Registre local d'une mission. Aucune entrée ne peut accorder un accès,
//! confirmer son auteur ou exécuter une instruction. Les droits, les retraits
//! et les preuves de rapprochement viennent de l'hôte, hors des imports.
use crate::{Erreur, Resultat, empreinte, observations::sha};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub mod import;

const MAX_FICHES: usize = 1024;
const MAX_FICHE: usize = 16 * 1024;
const MAX_COPIE: usize = MAX_FICHES * (MAX_FICHE + 1) + 512;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Origine {
    pub fournisseur: String,
    pub application: String,
    pub compte: String,
    pub espace: String,
    pub fil: String,
    pub objet: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declaration {
    pub nom: String,
    pub fournisseur: String,
    pub application: Option<String>,
    pub modele: Option<String>,
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Couverture {
    Inconnue,
    Partielle,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fiche {
    pub format: u32,
    pub mission: String,
    pub origine: Origine,
    pub revision: u32,
    pub parent: Option<String>,
    pub auteur_declare: Option<Declaration>,
    pub expediteur_affiche: Option<String>,
    pub relais_affiches: Vec<String>,
    pub resultat: String,
    pub references: Vec<String>,
    pub pieces_absentes: Vec<String>,
    pub suite: Option<String>,
    pub couverture: Couverture,
}

/// Ensemble courant fourni séparément et vérifié par l'appelant, pour une
/// consultation. Un changement impose de reconstruire la vue sous de nouveaux droits.
pub struct Cadre {
    pub execution: String,
    pub mission: String,
    pub acces: BTreeSet<Origine>,
    pub retraits: BTreeSet<Origine>,
}

impl Cadre {
    /// L’hôte choisit une nouvelle référence pour chaque exécution de contrôle.
    pub fn repere(&self) -> Resultat<String> {
        Ok(empreinte(&serde_json::to_vec(&(
            "cap-controle-v1",
            &self.execution,
            &self.mission,
            &self.acces,
            &self.retraits,
        ))?))
    }
}

/// Décision locale portant sur des versions précises. Pas de désérialisation
/// depuis un fournisseur, pas de rapprochement par nom, texte ou référence.
pub struct Attribution {
    pub controle: String,
    pub travail: String,
    pub agent: String,
    pub preuve: String,
    pub versions: Vec<String>,
}

#[derive(Serialize)]
pub struct Trace<'a> {
    pub empreinte: &'a str,
    pub fiche: &'a Fiche,
}
#[derive(Serialize)]
pub struct Contribution<'a> {
    pub travail: Option<&'a str>,
    pub agent: Option<&'a str>,
    pub preuve: Option<&'a str>,
    pub traces: Vec<Trace<'a>>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Copie<T> {
    format: u32,
    mission: String,
    historique: T,
}

struct Version {
    fiche: Fiche,
    sceau: String,
}
pub struct Registre<'a> {
    cadre: &'a Cadre,
    fils: BTreeMap<Origine, Vec<Version>>,
    nombre: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Admission {
    Ajout(String),
    DejaVue,
}

fn id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && !matches!(s, "." | "..")
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}

fn court(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 256 && !s.chars().any(char::is_control)
}
fn prose(s: &str) -> bool {
    !s.trim().is_empty()
        && s.len() <= 8192
        && !s
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
}

impl Origine {
    fn valide(&self) -> bool {
        [
            &self.fournisseur,
            &self.application,
            &self.compte,
            &self.espace,
            &self.fil,
            &self.objet,
        ]
        .iter()
        .all(|s| id(s))
    }
}

impl Fiche {
    fn valider(&self) -> Resultat<()> {
        let listes = [
            &self.references,
            &self.pieces_absentes,
            &self.relais_affiches,
        ];
        if self.format != 1
            || !id(&self.mission)
            || !self.origine.valide()
            || self.revision == 0
            || (self.revision == 1) != self.parent.is_none()
            || self.parent.as_ref().is_some_and(|s| !sha(s))
            || !prose(&self.resultat)
            || self.suite.as_ref().is_some_and(|s| !prose(s))
            || self.expediteur_affiche.as_ref().is_some_and(|s| !court(s))
            || self.auteur_declare.as_ref().is_some_and(|a| {
                ![&a.nom, &a.fournisseur, &a.role].iter().all(|s| court(s))
                    || a.application.as_ref().is_some_and(|s| !court(s))
                    || a.modele.as_ref().is_some_and(|s| !court(s))
            })
            || listes
                .iter()
                .any(|l| l.len() > 64 || l.iter().any(|s| !court(s)))
            || (!self.pieces_absentes.is_empty() && self.couverture != Couverture::Partielle)
        {
            return Err("Fiche de transmission non conforme".into());
        }
        Ok(())
    }
}

impl<'a> Registre<'a> {
    pub fn nouveau(cadre: &'a Cadre) -> Resultat<Self> {
        if !id(&cadre.execution)
            || !id(&cadre.mission)
            || !cadre
                .acces
                .iter()
                .chain(&cadre.retraits)
                .all(Origine::valide)
        {
            return Err("Périmètre invalide".into());
        }
        Ok(Self {
            cadre,
            fils: BTreeMap::new(),
            nombre: 0,
        })
    }

    /// L'origine attendue provient de la sélection locale, jamais de la fiche seule.
    pub fn importer(&mut self, attendue: &Origine, json: &[u8]) -> Resultat<Admission> {
        if json.len() > MAX_FICHE
            || !self.cadre.acces.contains(attendue)
            || self.cadre.retraits.contains(attendue)
        {
            return Err("Transmission hors périmètre".into());
        }
        let fiche: Fiche = serde_json::from_slice(json)
            .map_err(|_| Erreur::Refus("JSON de transmission invalide"))?;
        if fiche.origine != *attendue {
            return Err("Origine divergente".into());
        }
        self.inserer(fiche)
    }

    fn inserer(&mut self, fiche: Fiche) -> Resultat<Admission> {
        fiche.valider()?;
        let source = &fiche.origine;
        if fiche.mission != self.cadre.mission
            || !self.cadre.acces.contains(source)
            || self.cadre.retraits.contains(source)
        {
            return Err("Contribution hors mission ou retirée".into());
        }
        let versions = self.fils.get(source).map_or(&[][..], Vec::as_slice);
        let i = (fiche.revision - 1) as usize;
        if let Some(ancienne) = versions.get(i) {
            return if ancienne.fiche == fiche {
                Ok(Admission::DejaVue)
            } else {
                Err(Erreur::Conflit)
            };
        }
        if i != versions.len() || fiche.parent.as_ref() != versions.last().map(|v| &v.sceau) {
            return Err(Erreur::Conflit);
        }
        let octets = serde_json::to_vec(&fiche)?;
        if self.nombre >= MAX_FICHES || octets.len() > MAX_FICHE {
            return Err("Limite du registre atteinte".into());
        }
        let sceau = empreinte(&octets);
        self.fils.entry(source.clone()).or_default().push(Version {
            fiche,
            sceau: sceau.clone(),
        });
        self.nombre += 1;
        Ok(Admission::Ajout(sceau))
    }

    pub fn vue<'b>(&'b self, attributions: &'b [Attribution]) -> Resultat<Vec<Contribution<'b>>> {
        let mut actifs: BTreeMap<_, _> = self
            .fils
            .values()
            .filter_map(|v| v.last())
            .map(|v| {
                (
                    v.sceau.as_str(),
                    Trace {
                        empreinte: &v.sceau,
                        fiche: &v.fiche,
                    },
                )
            })
            .collect();
        let mut resultat = Vec::new();
        let mut travaux = BTreeSet::new();
        let controle = self.cadre.repere()?;
        let mut recus = BTreeSet::new();
        for a in attributions {
            if a.controle != controle
                || !recus.insert(&a.preuve)
                || !id(&a.travail)
                || !id(&a.agent)
                || !id(&a.preuve)
                || !travaux.insert(&a.travail)
                || a.versions.is_empty()
            {
                return Err("Attribution locale invalide".into());
            }
            let mut traces = Vec::new();
            for v in &a.versions {
                traces.push(actifs.remove(v.as_str()).ok_or(Erreur::Conflit)?);
            }
            resultat.push(Contribution {
                travail: Some(&a.travail),
                agent: Some(&a.agent),
                preuve: Some(&a.preuve),
                traces,
            });
        }
        resultat.extend(actifs.into_values().map(|t| Contribution {
            travail: None,
            agent: None,
            preuve: None,
            traces: vec![t],
        }));
        Ok(resultat)
    }

    /// Copie privée en clair, sans droits ni correspondances réutilisables.
    pub fn sauvegarder(&self) -> Resultat<Vec<u8>> {
        let historique: Vec<_> = self.fils.values().flatten().map(|v| &v.fiche).collect();
        Ok(serde_json::to_vec(&Copie {
            format: 1,
            mission: self.cadre.mission.clone(),
            historique,
        })?)
    }

    /// Exige la référence indépendante et le périmètre courant. Une copie
    /// antérieure n'autorise jamais la lecture d'une source absente ou retirée.
    pub fn restaurer(cadre: &'a Cadre, copie: &[u8], attendu: &str) -> Resultat<Self> {
        if copie.len() > MAX_COPIE || empreinte(copie) != attendu {
            return Err("Copie non conforme".into());
        }
        let c: Copie<Vec<Fiche>> =
            serde_json::from_slice(copie).map_err(|_| Erreur::Refus("Copie illisible"))?;
        if c.format != 1 || c.mission != cadre.mission || c.historique.len() > MAX_FICHES {
            return Err("Historique incompatible".into());
        }
        let mut r = Self::nouveau(cadre)?;
        for f in c.historique {
            if f.mission != cadre.mission {
                return Err("Mission divergente".into());
            }
            if cadre.retraits.contains(&f.origine) {
                continue;
            }
            if r.inserer(f)? == Admission::DejaVue {
                return Err("Historique dupliqué".into());
            }
        }
        Ok(r)
    }
}
