//! L’admission du premier document est absente du paquet de consultation.
use cap::{
    Resultat,
    continuite::Registre,
    mission::{self, Commande},
    operations,
    sql::{self, Acces},
    systeme::*,
};
use serde_json::{Value, json};
use std::{env, path::Path, time::Instant};
#[cfg(any(all(test, unix), feature = "admission"))]
#[path = "cap-pilote/admission.rs"]
mod admission;

// Le registre peut contenir 2 048 lignes. Conserver sa forme typée jusqu'à
// la sortie, sans seconde arborescence JSON ni copie des identités.
#[derive(serde::Serialize)]
struct Reponse {
    #[serde(flatten)]
    vue: Value,
    // Champ absent en mode dégradé, null si seul le registre est illisible.
    #[serde(skip_serializing_if = "Option::is_none")]
    operations: Option<Option<cap::registre::Synthese>>,
}

#[cfg(all(test, unix))]
impl std::ops::Deref for Reponse {
    type Target = Value;
    fn deref(&self) -> &Value {
        &self.vue
    }
}

#[cfg(all(test, unix))]
fn consulter(dir: &Path) -> Resultat<Reponse> {
    consulter_depuis(dir, Instant::now())
}

fn consulter_depuis(dir: &Path, debut: Instant) -> Resultat<Reponse> {
    prive(dir)?;
    let mut db = sql::lecture_depuis(&dir.join("missions.sqlite"), debut)?;
    let tx = db.transaction()?;
    let activite = suivi::Suivi::ouvrir(dir).ok();
    let (vue, bilan, preuve) = operations::consulter(&tx, dir, activite.is_some())?;
    let revision = vue.revision;
    let mut v = serde_json::to_value(vue)?;
    let concordance = bilan.revision == Some(revision)
        && matches!(
            bilan.autorite,
            operations::Autorite::Concordante | operations::Autorite::Retablie
        );
    let active = concordance && !bloque(dir);
    v["repere"] = json!(preuve);
    if activite.is_none() && interdit(&dir.join("suivi-g1")) {
        v["suivi"] = json!("inscription illisible");
    }
    if let Some(a) = activite
        && v["recu"]["sha256"] == a.rapport
        && let Ok((instant, ancien, preuve)) = a.verifier(dir)
        && (!ancien || suivi::historique_concordant(dir))
    {
        v["finSuivi"] = json!(preuve);
        v["constat"] = json!({"instant":instant,"historique":ancien || bilan.restauration,"pid":a.pid,"generation":1});
    }
    tx.commit()?;
    let session = if active && bilan.restauration && !bilan.arret {
        cap::habilitation::session_et_index(dir).ok()
    } else {
        None
    };
    let (id, index) = session.unzip();
    let operations = index.or_else(|| cap::registre::lire_index(dir).ok());
    finaliser_lecture(dir, &mut v, bilan, active, id)?;
    Ok(Reponse {
        vue: v,
        operations: Some(operations),
    })
}

// L’arrêt peut être inscrit après la transaction, pendant la lecture du registre.
// Un seul contrôle final. Le pilote revalide chaque commande à son admission.
fn finaliser_lecture(
    dir: &Path,
    v: &mut Value,
    mut bilan: operations::Bilan,
    active: bool,
    session: Option<String>,
) -> Resultat<()> {
    v["interdictionVerifiee"] = json!(interdiction_verifiee(dir));
    operations::actualiser_freins(&mut bilan, dir);
    let autorisee = active && !bilan.arret && (!bilan.restauration || session.is_some());
    v["continuite"] = json!(autorisee);
    if autorisee && let Some(id) = session {
        v["sessionLocale"] = json!(id);
    }
    if bilan.arret {
        v["etat"] = json!("arrêt");
    }
    v["bilan"] = serde_json::to_value(bilan)?;
    Ok(())
}

fn reponse(dir: &Path, effet: Option<(&str, u64)>, sauvegarde: Option<bool>) -> Resultat<Reponse> {
    let debut = Instant::now();
    let mut v = match consulter_depuis(dir, debut) {
        Ok(v) => v,
        Err(_) => Reponse {
            vue: json!({"protocole":1,"vueIndisponible":true,"bilan":operations::lire_bilan_depuis(dir, debut)}),
            operations: None,
        },
    };
    if let Some((action, revision)) = effet {
        v.vue["effetAcquis"] = json!({"action":action,"revision":revision,"supplante":bloque(dir)});
        if let Some(ok) = sauvegarde {
            v.vue["sauvegardeConfirmee"] = json!(ok);
            v.vue["operationAcquise"] = json!("DEMO-DOC-01");
        }
    }
    Ok(v)
}

