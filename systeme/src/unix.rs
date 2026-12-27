use super::*;
use std::fs::{DirBuilder, OpenOptions};
use std::os::unix::{
    fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    process::CommandExt,
};
pub fn prive(dir: &Path) -> Resultat<()> {
    let m = dir.symlink_metadata()?;
    // SAFETY: aucune donnée ni pointeur fourni au système.
    if !m.is_dir() || m.mode() & 0o077 != 0 || m.uid() != unsafe { libc::geteuid() } {
        return Err(Error::other(
            "Répertoire privé appartenant au compte requis",
        ));
    }
    Ok(())
}
pub fn creer_prive(dir: &Path) -> Resultat<()> {
    DirBuilder::new().mode(0o700).create(dir)
}
pub fn creer_fichier(p: &Path) -> Resultat<File> {
    OpenOptions::new()
        .create_new(true)
        .mode(0o600)
        .write(true)
        .open(p)
}
pub fn ouvrir_fichier(p: &Path) -> Resultat<(File, u64)> {
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(p)?;
    let m = f.metadata()?;
    if !m.is_file() {
        return Err(Error::other("Fichier ordinaire requis"));
    }
    Ok((f, m.len()))
}
pub fn synchroniser(dir: &Path) -> Resultat<()> {
    File::open(dir)?.sync_all()
}
pub fn aleatoire(buf: &mut [u8]) -> Resultat<()> {
    File::open("/dev/urandom")?.read_exact(buf)
}
pub fn remplacer(mut cmd: std::process::Command) -> Resultat<()> {
    Err(cmd.exec())
}
