#![deny(unsafe_code)]
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use cap_bureau::{Canal, Dernier, EnCours, Message, decomposer, fichier, lire_copie};
use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Instant,
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::WindowBuilder,
};
use wry::{NewWindowResponse, WebView, WebViewBuilder};

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
#[path = "../../mac/menu.rs"]
mod menu;
#[cfg(unix)]
mod surveillance;

// Le lecteur autonome reste en consultation quel que soit le nom du dossier.
const PAQUET: bool = cfg!(all(
    feature = "hote-mac",
    target_os = "macos",
    target_arch = "aarch64"
));

enum Signal {
    Rejet(u32),
    Appel(Message),
    Fin(u32, Canal, Option<String>),
}
struct Session {
    base: PathBuf,
    archive: bool,
    seule: Option<PathBuf>,
    echanges: Option<cap_bibliotheque::echanges::Lecteur>,
    copie: Option<String>,
    choix: Option<PathBuf>,
    preuve: Option<String>,
    actifs: EnCours,
    dernier: Option<Dernier>,
}
fn retour(web: &WebView, id: u32, succes: bool, texte: Option<String>) {
    // La réponse de données est une chaîne JSON, jamais du code à interpréter.
    let reponse = serde_json::to_string(&(id, succes, texte)).expect("réponse sérialisable");
    let _ = web.evaluate_script(&format!("window.capRetour(...{reponse})"));
}
fn dialogue<T>(web: &WebView, id: u32, action: impl FnOnce() -> T) -> T {
    let _ = web.evaluate_script(&format!("window.capDialogue({id},true)"));
    let resultat = action();
    let _ = web.evaluate_script(&format!("window.capDialogue({id},false)"));
    resultat
}
fn executer(
    base: &Path,
    choix: Option<PathBuf>,
    args: Vec<String>,
    archive: bool,
) -> Option<String> {
    let secours = args[0] == "secours";
    if archive {
        if !secours || args[1] != "tester" {
            return None;
        }
        return Some(lire_copie(choix.as_deref()?, &args[2])?.to_string());
    }
    if args[0] == "bibliotheque" {
        let d = directories::BaseDirs::new()?
            .data_local_dir()
            .join("Cap-Bibliotheque");
        return cap_bureau::consulter_bibliotheque(&d, &decomposer(&args));
    }
    #[cfg(unix)]
    let interruptible = !secours && matches!(args[1].as_str(), "lire" | "arreter");
    let mut cmd = Command::new(base.join(if secours { "cap-secours" } else { "cap-relais" }));
    if secours {
        let chemin = choix?;
        fichier(&chemin)?;
        chemin.to_str()?;
        cmd.arg("v1").arg(&args[1]).arg(chemin).arg(&args[2]);
    } else {
        cmd.args(args);
    }
    cmd.stdin(Stdio::null()).stderr(Stdio::null());
    #[cfg(unix)]
    let r = if interruptible {
        surveillance::borner(&mut cmd, Canal::Arret.delai())
    } else {
        cmd.output()
    }
    .ok()?;
    #[cfg(not(unix))]
    let r = cmd.output().ok()?;
    let valeur: Value = serde_json::from_slice(&r.stdout).ok()?;
    if !cap_bureau::statut_accepte(r.status.code(), secours, &valeur) {
        return None;
    }
    String::from_utf8(r.stdout).ok()
}
impl Session {
    fn fin(&mut self, web: &WebView, id: u32, c: Canal, mut texte: Option<String>) {
        if !self.actifs.finir(c, id) {
            return;
        }
        if c == Canal::Secours
            && let Some(s) = texte.as_deref()
        {
            if self.archive {
                self.copie = texte.take();
                texte = Some(json!({"archiveOuverte":true}).to_string());
            } else if let Ok(v) = serde_json::from_str::<Value>(s)
                && v["destinationLibre"] == true
                && v["bilan"]["restauration"] == true
                && v["bilan"]["effet"] == "rattache"
                && v["bilan"]["relance"] == false
                && v["architecture"] == "aarch64"
            {
                self.preuve = v["sha256"].as_str().map(String::from);
            }
        }
        retour(web, id, texte.is_some(), texte)
    }
    fn appel(&mut self, web: &WebView, proxy: &EventLoopProxy<Signal>, m: Message) {
        let id = m.id;
        let non = || retour(web, id, false, None);
        let a = decomposer(&m.args);
        if let ["accueil", "retenir", cle] = a.as_slice() {
            let ok = !self.archive
                && self
                    .dernier
                    .as_ref()
                    .is_some_and(|p| p.retenir(cle).is_ok());
            return retour(web, id, ok, None);
        }
        let canal = if self.echanges.is_some() {
            (a.first() == Some(&"echanges")).then_some(Canal::Bibliotheque)
        } else {
            cap_bureau::canal_fenetre(&a, self.archive, self.seule.is_some())
        };
        let Some(c) = canal else {
            return non();
        };
        if self.actifs.occupe(c)
            || (c == Canal::Secours
                && matches!(a[1], "choisir" | "restaurer")
                && !self.actifs.dialogue_permis())
        {
            return non();
        }
        if self.archive && c == Canal::Lecture {
            let s = self.copie.clone().unwrap_or_else(|| {
                json!({"protocole":1,"vueIndisponible":true,"archiveVide":true}).to_string()
            });
            return retour(web, id, true, Some(s));
        }
        if c == Canal::Secours {
            let preuve = self.preuve.take();
            match a[1] {
                "kit" | "choisir" => {
                    self.choix = None;
                    let p = if a[1] == "kit" {
                        let Some(p) = self.base.ancestors().nth(if PAQUET { 3 } else { 0 }) else {
                            return non();
                        };
                        p.join("Dossier.cap")
                    } else {
                        let Some(p) = dialogue(web, id, || {
                            rfd::FileDialog::new()
                                .set_title("Choisir une copie de Cap")
                                .add_filter("Dossier Cap", &["cap"])
                                .pick_file()
                        }) else {
                            return retour(web, id, true, None);
                        };
                        p
                    };
                    let Some(nom) = fichier(&p) else { return non() };
                    self.choix = Some(p);
                    return retour(web, id, true, Some(nom));
                }
                "restaurer" => {
                    if preuve.as_deref() != Some(a[2]) {
                        return non();
                    }
                    let decision = dialogue(web, id, || {
                        rfd::MessageDialog::new()
                        .set_title("Restaurer en consultation ?")
                        .set_description("Création d’un dossier neuf. Aucun remplacement ni transfert de droits.")
                        .set_buttons(rfd::MessageButtons::OkCancelCustom("Annuler".into(), "Restaurer".into()))
                        .show()
                    });
                    if decision != rfd::MessageDialogResult::Custom("Restaurer".into()) {
                        return retour(web, id, true, Some(json!({"annule":true}).to_string()));
                    }
                }
                _ => {}
            }
            if self.choix.is_none() {
                return non();
            }
        }
        if !self.actifs.lancer(c, id, Instant::now()) {
            return non();
        }
        let (base, choix, archive, emetteur) = (
            self.base.clone(),
            self.choix.clone(),
            self.archive,
            proxy.clone(),
        );
        let seule = self.seule.clone();
        let echanges = self.echanges.clone();
        if std::thread::Builder::new()
            .spawn(move || {
                let sortie = if let Some(rep) = echanges {
                    rep.lire(&decomposer(&m.args)).ok().map(|v| v.to_string())
                } else if let Some(rep) = seule {
                    cap_bureau::consulter_bibliotheque(&rep, &decomposer(&m.args))
                } else {
                    executer(&base, choix, m.args, archive)
                };
                let _ = emetteur.send_event(Signal::Fin(id, c, sortie));
            })
            .is_err()
        {
            self.fin(web, id, c, None)
        }
    }
}
// Seule la construction de consultation configurée pour le Dock reçoit ce repère.
// La bibliothèque et ses chemins privés ne font pas partie de l'application.
#[cfg(all(target_os = "macos", feature = "hote-mac", feature = "essai-echanges"))]
mod dock {
    use cap_coeur::{empreinte, observations::sha};
    use std::{
        ffi::OsString,
        fs,
        io::{Error, Read, Result},
        path::{Component, Path, PathBuf},
    };

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Repere {
        base: String,
        donnees: String,
        annexes: String,
    }

