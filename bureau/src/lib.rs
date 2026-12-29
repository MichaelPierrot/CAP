//! Protocole fermé commun aux fenêtres. Aucun chemin n’est reçu du document.
#![forbid(unsafe_code)]
use cap_coeur::{empreinte, observations::sha, sauvegarde};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub id: u32,
    pub args: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Canal {
    Lecture,
    Bibliotheque,
    Suivi,
    Commande,
    Arret,
    Secours,
}
impl Canal {
    pub fn delai(self) -> Duration {
        Duration::from_secs(if self == Self::Secours { 60 } else { 12 })
    }
}
/// Le pont n’émet que des trames courtes. Pour les rejets décodables,
/// communiquer l’identifiant sans interpréter les arguments.
pub fn decoder(s: &str) -> Result<Message, Option<u32>> {
    #[derive(Deserialize)]
    struct Entete {
        id: u32,
    }
    if s.len() <= 32768
        && let Ok(m) = serde_json::from_str::<Message>(s)
        && (s.len() <= 1024
            || matches!(decomposer(&m.args).as_slice(),["suivi","enregistrer",f] if f.len()<=24576))
    {
        return if m.id > 0 { Ok(m) } else { Err(Some(0)) };
    }
    if s.len() > 4096 {
        return Err(None);
    }
    Err(serde_json::from_str::<Entete>(s).ok().map(|m| m.id))
}
pub use cap_coeur::numero;
pub fn decomposer(a: &[String]) -> Vec<&str> {
    a.iter().map(String::as_str).collect()
}
/// Mode explicite sans pilote, préférences, kit ou sélection d'un autre chemin.
pub fn bibliotheque_seule(args: &[std::ffi::OsString]) -> std::io::Result<Option<PathBuf>> {
    if !args.iter().any(|s| s == "--bibliotheque") {
        return Ok(None);
    }
    if let [option, p] = args
        && option == "--bibliotheque"
        && Path::new(p).is_absolute()
    {
        cap_bibliotheque::catalogue::verifier_emplacement(Path::new(p)).map_err(|_| {
            std::io::Error::other("Bibliothèque privée et repères concordants requis")
        })?;
        return Ok(Some(PathBuf::from(p)));
    }
    Err(std::io::Error::other(
        "Chemin absolu unique attendu pour --bibliotheque",
    ))
}
/// Base privée figée. L'empreinte attendue est fournie séparément par le lanceur.
pub fn echanges_seuls(
    args: &[std::ffi::OsString],
) -> std::io::Result<Option<cap_bibliotheque::echanges::Lecteur>> {
    if !args.iter().any(|a| a == "--echanges") {
        return Ok(None);
    }
    if let [option, p, sha] = args
        && option == "--echanges"
        && let Some(h) = sha.to_str()
        && let Ok(v) = cap_bibliotheque::echanges::Lecteur::nouveau(Path::new(p), h)
    {
        return Ok(Some(v));
    }
    Err(std::io::Error::other(
        "Instantané privé ou empreinte non conforme",
    ))
}
pub fn canal_fenetre(a: &[&str], archive: bool, seule: bool) -> Option<Canal> {
    if seule {
        return canal(a, false).filter(|c| *c == Canal::Bibliotheque);
    }
    canal(a, archive)
}
pub fn canal(a: &[&str], archive: bool) -> Option<Canal> {
    if !archive
        && (matches!(
            a,
            ["suivi", "liste" | "sauvegarder"] | ["suivi", "enregistrer", _]
        ) || matches!(a,["suivi","restaurer",h] if cap_coeur::observations::sha(h)))
    {
        return Some(Canal::Suivi);
    }
    if a.len() > 7
        || a.iter()
            .any(|s| s.len() > 96 || s.chars().any(char::is_control))
    {
        return None;
    }
    match a {
        ["v1", "lire"] => Some(Canal::Lecture),
        ["bibliotheque", "liste"] if !archive => Some(Canal::Bibliotheque),
        ["bibliotheque", "chercher", q] if !archive && !q.trim().is_empty() => {
            Some(Canal::Bibliotheque)
        }
        ["bibliotheque", "fiche", id]
            if !archive && cap_bibliotheque::catalogue::identifiant(id) =>
        {
            Some(Canal::Bibliotheque)
        }
        ["v1", "arreter", "demo", "1"] if !archive => Some(Canal::Arret),
        ["v1", "pause" | "reprendre", "demo", "1", r, t, session @ ..]
            if !archive
                && numero(r)
                && numero(t)
                && (session.is_empty()
                    || matches!(session,[id] if id.len()==24&&id.bytes().all(|c|c.is_ascii_hexdigit()))) =>
        {
            Some(Canal::Commande)
        }
        ["secours", "kit" | "choisir"] => Some(Canal::Secours),
        ["secours", "tester", h] if sha(h) => Some(Canal::Secours),
        ["secours", "restaurer", h] if !archive && sha(h) => Some(Canal::Secours),
        _ => None,
    }
}

