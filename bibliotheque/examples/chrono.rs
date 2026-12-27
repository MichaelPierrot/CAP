//! Mesures locales sans imprimer les textes ni les identifiants.
use cap_bibliotheque::echanges::{Lecteur, reviser};
use cap_coeur::empreinte;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{fs, path::Path, time::Instant};
type R<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
fn main() -> R<()> {
    let a = std::env::args().collect::<Vec<_>>();
    let db = Path::new(&a[1]);
    let (fil, noeud, mot): (String, String, String) =
        serde_json::from_reader(std::io::stdin().lock())?;
    let t = Instant::now();
    let lecteur = Lecteur::nouveau(db, &a[2])?;
    lecteur.lire(&["echanges", "domaines"])?;
    let demarrage = t.elapsed().as_micros() as u64;
    let mut mesures = Vec::new();
    for req in [
        vec!["echanges", "liste", "", "le", "0"],
        vec!["echanges", "liste", "", "energie", "0"],
        vec!["echanges", "liste", "", &mot, "0"],
        vec!["echanges", "lire", &fil, &noeud, &mot],
    ] {
        let mut serie = vec![];
        for _ in 0..40 {
            let t = Instant::now();
            let sortie = lecteur.lire(&req)?.to_string();
            serie.push(t.elapsed().as_micros() as u64);
            assert!(!sortie.is_empty());
        }
        serie.sort_unstable();
        mesures.push(serie[37]);
    }
    let tmp = tempfile::tempdir()?;
    let copie = tmp.path().join("copie.sqlite");
    fs::copy(db, &copie)?;
    let mut c = Connection::open(copie)?;
    let mut delais = vec![];
    let (uid, original): (String, String) =
        c.query_row("SELECT id,donnees FROM noeud WHERE id=?", [noeud], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
    let val: Value = serde_json::from_str(&original)?;
    let texte = val["parties"][0].as_str().ok_or("Texte absent")?;
    for i in 0..40 {
        let ancien: String =
            c.query_row("SELECT donnees FROM noeud WHERE id=?", [&uid], |r| r.get(0))?;
        let h = empreinte(ancien.as_bytes());
        let nouvelle = format!("{texte} balisechrono{i}");
        let t = Instant::now();
        reviser(&mut c, &uid, &h, &nouvelle)?;
        delais.push(t.elapsed().as_micros() as u64);
        let hits: i64 = c.query_row(
            "SELECT count(*) FROM mots WHERE mots MATCH ?",
            [format!("balisechrono{i}")],
            |r| r.get(0),
        )?;
        assert_eq!(hits, 1);
    }
    delais.sort_unstable();
    println!(
        "{}",
        json!({"ouverture":demarrage,"p95_us":mesures,"revision_p95_us":delais[37],"octets_message":texte.len()})
    );
    Ok(())
}
