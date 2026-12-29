//! Essai jetable. Seul l'exécutable de ce banc est relancé.
//! Les témoins utilisent un sous-dossier privé du répertoire temporaire.
use super::*;
use rusqlite::OpenFlags;
use std::{
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use tempfile::{Builder, TempDir};
#[path = "effet.rs"]
mod effet;

const BASE: &str = "passation.sqlite";
const DELAI: Duration = Duration::from_secs(8);
const ROLES: [&str; 12] = [
    "avant",
    "apres",
    "ancien",
    "rejeu1",
    "rejeu2",
    "lire-avant",
    "lire-apres",
    "normal-effet",
    "avant-effet",
    "apres-effet",
    "pendant-effet",
    "reprendre-effet",
];

fn verifier(ok: bool, erreur: &'static str) -> Resultat<()> {
    if ok { Ok(()) } else { Err(erreur.into()) }
}
fn dossier() -> Resultat<TempDir> {
    let mut b = Builder::new();
    b.prefix("cap-passation-").rand_bytes(18);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        b.permissions(fs::Permissions::from_mode(0o700));
    }
    Ok(b.tempdir_in(env::temp_dir().canonicalize()?)?)
}
fn ouvrir(dir: &Path) -> Resultat<Connection> {
    let p = dir.join(BASE);
    verifier(p.symlink_metadata()?.is_file(), "Base temporaire attendue")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        verifier(
            dir.metadata()?.mode() & 0o077 == 0 && p.symlink_metadata()?.nlink() == 1,
            "Répertoire partagé ou fichier lié",
        )?;
    }
    let c = Connection::open_with_flags(
        &p,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    c.busy_timeout(Duration::from_secs(3))?;
    c.execute_batch(
        "PRAGMA trusted_schema=OFF; PRAGMA synchronous=FULL; PRAGMA temp_store=MEMORY;",
    )?;
    Ok(c)
}
fn creer(dir: &Path) -> Resultat<Connection> {
    fs::File::create_new(dir.join(BASE))?;
    let c = ouvrir(dir)?;
    let journal: String = c.query_row("PRAGMA journal_mode=DELETE", [], |r| r.get(0))?;
    verifier(journal == "delete", "Journal indisponible")?;
    creer_tables(&c)?;
    // Compter les insertions, y compris si un remplacement masquait un doublon.
    c.execute_batch(
        "CREATE TABLE admissions(total INTEGER NOT NULL,dossier TEXT NOT NULL) STRICT;
        CREATE TRIGGER compter AFTER INSERT ON demandes BEGIN
            UPDATE admissions SET total=total+1;
        END;",
    )?;
    c.execute("INSERT INTO admissions VALUES (0,?)", [nom_essai(dir)?])?;
    Ok(c)
}
fn nom_essai(dir: &Path) -> Resultat<&str> {
    dir.file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Nom de l’essai invalide".into())
}
fn controler(c: &Connection, n: u32) -> Resultat<()> {
    let etat: String = c.query_row("PRAGMA integrity_check(1)", [], |r| r.get(0))?;
    let lignes: u32 = c.query_row("SELECT count(*) FROM demandes", [], |r| r.get(0))?;
    let admissions: u32 = c.query_row("SELECT total FROM admissions", [], |r| r.get(0))?;
    verifier(
        etat == "ok" && lignes == n && admissions == n,
        "Intégrité ou nombre d'opérations incorrect",
    )
}
fn signal(dir: &Path, nom: &str) -> Resultat<()> {
    fs::File::create_new(dir.join(nom))?;
    Ok(())
}
fn attendre(mut condition: impl FnMut() -> Resultat<bool>) -> Resultat<()> {
    let debut = Instant::now();
    while !condition()? {
        verifier(debut.elapsed() < DELAI, "Délai du banc dépassé")?;
        thread::sleep(Duration::from_millis(10))
    }
    Ok(())
}

