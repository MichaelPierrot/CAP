use super::*;
use std::ffi::{c_char, c_int};
use std::mem::{MaybeUninit, size_of};
#[link(name = "System")]
unsafe extern "C" {
    fn clock_gettime_nsec_np(id: libc::clockid_t) -> u64;
}
#[link(name = "sandbox")]
unsafe extern "C" {
    fn sandbox_init(profile: *const c_char, flags: u64, error: *mut *mut c_char) -> c_int;
}
pub fn isoler() -> Resultat<()> {
    // SAFETY: au lancement du processus mono-fil, chaîne statique terminée par
    // zéro. Aucun tampon d'erreur n'est réclamé au système.
    unsafe {
        libc::umask(0o077);
        if sandbox_init(
            c"(version 1)(allow default)(deny network*)".as_ptr(),
            0,
            std::ptr::null_mut(),
        ) != 0
        {
            return Err(Error::other(
                "Isolement réseau indisponible. Arrêt sans traitement.",
            ));
        }
    }
    Ok(())
}
pub fn continu() -> u64 {
    // SAFETY: horloge Darwin définie par libc, sans pointeur d'appel.
    unsafe { clock_gettime_nsec_np(libc::CLOCK_MONOTONIC_RAW) }
}
pub fn absent(pid: libc::pid_t) -> bool {
    // SAFETY: signal zéro, uniquement un PID de processus strictement positif.
    pid > 1
        && unsafe { libc::kill(pid, 0) } == -1
        && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

pub fn dossier() -> Resultat<PathBuf> {
    let home = std::env::home_dir().ok_or_else(|| Error::other("Compte Mac indisponible"))?;
    Ok(home.join("Library/Application Support/Cap/demo"))
}
/// Heure de création Darwin en microsecondes. Le PID seul ne suffit pas.
pub fn naissance(pid: i32) -> Resultat<u64> {
    if pid <= 1 {
        return Err(Error::other("Identité du processus indisponible"));
    }
    let mut buf = MaybeUninit::<libc::proc_bsdinfo>::uninit();
    let taille = size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: tampon de la taille requise, lu seulement après écriture complète.
    let n = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            buf.as_mut_ptr().cast(),
            taille,
        )
    };
    if n != taille {
        return Err(Error::other("Identité du processus indisponible"));
    }
    // SAFETY: proc_pidinfo vient de remplir la structure.
    let b = unsafe { buf.assume_init() };
    if b.pbi_pid != pid as u32 || b.pbi_start_tvusec >= 1_000_000 {
        return Err(Error::other("Identité du processus indisponible"));
    }
    Ok(b.pbi_start_tvsec * 1_000_000 + b.pbi_start_tvusec)
}

pub(super) fn renommer(source: &Path, cible: &Path) -> Resultat<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let de = CString::new(source.as_os_str().as_bytes())?;
    let vers = CString::new(cible.as_os_str().as_bytes())?;
    // SAFETY: chemins terminés par NUL, possédés jusqu'au retour de renamex_np.
    if unsafe { libc::renamex_np(de.as_ptr(), vers.as_ptr(), libc::RENAME_EXCL) } != 0 {
        return Err(Error::last_os_error());
    }
    Ok(())
}
