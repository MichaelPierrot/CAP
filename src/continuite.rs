//! Repère local séparé de la base et des sauvegardes. Une entrée par décision.
//! Aucun réamorçage depuis une copie. En cas d'incertitude, lecture seule.
use crate::{Repere, Resultat, ecart, systeme::*};
use rusqlite::Connection;
use std::path::Path;

pub struct Registre<'a> {
    pub dir: &'a Path,
}
impl Registre<'_> {
    pub fn preuve(&self, db: &Connection) -> Resultat<String> {
        cap_coeur::sauvegarde::preuve(db)
    }
}
impl crate::mission::Continuite for Registre<'_> {
    fn verifier(&self, db: &Connection, rev: u64) -> Resultat<()> {
        self.verifier_preuve(&self.preuve(db)?, rev)
    }
    fn confirmer(&self, rev: u64) -> Resultat<()> {
        let dir = crate::habilitation::racine(self.dir);
        prive(&dir)?;
        let preuve = lire(&dir.join(format!("etat-{rev}")))?;
        inscrire(&dir.join(format!("valide-{rev}")), &preuve)?;
        Ok(())
    }
    fn reserver(&self, db: &Connection, rev: u64) -> Resultat<()> {
        let dir = crate::habilitation::racine(self.dir);
        prive(&dir)?;
        inscrire(&dir.join(format!("etat-{rev}")), &self.preuve(db)?)?;
        Ok(())
    }
}
impl Registre<'_> {
    pub(crate) fn verifier_preuve(&self, actuel: &str, rev: u64) -> Resultat<()> {
        let restauration = restaure(self.dir);
        if restauration {
            crate::habilitation::session(self.dir)?;
        }
        let dir = crate::habilitation::racine(self.dir);
        prive(&dir)?;
        let attendu = lire(&dir.join(format!("etat-{rev}")))?;
        let copie = Repere {
            mission: "demo",
            generation: 1,
            sequence: rev,
            preuves: actuel,
        };
        ecart(
            &copie,
            Some(&Repere {
                preuves: &attendu,
                ..copie
            }),
        )?;
        let mut r = Vec::new();
        let initial = lire(&dir.join("origine"))?
            .parse::<u64>()
            .map_err(|_| "Origine invalide")?;
        if bloque(self.dir) {
            return Err("Génération arrêtée".into());
        }
        for f in std::fs::read_dir(&dir)? {
            let nom = f?.file_name();
            let nom = nom.to_str().ok_or("Repère illisible")?;
            if (restauration && matches!(nom, "accord" | "empreinte" | "validation"))
                || nom.starts_with(".cap-")
                || matches!(nom, "origine" | "arret-suivi-g1" | "historique")
            {
                continue;
            }
            if let Some(numero) = nom.strip_prefix("valide-") {
                let v = numero.parse::<u64>().map_err(|_| "Validation invalide")?;
                if v <= initial || v > rev || nom != format!("valide-{v}") {
                    return Err("Validation inattendue".into());
                }
                continue;
            }
            let n = nom
                .strip_prefix("etat-")
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or("Repère inattendu")?;
            if nom != format!("etat-{n}") || n == 0 || n > rev {
                return Err("Décision plus récente ou non conforme".into());
            }
            r.push(n)
        }
        r.sort_unstable();
        if initial == 0 || !r.iter().copied().eq(initial..=rev) {
            return Err("Repère manquant".into());
        }
        for n in r.into_iter().skip(1) {
            let precedent;
            let etat = if n == rev {
                &attendu
            } else {
                precedent = lire(&dir.join(format!("etat-{n}")))?;
                &precedent
            };
            if &lire(&dir.join(format!("valide-{n}")))? != etat {
                return Err("Décision sans validation concordante".into());
            }
        }
        Ok(())
    }
}