// Les deux points de coupure utilisent la même écriture que retenir.
// La seconde interruption survient après validation, avant lecture du reçu.
fn temoin(role: &str, nom: &str) -> Resultat<()> {
    let dir = env::current_dir()?.canonicalize()?;
    verifier(
        ROLES.contains(&role)
            && nom.starts_with("cap-passation-")
            && dir.file_name() == Some(nom.as_ref())
            && dir.parent() == Some(env::temp_dir().canonicalize()?.as_path()),
        "Témoin hors de l'essai",
    )?;
    let mut c = ouvrir(&dir)?;
    let admis: u32 = c.query_row(
        "SELECT total FROM admissions WHERE dossier=?",
        [nom_essai(&dir)?],
        |r| r.get(0),
    )?;
    verifier(admis <= 1 && generation(&c)? == 1, "Essai hors périmètre")?;
    controler(&c, admis)?;
    let pause = demande(Acte::Pause, 1);
    match role {
        "normal-effet" | "avant-effet" | "pendant-effet" | "apres-effet" | "reprendre-effet" => {
            effet::temoin(&mut c, &dir, role)
        }
        "lire-avant" | "lire-apres" => {
            let attendu = if role == "lire-avant" {
                None
            } else {
                Some(Etat::Enregistree)
            };
            verifier(
                admis == u32::from(attendu.is_some()) && lire(&c, &pause)? == attendu,
                "Mauvaise reprise après interruption",
            )
        }
        "avant" | "apres" => {
            let t = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
            inscrire(&t, &pause)?;
            if role == "avant" {
                t.cache_flush()?;
                signal(&dir, role)?;
                thread::sleep(DELAI + DELAI);
                drop(t);
            } else {
                t.commit()?;
                signal(&dir, role)?;
                thread::sleep(DELAI + DELAI);
            }
            Err("Interruption attendue".into())
        }
        "ancien" => {
            verifier(
                lire(&c, &pause)? == Some(Etat::Attente),
                "Mauvais état initial",
            )?;
            signal(&dir, role)?;
            attendre(|| Ok(dir.join("suite").try_exists()?))?;
            let mut nouvelle = pause.clone();
            nouvelle.id.operation = "pause-tardive".into();
            verifier(
                matches!(
                    retenir(&mut c, &nouvelle),
                    Err(cap_coeur::Erreur::Refus("Ancien relais"))
                ),
                "Écriture tardive acceptée",
            )?;
            let result = constater(&mut c, &pause, "A", pause_verifiee(&pause)?);
            verifier(
                matches!(result, Err(cap_coeur::Erreur::Refus("Retour isolé"))),
                "Ancien relais encore actif",
            )?;
            verifier(
                generation(&c)? == 2 && lire(&c, &pause)? == Some(Etat::Incertaine),
                "Effet tardif mal isolé",
            )
        }
        "rejeu1" | "rejeu2" => {
            signal(&dir, role)?;
            attendre(|| Ok(dir.join("reprendre").try_exists()?))?;
            verifier(
                retenir(&mut c, &pause)? == Etat::Enregistree,
                "Rejeu incohérent",
            )
        }
        _ => Err("Rôle inconnu".into()),
    }
}

