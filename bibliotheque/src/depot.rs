//! Le parcours fournit des candidats. Il ne lit ni n'autorise leur contenu.
use ignore::WalkBuilder;
use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, thiserror::Error)]
pub enum Erreur {
    #[error("Répertoire de dépôt inaccessible")]
    Acces(#[from] io::Error),
    #[error("Parcours incomplet")]
    Parcours(#[from] ignore::Error),
    #[error("Surveillance indisponible")]
    Veille(#[from] notify::Error),
}

fn racine(depot: &Path) -> io::Result<PathBuf> {
    if !depot.symlink_metadata()?.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Dossier direct requis",
        ));
    }
    depot.canonicalize()
}

/// Rattrapage explicite. Ni les réglages Git du poste, ni ceux du dépôt
/// ne doivent pouvoir masquer ou réadmettre une fiche.
pub fn candidats(depot: &Path) -> Result<Vec<PathBuf>, Erreur> {
    let depot = racine(depot)?;
    let parcours = WalkBuilder::new(depot)
        .standard_filters(false)
        .hidden(true)
        .follow_links(false)
        .same_file_system(true)
        .filter_entry(|e| {
            e.depth() == 0 || !matches!(e.file_name().to_str(), Some("target" | "node_modules"))
        })
        .build();
    let mut fichiers = Vec::new();
    for entree in parcours {
        let entree = entree?;
        if entree.file_type().is_some_and(|t| t.is_file())
            && entree
                .file_name()
                .to_str()
                .is_some_and(|n| n.ends_with(".cap.json"))
        {
            fichiers.push(entree.into_path());
        }
    }
    fichiers.sort_unstable();
    Ok(fichiers)
}

/// Une rafale de notifications ne coûte qu'un indicateur. Ne jamais en
/// déduire qu'un répertoire silencieux est à jour.
pub struct Veille {
    _observateur: RecommendedWatcher,
    changement: Arc<AtomicBool>,
}

impl Veille {
    pub fn ouvrir(depot: &Path) -> Result<Self, Erreur> {
        let depot = racine(depot)?;
        // Installer la veille avant le premier parcours pour éviter un intervalle aveugle.
        let changement = Arc::new(AtomicBool::new(true));
        let signal = Arc::clone(&changement);
        let mut observateur = RecommendedWatcher::new(
            move |resultat: notify::Result<notify::Event>| {
                // Une erreur ou une perte d'événements impose également un rattrapage.
                if !matches!(resultat, Ok(e) if e.kind.is_access() && !e.need_rescan()) {
                    signal.store(true, Ordering::Relaxed);
                }
            },
            Config::default().with_follow_symlinks(false),
        )?;
        observateur.watch(&depot, RecursiveMode::Recursive)?;
        Ok(Self {
            _observateur: observateur,
            changement,
        })
    }

    /// Consommer avant le parcours. Toute modification en cours de parcours
    /// laissera le signal levé pour le prochain passage.
    pub fn prendre_signal(&self) -> bool {
        self.changement.swap(false, Ordering::Relaxed)
    }
}
