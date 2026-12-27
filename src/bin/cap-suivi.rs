//! Surveillance bornée, en lecture seule, du lot documentaire durant la revue.
//! Pas de boucle de calcul ni de relance. La moindre modification clôt ce suivi.
use cap::{
    Resultat, empreinte,
    sql::{self, Acces},
    systeme::*,
};
use std::{env, thread, time::Duration};
fn main() -> Resultat<()> {
    isoler()?;
    let args: Vec<_> = env::args().skip(1).collect();
    let ["v1", "demo", "1", h, t] = args.iter().map(String::as_str).collect::<Vec<_>>()[..] else {
        return Err("Version, mission, génération, empreinte et émission requises".into());
    };
    let emission: u64 = t.parse().map_err(|_| "Heure invalide")?;
    let debut = maintenant();
    let debut_continu = continu();
    if emission > debut || debut - emission > 20 {
        return Err("Demande périmée".into());
    }
    let dir = dossier()?;
    prive(&dir)?;
    let stop = || {
        restaure(&dir)
            || bloque(&dir)
            || interdit(&dir.join("arret-suivi-g1"))
            || interdit(&registre(&dir).join("arret-suivi-g1"))
            || interdit(&registre(&dir).join("historique"))
    };
    if stop() {
        return Err("Génération fermée".into());
    }
    let db = sql::ouvrir(&dir.join("missions.sqlite"), Acces::Lecture)?;
    let version = || db.pragma_query_value(None, "data_version", |r| r.get::<_, i64>(0));
    let initiale = version()?;
    let texte:String=db.query_one("SELECT contenu FROM pieces JOIN recu ON pieces.empreinte=recu.empreinte
        JOIN mission ON mission.version=recu.obtenue
        WHERE id='demo' AND etat='consultation' AND generation=1 AND nom='rapport.md' AND recu.empreinte=?1",[h],|r|r.get(0))?;
    if empreinte(texte.as_bytes()) != h || stop() {
        return Err("Contrôle impossible".into());
    }
    let pid = std::process::id();
    let creation = suivi::naissance(pid as i32)?;
    inscrire(
        &dir.join("suivi-g1"),
        &format!(
            "{pid} cap-suivi demo g1 début={debut} échéance={} UTC, SHA-256={h} naissance-us={creation}\n",
            emission + 180
        ),
    )?;
    println!("Surveillance du rapport vérifié · PID {pid} · échéance autonome 180 s");
    let motif = loop {
        if stop() {
            break "interdiction reçue";
        }
        let n = maintenant();
        if n < debut
            || n >= emission + 180
            || continu().saturating_sub(debut_continu) >= 180_000_000_000
        {
            break "limite autonome atteinte ou horloge incohérente";
        }
        if version()? != initiale {
            break "base modifiée, nouvelle revue nécessaire";
        }
        thread::sleep(Duration::from_millis(100));
    };
    println!(
        "{motif} · {} UTC · durée {} ms",
        maintenant(),
        continu().saturating_sub(debut_continu) / 1_000_000
    );
    let enregistrement = suivi::Suivi::ouvrir(&dir)?;
    if enregistrement.creation != Some(creation) || enregistrement.pid != pid as i32 {
        return Err("Identité du suivi modifiée".into());
    }
    inscrire(&dir.join("sortie-suivi-g1"), &enregistrement.sortie())?;
    Ok(())
}
