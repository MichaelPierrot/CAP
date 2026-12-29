//! Programme hors paquet. Les copies d'échanges ne sont jamais incorporées au code.
use cap_bibliotheque::echanges::{
    Lecteur, actualiser, admettre, documenter, empreintes, prolonger,
};
use std::{env, fs, path::Path};
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let a = args.iter().map(String::as_str).collect::<Vec<_>>();
    let (base, ordre) = a.split_first().ok_or("Base absente")?;
    let path = Path::new(base);
    let relire = |nom: &str, max: u64| -> std::io::Result<Vec<u8>> {
        use std::io::Read;
        let (f, _) = cap_systeme::ouvrir_fichier(Path::new(nom))?;
        let mut b = Vec::new();
        f.take(max + 1).read_to_end(&mut b)?;
        Ok(b)
    };
    match ordre {
        ["empreintes", sha] => println!("{}", empreintes(&relire(base, 32 * 1024 * 1024)?, sha)?),
        ["actualiser", source, reference, lot, inv, sha] => println!(
            "{}",
            actualiser(
                Path::new(source),
                reference,
                path,
                // Le tiret permet les retraits sans disposer du lot de texte.
                &if *lot == "-" {
                    Vec::new()
                } else {
                    relire(lot, 32 * 1024 * 1024)?
                },
                &relire(inv, 1024 * 1024)?,
                sha
            )?
        ),
        ["admettre", lot, sha] | ["prolonger" | "documenter", _, _, lot, sha]
            if path.is_absolute() && fs::symlink_metadata(lot)?.is_file() =>
        {
            use std::io::Read;
            let mut data = Vec::new();
            fs::File::open(lot)?
                .take(32 * 1024 * 1024 + 1)
                .read_to_end(&mut data)?;
            let fait = if let ["documenter", source, reference, _, _] = ordre {
                documenter(Path::new(source), reference, path, &data, sha)?
            } else if let ["prolonger", source, reference, _, _] = ordre {
                prolonger(Path::new(source), reference, path, &data, sha)?
            } else {
                admettre(path, &data, sha)?
            };
            println!("{fait}")
        }
        [sha, "verifier"] => {
            println!(
                "{}",
                cap_bibliotheque::echanges::verifier_conservation(path, sha)?
            );
        }
        [sha, "serie"] => {
            let lecteur = Lecteur::nouveau(path, sha)?;
            use std::io::{BufRead, Read};
            let mut flux = std::io::stdin().lock();
            loop {
                let mut ligne = String::new();
                let n = flux.by_ref().take(8193).read_line(&mut ligne)?;
                if n == 0 {
                    break;
                }
                if n > 8192 {
                    return Err("Ligne trop longue".into());
                }
                let demande: Vec<String> = serde_json::from_str(&ligne)?;
                let args: Vec<_> = demande.iter().map(String::as_str).collect();
                println!("{}", lecteur.lire(&args)?);
            }
        }
        [sha, "echanges", ..] => println!("{}", Lecteur::nouveau(path, sha)?.lire(&ordre[1..])?),
        _ => return Err("Requête inattendue".into()),
    }
    Ok(())
}
