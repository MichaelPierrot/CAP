//! Lecture d'une copie sur l'entrée standard. Aucun droit ni chemin utilisateur.
//! N'afficher que les éléments de rapprochement, jamais les pièces.
use cap_coeur::{
    Resultat,
    sauvegarde::{MAX, consulter},
};
use std::io::{self, Read};

fn main() -> Resultat<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [reference] = args.as_slice() else {
        return Err("SHA-256 indépendant requis".into());
    };
    let mut copie = Vec::new();
    io::stdin().lock().take(MAX + 1).read_to_end(&mut copie)?;
    let lecture = consulter(&copie, reference)?;
    println!(
        "{}",
        serde_json::json!({
            "capture":lecture.capture, "bilan":lecture.bilan, "document":lecture.vue.is_some(),
            "observations":lecture.observations.observations, "sqlite":rusqlite::version()
        })
    );
    Ok(())
}
