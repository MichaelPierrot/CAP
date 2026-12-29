//! Adaptateurs hors ligne. Les métadonnées locales ne proviennent jamais du texte.
//! L'appelant conserve séparément la source brute et sélectionne chaque origine.
use super::{Couverture, Declaration, Fiche, MAX_FICHE, Origine, court, id, prose};
use crate::{Resultat, empreinte};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Transmission {
    repere_essai: Option<String>,
    auteur_declare: Option<Declaration>,
    resultat: String,
    references: Vec<String>,
    pieces_absentes: Vec<String>,
    suite: Option<String>,
    couverture: Couverture,
}

pub struct Apercu {
    pub source_sha256: String,
    pub repere_declare: Option<String>,
    pub fiche: Fiche,
}
fn apercu(mission: &str, origine: &Origine, source: &[u8], t: Transmission) -> Resultat<Apercu> {
    if t.repere_essai.as_ref().is_some_and(|s| !id(s)) {
        return Err("Repère déclaré invalide".into());
    }
    let fiche = Fiche {
        format: 1,
        mission: mission.into(),
        origine: origine.clone(),
        revision: 1,
        parent: None,
        auteur_declare: t.auteur_declare,
        expediteur_affiche: None,
        relais_affiches: vec![],
        resultat: t.resultat,
        references: t.references,
        pieces_absentes: t.pieces_absentes,
        suite: t.suite,
        couverture: t.couverture,
    };
    fiche.valider()?;
    if serde_json::to_vec(&fiche)?.len() > MAX_FICHE {
        return Err("Transmission trop longue".into());
    }
    Ok(Apercu {
        source_sha256: empreinte(source),
        repere_declare: t.repere_essai,
        fiche,
    })
}

/// Un bloc JSON isolé. Ni le rapport qui l'entoure, ni un export natif.
pub fn manuelle(mission: &str, origine: &Origine, source: &[u8]) -> Resultat<Apercu> {
    if source.len() > MAX_FICHE {
        return Err("Transmission trop longue".into());
    }
    apercu(mission, origine, source, serde_json::from_slice(source)?)
}

/// Texte volontairement sélectionné ou notice. L'hôte impose l'identité
/// composite de la source. Une référence ne fournit ni preuve ni accès.
pub fn extrait(mission: &str, origine: &Origine, texte: &str, reference: &str) -> Resultat<Apercu> {
    if !prose(texte) || !court(reference) {
        return Err("Extrait invalide".into());
    }
    apercu(
        mission,
        origine,
        texte.as_bytes(),
        Transmission {
            repere_essai: None,
            auteur_declare: None,
            resultat: texte.into(),
            references: vec![reference.into()],
            pieces_absentes: vec![],
            suite: None,
            couverture: Couverture::Partielle,
        },
    )
}

#[derive(Deserialize)]
struct Session {
    id: String,
    messages: Vec<Message>,
}
#[derive(Deserialize)]
struct Message {
    role: String,
    content: Option<serde_json::Value>,
}

pub struct Dialogue {
    pub fil_declare: String,
    pub ligne: usize,
    pub messages: Vec<Texte>,
    pub non_repris: usize,
}
pub struct Texte {
    pub rang: usize,
    pub role: String,
    pub contenu: String,
}

/// Projection partielle de sessions JSONL, une par ligne. Aucune hypothèse
/// sur la stabilité du rang. Pas de pièces, de résultats d'outils ou de
/// métadonnées système exportés. Toute ligne illisible bloque le lot entier.
pub fn hermes(source: &[u8]) -> Resultat<Vec<Dialogue>> {
    if source.is_empty() || source.len() > 2 * 1024 * 1024 {
        return Err("Volume de sessions refusé".into());
    }
    let mut lot = Vec::new();
    let mut comptes = 0;
    for (i, ligne) in std::str::from_utf8(source)
        .map_err(|_| "Sessions illisibles")?
        .lines()
        .enumerate()
    {
        let s: Session = serde_json::from_str(ligne)?;
        comptes += s.messages.len();
        if i >= 128 || comptes > 4096 || !court(&s.id) || s.messages.is_empty() {
            return Err("Lot de sessions incompatible".into());
        }
        let mut d = Dialogue {
            fil_declare: s.id,
            ligne: i + 1,
            messages: Vec::new(),
            non_repris: 0,
        };
        for (j, m) in s.messages.into_iter().enumerate() {
            if matches!(m.role.as_str(), "user" | "assistant")
                && let Some(serde_json::Value::String(contenu)) = m.content
                && prose(&contenu)
            {
                d.messages.push(Texte {
                    rang: j + 1,
                    role: m.role,
                    contenu,
                });
            } else {
                d.non_repris += 1;
            }
        }
        lot.push(d);
    }
    Ok(lot)
}
