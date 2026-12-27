//! Superviseur à sens unique. Ne démarre rien, ne consulte jamais SQLite
//! et n'envoie aucun signal à un PID fourni par un fichier.
use cap_systeme::*;
use std::{env, path::Path, thread, time::Duration};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Aucun accès au dossier avant le confinement. Le relais distingue cet
    // échec d’un arrêt inscrit dont le contrôle n’a pas pu aboutir.
    if let Err(e) = isoler() {
        eprintln!("{e}");
        std::process::exit(ISOLEMENT_REFUSE);
    }
    let a: Vec<_> = env::args().skip(1).collect();
    arreter(
        &dossier()?,
        &a.iter().map(String::as_str).collect::<Vec<_>>(),
    )
}

fn arreter(dir: &Path, args: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
    prive(dir)?;
    let cible = match args {
        ["v1", "demo", "1"] => "arret-g1",
        ["v1", "suivi", "1"] => "arret-suivi-g1",
        _ => return Err("Préciser v1 demo 1 ou v1 suivi 1".into()),
    };
    let texte = format!("{cible} {} +00:00 (secondes Unix)\n", maintenant());
    // Même en cas de perte du registre, tenter le frein du dossier lui-même.
    let registre = registre(dir);
    let externe = if interdit(&registre) {
        Some(prive(&registre).and_then(|_| inscrire_une_fois(&registre.join(cible), &texte)))
    } else {
        None
    };
    let retenu = externe
        .as_ref()
        .and_then(|r| r.as_deref().ok())
        .filter(|s| suivi::date_ordre(cible, s).is_ok())
        .unwrap_or(&texte);
    let local = inscrire_une_fois(&dir.join(cible), retenu)?;
    let ordre = suivi::date_ordre(cible, &local)?;
    eprintln!("Interdiction locale enregistrée · {cible}");
    if let Some(resultat) = externe {
        suivi::date_ordre(cible, &resultat?)?;
    }
    if restaure(dir) {
        eprintln!(
            "Copie restaurée. L’ancien suivi est historique, aucune nouvelle cessation attestée."
        );
        return Ok(());
    }
    if !interdit(&dir.join("suivi-g1")) {
        if interdit(&dir.join("fin-suivi-g1")) {
            return Err("Constat sans inscription".into());
        }
        eprintln!("Aucun suivi enregistré. Cessation non attestée.");
        return Ok(());
    }
    let activite = suivi::Suivi::ouvrir(dir)?;
    let fin = dir.join("fin-suivi-g1");
    let start = continu();
    loop {
        if interdit(&fin) {
            let (_, ancien, preuve) = activite.verifier(dir)?;
            if ancien {
                if !suivi::historique_concordant(dir) {
                    return Err("Trace historique discordante".into());
                }
                eprintln!("Constat historique uniquement. Aucune nouvelle attestation.");
            } else {
                eprint!("{preuve}");
            }
            return Ok(());
        }
        let creation = activite
            .creation
            .ok_or("Ancienne inscription sans preuve concordante")?;
        if absent(activite.pid) {
            if !activite.confirme_sortie(dir) {
                return Err("Sortie coopérative non vérifiée".into());
            }
            inscrire_une_fois(&fin, &activite.constat(maintenant(), cible, ordre))?;
            activite.verifier(dir)?;
            return Ok(());
        }
        if let Ok(t) = suivi::naissance(activite.pid)
            && t != creation
        {
            return Err("PID réutilisé. Cessation non vérifiable".into());
        }
        if continu().saturating_sub(start) > 4_000_000_000 {
            return Err("Ordre inscrit. Cessation du suivi non vérifiable.".into());
        }
        thread::sleep(Duration::from_millis(40));
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn arret_sans_base_et_sans_reactivation() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(arreter(dir, &["v1", "demo", "2"]).is_err());
        assert!(!bloque(dir));
        arreter(dir, &["v1", "suivi", "1"]).unwrap();
        assert!(interdit(&dir.join("arret-suivi-g1")));
        assert!(!bloque(dir));
        arreter(dir, &["v1", "demo", "1"]).unwrap();
        let premier = lire(&dir.join("arret-g1")).unwrap();
        arreter(dir, &["v1", "demo", "1"]).unwrap();
        assert!(bloque(dir));
        assert_eq!(lire(&dir.join("arret-g1")).unwrap(), premier);
        assert!(!dir.join("missions.sqlite").exists());
        assert!(!dir.join("fin-suivi-g1").exists());
    }
}

