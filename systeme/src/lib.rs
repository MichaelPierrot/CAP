//! Stockage et processus. Les règles de mission ne dépendent pas de la plateforme.
use std::fs::File;
use std::io::{Error, Read, Result as Resultat, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod hote;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod hote;
#[cfg(windows)]
#[path = "windows.rs"]
mod hote;
#[cfg(unix)]
mod unix;
pub use hote::*;
#[cfg(unix)]
pub use unix::*;
pub const ISOLEMENT_REFUSE: i32 = 3;
pub fn auxiliaire(base: &Path, nom: &str) -> PathBuf {
    base.join(format!("{nom}{}", std::env::consts::EXE_SUFFIX))
}
pub fn maintenant() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn temporaire(dir: &Path, instant: u64) -> Resultat<(PathBuf, File)> {
    // Réserver une série de noms par appel, même à horloge identique.
    use std::sync::atomic::{AtomicUsize, Ordering};
    static SERIE: AtomicUsize = AtomicUsize::new(0);
    reserver(dir, instant, SERIE.fetch_add(1, Ordering::Relaxed))
}
fn reserver(dir: &Path, instant: u64, serie: usize) -> Resultat<(PathBuf, File)> {
    // Réserver seulement un nom libre. AlreadyExists reste réservé à la cible.
    for tentative in 0..16 {
        let tmp = dir.join(format!(
            ".cap-{}-{instant}-{serie}-{tentative}",
            std::process::id()
        ));
        match creer_fichier(&tmp) {
            Ok(f) => return Ok((tmp, f)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(Error::other("Aucun nom temporaire disponible"))
}
#[test]
fn collision_temporaire_distincte_de_la_publication() {
    let t = tempfile::tempdir().unwrap();
    let (ancien, mut a) = reserver(t.path(), 42, usize::MAX).unwrap();
    a.write_all(b"premier").unwrap();
    let (autre, _) = reserver(t.path(), 42, usize::MAX).unwrap();
    assert_ne!(ancien, autre);
    for _ in 2..16 {
        reserver(t.path(), 42, usize::MAX).unwrap();
    }
    assert_eq!(
        reserver(t.path(), 42, usize::MAX).unwrap_err().kind(),
        std::io::ErrorKind::Other
    );
    for _ in 0..32 {
        temporaire(t.path(), 42).unwrap();
    }
    assert_eq!(lire(&ancien).unwrap(), "premier");
}
/// La publication exclusive rend visible un fichier complet sans écraser un premier auteur.
/// Une interruption peut laisser un temporaire sans valeur de constat.
pub fn inscrire(path: &Path, contenu: &str) -> Resultat<()> {
    let dir = path.parent().ok_or_else(|| Error::other("Parent absent"))?;
    let (tmp, mut f) = temporaire(dir, continu())?;
    let resultat = (|| {
        f.write_all(contenu.as_bytes())?;
        f.sync_all()?;
        drop(f);
        #[cfg(windows)]
        {
            hote::renommer(&tmp, path)
        }
        #[cfg(unix)]
        {
            lier_et_confirmer(&tmp, path, dir, synchroniser)
        }
    })();
    let _ = std::fs::remove_file(tmp);
    resultat
}
#[cfg(unix)]
fn lier_et_confirmer(
    tmp: &Path,
    cible: &Path,
    dir: &Path,
    sync: impl FnOnce(&Path) -> Resultat<()>,
) -> Resultat<()> {
    std::fs::hard_link(tmp, cible)?;
    // Une erreur postérieure au lien ne doit jamais être traitée comme une
    // collision ni comme une preuve d'absence.
    sync(dir).map_err(|e| {
        Error::other(format!(
            "Fichier publié, durabilité incertaine. Contrôler sans réécrire. {e}"
        ))
    })
}

#[test]
#[cfg(unix)]
fn lien_visible_sans_confirmation() {
    let t = tempfile::tempdir().unwrap();
    let tmp = t.path().join("tmp");
    let cible = t.path().join("etat-7");
    std::fs::write(&tmp, "preuve").unwrap();
    let e = lier_et_confirmer(&tmp, &cible, t.path(), |_| {
        Err(std::io::ErrorKind::AlreadyExists.into())
    })
    .unwrap_err();
    assert_eq!(e.kind(), std::io::ErrorKind::Other);
    assert_eq!(lire(&cible).unwrap(), "preuve");
    assert_eq!(inscrire_une_fois(&cible, "autre").unwrap(), "preuve");
}

#[test]
fn arret_incomplet_bloque_sans_prouver_la_cessation() {
    let t = tempfile::tempdir().unwrap();
    let d = t.path().join("demo");
    std::fs::create_dir(&d).unwrap();
    inscrire(&d.join("arret-g1"), "").unwrap();
    assert!(bloque(&d));
    assert!(!interdiction_verifiee(&d));
}

pub fn inscrire_une_fois(path: &Path, contenu: &str) -> Resultat<String> {
    match inscrire(path, contenu) {
        Ok(()) => Ok(contenu.to_owned()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let existant = lire(path)?;
            synchroniser(path.parent().ok_or_else(|| Error::other("Parent absent"))?)?;
            Ok(existant)
        }
        Err(e) => Err(e),
    }
}
pub fn lire(path: &Path) -> Resultat<String> {
    let (f, taille) = ouvrir_fichier(path)?;
    if taille > 1_000_000 {
        return Err(Error::other("Pièce non admissible"));
    }
    let mut texte = String::with_capacity(taille as usize);
    if f.take(1_000_001).read_to_string(&mut texte)? > 1_000_000 {
        return Err(Error::other("Pièce trop longue"));
    }
    Ok(texte)
}
pub fn interdit(path: &Path) -> bool {
    match path.symlink_metadata() {
        Ok(_) => true,
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}
pub fn bloque(dir: &Path) -> bool {
    interdit(&dir.join("arret-g1")) || interdit(&registre(dir).join("arret-g1"))
}

pub fn registre(dir: &Path) -> PathBuf {
    dir.with_file_name("Continuite-demo-g1")
}
pub mod suivi;

pub fn interdiction_verifiee(dir: &Path) -> bool {
    [dir, &registre(dir)].iter().any(|d| {
        lire(&d.join("arret-g1"))
            .and_then(|s| suivi::date_ordre("arret-g1", &s))
            .is_ok()
    })
}

pub fn restaure(dir: &Path) -> bool {
    interdit(&dir.join("lecture-seule")) || interdit(&registre(dir).join("lecture-seule"))
}
#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum Publication {
    Confirmee,
    DurabiliteInconnue,
}
/// L'existence est acquise dès le renommage, même si sa durabilité reste incertaine.
pub fn publier_dossier(source: &Path, cible: &Path) -> Resultat<Publication> {
    publier_avec(source, cible, synchroniser)
}
fn publier_avec(
    source: &Path,
    cible: &Path,
    synchroniser: impl FnOnce(&Path) -> Resultat<()>,
) -> Resultat<Publication> {
    let parent = cible
        .parent()
        .ok_or_else(|| Error::other("Parent absent"))?;
    hote::renommer(source, cible)?;
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    Ok(if synchroniser(parent).is_ok() {
        Publication::Confirmee
    } else {
        Publication::DurabiliteInconnue
    })
}

#[test]
fn panne_apres_publication_sans_ecrasement() {
    let t = tempfile::tempdir().unwrap();
    let source = t.path().join("origine");
    let cible = t.path().join("cible");
    std::fs::write(&source, b"unique").unwrap();
    let resultat = publier_avec(&source, &cible, |_| Err(Error::other("panne simulée"))).unwrap();
    assert_eq!(resultat, Publication::DurabiliteInconnue);
    assert!(!source.exists());
    std::fs::write(&source, b"bis").unwrap();
    assert!(publier_dossier(&source, &cible).is_err());
    assert_eq!(std::fs::read(cible).unwrap(), b"unique");
}

#[cfg(any(test, target_os = "linux"))]
fn debut_linux(stat: &str, horloge: &str, hz: i64, pid: i32) -> Resultat<u64> {
    let invalide = || Error::other("Identité Linux incomplète");
    let (meta, champs) = stat.rsplit_once(") ").ok_or_else(invalide)?;
    if hz <= 0 || pid <= 1 || !meta.starts_with(&format!("{pid} (")) {
        return Err(invalide());
    }
    let ticks = champs
        .split_ascii_whitespace()
        .nth(19)
        .and_then(|v| v.parse::<u64>().ok())
        .ok_or_else(invalide)?;
    let base = horloge
        .lines()
        .find_map(|s| s.strip_prefix("btime "))
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or_else(invalide)?;
    base.checked_mul(1_000_000)
        .and_then(|b| b.checked_add(ticks.checked_mul(1_000_000)? / hz as u64))
        .filter(|&t| t > 0)
        .ok_or_else(invalide)
}
#[test]
fn identite_linux_avec_parentheses_et_pid_reutilise() {
    let s = format!("42 (essai) (cap)) S {}150 0", "0 ".repeat(18));
    assert_eq!(
        debut_linux(&s, "cpu 0\nbtime 100", 100, 42).unwrap(),
        101_500_000
    );
    for (h, f, p) in [("", 100, 42), ("btime 100", 0, 42), ("btime 100", 100, 43)] {
        assert!(debut_linux(&s, h, f, p).is_err());
    }
}

#[cfg(any(test, windows))]
fn exiger_confinement(conteneur: u32, capacites: u32) -> Resultat<()> {
    if conteneur == 1 && capacites == 0 {
        Ok(())
    } else {
        Err(Error::other("AppContainer sans capacité requis"))
    }
}
#[cfg(any(test, windows))]
fn date_windows(haut: u32, bas: u32) -> Resultat<u64> {
    let ticks = ((haut as u64) << 32) | bas as u64;
    (ticks / 10)
        .checked_sub(11_644_473_600_000_000)
        .ok_or_else(|| Error::other("Création antérieure à 1970"))
}
#[test]
fn jeton_et_horloge_windows() {
    assert!(exiger_confinement(1, 0).is_ok());
    for (c, n) in [(0, 0), (0, 1), (1, 1), (2, 0)] {
        assert!(exiger_confinement(c, n).is_err())
    }
    let ticks = 116_444_736_012_345_670u64;
    assert_eq!(
        date_windows((ticks >> 32) as u32, ticks as u32).unwrap(),
        1_234_567
    );
    assert!(date_windows(0, 0).is_err());
}