// Garder la référence de l'enfant créé ici pour l'arrêter et attendre sa fin
// même en cas d'erreur, avant que le répertoire temporaire ne disparaisse.
struct Temoin {
    processus: Child,
    pret: PathBuf,
}
impl Temoin {
    fn lancer(dir: &Path, role: &str) -> Resultat<Self> {
        let nom = dir.file_name().ok_or("Dossier d'essai absent")?;
        let processus = Command::new(env::current_exe()?)
            .current_dir(dir)
            .arg("--temoin")
            .arg(role)
            .arg(nom)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()?;
        let mut t = Self {
            processus,
            pret: dir.join(role),
        };
        if matches!(
            role,
            "lire-avant" | "lire-apres" | "normal-effet" | "reprendre-effet"
        ) {
            return Ok(t);
        }
        attendre(|| {
            verifier(
                t.processus.try_wait()?.is_none(),
                "Témoin arrêté prématurément",
            )?;
            Ok(t.pret.try_exists()?)
        })?;
        Ok(t)
    }
    fn interrompre(mut self) -> Resultat<()> {
        verifier(self.processus.try_wait()?.is_none(), "Témoin déjà terminé")?;
        self.processus.kill()?;
        let etat = self.processus.wait()?;
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            verifier(
                etat.signal() == Some(9),
                "Interruption forcée non confirmée",
            )?;
        }
        verifier(!etat.success(), "Interruption absente")
    }
    fn terminer(mut self) -> Resultat<()> {
        attendre(|| Ok(self.processus.try_wait()?.is_some()))?;
        verifier(self.processus.wait()?.success(), "Échec du témoin")
    }
}
impl Drop for Temoin {
    fn drop(&mut self) {
        if let Ok(None) = self.processus.try_wait() {
            let _ = self.processus.kill();
            let _ = self.processus.wait();
        }
    }
}