    fn refus() -> Error {
        Error::other("Accès local à la collection courante non conforme")
    }

    fn fichier(racine: &Path, relatif: &str) -> Result<PathBuf> {
        let p = Path::new(relatif);
        if relatif.is_empty() || !p.components().all(|c| matches!(c, Component::Normal(_))) {
            return Err(refus());
        }
        let chemin = racine.join(p);
        if !chemin.symlink_metadata()?.is_file() || chemin.canonicalize()? != chemin {
            return Err(refus());
        }
        Ok(chemin)
    }

    fn courant(racine: &Path, nom: &str, sceau: &str) -> Result<Vec<OsString>> {
        let chemin = fichier(racine, nom)?;
        let mut octets = Vec::new();
        fs::File::open(chemin)?
            .take(4097)
            .read_to_end(&mut octets)?;
        if octets.len() > 4096 || empreinte(&octets) != sceau {
            return Err(refus());
        }
        let r: Repere = serde_json::from_slice(&octets).map_err(|_| refus())?;
        if !sha(&r.donnees) || !sha(&r.annexes) {
            return Err(refus());
        }
        let base = fichier(racine, &r.base)?;
        if base.file_name() != Some("courant.sqlite".as_ref()) {
            return Err(refus());
        }
        fichier(
            racine,
            Path::new(&r.base)
                .with_extension("annexes")
                .to_str()
                .ok_or_else(refus)?,
        )?;
        Ok(vec![
            "--echanges".into(),
            base.into_os_string(),
            format!("{}:{}", r.donnees, r.annexes).into(),
        ])
    }

