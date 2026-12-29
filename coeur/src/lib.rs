//! Décisions et documents communs à tous les hôtes. Aucun accès à un pilote.
#![forbid(unsafe_code)]
pub const PROTOCOLE: u32 = 1;
pub mod accord;
pub mod bilan;
pub mod branches;
pub mod contributions;
pub mod document;
pub mod mission;
pub mod observations;
pub mod sauvegarde;
pub mod sql;
use sha2::{Digest, Sha256};

pub fn empreinte(data: &[u8]) -> String {
    empreinte_segments(&[data])
}

pub fn empreinte_segments(segments: &[&[u8]]) -> String {
    let mut h = Sha256::new();
    for segment in segments {
        h.update(segment);
    }
    hexadecimal(h)
}

fn hexadecimal(h: Sha256) -> String {
    const HEX: &[u8] = b"0123456789abcdef";
    let mut sortie = String::with_capacity(64);
    for octet in h.finalize() {
        sortie.push(HEX[(octet >> 4) as usize] as char);
        sortie.push(HEX[(octet & 15) as usize] as char);
    }
    sortie
}

#[derive(thiserror::Error, Debug)]
pub enum Erreur {
    #[error("Destination publiée. Durabilité incertaine. Ne pas répéter, contrôler la copie.")]
    PublicationIncertaine(serde_json::Value),
    #[error("{0}")]
    Refus(&'static str),
    #[error("Opération SQLite impossible")]
    Base(#[from] rusqlite::Error),
    #[error("Pièce JSON non conforme")]
    Format(#[from] serde_json::Error),
    #[error("Accès local impossible")]
    Fichier(#[from] std::io::Error),
    #[error("Conflit de révision ou d’autorité, relire la mission")]
    Conflit,
}
pub type Resultat<T> = Result<T, Erreur>;
impl From<&'static str> for Erreur {
    fn from(message: &'static str) -> Self {
        Self::Refus(message)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Etat {
    Consultation,
    Pause,
    Revoque,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ordre {
    Pause,
    Reprendre,
    Arret,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Livraison {
    Rattacher,
    Reexaminer,
    Incertaine,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Preuve {
    Conforme,
    AbsenceApresCloture,
    Inconnue,
}

/// Exécutant, relais, files et programmations. Une preuve partielle ne suffit pas.
/// Un résultat positif n'est jamais un ordre de relance.
pub fn livraison(effet: Preuve, maillons: &[Option<bool>]) -> Livraison {
    match effet {
        Preuve::Conforme => Livraison::Rattacher,
        Preuve::AbsenceApresCloture
            if maillons.len() == 4 && maillons.iter().all(|m| *m == Some(true)) =>
        {
            Livraison::Reexaminer
        }
        _ => Livraison::Incertaine,
    }
}
#[derive(PartialEq, Eq, Debug)]
pub struct Repere<'a> {
    pub mission: &'a str,
    pub sequence: u64,
    pub generation: u64,
    pub preuves: &'a str,
}
/// L'appelant doit authentifier la source indépendante. Aucun adaptateur de
/// confiance n'est livré au premier lot. Une copie seule ne suffit jamais.
pub fn ecart(copie: &Repere, externe: Option<&Repere>) -> Result<(), &'static str> {
    match externe {
        Some(r) if r == copie && !r.preuves.is_empty() => Ok(()),
        Some(_) => Err("Écart de séquence, génération, mission ou preuves"),
        None => Err("Repère indépendant absent"),
    }
}

#[derive(Clone, Copy)]
pub struct Validite {
    pub plage: Option<(u64, u64)>,
    pub debut: u64,
    pub fin: u64,
}
impl Validite {
    pub fn certaine(self) -> bool {
        matches!(self.plage, Some((a,b)) if self.debut <= a && a <= b && b < self.fin)
    }
}
pub fn transition(
    etat: Etat,
    ordre: Ordre,
    generation: u64,
    visee: u64,
    revision: u64,
    base: u64,
    temps: Validite,
) -> Result<Etat, &'static str> {
    if generation != visee {
        return Err("Génération incorrecte");
    }
    if ordre == Ordre::Arret {
        return Ok(Etat::Revoque);
    }
    if etat == Etat::Revoque {
        return Err("Génération révoquée");
    }
    if revision != base {
        return Err("État modifié, relire la mission");
    }
    match (etat, ordre) {
        (_, Ordre::Pause) => Ok(Etat::Pause),
        (Etat::Pause, Ordre::Reprendre) if temps.certaine() => Ok(Etat::Consultation),
        _ => Err("Pause non concordante ou validité horaire incertaine"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn une_copie_en_transit_interdit_un_nouvel_essai() {
        assert_eq!(
            livraison(Preuve::AbsenceApresCloture, &[Some(true), None]),
            Livraison::Incertaine
        );
        assert_eq!(
            livraison(Preuve::Inconnue, &[Some(true)]),
            Livraison::Incertaine
        );
        assert_eq!(livraison(Preuve::Conforme, &[None]), Livraison::Rattacher);
    }
    #[test]
    fn une_sauvegarde_ne_retablit_aucun_droit() {
        let c = Repere {
            mission: "demo",
            sequence: 1,
            generation: 1,
            preuves: "reçu",
        };
        assert!(ecart(&c, None).is_err());
        assert!(ecart(&c, Some(&Repere { sequence: 2, ..c })).is_err());
    }
    #[test]
    fn un_doute_de_temps_ne_bloque_pas_un_arret() {
        let v = Validite {
            plage: Some((9, 11)),
            debut: 0,
            fin: 10,
        };
        assert!(transition(Etat::Pause, Ordre::Reprendre, 1, 1, 2, 2, v).is_err());
        assert_eq!(
            transition(Etat::Pause, Ordre::Arret, 1, 1, 2, 1, v),
            Ok(Etat::Revoque)
        );
        assert!(transition(Etat::Revoque, Ordre::Reprendre, 1, 1, 2, 2, v).is_err());
        assert!(transition(Etat::Pause, Ordre::Arret, 2, 1, 2, 1, v).is_err());
    }
}

/// Révision ou instant strictement positif, représentable sans perte par le document.
pub fn numero(s: &str) -> bool {
    !s.starts_with('0')
        && s.bytes().all(|c| c.is_ascii_digit())
        && s.parse::<u64>()
            .is_ok_and(|n| n > 0 && n <= 9007199254740991)
}

#[test]
fn valeurs_du_relais() {
    for s in [
        "0",
        "01",
        "-1",
        "+1",
        "",
        "9007199254740992",
        "18446744073709551615",
    ] {
        assert!(!numero(s))
    }
    assert!(numero("1"));
    assert!(numero("9007199254740991"));
}