/// Un délai ne vaut jamais confirmation. Seuls la lecture et l’arrêt idempotent
/// peuvent être redemandés explicitement pendant la fin de leur groupe privé.
#[derive(Default)]
pub struct EnCours(HashMap<Canal, (u32, Option<Instant>)>);
impl EnCours {
    pub fn occupe(&self, c: Canal) -> bool {
        self.0.contains_key(&c)
    }
    pub fn lancer(&mut self, c: Canal, id: u32, maintenant: Instant) -> bool {
        if self.occupe(c) || self.0.values().any(|(i, _)| *i == id) {
            return false;
        }
        self.0.insert(c, (id, Some(maintenant + c.delai())));
        true
    }
    pub fn prochain(&self) -> Option<Instant> {
        self.0.values().filter_map(|x| x.1).min()
    }
    pub fn expirer(&mut self, maintenant: Instant) -> Vec<u32> {
        let ids = self
            .0
            .values_mut()
            .filter_map(|(id, d)| {
                if d.is_some_and(|t| maintenant >= t) {
                    *d = None;
                    Some(*id)
                } else {
                    None
                }
            })
            .collect();
        self.0.retain(|c, (_, d)| {
            d.is_some() || !matches!(c, Canal::Arret | Canal::Lecture | Canal::Bibliotheque)
        });
        ids
    }
    pub fn dialogue_permis(&self) -> bool {
        self.0.is_empty()
    }
    pub fn finir(&mut self, c: Canal, id: u32) -> bool {
        if self.0.get(&c).is_none_or(|x| x.0 != id) {
            return false;
        }
        self.0.remove(&c).is_some_and(|x| x.1.is_some())
    }
}

pub fn fichier(p: &Path) -> Option<String> {
    let nom = p.file_name()?.to_str()?;
    if !p.is_absolute()
        || !p.extension()?.eq_ignore_ascii_case("cap")
        || nom
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'))
    {
        return None;
    }
    let m = p.symlink_metadata().ok()?;
    if !m.file_type().is_file() || m.len() > sauvegarde::MAX {
        return None;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return None;
        }
    }
    Some(nom.to_string())
}

// Le type et la taille sont contrôlés sur le fichier réellement ouvert.
fn ouvrir_ordinaire(p: &Path, limite: u64) -> Option<(fs::File, usize)> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use rustix::fs::OFlags;
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits() as i32);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let f = options.open(p).ok()?;
    let m = f.metadata().ok()?;
    if !m.file_type().is_file() || m.len() > limite {
        return None;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return None;
        }
    }
    Some((f, m.len() as usize))
}