    pub fn arguments(args: Vec<OsString>) -> Result<Vec<OsString>> {
        match (
            option_env!("CAP_DOCK_REPERE"),
            option_env!("CAP_DOCK_EMPREINTE"),
        ) {
            (None, None) => Ok(args),
            (Some(nom), Some(sceau)) if args.is_empty() => {
                let dirs = directories::BaseDirs::new().ok_or_else(refus)?;
                courant(&dirs.home_dir().canonicalize()?, nom, sceau)
            }
            _ => Err(refus()),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::os::unix::fs::symlink;

        fn repere(nom: &str) -> Vec<u8> {
            serde_json::to_vec(&serde_json::json!({
                "base":nom, "donnees":"a".repeat(64), "annexes":"b".repeat(64)
            }))
            .unwrap()
        }

        #[test]
        fn collection_courante_et_deux_empreintes() {
            let d = tempfile::tempdir().unwrap();
            let r = d.path().canonicalize().unwrap();
            let b = repere("courant.sqlite");
            fs::write(r.join("fiche"), &b).unwrap();
            fs::write(r.join("courant.sqlite"), b"fictif").unwrap();
            assert!(courant(&r, "fiche", &empreinte(&b)).is_err());
            fs::write(r.join("courant.annexes"), b"fictif").unwrap();
            let args = courant(&r, "fiche", &empreinte(&b)).unwrap();
            assert_eq!(args[0], "--echanges");
            assert_eq!(Path::new(&args[1]), r.join("courant.sqlite"));
            assert_eq!(
                args[2],
                OsString::from(format!("{}:{}", "a".repeat(64), "b".repeat(64)))
            );
            assert!(cap_bureau::echanges_seuls(&args).is_err());
            assert!(courant(&r, "fiche", &"f".repeat(64)).is_err());
        }

        #[test]
        fn refus_des_redirections_et_des_archives() {
            let d = tempfile::tempdir().unwrap();
            let r = d.path().canonicalize().unwrap();
            for n in [
                "courant.sqlite",
                "courant.annexes",
                "archives.sqlite",
                "archives.annexes",
            ] {
                fs::write(r.join(n), b"fictif").unwrap();
            }
            symlink(&r, r.join("alias")).unwrap();
            for (i, n) in [
                "archives.sqlite",
                "alias/courant.sqlite",
                "../courant.sqlite",
                "/courant.sqlite",
            ]
            .iter()
            .enumerate()
            {
                let b = repere(n);
                let f = format!("fiche{i}");
                fs::write(r.join(&f), &b).unwrap();
                assert!(courant(&r, &f, &empreinte(&b)).is_err());
            }
        }

        #[test]
        fn fiche_trop_longue_malformee_ou_liee() {
            let d = tempfile::tempdir().unwrap();
            let r = d.path().canonicalize().unwrap();
            for (i, b) in [vec![b' '; 4097], b"{}".to_vec(), vec![0xff]]
                .iter()
                .enumerate()
            {
                let f = format!("fiche{i}");
                fs::write(r.join(&f), b).unwrap();
                assert!(courant(&r, &f, &empreinte(b)).is_err());
            }
            symlink(r.join("fiche0"), r.join("lien")).unwrap();
            assert!(fichier(&r, "lien").is_err());
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    #[cfg(all(target_os = "macos", feature = "hote-mac", feature = "essai-echanges"))]
    let args = dock::arguments(args)?;
    let base = env::current_exe()?
        .parent()
        .ok_or("Emplacement absent")?
        .to_owned();
    let seule = cap_bureau::bibliotheque_seule(&args)?;
    let echanges = cap_bureau::echanges_seuls(&args)?;
    if cfg!(feature = "essai-echanges") && echanges.is_none() {
        return Err("Cette construction nécessite le lanceur privé des échanges".into());
    }
    let archive =
        echanges.is_some() || seule.is_some() || !PAQUET || args.iter().any(|s| s == "--lecture");
    let dernier = if archive { None } else { Dernier::local() };
    // Les libellés privés du lanceur restent hors du paquet et du catalogue.
    let libelles = seule.as_ref().and_then(|_| {
        let texte = env::var("CAP_LIBELLES_ESSAI").ok()?;
        serde_json::from_str::<Vec<[String; 3]>>(&texte).ok()
    });
    let config = json!({
        "archive":archive, "bibliotheque":!archive || seule.is_some(), "seule":seule.is_some() || echanges.is_some(), "echanges":echanges.is_some(),
        "dernier":dernier.as_ref().and_then(Dernier::lire), "libelles":libelles
    });
    let mut session = Session {
        base: base.clone(),
        archive,
        seule,
        echanges,
        copie: None,
        choix: None,
        preuve: None,
        actifs: EnCours::default(),
        dernier,
    };
    let chemin = if PAQUET {
        base.join("../Resources/index.html")
    } else {
        base.join("index.html")
    };
    let html = fs::read_to_string(chemin)?;
    let boucle = EventLoopBuilder::<Signal>::with_user_event().build();
    let proxy = boucle.create_proxy();
    let envoi = proxy.clone();
    let fenetre = WindowBuilder::new()
        .with_title(if session.echanges.is_some() {
            "Cap · Échanges en lecture seule"
        } else if session.seule.is_some() {
            "Cap · Bibliothèque en lecture seule"
        } else if archive {
            "Cap · Lecture d’une copie"
        } else {
            "Cap"
        })
        .with_inner_size(LogicalSize::new(1090., 790.))
        .with_min_inner_size(LogicalSize::new(350., 440.))
        .build(&boucle)?;
    #[cfg(target_os = "macos")]
    menu::installer();
    let builder = WebViewBuilder::new()
        .with_incognito(true)
        .with_devtools(false)
        .with_navigation_handler(|s| s == "about:blank")
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_download_started_handler(|_, _| false)
        .with_drag_drop_handler(|_| true)
        .with_initialization_script(format!("window.capConfiguration=Object.freeze({config})"))
        .with_ipc_handler(move |req| {
            let event = match cap_bureau::decoder(req.body()) {
                Ok(m) => Signal::Appel(m),
                Err(Some(id)) => Signal::Rejet(id),
                Err(None) => return,
            };
            let _ = envoi.send_event(event);
        })
        .with_html(html);
    #[cfg(target_os = "linux")]
    let web = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        builder.build_gtk(fenetre.default_vbox().ok_or("Fenêtre indisponible")?)?
    };
    #[cfg(not(target_os = "linux"))]
    let web = builder.build(&fenetre)?;
    boucle.run(move |e, _, flux| {
        let _garder = &fenetre;
        for id in session.actifs.expirer(Instant::now()) {
            retour(&web, id, false, None)
        }
        match e {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *flux = ControlFlow::Exit;
                return;
            }
            Event::UserEvent(Signal::Rejet(id)) => retour(&web, id, false, None),
            Event::UserEvent(Signal::Appel(m)) => session.appel(&web, &proxy, m),
            Event::UserEvent(Signal::Fin(id, c, s)) => session.fin(&web, id, c, s),
            _ => {}
        }
        *flux = session
            .actifs
            .prochain()
            .map_or(ControlFlow::Wait, ControlFlow::WaitUntil)
    })
}
