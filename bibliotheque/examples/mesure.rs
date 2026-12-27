//! Mesure locale sur des données synthétiques, sans accès aux missions de CAP.
use cap_bibliotheque::{Fiche, recherche::Recherche};
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fiches: Vec<_> = (1..=10_000)
        .map(|n| {
            Fiche::nouvelle(
                format!("Étude {n}"),
                format!(
                    "Énergie secteur{} {n} {}",
                    n % 100,
                    match n {
                        123 => "cœur œuvre océan",
                        124 => "cote côte côté",
                        _ => "vent courant",
                    }
                ),
            )
        })
        .collect();
    let debut = Instant::now();
    let mut index = Recherche::nouvelle()?;
    index.appliquer(&fiches, &[])?;
    println!("Indexation des 10 000 fiches en {:?}", debut.elapsed());
    assert_eq!(index.chercher("coeur ocean")?, [fiches[122].id]);
    for q in ["secteur23", "energie"] {
        assert_eq!(index.chercher(q)?.len(), 20);
        let mut temps = Vec::with_capacity(120);
        for _ in 0..120 {
            let debut = Instant::now();
            let ids = index.chercher(q)?;
            temps.push(debut.elapsed());
            assert_eq!(ids.len(), 20);
        }
        temps.sort_unstable();
        println!("{q} · 120 recherches à chaud · p95 {:?}", temps[113]);
    }
    let debut = Instant::now();
    index.appliquer(&[], &[fiches[122].id])?;
    println!("Retrait d'une fiche en {:?}", debut.elapsed());
    assert!(index.chercher("coeur")?.is_empty());
    Ok(())
}