fn traiter(dir: &Path, mots: &[&str]) -> Resultat<Reponse> {
    let mut issue = mission::Issue::Confirmee;
    let (effet, sauvegarde) = match mots {
        ["v1", "lire"] => (None, None),
        #[cfg(feature = "admission")]
        ["v1", "admettre", lot, h, a, b] => {
            let ok = admission::admettre(
                dir,
                Path::new(lot),
                h,
                a.parse().map_err(|_| "Début")?,
                b.parse().map_err(|_| "Fin")?,
            )?;
            (Some(("admettre", 1)), Some(ok))
        }
        [
            "v1",
            action @ ("pause" | "reprendre"),
            "demo",
            "1",
            r,
            t,
            canal,
            session @ ..,
        ] => {
            if !cap::numero(r) || !cap::numero(t) {
                return Err("Révision ou date hors limites".into());
            }
            if restaure(dir) {
                if session != [cap::habilitation::session(dir)?.as_str()] {
                    return Err("Nouvelle décision locale requise".into());
                }
            } else if !session.is_empty() {
                return Err("Session inattendue".into());
            }
            let debut = continu();
            let base = r.parse().map_err(|_| "Révision invalide")?;
            let c = Commande {
                action,
                base,
                emission: t.parse().map_err(|_| "Date invalide")?,
                canal,
            };
            prive(dir)?;
            let mut db = sql::ouvrir(&dir.join("missions.sqlite"), Acces::Ecriture)?;
            issue = mission::appliquer(
                &mut db,
                c,
                &Registre { dir },
                || (maintenant(), continu().saturating_sub(debut)),
                || bloque(dir),
            )?;
            (Some((*action, base + 1)), None)
        }
        _ => return Err("Commande non reconnue".into()),
    };
    terminer(dir, effet, sauvegarde, issue)
}
fn terminer(
    dir: &Path,
    effet: Option<(&str, u64)>,
    sauvegarde: Option<bool>,
    issue: mission::Issue,
) -> Resultat<Reponse> {
    let mut v = reponse(dir, effet, sauvegarde)?;
    if effet.is_some() && (issue == mission::Issue::Supplantee || bloque(dir)) {
        v.vue["effetAcquis"]["supplante"] = json!(true);
        v.vue["continuite"] = json!(false);
        v.vue["etat"] = json!("arrêt");
    }
    if issue == mission::Issue::AVerifier {
        v.vue["effetAcquis"]["confirmationManquante"] = json!(true);
        v.vue["continuite"] = json!(false);
    }
    Ok(v)
}
fn statut(v: &Value) -> u8 {
    if v["effetAcquis"]["supplante"] == true || v["effetAcquis"]["confirmationManquante"] == true {
        2
    } else {
        0
    }
}
fn executer() -> Resultat<u8> {
    isoler()?;
    let args: Vec<_> = env::args().skip(1).collect();
    let mots: Vec<_> = args.iter().map(String::as_str).collect();
    let v = traiter(&dossier()?, &mots)?;
    use std::io::Write;
    let mut sortie = std::io::BufWriter::new(std::io::stdout().lock());
    serde_json::to_writer(&mut sortie, &v)?;
    writeln!(sortie)?;
    sortie.flush()?;
    Ok(statut(&v.vue))
}
fn main() -> std::process::ExitCode {
    match executer() {
        Ok(code) => std::process::ExitCode::from(code),
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use cap::{document::PIECES, empreinte, mission::Continuite, secours};
    use std::{fs, os::unix::fs::DirBuilderExt};

    fn lot(root: &Path) -> String {
        let mut liste = String::new();
        for nom in PIECES {
            let valeur=match nom {
                "dossier.json"=>json!({"format":1,"mission":"demo","titre":"test","objet":"","auteur":"","version":"1","decision":"","synthese":"","acquis":"","ancien":"","profil":[{"m":0,"p":0}],"suite":"","references":["S1","S2","S3","S4"]}).to_string(),
                "rapport.md"=>"test".to_owned(),
                _=>json!({"ref":&nom[..2],"organisme":"","titre":"","url":"https://doi.org/10.test","version":"","periode":"","lu":"","repere":"","texte":""}).to_string()
            };
            fs::write(root.join(nom), &valeur).unwrap();
            liste.push_str(&format!("{}  {nom}\n", empreinte(valeur.as_bytes())));
        }
        fs::write(root.join("INVENTAIRE"), &liste).unwrap();
        empreinte(liste.as_bytes())
    }
    fn exemple() -> (tempfile::TempDir, std::path::PathBuf) {
        let t = tempfile::tempdir().unwrap();
        let root = t.path().canonicalize().unwrap();
        let dir = root.join("demo");
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
        let h = lot(&root);
        let n = maintenant();
        assert!(admission::admettre(&dir, &root, &h, n - 10, n + 100).unwrap());
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
        (t, dir)
    }
    fn amorcer(dir: &Path) {
        let db = sql::ouvrir(&dir.join("missions.sqlite"), Acces::Lecture).unwrap();
        fs::DirBuilder::new()
            .mode(0o700)
            .create(registre(dir))
            .unwrap();
        inscrire(&registre(dir).join("origine"), "1").unwrap();
        Registre { dir }.reserver(&db, 1).unwrap();
    }
    #[test]
    fn arret_apres_transaction_avant_remise_de_la_vue() {
        let (_t, d) = exemple();
        amorcer(&d);
        let mut db = sql::ouvrir(&d.join("missions.sqlite"), Acces::Lecture).unwrap();
        let tx = db.transaction().unwrap();
        let (vue, bilan, _) = operations::consulter(&tx, &d, false).unwrap();
        tx.commit().unwrap();
        assert!(!bilan.arret);
        let mut v = serde_json::to_value(vue).unwrap();
        inscrire(&d.join("arret-g1"), "interdit").unwrap();
        finaliser_lecture(&d, &mut v, bilan, true, Some("a".repeat(24))).unwrap();
        assert_eq!(v["etat"], "arrêt");
        assert_eq!(v["bilan"]["arret"], true);
        assert_eq!(v["continuite"], false);
        assert!(v.get("sessionLocale").is_none());
    }

    #[test]
    fn verrou_persistant_un_seul_delai_et_arret_prioritaire() {
        let (_t, d) = exemple();
        amorcer(&d);
        let db = sql::ouvrir(&d.join("missions.sqlite"), Acces::Ecriture).unwrap();
        db.execute_batch("BEGIN EXCLUSIVE").unwrap();
        inscrire(&d.join("arret-g1"), "interdit").unwrap();
        let debut = Instant::now();
        let v = reponse(&d, None, None).unwrap();
        assert!(debut.elapsed() < std::time::Duration::from_millis(1800));
        assert_eq!(v["vueIndisponible"], true);
        assert_eq!(v["bilan"]["effet"], "incertain");
        assert_eq!(v["bilan"]["autorite"], "arret");
        assert_eq!(v["bilan"]["relance"], false);
        db.execute_batch("ROLLBACK").unwrap();
        let vue = consulter(&d).unwrap();
        assert_eq!(vue["etat"], "arrêt");
        assert_eq!(vue["continuite"], false);
    }

    #[test]
    fn lecture_apres_verrou_bref_et_bilan_sans_attente() {
        let (_t, d) = exemple();
        amorcer(&d);
        let db = sql::ouvrir(&d.join("missions.sqlite"), Acces::Ecriture).unwrap();
        db.execute_batch("BEGIN EXCLUSIVE").unwrap();
        let expire = Instant::now() - std::time::Duration::from_secs(2);
        assert!(consulter_depuis(&d, expire).is_err());
        let fin = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(80));
            db.execute_batch("ROLLBACK").unwrap();
        });
        let v = reponse(&d, None, None).unwrap();
        fin.join().unwrap();
        assert_eq!(v["continuite"], true);
        assert_eq!(v["bilan"]["effet"], "rattache");
        let b = operations::lire_bilan_depuis(&d, expire);
        assert_eq!(b.autorite, operations::Autorite::Concordante);
        assert!(!b.relance);
    }

    #[test]
    fn preuve_unique_sans_cache_de_droits() {
        let (_t, d) = exemple();
        amorcer(&d);
        let etat = registre(&d).join("etat-1");
        let avant = consulter(&d).unwrap();
        assert_eq!(avant["repere"], fs::read_to_string(&etat).unwrap());
        fs::write(etat, "0".repeat(64)).unwrap();
        let apres = consulter(&d).unwrap();
        assert_eq!(apres["repere"], avant["repere"]);
        assert_eq!(apres["continuite"], false);
        assert_eq!(apres["bilan"]["autorite"], "discordante");
        assert_eq!(apres["bilan"]["relance"], false);
    }

    #[test]
    fn relecture_apres_pause_et_sauvegarde_ancienne() {
        let (_t, d) = exemple();
        let pause = ["v1", "pause", "demo", "1", "1", "100", "terminal"];
        assert_eq!(consulter(&d).unwrap()["continuite"], false);
        assert!(traiter(&d, &pause).is_err());
        amorcer(&d);
        let v = traiter(&d, &pause).unwrap();
        assert_eq!(v["effetAcquis"]["revision"], 2);
        assert_eq!(v["continuite"], true);
        let mut encore = pause;
        encore[4] = "2";
        assert_eq!(traiter(&d, &encore).unwrap()["revision"], 3);
        let n = maintenant().to_string();
        let mut r = ["v1", "reprendre", "demo", "1", "2", &n, "terminal"];
        assert!(traiter(&d, &r).is_err());
        r[4] = "3";
        assert_eq!(traiter(&d, &r).unwrap()["etat"], "consultation");
        fs::copy(d.join("sauvegarde-1.sqlite"), d.join("missions.sqlite")).unwrap();
        assert_eq!(consulter(&d).unwrap()["continuite"], false);
        assert!(traiter(&d, &pause).is_err());
    }
    #[test]
    fn effet_acquis_si_document_illisible() {
        let (_t, d) = exemple();
        amorcer(&d);
        sql::ouvrir(&d.join("missions.sqlite"), Acces::Ecriture)
            .unwrap()
            .execute(
                "UPDATE pieces SET contenu='autre' WHERE nom='rapport.md'",
                [],
            )
            .unwrap();
        let v = traiter(&d, &["v1", "pause", "demo", "1", "1", "100", "terminal"]).unwrap();
        assert_eq!(v["effetAcquis"]["revision"], 2);
        assert_eq!(v["vueIndisponible"], true);
    }
    #[test]
    fn sauvegarde_impossible_apres_validation() {
        let (_t, d) = exemple();
        let db = sql::ouvrir(&d.join("missions.sqlite"), Acces::Ecriture).unwrap();
        let ok = admission::sauvegarder(&db, &d.join("sauvegarde-1.sqlite"));
        assert!(!ok);
        let v = reponse(&d, Some(("admettre", 1)), Some(ok)).unwrap();
        assert_eq!(v["sauvegardeConfirmee"], false);
        assert_eq!(v["operationAcquise"], v["recu"]["operation"]);
        assert_eq!(v["revision"], 1);
    }
    #[test]
    fn refus_recu_altere() {
        for t in [
            "inconnu",
            "2025-02-29T12:00:00+00:00",
            "2024-01-01T10:00:00+00:00",
        ] {
            let (_temp, d) = exemple();
            let db = sql::ouvrir(&d.join("missions.sqlite"), Acces::Ecriture).unwrap();
            db.execute("UPDATE recu SET effet=?1", [t]).unwrap();
            assert!(consulter(&d).is_err());
        }
    }
    #[test]
    fn suivi_independant_des_revisions() {
        let (_t, d) = exemple();
        amorcer(&d);
        let rapport = consulter(&d).unwrap()["recu"]["sha256"].clone();
        let texte = format!(
            "123 cap-suivi demo g1 début=101 échéance=281 UTC, SHA-256={} naissance-us=100000000\n",
            rapport.as_str().unwrap()
        );
        for (nom, s) in [
            ("suivi-g1", texte.clone()),
            ("sortie-suivi-g1", format!("sortie {texte}")),
            (
                "arret-suivi-g1",
                "arret-suivi-g1 102 +00:00 (secondes Unix)\n".to_owned(),
            ),
            (
                "fin-suivi-g1",
                format!("fin-v2 104 arret-suivi-g1 102 ESRCH {texte}"),
            ),
        ] {
            inscrire(&d.join(nom), &s).unwrap();
            assert_eq!(consulter(&d).unwrap()["continuite"], true);
        }
        let v = traiter(&d, &["v1", "pause", "demo", "1", "1", "100", "terminal"]).unwrap();
        assert_eq!(v["etat"], "pause");
        assert_eq!(v["constat"]["instant"], 104);
        assert_eq!(v["continuite"], true);
    }
    #[test]
    fn arret_entre_derniere_verification_et_commit() {
        let (_t, d) = exemple();
        amorcer(&d);
        traiter(&d, &["v1", "pause", "demo", "1", "1", "100", "terminal"]).unwrap();
        let mut db = sql::ouvrir(&d.join("missions.sqlite"), Acces::Ecriture).unwrap();
        let n = maintenant();
        let ordre = Commande {
            action: "reprendre",
            base: 2,
            emission: n,
            canal: "terminal",
        };
        let reg = Registre { dir: &d };
        // Déclencher le marqueur au dernier appel de l'horloge, après la
        // réservation et le dernier contrôle de l'arrêt, juste avant COMMIT.
        let resultat = mission::appliquer(
            &mut db,
            ordre,
            &reg,
            || {
                if registre(&d).join("etat-3").exists() {
                    inscrire(
                        &registre(&d).join("arret-g1"),
                        &format!("arret-g1 {n} +00:00 (secondes Unix)\n"),
                    )
                    .unwrap();
                }
                (n, 0)
            },
            || bloque(&d),
        )
        .unwrap();
        assert_eq!(resultat, mission::Issue::Supplantee);
        assert!(!registre(&d).join("valide-3").exists());
        let v = terminer(&d, Some(("reprendre", 3)), None, resultat).unwrap();
        assert_eq!(statut(&v), 2);
        assert_eq!(v["effetAcquis"]["supplante"], true);
        assert_eq!(v["revision"], 3);
        assert_eq!(v["etat"], "arrêt");
        assert_eq!(v["continuite"], false);
        assert!(reg.verifier(&db, 3).is_err());
    }
    #[test]
    fn refus_confirmation_perdue_apres_commit() {
        let (_t, d) = exemple();
        amorcer(&d);
        let mut db = sql::ouvrir(&d.join("missions.sqlite"), Acces::Ecriture).unwrap();
        let reg = Registre { dir: &d };
        let ordre = Commande {
            action: "pause",
            base: 1,
            emission: 100,
            canal: "bureau",
        };
        let resultat = mission::appliquer(
            &mut db,
            ordre,
            &reg,
            || (100, 0),
            || {
                if registre(&d).join("etat-2").exists() && !registre(&d).join("valide-2").exists() {
                    inscrire(&registre(&d).join("valide-2"), "incomplet").unwrap()
                }
                false
            },
        )
        .unwrap();
        assert_eq!(resultat, mission::Issue::AVerifier);
        let v = terminer(&d, Some(("pause", 2)), None, resultat).unwrap();
        assert_eq!(statut(&v), 2);
        assert_eq!(v["effetAcquis"]["confirmationManquante"], true);
        assert_eq!(v["continuite"], false);
        assert_eq!(v["revision"], 2);
    }
    #[test]
    fn secours_sur_mac_vide_sans_rejouer() {
        let (t, d) = exemple();
        amorcer(&d);
        let fichier = t.path().canonicalize().unwrap().join("Dossier.cap");
        let cible = t.path().canonicalize().unwrap().join("neuf");
        let h = secours::exporter(&d, &fichier).unwrap();
        assert!(secours::exporter(&d, &fichier).is_err());
        let b = secours::restaurer(&cible, &fichier, &h).unwrap();
        assert!(b.restauration && !b.relance);
        let copie = cible.join("demo");
        let v = consulter(&copie).unwrap();
        let original = consulter(&d).unwrap();
        for champ in [
            "recu", "dossier", "sources", "journal", "revision", "rapport", "repere",
        ] {
            assert_eq!(v[champ], original[champ]);
        }
        assert_eq!(v["continuite"], false);
        assert!(secours::restaurer(&cible, &fichier, &h).is_err());
        assert!(!registre(&copie).join("origine").exists());
        assert_eq!(
            fs::read(cible.join("Recuperation.cap")).unwrap(),
            fs::read(&fichier).unwrap()
        );
        assert!(
            traiter(
                &copie,
                &["v1", "pause", "demo", "1", "1", "100", "terminal"]
            )
            .is_err()
        );
        assert!(secours::exporter(&copie, &t.path().canonicalize().unwrap().join("bis")).is_err());
        assert_eq!(consulter(&copie).unwrap()["journal"], original["journal"]);
    }
    #[test]
    fn secours_refuse_troncature_substitution_et_lien() {
        let (t, d) = exemple();
        let p = t.path().canonicalize().unwrap().join("Dossier.cap");
        let cible = t.path().canonicalize().unwrap().join("neuf");
        let h = secours::exporter(&d, &p).unwrap();
        let brut = fs::read(&p).unwrap();
        assert!(secours::restaurer(&cible, &p, "").is_err());
        let mut faux = brut.clone();
        let i = faux.windows(4).position(|w| w == b"demo").unwrap();
        faux[i] = b'x';
        for data in [&brut[..15], &brut[..brut.len() - 1], &faux] {
            fs::write(&p, data).unwrap();
            assert!(secours::restaurer(&cible, &p, &h).is_err());
            assert!(secours::restaurer(&cible, &p, &empreinte(data)).is_err());
            assert!(!cible.exists());
        }
        fs::write(&p, &brut).unwrap();
        std::os::unix::fs::symlink(&d, &cible).unwrap();
        assert!(secours::restaurer(&cible, &p, &h).is_err());
        assert!(!restaure(&d));
    }
    #[test]
    fn secours_conserve_le_frein_exterieur() {
        let (t, d) = exemple();
        amorcer(&d);
        inscrire(
            &registre(&d).join("arret-g1"),
            "arret-g1 100 +00:00 (secondes Unix)\n",
        )
        .unwrap();
        let p = t.path().canonicalize().unwrap().join("Dossier.cap");
        let cible = t.path().canonicalize().unwrap().join("neuf");
        let h = secours::exporter(&d, &p).unwrap();
        let b = secours::restaurer(&cible, &p, &h).unwrap();
        assert!(b.arret && b.restauration && !b.relance);
        assert_eq!(consulter(&cible.join("demo")).unwrap()["etat"], "arrêt");
    }
    #[test]
    fn deux_restaurations_une_seule_publication() {
        let (t, d) = exemple();
        let p = t.path().canonicalize().unwrap().join("Dossier.cap");
        let cible = t.path().canonicalize().unwrap().join("neuf");
        let h = secours::exporter(&d, &p).unwrap();
        let essayer = || secours::restaurer(&cible, &p, &h).is_ok();
        std::thread::scope(|s| {
            let autre = s.spawn(essayer);
            assert_ne!(essayer(), autre.join().unwrap());
        });
        assert!(operations::lire_bilan(&cible.join("demo")).restauration);
    }
    #[test]
    fn intention_durable_chaine_fermee_ou_incomplete() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path().canonicalize().unwrap().join("demo");
        fs::DirBuilder::new().mode(0o700).create(&d).unwrap();
        let db = admission::base_neuve(&d.join("missions.sqlite")).unwrap();
        for l in cap_coeur::sql::SCHEMA_V1.lines() {
            db.execute(l, []).unwrap();
        }
        db.execute(
            "INSERT INTO mission VALUES('demo',1,'consultation',1,0)",
            [],
        )
        .unwrap();
        let h = "a".repeat(64);
        db.execute("INSERT INTO intention VALUES('DEMO-DOC-01','DEMO-T01','Cap lot 1, dossier local privé',?1,1,0,100,'cap-pilote',strftime('%FT%T+00:00','now'))",[&h]).unwrap();
        let v = traiter(&d, &["v1", "lire"]).unwrap();
        assert_eq!(v["vueIndisponible"], true);
        assert_eq!(v["bilan"]["effet"], "intention_seule");
        let att = json!({"mission":"demo","generation":1,"operation":"DEMO-DOC-01","tentative":"DEMO-T01","destination":"demo/missions.sqlite","inventaire":h,"absence_apres_cloture":true,"executant_clos":true,"relais_clos":true,"files_vides":true,"programmations_closes":true});
        let examiner = |x: &Value| {
            let s = x.to_string();
            operations::rapprocher(&db, &d, &s, &empreinte(s.as_bytes()))
        };
        use operations::Effet;
        assert!(operations::rapprocher(&db, &d, &att.to_string(), "").is_err());
        let b = examiner(&att).unwrap();
        assert_eq!(b.effet, Effet::Reexamen);
        assert!(!b.relance);
        for cle in [
            "absence_apres_cloture",
            "executant_clos",
            "relais_clos",
            "files_vides",
            "programmations_closes",
        ] {
            let mut x = att.clone();
            x[cle] = json!(false);
            assert_eq!(examiner(&x).unwrap().effet, Effet::IntentionSeule);
            x.as_object_mut().unwrap().remove(cle);
            assert!(examiner(&x).is_err());
        }
        let mut autre = att.clone();
        autre["tentative"] = json!("T02");
        assert!(examiner(&autre).is_err());
        let p = t.path().canonicalize().unwrap().join("intention.cap");
        let cible = t.path().canonicalize().unwrap().join("neuf");
        let sha = secours::exporter(&d, &p).unwrap();
        let b = secours::restaurer(&cible, &p, &sha).unwrap();
        assert!(b.restauration && !b.relance && b.effet == Effet::IntentionSeule);
        // Un registre de continuité présent peut matérialiser un effet antérieur.
        // L’attestation seule ne permet alors même pas le réexamen.
        fs::DirBuilder::new()
            .mode(0o700)
            .create(registre(&d))
            .unwrap();
        assert_eq!(examiner(&att).unwrap().effet, Effet::IntentionSeule);
        fs::remove_dir(registre(&d)).unwrap();
        inscrire(&d.join("arret-g1"), "stop").unwrap();
        assert_eq!(examiner(&att).unwrap().effet, Effet::IntentionSeule);
        assert_eq!(
            db.query_one("SELECT count(*) FROM recu", [], |row| row
                .get::<_, usize>(0))
                .unwrap(),
            0
        );
    }
    #[test]
    fn resultat_documentaire_et_commande_incertains_separes() {
        let (_t, d) = exemple();
        amorcer(&d);
        let pause = ["v1", "pause", "demo", "1", "1", "100", "terminal"];
        traiter(&d, &pause).unwrap();
        fs::remove_file(registre(&d).join("valide-2")).unwrap();
        let v = consulter(&d).unwrap();
        assert_eq!(v["bilan"]["effet"], "rattache");
        assert_eq!(v["bilan"]["autorite"], "sans_confirmation");
        assert_eq!(v["continuite"], false);
        assert!(traiter(&d, &pause).is_err());
        fs::copy(d.join("sauvegarde-1.sqlite"), d.join("missions.sqlite")).unwrap();
        let v = consulter(&d).unwrap();
        assert_eq!(v["bilan"]["autorite"], "reservation");
        assert_eq!(v["bilan"]["relance"], false);
        assert!(traiter(&d, &pause).is_err());
    }
    #[test]
    fn revision_et_date_bornees_avant_acces() {
        let t = tempfile::tempdir().unwrap();
        for (r, date) in [("0", "1"), ("1", "0"), ("1", "9007199254740992")] {
            assert!(matches!(
                traiter(t.path(), &["v1", "pause", "demo", "1", r, date, "terminal"]),
                Err(cap::Erreur::Refus("Révision ou date hors limites"))
            ));
        }
    }
    #[test]
    fn incertitudes_conservees_en_memoire_et_sur_disque() {
        for attendu in ["sans_confirmation", "reservation"] {
            let (_t, d) = exemple();
            amorcer(&d);
            traiter(&d, &["v1", "pause", "demo", "1", "1", "100", "terminal"]).unwrap();
            fs::remove_file(registre(&d).join("valide-2")).unwrap();
            if attendu == "reservation" {
                fs::copy(d.join("sauvegarde-1.sqlite"), d.join("missions.sqlite")).unwrap();
            }
            assert_eq!(consulter(&d).unwrap()["bilan"]["autorite"], attendu);
            let root = d.parent().unwrap();
            let kit = root.join("incertain.cap");
            let h = secours::exporter(&d, &kit).unwrap();
            let lecture = cap::sauvegarde::consulter(&fs::read(&kit).unwrap(), &h).unwrap();
            let cible = root.join("apres");
            let disque = secours::restaurer(&cible, &kit, &h).unwrap();
            let dir = cible.join("demo");
            assert_eq!(lecture.bilan, disque);
            assert_eq!(disque, operations::lire_bilan(&dir));
            let v = consulter(&dir).unwrap();
            assert_eq!(v["bilan"]["autorite"], attendu);
            assert_eq!(v["bilan"]["relance"], false);
            assert_eq!(v["continuite"], false);
            assert!(cap::habilitation::demander(&dir).is_err());
            // Une source incertaine ne peut acquérir le droit d'être réexportée.
            let suivant = dir.with_file_name("suivant.cap");
            assert!(secours::exporter(&dir, &suivant).is_err());
            assert!(!suivant.exists());
            inscrire(&dir.join("arret-g1"), "stop").unwrap();
            assert_eq!(consulter(&dir).unwrap()["bilan"]["autorite"], "arret");
        }
    }
    #[test]
    fn defauts_complementaires_sans_perdre_le_document() {
        let (_t, d) = exemple();
        inscrire(&d.join("suivi-g1"), "tronqué").unwrap();
        let base = d.with_file_name("Operations");
        creer_prive(&base).unwrap();
        inscrire(&base.join("000002.json"), "{}").unwrap();
        let v = serde_json::to_value(consulter(&d).unwrap()).unwrap();
        assert_eq!(v["suivi"], "inscription illisible");
        assert!(v.get("constat").is_none());
        assert_eq!(v.get("operations"), Some(&Value::Null));
        assert_eq!(v["recu"]["operation"], "DEMO-DOC-01");
    }
    #[test]
    fn lot_exact_et_sortie_du_registre() {
        for sql in [
            "INSERT INTO pieces VALUES('extra','','')",
            "DELETE FROM pieces WHERE nom='S4.json'",
            "UPDATE pieces SET contenu=zeroblob(1000001) WHERE nom='S3.json'",
            "UPDATE pieces SET nom='autre' WHERE nom='S2.json'",
        ] {
            let (_t, d) = exemple();
            let normale = serde_json::to_value(consulter(&d).unwrap()).unwrap();
            assert_eq!(normale["operations"]["lignes"], json!([]));
            let db = sql::ouvrir(&d.join("missions.sqlite"), Acces::Ecriture).unwrap();
            db.execute(sql, []).unwrap();
            let degradee = serde_json::to_value(traiter(&d, &["v1", "lire"]).unwrap()).unwrap();
            assert_eq!(degradee["vueIndisponible"], true);
            assert!(degradee.get("operations").is_none());
        }
    }
    fn restaurations() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
        let (t, d) = exemple();
        amorcer(&d);
        let root = d.parent().unwrap();
        let kit = root.join("copie.cap");
        let h = secours::exporter(&d, &kit).unwrap();
        let a = root.join("un");
        let b = root.join("deux");
        for p in [&a, &b] {
            secours::restaurer(p, &kit, &h).unwrap();
        }
        (t, a.join("demo"), b.join("demo"))
    }
    #[test]
    fn diagnostic_apres_accord_et_perte_de_confirmation() {
        let (_t, d, b) = restaurations();
        for dir in [&d, &b] {
            valider(dir, &accord(dir)).unwrap();
        }
        let id = cap::habilitation::session(&d).unwrap();
        let n = maintenant().to_string();
        traiter(&d, &["v1", "pause", "demo", "1", "1", &n, "terminal", &id]).unwrap();
        fs::remove_file(cap::habilitation::racine(&d).join("valide-2")).unwrap();
        inscrire(&cap::habilitation::racine(&b).join("etat-2"), "reserve").unwrap();
        for (dir, etat) in [(&d, "sans_confirmation"), (&b, "reservation")] {
            let v = consulter(dir).unwrap();
            assert_eq!(v["continuite"], false);
            assert_eq!(v["bilan"]["autorite"], etat);
            assert_eq!(
                operations::lire_bilan(dir).autorite,
                operations::examiner(
                    &sql::ouvrir(&dir.join("missions.sqlite"), Acces::Lecture).unwrap(),
                    dir
                )
                .unwrap()
                .autorite
            );
            inscrire(&dir.join("arret-g1"), "stop").unwrap();
            assert_eq!(consulter(dir).unwrap()["bilan"]["autorite"], "arret");
        }
    }
    #[test]
    fn abandon_avant_publication_sans_residu() {
        let (t, d) = exemple();
        amorcer(&d);
        let root = t.path().canonicalize().unwrap();
        let kit = root.join("copie.cap");
        secours::exporter(&d, &kit).unwrap();
        let mut data = fs::read(&kit).unwrap();
        let position = data
            .windows(10)
            .position(|w| w == b"\"repere\":\"")
            .unwrap()
            + 10;
        data[position] = if data[position] == b'a' { b'b' } else { b'a' };
        fs::write(&kit, &data).unwrap();
        let cible = root.join("apres");
        assert!(secours::restaurer(&cible, &kit, &empreinte(&data)).is_err());
        assert!(!cible.exists());
        assert!(!fs::read_dir(root).unwrap().any(|e| {
            e.unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".cap-secours-")
        }));
    }
    fn accord(d: &Path) -> Value {
        let n = maintenant();
        json!({"demande":cap::habilitation::demander(d).unwrap(),"decision":"pause-reprise-locale","ancien_mac_revoque":true,"decisions_rapprochees":true,"livraisons_closes":true,"autoriser_pause_reprise":true,"debut":n-10,"fin":n+150})
    }
    fn valider(d: &Path, x: &Value) -> Resultat<()> {
        let t = x.to_string();
        cap::habilitation::autoriser(d, &t, &empreinte(t.as_bytes()))
    }
    #[test]
    fn habilitation_ne_voyage_pas_et_ne_rejoue_rien() {
        let (_t, d, b) = restaurations();
        let a = accord(&d);
        assert!(valider(&b, &a).is_err());
        assert!(cap::habilitation::autoriser(&d, &a.to_string(), "").is_err());
        for cle in [
            "ancien_mac_revoque",
            "decisions_rapprochees",
            "livraisons_closes",
            "autoriser_pause_reprise",
        ] {
            let mut x = a.clone();
            x[cle] = false.into();
            assert!(valider(&d, &x).is_err());
        }
        let mut expire = a.clone();
        expire["fin"] = (maintenant() - 1).into();
        assert!(valider(&d, &expire).is_err());
        let mut ancien = a.clone();
        ancien["demande"]["revision"] = json!(2);
        assert!(valider(&d, &ancien).is_err());
        let avant = consulter(&d).unwrap();
        valider(&d, &a).unwrap();
        assert!(valider(&d, &a).is_err());
        let v = consulter(&d).unwrap();
        assert_eq!(v["continuite"], true);
        assert_eq!(v["journal"], avant["journal"]);
        assert_eq!(v["bilan"]["autorite"], "retablie");
        let id = v["sessionLocale"].as_str().unwrap();
        let n = maintenant().to_string();
        let p = ["v1", "pause", "demo", "1", "1", &n, "terminal", id];
        assert!(traiter(&d, &p[..7]).is_err());
        assert!(traiter(&b, &p).is_err());
        assert_eq!(traiter(&d, &p).unwrap()["etat"], "pause");
        let r = ["v1", "reprendre", "demo", "1", "2", &n, "terminal", id];
        assert_eq!(traiter(&d, &r).unwrap()["etat"], "consultation");
        assert!(traiter(&d, &p).is_err());
        let root = d.parent().unwrap();
        let kit = root.join("suite.cap");
        let h = secours::exporter(&d, &kit).unwrap();
        let cible = root.join("trois");
        secours::restaurer(&cible, &kit, &h).unwrap();
        assert_eq!(consulter(&cible.join("demo")).unwrap()["continuite"], false);
        assert!(valider(&cible.join("demo"), &a).is_err());
        inscrire(&registre(&d).join("arret-g1"), "stop").unwrap();
        assert_eq!(consulter(&d).unwrap()["continuite"], false);
        assert!(traiter(&d, &["v1", "pause", "demo", "1", "3", &n, "terminal", id]).is_err());
    }
    #[test]
    fn frein_et_validation_manquante_priment() {
        let (_t, d, b) = restaurations();
        let mut a = accord(&d);
        a["demande"]["dossier"] = json!("a".repeat(64));
        assert!(valider(&d, &a).is_err());
        let a = accord(&d);
        inscrire(&d.join("arret-g1"), "stop").unwrap();
        assert!(valider(&d, &a).is_err());
        valider(&b, &accord(&b)).unwrap();
        fs::remove_file(cap::habilitation::racine(&b).join("validation")).unwrap();
        assert!(!consulter(&b).unwrap()["continuite"].as_bool().unwrap());
    }
    fn intention(m: &str, dest: &str) -> Value {
        json!({"id":{"mission":m,"generation":1,"destination":dest,"operation":"OP-42","tentative":"T01"},
         "inventaire":"a".repeat(64),"precedent":null,"observation":{"type":"intention"}})
    }
    fn observer(d: &Path, x: &Value) -> Resultat<cap::registre::Synthese> {
        let s = x.to_string();
        cap::registre::ajouter(d, &s, &empreinte(s.as_bytes()))
    }
    #[test]
    fn index_multi_missions_et_destinations_sans_repetition() {
        let (_t, d) = exemple();
        amorcer(&d);
        let mut a = intention("alpha", "depot-A");
        let b = intention("beta", "depot-A");
        let c = intention("alpha", "depot-B");
        let h = observer(&d, &a).unwrap().lignes[0].preuve.clone();
        observer(&d, &b).unwrap();
        observer(&d, &c).unwrap();
        assert_eq!(observer(&d, &a).unwrap().observations, 3);
        a["precedent"] = h.into();
        a["observation"] = json!({"type":"cloture","executant":true,"relais":true,"files_vides":false,"programmations":true,"absence_apres_cloture":true});
        let v = observer(&d, &a).unwrap();
        assert_eq!(v.lignes[0].etat, "incertain");
        a["observation"]["files_vides"] = true.into();
        assert!(observer(&d, &a).is_err());
        a["precedent"] = v.lignes[0].preuve.clone().into();
        let v = observer(&d, &a).unwrap();
        assert_eq!(v.lignes[0].etat, "reexamen");
        a["precedent"] = v.lignes[0].preuve.clone().into();
        a["observation"] = json!({"type":"recu","empreinte":"c".repeat(64)});
        let v = observer(&d, &a).unwrap();
        assert_eq!(v.lignes[0].etat, "rattache");
        assert!(v.lignes.iter().all(|l| !l.relance));
        assert!(v.lignes[1..].iter().all(|l| l.etat == "intention_seule"));
        a["precedent"] = v.lignes[0].preuve.clone().into();
        assert!(observer(&d, &a).is_err());
        let root = d.parent().unwrap();
        let kit = root.join("index.cap");
        let cible = root.join("nouveau");
        let h = secours::exporter(&d, &kit).unwrap();
        secours::restaurer(&cible, &kit, &h).unwrap();
        let copie = cible.join("demo");
        assert_eq!(
            cap::registre::lire_index(&copie).unwrap().empreinte,
            v.empreinte
        );
        assert!(cap::habilitation::demander(&copie).is_ok());
        fs::remove_file(cible.join("Operations/000002.json")).unwrap();
        assert!(cap::registre::lire_index(&copie).is_err());
        assert!(cap::habilitation::demander(&copie).is_err());
    }
    #[test]
    fn doute_local_sans_effet_sur_autre_mission() {
        let (_t, d, b) = restaurations();
        let a = accord(&d);
        observer(&d, &intention("demo", "depot-B")).unwrap();
        assert!(valider(&d, &a).is_err());
        assert!(cap::habilitation::demander(&d).is_err());
        observer(&b, &intention("autre", "depot-A")).unwrap();
        assert!(cap::habilitation::demander(&b).is_ok());
        let mut faux = intention("autre", "../privé");
        assert!(observer(&b, &faux).is_err());
        faux["id"]["destination"] = "depot-C".into();
        assert!(cap::registre::ajouter(&b, &faux.to_string(), "invalide").is_err());
    }

    #[test]
    fn essai_du_kit_sur_destination_vide_ou_occupee() {
        let (_t, d) = exemple();
        amorcer(&d);
        let root = d.parent().unwrap();
        let kit = root.join("essai.cap");
        let h = secours::exporter(&d, &kit).unwrap();
        let cible = root.join("neuf");
        assert!(secours::tester(&cible, &kit, "faux").is_err());
        let v = secours::tester(&cible, &kit, &h).unwrap();
        assert_eq!(v["destinationLibre"], true);
        assert!(v["bilan"]["restauration"].as_bool().unwrap());
        assert!(!cible.exists());
        assert_eq!(
            secours::tester(root, &kit, &h).unwrap()["destinationLibre"],
            false
        );
        assert!(consulter(&d).unwrap()["continuite"].as_bool().unwrap());
    }
}
