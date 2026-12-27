//! Linux x64. Le confinement s’applique uniquement à cet auxiliaire.
use super::*;
use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;

pub fn dossier() -> Resultat<PathBuf> {
    let racine = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            std::env::home_dir()
                .filter(|p| p.is_absolute())
                .map(|p| p.join(".local/share"))
        })
        .ok_or_else(|| Error::other("Espace privé introuvable"))?;
    Ok(racine.join("Cap/demo"))
}

pub fn isoler() -> Resultat<()> {
    // Filtre seccomp x86_64. Refuser les autres ABI. Aucun des auxiliaires
    // n’a besoin de créer un socket ou une file d’E/S asynchrones.
    if !cfg!(target_arch = "x86_64") {
        return Err(Error::other("Architecture non qualifiée"));
    }
    let charger = |offset| libc::sock_filter {
        code: 0x20,
        jt: 0,
        jf: 0,
        k: offset,
    };
    let egal = |n, jt, jf| libc::sock_filter {
        code: 0x15,
        jt,
        jf,
        k: n,
    };
    let retour = |k| libc::sock_filter {
        code: 0x06,
        jt: 0,
        jf: 0,
        k,
    };
    let refus = retour(libc::SECCOMP_RET_ERRNO | libc::EPERM as u32);
    let mut regles = [
        charger(4),
        egal(0xc000003e, 1, 0),
        refus,
        charger(0),
        libc::sock_filter {
            code: 0x35,
            jt: 0,
            jf: 1,
            k: 0x40000000,
        },
        refus,
        egal(libc::SYS_socket as u32, 0, 1),
        refus,
        egal(libc::SYS_connect as u32, 0, 1),
        refus,
        egal(libc::SYS_bind as u32, 0, 1),
        refus,
        egal(libc::SYS_io_uring_setup as u32, 0, 1),
        refus,
        retour(libc::SECCOMP_RET_ALLOW),
    ];
    let filtre = libc::sock_fprog {
        len: regles.len() as _,
        filter: regles.as_mut_ptr(),
    };
    // SAFETY: lancement mono-fil, le noyau copie le tableau durant prctl.
    unsafe {
        libc::umask(0o077);
        if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0
            || libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &filtre) != 0
        {
            return Err(Error::last_os_error());
        }
    }
    Ok(())
}
pub fn continu() -> u64 {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: tampon valide, une horloge indisponible interdit la poursuite.
    assert_eq!(
        unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) },
        0
    );
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}
pub fn absent(pid: i32) -> bool {
    // SAFETY: le signal zéro ne modifie aucun processus.
    pid > 1
        && unsafe { libc::kill(pid, 0) } == -1
        && Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}
pub fn naissance(pid: i32) -> Resultat<u64> {
    if pid <= 1 {
        return Err(Error::other("PID invalide"));
    }
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat"))?;
    let horloge = std::fs::read_to_string("/proc/stat")?;
    // SAFETY: sysconf ne prend pas de pointeur.
    super::debut_linux(
        &stat,
        &horloge,
        unsafe { libc::sysconf(libc::_SC_CLK_TCK) },
        pid,
    )
}
pub(super) fn renommer(source: &Path, cible: &Path) -> Resultat<()> {
    let de = CString::new(source.as_os_str().as_bytes())?;
    let vers = CString::new(cible.as_os_str().as_bytes())?;
    // SAFETY: deux chemins valides conservés pendant tout l'appel.
    if unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            de.as_ptr(),
            libc::AT_FDCWD,
            vers.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    } != 0
    {
        return Err(Error::last_os_error());
    }
    Ok(())
}
