//! Auxiliaires Windows pour un lanceur AppContainer sans capacité réseau.
//! Jamais de repli sur le compte non confiné.
use super::*;
use std::os::windows::{
    ffi::OsStrExt,
    fs::{MetadataExt, OpenOptionsExt},
    io::{AsRawHandle, FromRawHandle, OwnedHandle},
};
use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::*,
    Security::{
        Authorization::*,
        Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom},
        *,
    },
    Storage::FileSystem::*,
    System::Threading::*,
};

fn chemin(p: &Path) -> Resultat<Vec<u16>> {
    let mut v: Vec<_> = p.as_os_str().encode_wide().collect();
    if v.contains(&0) {
        return Err(Error::other("Chemin invalide"));
    }
    v.push(0);
    Ok(v)
}
fn verifier(ok: i32) -> Resultat<()> {
    if ok == 0 {
        Err(Error::last_os_error())
    } else {
        Ok(())
    }
}
struct Local(HLOCAL);
impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: tampon détenu, alloué par les fonctions de conversion Win32.
        unsafe {
            LocalFree(self.0);
        }
    }
}
fn chaine(ptr: *mut u16) -> Resultat<String> {
    if ptr.is_null() {
        return Err(Error::other("Descripteur absent"));
    }
    let _local = Local(ptr.cast());
    // SAFETY: seules les chaînes UTF-16 terminées de Win32 arrivent ici.
    unsafe {
        let mut n = 0;
        while *ptr.add(n) != 0 {
            n += 1;
        }
        String::from_utf16(std::slice::from_raw_parts(ptr, n)).map_err(Error::other)
    }
}
fn jeton() -> Resultat<OwnedHandle> {
    let mut p = null_mut();
    // SAFETY: acquisition et transfert unique du handle de consultation.
    unsafe {
        verifier(OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut p))?;
        Ok(OwnedHandle::from_raw_handle(p))
    }
}
fn information(h: &OwnedHandle, classe: TOKEN_INFORMATION_CLASS) -> Resultat<Box<[usize]>> {
    let mut n = 0;
    // SAFETY: demande de taille suivie d’une allocation alignée sur un pointeur.
    unsafe {
        GetTokenInformation(h.as_raw_handle(), classe, null_mut(), 0, &mut n);
        if !(4..=65536).contains(&n) {
            return Err(Error::other("Jeton non vérifiable"));
        }
        let mut buf = vec![0usize; (n as usize).div_ceil(size_of::<usize>())].into_boxed_slice();
        verifier(GetTokenInformation(
            h.as_raw_handle(),
            classe,
            buf.as_mut_ptr().cast(),
            n,
            &mut n,
        ))?;
        Ok(buf)
    }
}
pub fn isoler() -> Resultat<()> {
    let h = jeton()?;
    let conteneur = information(&h, TokenIsAppContainer)?;
    let capacites = information(&h, TokenCapabilities)?;
    // Les deux structures débutent par un entier DWORD en ordre little-endian.
    super::exiger_confinement(conteneur[0] as u32, capacites[0] as u32)
}
fn sid(s: PSID) -> Resultat<String> {
    if s.is_null() {
        return Err(Error::other("Identité absente"));
    }
    let mut ptr = null_mut();
    // SAFETY: identifiant issu du jeton toujours détenu par l’appelant.
    verifier(unsafe { ConvertSidToStringSidW(s, &mut ptr) })?;
    chaine(ptr)
}
fn droits() -> Resultat<String> {
    let h = jeton()?;
    let user = information(&h, TokenUser)?;
    let conteneur = information(&h, TokenAppContainerSid)?;
    // SAFETY: les tampons restent vivants pendant la conversion des SID.
    let (u, c) = unsafe {
        (
            sid((*user.as_ptr().cast::<TOKEN_USER>()).User.Sid)?,
            sid((*conteneur.as_ptr().cast::<TOKEN_APPCONTAINER_INFORMATION>()).TokenAppContainer)?,
        )
    };
    Ok(format!("O:{u}D:P(A;OICI;FA;;;{u})(A;OICI;FA;;;{c})"))
}
pub fn creer_prive(dir: &Path) -> Resultat<()> {
    let p = chemin(dir)?;
    let s = chemin(Path::new(&droits()?))?;
    let mut sd = null_mut();
    // SAFETY: le descripteur reste valide jusqu’à la création du dossier.
    unsafe {
        verifier(ConvertStringSecurityDescriptorToSecurityDescriptorW(
            s.as_ptr(),
            SDDL_REVISION_1,
            &mut sd,
            null_mut(),
        ))?;
        let _local = Local(sd);
        let sa = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as _,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        };
        verifier(CreateDirectoryW(p.as_ptr(), &sa))?;
    }
    prive(dir)
}
pub fn prive(dir: &Path) -> Resultat<()> {
    let m = dir.symlink_metadata()?;
    if !m.is_dir() || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(Error::other("Répertoire direct requis"));
    }
    let p = chemin(dir)?;
    let flags = OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION;
    let mut sd = null_mut();
    let mut ptr = null_mut();
    // SAFETY: nom nul-terminé, sorties écrites par l’API, libération unique.
    let acl = unsafe {
        let code = GetNamedSecurityInfoW(
            p.as_ptr(),
            SE_FILE_OBJECT,
            flags,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            &mut sd,
        );
        if code != ERROR_SUCCESS {
            return Err(Error::from_raw_os_error(code as _));
        }
        let _local = Local(sd);
        verifier(ConvertSecurityDescriptorToStringSecurityDescriptorW(
            sd,
            SDDL_REVISION_1,
            flags,
            &mut ptr,
            null_mut(),
        ))?;
        chaine(ptr)?
    };
    if acl != droits()? {
        return Err(Error::other("Droits privés non confirmés"));
    }
    Ok(())
}
pub fn dossier() -> Resultat<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| Error::other("Dossier local absent"))?;
    Ok(base.join("Cap/demo"))
}
pub fn ouvrir_fichier(p: &Path) -> Resultat<(File, u64)> {
    let f = File::options()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(p)?;
    let m = f.metadata()?;
    if !m.is_file() || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(Error::other("Lien ou fichier spécial refusé"));
    }
    Ok((f, m.len()))
}
pub fn creer_fichier(p: &Path) -> Resultat<File> {
    File::options()
        .write(true)
        .create_new(true)
        .custom_flags(FILE_FLAG_WRITE_THROUGH)
        .open(p)
}
pub fn synchroniser(dir: &Path) -> Resultat<()> {
    // Windows ne fournit pas le fsync POSIX du répertoire. Les fichiers sont
    // vidés avant publication et la publication finale force WRITE_THROUGH.
    let m = dir.symlink_metadata()?;
    if !m.is_dir() || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(Error::other("Parent invalide"));
    }
    Ok(())
}
pub(super) fn renommer(a: &Path, b: &Path) -> Resultat<()> {
    let (a, b) = (chemin(a)?, chemin(b)?);
    // SAFETY: chemins détenus. Aucun remplacement ni copie entre volumes.
    verifier(unsafe { MoveFileExW(a.as_ptr(), b.as_ptr(), MOVEFILE_WRITE_THROUGH) })
}
pub fn aleatoire(buf: &mut [u8]) -> Resultat<()> {
    let n = buf.len().try_into().map_err(Error::other)?;
    // SAFETY: le générateur système remplit uniquement les n octets fournis.
    if unsafe {
        BCryptGenRandom(
            null_mut(),
            buf.as_mut_ptr(),
            n,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    } != 0
    {
        return Err(Error::other("Générateur système indisponible"));
    }
    Ok(())
}
pub fn continu() -> u64 {
    static ORIGINE: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    ORIGINE
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_nanos() as u64
}
fn processus(pid: i32) -> Resultat<OwnedHandle> {
    if pid <= 1 {
        return Err(Error::other("PID invalide"));
    }
    // SAFETY: ouverture sans héritage et fermeture par OwnedHandle.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid as u32);
        if handle.is_null() {
            return Err(Error::last_os_error());
        }
        Ok(OwnedHandle::from_raw_handle(handle))
    }
}
pub fn absent(pid: i32) -> bool {
    processus(pid).is_err_and(|e| e.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32))
}
pub fn naissance(pid: i32) -> Resultat<u64> {
    let p = processus(pid)?;
    let (mut t, mut e, mut k, mut u) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: quatre sorties disjointes et handle vivant.
    verifier(unsafe { GetProcessTimes(p.as_raw_handle(), &mut t, &mut e, &mut k, &mut u) })?;
    super::date_windows(t.dwHighDateTime, t.dwLowDateTime)
}
pub fn remplacer(mut cmd: std::process::Command) -> Resultat<()> {
    std::process::exit(cmd.status()?.code().unwrap_or(1))
}
