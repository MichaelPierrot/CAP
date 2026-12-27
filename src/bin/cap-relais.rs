//! Contrat fermé. Aucun chemin, texte libre ou ordre d'admission depuis le WebView.
use cap::systeme::{auxiliaire, remplacer};
use std::{env, process::Command};
fn main() -> Result<(), String> {
    let a: Vec<_> = env::args().skip(1).collect();
    let mut exe = env::current_exe().map_err(|e| e.to_string())?;
    exe.pop();
    let mut pilote = Command::new(auxiliaire(&exe, "cap-pilote"));
    match a.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["v1", "lire"] => {
            pilote.args(&a);
        }
        ["v1", "pause" | "reprendre", "demo", "1", r, t, session @ ..]
            if (session.is_empty()
                || matches!(session,[id] if id.len()==24&&id.bytes().all(|c|c.is_ascii_hexdigit())))
                && cap::numero(r)
                && cap::numero(t) =>
        {
            pilote.args(&a[..6]).arg("bureau").args(session);
        }
        ["v1", "arreter", "demo", "1"] => {
            let resultat = Command::new(auxiliaire(&exe, "cap-arret"))
                .args(["v1", "demo", "1"])
                .status();
            // Toujours tenter une lecture, sans subordonner le retour d'arrêt à SQLite.
            let mut vue = pilote
                .args(["v1", "lire"])
                .output()
                .ok()
                .filter(|s| s.status.success())
                .and_then(|s| serde_json::from_slice::<serde_json::Value>(&s.stdout).ok())
                .filter(|v| v.is_object())
                .unwrap_or_else(|| serde_json::json!({"protocole":1,"vueIndisponible":true}));
            let interdit =
                cap::systeme::dossier().is_ok_and(|dir| cap::systeme::interdiction_verifiee(&dir));
            let refus = resultat
                .as_ref()
                .is_ok_and(|s| s.code() == Some(cap::systeme::ISOLEMENT_REFUSE));
            vue["arret"] = serde_json::json!({"transmis":resultat.is_ok() && !refus,"interdit":interdit,
                "controle":resultat.is_ok_and(|s|s.success())});
            if refus {
                vue["arret"]["isolementRefuse"] = true.into();
            }
            println!("{vue}");
            return Ok(());
        }
        _ => return Err("Message non admis".into()),
    }
    remplacer(pilote).map_err(|e| e.to_string())
}
