//! Contrat fermé du suivi local. Les anciennes traces sont historiques seulement.
pub use super::naissance;
use super::*;
fn invalide() -> Error {
    Error::other("Constat de suivi non vérifiable")
}

pub fn date_ordre(nom: &str, texte: &str) -> Resultat<u64> {
    let t = texte
        .strip_prefix(nom)
        .and_then(|s| s.strip_prefix(' '))
        .and_then(|s| s.strip_suffix(" +00:00 (secondes Unix)\n"))
        .ok_or_else(invalide)?;
    nombre(t)
}
fn nombre(s: &str) -> Resultat<u64> {
    let n: u64 = s.parse().map_err(|_| invalide())?;
    if n == 0 || n > 253402300799 || s != n.to_string() {
        return Err(invalide());
    }
    Ok(n)
}
pub struct Suivi {
    pub pid: i32,
    pub creation: Option<u64>,
    pub debut: u64,
    pub rapport: String,
    texte: String,
}
impl Suivi {
    pub fn ouvrir(dir: &Path) -> Resultat<Self> {
        let texte = lire(&dir.join("suivi-g1"))?;
        let champs = texte
            .strip_suffix('\n')
            .ok_or_else(invalide)?
            .split(' ')
            .collect::<Vec<_>>();
        let [p, "cap-suivi", "demo", "g1", d, e, "UTC,", h, reste @ ..] = champs.as_slice() else {
            return Err(invalide());
        };
        let pid = i32::try_from(nombre(p)?).map_err(|_| invalide())?;
        let debut = nombre(d.strip_prefix("début=").ok_or_else(invalide)?)?;
        let fin = nombre(e.strip_prefix("échéance=").ok_or_else(invalide)?)?;
        let rapport = h.strip_prefix("SHA-256=").ok_or_else(invalide)?.to_owned();
        if pid <= 1
            || !(160..=180).contains(&fin.saturating_sub(debut))
            || rapport.len() != 64
            || !rapport.bytes().all(|c| c.is_ascii_hexdigit())
        {
            return Err(invalide());
        }
        let creation = match reste {
            [] => None,
            [s] => {
                let t = s.strip_prefix("naissance-us=").ok_or_else(invalide)?;
                let n: u64 = t.parse().map_err(|_| invalide())?;
                if t != n.to_string() || n == 0 || n / 1_000_000 > debut {
                    return Err(invalide());
                }
                Some(n)
            }
            _ => return Err(invalide()),
        };
        Ok(Self {
            pid,
            creation,
            debut,
            rapport,
            texte,
        })
    }
    pub fn sortie(&self) -> String {
        format!("sortie {}", self.texte)
    }
    pub fn confirme_sortie(&self, dir: &Path) -> bool {
        self.creation.is_some()
            && lire(&dir.join("sortie-suivi-g1")).is_ok_and(|s| s == self.sortie())
    }
    pub fn constat(&self, instant: u64, cible: &str, ordre: u64) -> String {
        format!("fin-v2 {instant} {cible} {ordre} ESRCH {}", self.texte)
    }
    pub fn verifier(&self, dir: &Path) -> Resultat<(u64, bool, String)> {
        let fin = lire(&dir.join("fin-suivi-g1"))?;
        let (instant, ancien) = if self.creation.is_none() {
            let ordre = date_ordre("arret-suivi-g1", &lire(&dir.join("arret-suivi-g1"))?)?;
            let debut = format!("suivi-g1 pid={} absent à ", self.pid);
            let suffixe = format!(
                " UTC, ordre={ordre} UTC, observation=ESRCH, enfants=0, délégations=0, programmations=0\n"
            );
            let t = nombre(
                fin.strip_prefix(&debut)
                    .and_then(|s| s.strip_suffix(&suffixe))
                    .ok_or_else(invalide)?,
            )?;
            if ordre < self.debut || t < ordre {
                return Err(invalide());
            }
            (t, true)
        } else {
            let mut c = fin.split(' ');
            if c.next() != Some("fin-v2") {
                return Err(invalide());
            }
            let t = nombre(c.next().ok_or_else(invalide)?)?;
            let cible = c.next().ok_or_else(invalide)?;
            if !matches!(cible, "arret-g1" | "arret-suivi-g1") {
                return Err(invalide());
            }
            let ordre = date_ordre(cible, &lire(&dir.join(cible))?)?;
            if t < ordre
                || t < self.debut
                || fin != self.constat(t, cible, ordre)
                || !self.confirme_sortie(dir)
            {
                return Err(invalide());
            }
            (t, false)
        };
        Ok((instant, ancien, fin))
    }
}

/// Les traces du premier lot sont comparées à la copie de référence
/// conservée à part. Elles ne font pas évoluer la révision de la mission.
pub fn historique_concordant(dir: &Path) -> bool {
    let externe = registre(dir);
    let historique = externe.join("historique");
    prive(&externe).is_ok()
        && prive(&historique).is_ok()
        && ["suivi-g1", "fin-suivi-g1", "arret-suivi-g1"]
            .iter()
            .all(|nom| {
                lire(&dir.join(nom))
                    .is_ok_and(|s| lire(&historique.join(nom)).is_ok_and(|h| s == h))
            })
}
