//! Récupération vers un dossier neuf et rapprochement local sans exécution de mission.
use cap::{
    Erreur, Resultat, habilitation, operations, registre as journal, secours,
    sql::{self, Acces},
    systeme::*,
};
use std::{env, path::Path, process::ExitCode};
fn executer() -> Resultat<()> {
    isoler()?;
    if !cfg!(any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(any(target_os = "linux", windows), target_arch = "x86_64")
    )) {
        return Err("Architecture non prise en charge".into());
    }
    let args: Vec<_> = env::args().skip(1).collect();
    let dir = dossier()?;
    let mots: Vec<_> = args.iter().map(String::as_str).collect();
    let resultat = match mots.as_slice() {
        ["v1", "registre"] => serde_json::to_value(journal::lire_index(&dir)?)?,
        ["v1", "enregistrer", f, h] => {
            serde_json::to_value(journal::ajouter(&dir, &lire(Path::new(f))?, h)?)?
        }
        ["v1", "demande"] => serde_json::to_value(habilitation::demander(&dir)?)?,
        ["v1", "autoriser", f, h] => {
            habilitation::autoriser(&dir, &lire(Path::new(f))?, h)?;
            serde_json::to_value(operations::lire_bilan(&dir))?
        }
        ["v1", "bilan"] => serde_json::to_value(operations::lire_bilan(&dir))?,
        ["v1", "exporter", sortie] => {
            let h = secours::exporter(&dir, Path::new(sortie))?;
            serde_json::json!({"sha256":h,"version":env!("CARGO_PKG_VERSION")})
        }
        ["v1", "tester", f, h] => {
            secours::tester(dir.parent().ok_or("Parent absent")?, Path::new(f), h)?
        }
        ["v1", "restaurer", fichier, h] => {
            let parent = dir.parent().ok_or("Parent absent")?;
            serde_json::to_value(secours::restaurer(parent, Path::new(fichier), h)?)?
        }
        ["v1", "rapprocher", attestation, h] => {
            prive(&dir)?;
            let mut db = sql::ouvrir(&dir.join("missions.sqlite"), Acces::Lecture)?;
            let tx = db.transaction()?;
            let b = operations::rapprocher(&tx, &dir, &lire(Path::new(attestation))?, h)?;
            tx.commit()?;
            serde_json::to_value(b)?
        }
        _ => return Err("Commande de secours inconnue. Consulter SECOURS.md.".into()),
    };
    println!("{resultat}");
    Ok(())
}
fn main() -> ExitCode {
    terminer(executer())
}
fn terminer(resultat: Resultat<()>) -> ExitCode {
    match resultat {
        Err(ref e @ Erreur::PublicationIncertaine(ref constat)) => {
            eprintln!("{e}");
            println!("{constat}");
            ExitCode::from(2)
        }
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[test]
fn code_distinct_apres_publication() {
    assert_eq!(
        terminer(Err(Erreur::PublicationIncertaine(
            serde_json::json!({"publie":true})
        ))),
        ExitCode::from(2)
    );
    assert_eq!(terminer(Err(Erreur::Conflit)), ExitCode::FAILURE);
}