fn concurrence(dir: &Path) -> Resultat<()> {
    let a = Temoin::lancer(dir, "rejeu1")?;
    let b = Temoin::lancer(dir, "rejeu2")?;
    signal(dir, "reprendre")?;
    a.terminer()?;
    b.terminer()?;
    let c = ouvrir(dir)?;
    controler(&c, 1)?;
    verifier(
        lire(&c, &demande(Acte::Pause, 1))? == Some(Etat::Enregistree),
        "Mauvaise demande enregistrée",
    )
}
fn scenario() -> Resultat<()> {
    {
        let vide = dossier()?;
        drop(creer(vide.path())?);
        concurrence(vide.path())?;
        vide.close()?;
        println!("Premier dépôt concurrent · deux processus, une seule insertion");
    }
    let rep = dossier()?;
    let dir = rep.path();
    drop(creer(dir)?);
    let pause = demande(Acte::Pause, 1);
    let avant = Temoin::lancer(dir, "avant")?;
    verifier(
        dir.join("passation.sqlite-journal").metadata()?.len() > 0,
        "Journal vide avant coupure",
    )?;
    avant.interrompre()?;
    Temoin::lancer(dir, "lire-avant")?.terminer()?;
    println!("Avant validation · interruption confirmée, aucune demande conservée");
    Temoin::lancer(dir, "apres")?.interrompre()?;
    Temoin::lancer(dir, "lire-apres")?.terminer()?;
    println!("Après validation · reçu perdu, une demande retrouvée par un nouveau processus");
    concurrence(dir)?;
    let mut c = ouvrir(dir)?;
    controler(&c, 1)?;
    let mut autre = pause.clone();
    autre.id.tentative = "T2".into();
    verifier(
        matches!(
            retenir(&mut c, &autre),
            Err(cap_coeur::Erreur::Refus(
                "Opération déjà liée à une autre demande"
            ))
        ),
        "Tentative concurrente acceptée",
    )?;
    verifier(
        constater(&mut c, &pause, "A", Constat::Accuse)? == Etat::Attente,
        "Accusé pris pour un effet",
    )?;
    println!("Deux rejeux · une seule demande, tentative contradictoire refusée");
    let ancien = Temoin::lancer(dir, "ancien")?;
    passer_relais(&mut c, 1)?;
    let stop = demande(Acte::Arret, 2);
    retenir(&mut c, &stop)?;
    signal(dir, "suite")?;
    ancien.terminer()?;
    controler(&c, 2)?;
    verifier(
        lire(&c, &pause)? == Some(Etat::Incertaine),
        "Réponse tardive admise",
    )?;
    verifier(
        constater(&mut c, &stop, "A", Constat::Accuse)? == Etat::Attente,
        "Arrêt confondu avec son accusé",
    )?;
    let mut pieces = preuves(&stop)?;
    pieces[4] = None;
    verifier(
        constater(&mut c, &stop, "A", Constat::Fin(pieces))? == Etat::Incertaine,
        "Preuve partielle acceptée",
    )?;
    drop(c);
    let mut c = ouvrir(dir)?;
    verifier(
        generation(&c)? == 2 && lire(&c, &stop)? == Some(Etat::Incertaine),
        "Incertitude perdue à la réouverture",
    )?;
    println!(
        "Passation · ancienne écriture et reçu tardif refusés, arrêt incertain après réouverture"
    );
    verifier(
        constater(&mut c, &stop, "A", Constat::Fin(preuves(&stop)?))? == Etat::ArretConfirme,
        "Preuve complète non reconnue",
    )?;
    drop(c);
    let c = ouvrir(dir)?;
    controler(&c, 2)?;
    verifier(
        lire(&c, &stop)? == Some(Etat::ArretConfirme)
            && lire(&c, &pause)? == Some(Etat::Incertaine),
        "États finaux incohérents",
    )?;
    drop(c);
    rep.close()?;
    println!("Fin de l’essai · arrêt confirmé sur cinq constats fictifs, dossier temporaire fermé");
    Ok(())
}
pub(super) fn lancer(args: &[OsString]) -> Resultat<()> {
    match args {
        [a] if a == "--disque" => scenario(),
        [a] if a == "--effet" => effet::scenario(),
        [a, r, n] if a == "--temoin" => temoin(
            r.to_str().ok_or("Rôle invalide")?,
            n.to_str().ok_or("Nom invalide")?,
        ),
        _ => Err("Options de l’essai local : --disque ou --effet".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aucun_ecrasement_ni_creation_implicite() -> Resultat<()> {
        let d = dossier()?;
        let p = d.path().join(BASE);
        assert!(ouvrir(d.path()).is_err());
        assert!(!p.try_exists()?);
        fs::write(&p, b"preuve de conservation")?;
        assert!(creer(d.path()).is_err());
        assert_eq!(fs::read(&p)?, b"preuve de conservation");
        Ok(())
    }
    #[test]
    fn doublon_verifie_memes_cible_et_generation() -> Resultat<()> {
        for modification in [
            "UPDATE demandes SET cible='B'",
            "UPDATE demandes SET generation=2",
            "UPDATE demandes SET relais=2",
            "UPDATE demandes SET arret=1",
            "UPDATE demandes SET etat='Arrêt confirmé'",
        ] {
            let d = dossier()?;
            let mut c = creer(d.path())?;
            let pause = demande(Acte::Pause, 1);
            retenir(&mut c, &pause)?;
            c.execute(modification, [])?;
            assert!(retenir(&mut c, &pause).is_err());
            assert!(constater(&mut c, &pause, "A", Constat::Accuse).is_err());
            controler(&c, 1)?;
        }
        Ok(())
    }
    #[test]
    fn transfert_atomique_repris_une_seule_fois() -> Resultat<()> {
        let dir = dossier()?;
        let mut a = creer(dir.path())?;
        let mut b = ouvrir(dir.path())?;
        let d = demande(Acte::Pause, 1);
        retenir(&mut a, &d)?;
        passer_relais(&mut b, 1)?;
        assert!(passer_relais(&mut a, 1).is_err());
        assert_eq!(generation(&a)?, 2);
        let mut autre = d.clone();
        autre.id.operation = "pause-2".into();
        assert!(retenir(&mut a, &autre).is_err());
        controler(&a, 1)?;
        assert_eq!(lire(&b, &d)?, Some(Etat::Incertaine));
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn refus_des_liens() -> Resultat<()> {
        let original = dossier()?;
        let essai = dossier()?;
        drop(creer(original.path())?);
        let source = original.path().join(BASE);
        let p = essai.path().join(BASE);
        let avant = fs::read(&source)?;
        std::os::unix::fs::symlink(&source, &p)?;
        assert!(ouvrir(essai.path()).is_err());
        let autre = dossier()?;
        fs::hard_link(&source, autre.path().join(BASE))?;
        assert!(ouvrir(autre.path()).is_err());
        assert_eq!(avant, fs::read(&source)?);
        Ok(())
    }
}