#[cfg(all(test, unix))]
mod interruptions {
    use super::*;
    use std::{fs, os::unix::fs::DirBuilderExt, process::Command, sync::Barrier};
    fn cible() -> (tempfile::TempDir, std::path::PathBuf) {
        let t = tempfile::tempdir().unwrap();
        let d = t.path().join("demo");
        for p in [&d, &registre(&d)] {
            fs::DirBuilder::new().mode(0o700).create(p).unwrap();
        }
        (t, d)
    }
    fn inscription(dir: &Path, pid: i32, creation: u64) -> String {
        let d = maintenant();
        let texte = format!(
            "{pid} cap-suivi demo g1 début={d} échéance={} UTC, SHA-256={} naissance-us={creation}\n",
            d + 180,
            "a".repeat(64)
        );
        inscrire(&dir.join("suivi-g1"), &texte).unwrap();
        texte
    }
    const STOP: [&str; 3] = ["v1", "demo", "1"];
    #[test]
    fn deux_arrets_et_restauration_sans_marqueur_local() {
        let (_t, d) = cible();
        let b = Barrier::new(2);
        let essai = || {
            b.wait();
            arreter(&d, &STOP).is_ok()
        };
        thread::scope(|s| {
            let autre = s.spawn(essai);
            assert!(essai());
            assert!(autre.join().unwrap());
        });
        assert!(interdiction_verifiee(&d));
        fs::remove_file(d.join("arret-g1")).unwrap();
        assert!(bloque(&d));
    }
    #[test]
    fn preuve_vide_ou_sans_inscription_refusee() {
        for avec in [false, true] {
            let (_t, d) = cible();
            if avec {
                inscription(&d, std::process::id() as i32, 1);
            }
            inscrire(&d.join("fin-suivi-g1"), "").unwrap();
            assert!(arreter(&d, &STOP).is_err());
            assert!(bloque(&d));
        }
    }
    #[test]
    fn pid_reutilise_ne_prouve_rien() {
        let (_t, d) = cible();
        let pid = std::process::id() as i32;
        inscription(&d, pid, suivi::naissance(pid).unwrap() - 1);
        assert!(
            arreter(&d, &STOP)
                .unwrap_err()
                .to_string()
                .contains("PID réutilisé")
        );
        assert!(!d.join("fin-suivi-g1").exists());
    }
    #[test]
    fn processus_encore_vivant_interdit_sans_constat() {
        let (_t, d) = cible();
        let pid = std::process::id() as i32;
        inscription(&d, pid, suivi::naissance(pid).unwrap());
        assert!(
            arreter(&d, &STOP)
                .unwrap_err()
                .to_string()
                .contains("Cessation")
        );
        assert!(interdiction_verifiee(&d));
        assert!(!d.join("fin-suivi-g1").exists());
    }
    #[test]
    fn sortie_liee_au_processus_et_ordre() {
        let (_t, d) = cible();
        let mut enfant = Command::new("/bin/sleep").arg("0.3").spawn().unwrap();
        let pid = enfant.id() as i32;
        let s = inscription(&d, pid, suivi::naissance(pid).unwrap());
        enfant.wait().unwrap();
        assert!(arreter(&d, &STOP).is_err());
        inscrire(&d.join("sortie-suivi-g1"), &format!("sortie {s}")).unwrap();
        arreter(&d, &STOP).unwrap();
        arreter(&d, &STOP).unwrap();
        let a = suivi::Suivi::ouvrir(&d).unwrap();
        assert!(!a.verifier(&d).unwrap().1);
        fs::write(d.join("arret-g1"), "arret-g1 1 +00:00 (secondes Unix)\n").unwrap();
        assert!(a.verifier(&d).is_err());
        assert!(bloque(&d));
    }
}