pub fn lire_copie(p: &Path, h: &str) -> Option<Value> {
    if !sha(h) {
        return None;
    }
    fichier(p)?;
    let (f, taille) = ouvrir_ordinaire(p, sauvegarde::MAX)?;
    let mut octets = Vec::with_capacity(taille);
    f.take(sauvegarde::MAX + 1).read_to_end(&mut octets).ok()?;
    let lecture = sauvegarde::consulter(&octets, h).ok()?;
    let mut v = if let Some(vue) = lecture.vue {
        serde_json::to_value(vue).ok()?
    } else {
        json!({"protocole":1,"vueIndisponible":true})
    };
    v["bilan"] = json!(lecture.bilan);
    v["operations"] = json!(lecture.observations);
    v["continuite"] = json!(false);
    v["capture"] = json!(lecture.capture);
    v["suivi"] = json!("Copie historique");
    Some(v)
}

/// Préférence locale sans effet sur la mission, ses droits ou ses preuves.
pub struct Dernier(PathBuf);
impl Dernier {
    pub fn local() -> Option<Self> {
        let racine = directories::BaseDirs::new()?.cache_dir().join("Cap-Demo");
        Some(Self(racine))
    }
    pub fn lire(&self) -> Option<String> {
        self.preference("dernier.json").filter(|s| cle_valide(s))
    }
    pub fn sombre(&self) -> bool {
        self.preference("apparence").as_deref() == Some("sombre")
    }
    pub fn apparence(&self, valeur: &str) -> std::io::Result<()> {
        if !matches!(valeur, "clair" | "sombre") {
            return Err(std::io::Error::other("Apparence invalide"));
        }
        self.ecrire("apparence", valeur)
    }
    fn preference(&self, nom: &str) -> Option<String> {
        let chemin = self.0.join(nom);
        if !self.0.symlink_metadata().ok()?.is_dir() {
            return None;
        }
        let mut s = String::new();
        ouvrir_ordinaire(&chemin, 160)?
            .0
            .take(161)
            .read_to_string(&mut s)
            .ok()?;
        Some(s)
    }
    pub fn retenir(&self, cle: &str) -> std::io::Result<()> {
        if !cle_valide(cle) {
            return Err(std::io::Error::other("Identité invalide"));
        }
        self.ecrire("dernier.json", cle)
    }
    fn ecrire(&self, nom: &str, cle: &str) -> std::io::Result<()> {
        let mut options = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            options.mode(0o700);
        }
        options.recursive(true).create(&self.0)?;
        if !self.0.symlink_metadata()?.is_dir() {
            return Err(std::io::Error::other("Cache indisponible"));
        }
        let dst = self.0.join(nom);
        let tmp = self.0.join(format!(
            ".{}-{}",
            std::process::id(),
            &empreinte(cle.as_bytes())[..16]
        ));
        let mut o = fs::OpenOptions::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        let mut f = o.create_new(true).write(true).open(&tmp)?;
        let resultat = (|| {
            f.write_all(cle.as_bytes())?;
            drop(f);
            fs::rename(&tmp, dst)
        })();
        if resultat.is_err() {
            let _ = fs::remove_file(tmp);
        }
        resultat
    }
}
pub fn consulter_bibliotheque(d: &Path, a: &[&str]) -> Option<String> {
    use cap_bibliotheque::catalogue::{Lecture, consulter};
    let lecture = match a {
        ["bibliotheque", "liste"] => Lecture::Liste,
        ["bibliotheque", "chercher", q] => Lecture::Chercher(q),
        ["bibliotheque", "fiche", id] => Lecture::Fiche(id),
        _ => return None,
    };
    if matches!(lecture, Lecture::Liste)
        && matches!(d.symlink_metadata(),Err(e) if e.kind()==std::io::ErrorKind::NotFound)
    {
        return Some(json!({"absente":true}).to_string());
    }
    Some(consulter(d, lecture).ok()?.to_string())
}

