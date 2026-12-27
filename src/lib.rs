//! Fonctions locales. Les accès propres à chaque hôte restent dans cap-systeme.
pub use cap_coeur::*;
pub use cap_systeme as systeme;
#[cfg(target_os = "macos")]
pub use cap_systeme as mac;
pub mod continuite;
pub mod habilitation;
pub mod operations;
pub mod registre;
pub mod secours;
