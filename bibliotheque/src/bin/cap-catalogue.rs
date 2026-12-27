//! Administration explicite d'une bibliothèque privée. Jamais appelée par la fenêtre.
#![forbid(unsafe_code)]
use cap_bibliotheque::catalogue::{Lecture, admettre, consulter, initialiser};
use std::path::Path;
fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (racine, suite) = args.split_first().ok_or("Dossier requis")?;
    let d = Path::new(racine);
    let mut complet = true;
    let resultat =
        match suite {
            [op] if op == "init" => {
                initialiser(d)?;
                consulter(d, Lecture::Liste)?
            }
            [op] if op == "liste" => consulter(d, Lecture::Liste)?,
            [op, f] if op == "admettre" => {
                let r = admettre(d, Path::new(f))?;
                complet = ["conflits", "exclus", "anciens"]
                    .iter()
                    .all(|k| r[k].as_array().is_some_and(Vec::is_empty));
                r
            }
            [op, f] if op == "verifier" => {
                let r = consulter(d, Lecture::Verifier(Path::new(f)))?;
                complet = r["resultat"]["horsInventaire"] == 0
                    && r["resultat"]["ecarts"]
                        .as_array()
                        .is_some_and(Vec::is_empty);
                r
            }
            [op, q] if op == "chercher" => {
                consulter(d, Lecture::Chercher(q.to_str().ok_or("UTF-8 attendu")?))?
            }
            [op, id] if op == "fiche" => {
                consulter(d, Lecture::Fiche(id.to_str().ok_or("UUID attendu")?))?
            }
            _ => return Err(
                "init | liste | admettre LOT | verifier INVENTAIRE | chercher MOTS | fiche UUID"
                    .into(),
            ),
        };
    println!("{resultat}");
    Ok(complet)
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(true) => std::process::ExitCode::SUCCESS,
        Ok(false) => std::process::ExitCode::from(2),
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