pub fn cle_valide(cle: &str) -> bool {
    if let Some(id) = cle
        .strip_prefix("fiche/")
        .or_else(|| cle.strip_prefix("suivi/"))
    {
        return cap_bibliotheque::catalogue::identifiant(id);
    }
    cle.split_once(':').is_some_and(|(m, g)| {
        !m.is_empty()
            && m.len() <= 96
            && !matches!(m, "." | "..")
            && m.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            && numero(g)
    })
}

/// Le code 2 indique une publication incertaine ou un effet acquis
/// supplanté ou non confirmé. Le relais rend le bilan d’arrêt avec le code 0.
pub fn statut_accepte(code: Option<i32>, secours: bool, v: &Value) -> bool {
    if !v.is_object() {
        return false;
    }
    match code {
        Some(0) => true,
        Some(2) if secours => v["publie"] == true,
        Some(2) => {
            v["effetAcquis"]["supplante"] == true
                || v["effetAcquis"]["confirmationManquante"] == true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retour_incertain_conserve_le_diagnostic() {
        for champ in ["supplante", "confirmationManquante"] {
            let v = json!({"effetAcquis":{champ:true}});
            assert!(statut_accepte(Some(2), false, &v));
            assert!(!statut_accepte(Some(2), true, &v));
            assert!(!statut_accepte(None, false, &v));
        }
        assert!(statut_accepte(Some(2), true, &json!({"publie":true})));
        assert!(!statut_accepte(Some(2), false, &json!({})));
    }
    #[test]
    fn aucun_ordre_depuis_une_copie() {
        for msg in [
            &["v1", "arreter", "demo", "1"][..],
            &["v1", "pause", "demo", "1", "3", "100"],
            &["v1", "reprendre", "demo", "1", "3", "100"],
            &["secours", "restaurer", &"a".repeat(64)],
        ] {
            assert!(canal(msg, true).is_none());
            assert!(canal(msg, false).is_some());
        }
        assert_eq!(canal(&["v1", "lire"], true), Some(Canal::Lecture));
    }
    #[test]
    fn bibliotheque_isolee() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().canonicalize().unwrap();
        assert!(
            bibliotheque_seule(&["--bibliotheque".into(), dir.clone().into_os_string()]).is_err()
        );
        let d = dir.join("catalogue");
        cap_bibliotheque::catalogue::initialiser(&d).unwrap();
        let p = d.as_os_str().to_owned();
        assert_eq!(
            bibliotheque_seule(&["--bibliotheque".into(), p.clone()]).unwrap(),
            Some(d)
        );
        assert!(bibliotheque_seule(&["--bibliotheque".into(), "relatif".into()]).is_err());
        assert!(bibliotheque_seule(&["--lecture".into(), "--bibliotheque".into(), p]).is_err());
        assert_eq!(
            canal_fenetre(&["bibliotheque", "liste"], true, true),
            Some(Canal::Bibliotheque)
        );
        for a in [
            &["v1", "lire"][..],
            &["v1", "arreter", "demo", "1"],
            &["secours", "kit"],
            &["accueil", "retenir", "demo:1"],
        ] {
            assert_eq!(canal_fenetre(a, true, true), None);
        }
    }
    #[test]
    fn lecture_des_fiches_sans_chemins_ni_commandes() {
        let id = "11111111-2222-4333-8444-555555555555";
        for args in [
            &["bibliotheque", "liste"][..],
            &["bibliotheque", "chercher", "mer"],
            &["bibliotheque", "fiche", id],
        ] {
            assert_eq!(canal(args, false), Some(Canal::Bibliotheque));
            assert_eq!(canal(args, true), None);
        }
        for args in [
            &["bibliotheque", "admettre", id][..],
            &["bibliotheque", "fiche", "../x"],
            &["bibliotheque", "liste", id],
        ] {
            assert_eq!(canal(args, false), None);
        }
        assert!(cle_valide(&format!("fiche/{id}")));
        let t = tempfile::tempdir().unwrap();
        let d = t.path().canonicalize().unwrap().join("b");
        let a = &["bibliotheque", "liste"];
        assert!(consulter_bibliotheque(&d, a).unwrap().contains("absente"));
        assert!(!d.exists());
        cap_bibliotheque::catalogue::initialiser(&d).unwrap();
        assert!(consulter_bibliotheque(&d, a).unwrap().contains("fiches"));
        assert!(consulter_bibliotheque(&d, &["bibliotheque", "retirer", id]).is_none());
    }
    #[test]
    fn protocole_ferme() {
        for msg in [
            &["v1", "arreter", "autre", "1"][..],
            &["v1", "arreter", "demo", "2"],
            &["v1", "pause", "demo", "1", "-3", "100"],
            &[
                "v1",
                "reprendre",
                "demo",
                "1",
                "3",
                "100",
                "secret-invalide",
            ],
            &["secours", "choisir", "f.cap"],
            &["secours", "tester", "xyz"],
            &["v1", "admettre"],
        ] {
            assert!(canal(msg, false).is_none());
        }
        assert!(serde_json::from_str::<Message>(r#"{"id":1,"args":[],"path":"x"}"#).is_err());
    }
    #[test]
    fn expiration_bibliotheque() {
        let mut t = EnCours::default();
        let c = Canal::Bibliotheque;
        let n = Instant::now();
        assert!(t.lancer(c, 1, n));
        assert_eq!(t.expirer(n + c.delai()), vec![1]);
        assert!(t.lancer(c, 2, n + c.delai()));
        assert!(!t.finir(c, 1));
        assert!(t.finir(c, 2));
    }
    #[test]
    fn expiration_sans_rejeu_et_arret_independant() {
        let mut t = EnCours::default();
        let n = Instant::now();
        assert!(t.lancer(Canal::Commande, 1, n));
        assert!(t.lancer(Canal::Secours, 2, n));
        assert!(!t.lancer(Canal::Commande, 3, n));
        assert!(t.expirer(n + Duration::from_secs(11)).is_empty());
        assert_eq!(t.expirer(n + Duration::from_secs(12)), vec![1]);
        assert!(!t.lancer(Canal::Commande, 3, n));
        assert!(t.lancer(Canal::Arret, 4, n));
        assert!(t.finir(Canal::Arret, 4));
        assert!(!t.finir(Canal::Commande, 1));
        assert!(!t.finir(Canal::Commande, 1));
        assert!(t.lancer(Canal::Commande, 5, n));
        assert!(!t.finir(Canal::Commande, 1));
        assert!(t.finir(Canal::Commande, 5));
        assert_eq!(t.expirer(n + Duration::from_secs(60)), vec![2]);
        assert!(t.prochain().is_none());
        assert!(!t.lancer(Canal::Secours, 6, n));
        assert!(!t.finir(Canal::Secours, 2));
        assert!(t.lancer(Canal::Secours, 6, n));
        assert!(t.finir(Canal::Secours, 6));
    }
    #[test]
    fn preference_sans_chemin_et_reouverture() {
        let d = tempfile::tempdir().unwrap();
        let index = Dernier(d.path().join("cache"));
        assert_eq!(index.lire(), None);
        for x in [
            "../:1",
            "..:2",
            "a:b:1",
            "a:0",
            "a:9007199254740992",
            "a/b:1",
        ] {
            assert!(index.retenir(x).is_err());
        }
        index.retenir("demo:1").unwrap();
        index.retenir("atlas:2").unwrap();
        assert_eq!(index.lire().as_deref(), Some("atlas:2"));
    }
    #[test]
    #[cfg(unix)]
    fn preference_remplacee_par_un_lien() {
        let d = tempfile::tempdir().unwrap();
        let cache = Dernier(d.path().join("cache"));
        cache.retenir("demo:1").unwrap();
        let choix = cache.0.join("dernier.json");
        let autre = d.path().join("autre");
        fs::rename(&choix, &autre).unwrap();
        std::os::unix::fs::symlink(&autre, &choix).unwrap();
        assert!(ouvrir_ordinaire(&choix, 160).is_none());
        assert!(cache.lire().is_none());
        cache.retenir("atlas:2").unwrap();
        assert_eq!(fs::read_to_string(&autre).unwrap(), "demo:1");
    }
    #[test]
    fn selection_sans_lien_ni_repertoire() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("Dossier.CAP");
        fs::write(&p, b"vide").unwrap();
        assert_eq!(fichier(&p).as_deref(), Some("Dossier.CAP"));
        assert!(lire_copie(&p, &empreinte(b"vide")).is_none());
        assert!(fichier(Path::new("relatif.cap")).is_none());
        #[cfg(unix)]
        {
            let lien = d.path().join("lien.cap");
            std::os::unix::fs::symlink(&p, &lien).unwrap();
            assert!(fichier(&lien).is_none());
        }
        fs::remove_file(&p).unwrap();
        fs::create_dir(&p).unwrap();
        assert!(fichier(&p).is_none());
    }
}

#[cfg(test)]
mod delais {
    use super::*;
    #[test]
    fn suivi_reserve_au_paquet_et_preferences_separees() {
        let d = tempfile::tempdir().unwrap();
        let cache = Dernier(d.path().join("local"));
        assert!(!cache.sombre());
        cache.retenir("demo:1").unwrap();
        cache.apparence("sombre").unwrap();
        assert!(Dernier(cache.0.clone()).sombre());
        assert_eq!(cache.lire().as_deref(), Some("demo:1"));
        assert!(cache.apparence("auto").is_err());
        cache.apparence("clair").unwrap();
        assert!(!cache.sombre());
        let h = "a".repeat(64);
        assert!(canal(&["suivi", "restaurer", "../"], false).is_none());
        for a in [
            &["suivi", "liste"][..],
            &["suivi", "enregistrer", "{}"],
            &["suivi", "sauvegarder"],
            &["suivi", "restaurer", &h],
        ] {
            assert_eq!(canal_fenetre(a, false, false), Some(Canal::Suivi));
            for (archive, seule) in [(true, false), (true, true), (false, true)] {
                assert!(canal_fenetre(a, archive, seule).is_none());
            }
        }
        let t = json!({"id":8,"args":["suivi","enregistrer","x".repeat(9000)]}).to_string();
        assert!(decoder(&t).is_ok());
        assert!(decoder(&t.replace("suivi", "v1")).is_err());
    }
    #[test]
    fn trames_refusees_et_identifiant() {
        let s = format!(r#"{{"id":17,"args":["{}"]}}"#, "x".repeat(1025));
        assert!(matches!(decoder(&s), Err(Some(17))));
        assert!(matches!(decoder(r#"{"id":0,"args":[]}"#), Err(Some(0))));
        assert!(matches!(decoder(r#"{"id":1,"args":42}"#), Err(Some(1))));
        assert!(matches!(decoder("{"), Err(None)));
        assert!(matches!(decoder(&" ".repeat(4097)), Err(None)));
        assert!(decoder(r#"{"id":1,"args":["v1","lire"]}"#).is_ok());
    }
    #[test]
    fn dialogue_exclu_pendant_lecture() {
        let mut t = EnCours::default();
        assert!(t.lancer(Canal::Lecture, 1, Instant::now()));
        assert!(!t.dialogue_permis());
        assert!(t.finir(Canal::Lecture, 1));
        assert!(t.dialogue_permis());
    }
    #[test]
    fn arret_mu_et_nouvel_ordre_manuel() {
        let n = Instant::now();
        let mut t = EnCours::default();
        assert!(t.lancer(Canal::Arret, 1, n));
        assert_eq!(t.expirer(n + Canal::Arret.delai()), vec![1]);
        assert!(t.lancer(Canal::Arret, 2, n + Canal::Arret.delai()));
        assert!(!t.finir(Canal::Arret, 1));
        assert!(t.finir(Canal::Arret, 2));
    }
}
