//! Fiches déclaratives locales. Aucun ordre, aucune lecture des pièces citées.
//! La révision précédente et son empreinte lient la saisie à la version relue.
mod conservation;
use crate::catalogue::{Erreur, identifiant};
use cap_coeur::empreinte;
use cap_systeme::{creer_fichier, creer_prive, prive};
use rusqlite::{Connection, OpenFlags, Transaction, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{io::ErrorKind, path::Path, time::Duration};

type Resultat<T> = Result<T, Erreur>;
const MAX_FICHES: usize = 500;
const SCHEMA: &str = "CREATE TABLE suivi_v1 (
          id TEXT NOT NULL, revision INTEGER NOT NULL, date TEXT NOT NULL,
          contenu TEXT NOT NULL CHECK(length(CAST(contenu AS BLOB))<=24576),
          sceau TEXT NOT NULL, PRIMARY KEY(id,revision)
        ) STRICT";

// Une réponse décrit uniquement la version précédente. Elle ne constitue
// jamais une autorisation d’exécution, ni une lecture de la source citée.
#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Choix {
    Accepter,
    Refuser,
    Corriger,
    Reporter,
}
#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Arbitrage {
    choix: Choix,
    destination: String,
    auteur: String,
    cible: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fiche {
    id: String,
    revision: u32,
    parent: String,
    titre: String,
    objet: String,
    responsable: String,
    resultat: String,
    changement: String,
    preuve: String,
    passage: String,
    decision: String,
    suite: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    arbitrage: Option<Arbitrage>,
}
impl Fiche {
    fn verifier_reponse(&self, avant: &Self) -> Resultat<()> {
        if self.arbitrage.is_some()
            && (avant
                .arbitrage
                .as_ref()
                .is_some_and(|a| a.choix != Choix::Reporter)
                || self.titre != avant.titre
                || self.objet != avant.objet
                || self.responsable != avant.responsable
                || self.resultat != avant.resultat
                || self.changement != avant.changement
                || self.preuve != avant.preuve
                || self.passage != avant.passage
                || self.decision != avant.decision
                || self.suite != avant.suite)
        {
            return Err(Erreur::Repere);
        }
        Ok(())
    }

    fn verifier(&self) -> Resultat<()> {
        if !identifiant(&self.id)
            || self.revision == 0
            || self.titre.trim().is_empty()
            || self.objet.trim().is_empty()
            || if self.revision == 1 {
                !self.parent.is_empty()
            } else {
                !cap_coeur::observations::sha(&self.parent)
            }
        {
            return Err(Erreur::Format);
        }
        if let Some(a) = &self.arbitrage
            && (self.revision < 2
                || a.cible != self.parent
                || self.decision.trim().is_empty()
                || a.auteur.trim().is_empty()
                || a.auteur.encode_utf16().count() > 95
                || a.auteur.chars().any(char::is_control)
                || a.destination.trim().is_empty()
                || a.destination.encode_utf16().count() > 120
                || a.destination.chars().any(char::is_control))
        {
            return Err(Erreur::Format);
        }
        for (s, n, multi) in [
            (&self.titre, 95, false),
            (&self.objet, 350, true),
            (&self.responsable, 95, false),
            (&self.resultat, 600, true),
            (&self.changement, 350, true),
            (&self.preuve, 350, false),
            (&self.passage, 600, true),
            (&self.decision, 350, true),
            (&self.suite, 350, true),
        ] {
            if s.encode_utf16().count() > n
                || s.chars()
                    .any(|c| c.is_control() && !(multi && matches!(c, '\n' | '\t')))
            {
                return Err(Erreur::Format);
            }
        }
        Ok(())
    }
}
fn connexion(dir: &Path, ecriture: bool, creation: bool) -> Resultat<Connection> {
    if ecriture
        && (cap_systeme::interdit(&dir.join("lecture-seule"))
            || cap_systeme::interdit(&dir.join("manifeste.json")))
    {
        return Err(Erreur::Repere);
    }
    if creation && !dir.try_exists()? {
        match creer_prive(dir) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(e.into()),
            _ => {}
        }
    }
    prive(dir)?;
    let chemin = dir.join("suivi.sqlite");
    let mut nouveau = false;
    if creation && !chemin.try_exists()? {
        match creer_fichier(&chemin) {
            Ok(_) => nouveau = true,
            Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(e.into()),
            _ => {}
        }
    }
    let meta = chemin.symlink_metadata()?;
    if !meta.is_file() {
        return Err(Erreur::Format);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.nlink() != 1 || meta.mode() & 0o077 != 0 {
            return Err(Erreur::Format);
        }
    }
    let acces = if ecriture {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let c = Connection::open_with_flags(chemin, acces | OpenFlags::SQLITE_OPEN_NOFOLLOW)?;
    c.busy_timeout(Duration::from_secs(2))?;
    c.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA temp_store=MEMORY;")?;
    if ecriture {
        c.execute_batch("PRAGMA synchronous=FULL;")?;
    }
    if nouveau {
        c.execute_batch(SCHEMA)?;
    }
    Ok(c)
}
fn sceau(date: &str, contenu: &str) -> String {
    empreinte(format!("suivi-v1\n{date}\n{contenu}").as_bytes())
}
struct Ligne {
    id: String,
    revision: u32,
    date: String,
    contenu: String,
    sceau: String,
}
impl Ligne {
    fn lire(r: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            revision: r.get(1)?,
            date: r.get(2)?,
            contenu: r.get(3)?,
            sceau: r.get(4)?,
        })
    }
    fn verifier(&self, parent: Option<&Self>) -> Resultat<Fiche> {
        let f: Fiche = serde_json::from_str(&self.contenu)?;
        f.verifier()?;
        let lie = match parent {
            None => self.revision == 1,
            Some(p) => p.revision.checked_add(1) == Some(self.revision) && p.sceau == f.parent,
        };
        if !lie
            || f.id != self.id
            || f.revision != self.revision
            || self.sceau != sceau(&self.date, &self.contenu)
        {
            return Err(Erreur::Repere);
        }
        Ok(f)
    }
    fn recu(&self, f: &Fiche) -> Value {
        json!({"fiche":f,"date":self.date,"sceau":self.sceau})
    }
}
// Un seul instantané pour le schéma et la chaîne entière. En mémoire,
// conserver seulement la dernière révision vérifiée de chaque fiche.
fn historique(tx: &Transaction<'_>) -> Resultat<Vec<(Ligne, Fiche)>> {
    let (n, schema): (i64, Option<String>) = tx.query_row(
        "SELECT count(*),min(sql) FROM sqlite_schema WHERE name NOT GLOB 'sqlite_*'",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if n != 1 || schema.as_deref() != Some(SCHEMA) {
        return Err(Erreur::Format);
    }
    let mut q =
        tx.prepare("SELECT id,revision,date,contenu,sceau FROM suivi_v1 ORDER BY id,revision")?;
    let mut resultat: Vec<(Ligne, Fiche)> = Vec::new();
    for ligne in q.query_map([], Ligne::lire)? {
        let l = ligne?;
        if let Some(dernier) = resultat.last_mut().filter(|(p, _)| p.id == l.id) {
            let f = l.verifier(Some(&dernier.0))?;
            f.verifier_reponse(&dernier.1)?;
            *dernier = (l, f);
        } else {
            if resultat.len() >= MAX_FICHES {
                return Err(Erreur::Format);
            }
            let f = l.verifier(None)?;
            resultat.push((l, f));
        }
    }
    Ok(resultat)
}
fn liste(dir: &Path) -> Resultat<Value> {
    if matches!(dir.symlink_metadata(),Err(e) if e.kind()==ErrorKind::NotFound) {
        return Ok(json!([]));
    }
    let mut c = connexion(dir, false, false)?;
    let tx = c.transaction()?;
    Ok(Value::Array(
        historique(&tx)?
            .into_iter()
            .map(|(l, f)| l.recu(&f))
            .collect(),
    ))
}
fn enregistrer(dir: &Path, brut: &str) -> Resultat<Value> {
    let f: Fiche = serde_json::from_str(brut)?;
    f.verifier()?;
    let contenu = serde_json::to_string(&f)?;
    let mut c = connexion(dir, true, f.revision == 1)?;
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let fiches = historique(&tx)?;
    if let Some((ligne, ancienne)) = fiches.iter().find(|(l, _)| l.id == f.id) {
        if ligne.contenu == contenu {
            return Ok(ligne.recu(ancienne));
        }
        if ligne.revision.checked_add(1) != Some(f.revision) || ligne.sceau != f.parent {
            return Ok(json!({"conflit":true}));
        }
        f.verifier_reponse(ancienne)?;
    } else if f.revision != 1 || fiches.len() >= MAX_FICHES {
        return Ok(json!({"conflit":true}));
    }
    let date: String = tx.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| {
        r.get(0)
    })?;
    let sceau = sceau(&date, &contenu);
    tx.execute(
        "INSERT INTO suivi_v1(id,revision,date,contenu,sceau) VALUES (?,?,?,?,?)",
        params![f.id, f.revision, date, contenu, sceau],
    )?;
    tx.commit()?;
    Ok(json!({"fiche":f,"date":date,"sceau":sceau}))
}
pub fn traiter(dir: &Path, args: &[&str]) -> Resultat<Value> {
    match args {
        ["suivi", "liste"] => liste(dir),
        ["suivi", "sauvegarder"] | ["suivi", "restaurer", _] => conservation::traiter(dir, args),
        ["suivi", "enregistrer", s] if s.len() <= 24576 => enregistrer(dir, s),
        _ => Err(Erreur::Format),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn exemple() -> Value {
        json!({"id":uuid::Uuid::new_v4(),"revision":1,"parent":"","titre":"Atlas","objet":"Comparer les éditions","responsable":"Édith","resultat":"Page retrouvée","changement":"","preuve":"Atlas v1 · p. 32","passage":"Premier\nextrait","decision":"","suite":"Relire la légende"})
    }
    #[test]
    fn reponses_bornees_a_la_version_et_reouverture() {
        for choix in ["accepter", "refuser", "corriger", "reporter"] {
            let d = tempfile::tempdir().unwrap();
            let p = d.path().canonicalize().unwrap().join("fiches");
            let mut a = exemple();
            a["decision"] = json!("Retenir cette édition ?");
            let v1 = enregistrer(&p, &a.to_string()).unwrap();
            a["revision"] = json!(2);
            a["parent"] = v1["sceau"].clone();
            a["arbitrage"] = json!({"choix":choix,"auteur":"Utilisateur local","destination":"Dossier témoin","cible":v1["sceau"]});
            let mut modifie = a.clone();
            modifie["passage"] = json!("Nouveau texte");
            assert!(enregistrer(&p, &modifie.to_string()).is_err());
            for (cle, val) in [
                ("destination", "  "),
                ("auteur", "\t"),
                ("cible", "autre"),
                ("choix", "executer"),
            ] {
                let mut faux = a.clone();
                faux["arbitrage"][cle] = json!(val);
                assert!(enregistrer(&p, &faux.to_string()).is_err());
            }
            let v2 = enregistrer(&p, &a.to_string()).unwrap();
            assert_eq!(enregistrer(&p, &a.to_string()).unwrap(), v2);
            assert_eq!(liste(&p).unwrap()[0], v2);
            let mut tardif = a.clone();
            tardif["arbitrage"]["destination"] = json!("Autre");
            assert_eq!(
                enregistrer(&p, &tardif.to_string()).unwrap()["conflit"],
                true
            );
            a["revision"] = json!(3);
            a["parent"] = v2["sceau"].clone();
            a["arbitrage"]["cible"] = v2["sceau"].clone();
            a["arbitrage"]["choix"] = json!("accepter");
            if choix == "reporter" {
                assert!(enregistrer(&p, &a.to_string()).is_ok());
            } else {
                assert!(enregistrer(&p, &a.to_string()).is_err());
                a.as_object_mut().unwrap().remove("arbitrage");
                a["preuve"] = json!("Deuxième édition");
                let v3 = enregistrer(&p, &a.to_string()).unwrap();
                assert!(v3["fiche"].get("arbitrage").is_none());
                assert_eq!(liste(&p).unwrap()[0], v3);
            }
        }
    }
    #[test]
    fn retour_apres_fermeture_et_conflit() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().canonicalize().unwrap().join("fiches");
        let mut a = exemple();
        assert_eq!(liste(&p).unwrap(), json!([]));
        assert!(!p.exists());
        let v1 = enregistrer(&p, &a.to_string()).unwrap();
        assert_eq!(liste(&p).unwrap()[0], v1);
        assert_eq!(enregistrer(&p, &a.to_string()).unwrap(), v1);
        let b = enregistrer(&p, &exemple().to_string()).unwrap();
        a["revision"] = json!(2);
        a["parent"] = v1["sceau"].clone();
        a["suite"] = json!("Comparer les échelles");
        let v2 = enregistrer(&p, &a.to_string()).unwrap();
        assert_eq!(v2["fiche"], a);
        a["suite"] = json!("Proposition concurrente");
        assert_eq!(enregistrer(&p, &a.to_string()).unwrap()["conflit"], true);
        a["revision"] = json!(3);
        assert_eq!(enregistrer(&p, &a.to_string()).unwrap()["conflit"], true);
        let fiches = liste(&p).unwrap();
        let fiches = fiches.as_array().unwrap();
        assert!(fiches.len() == 2 && fiches.contains(&v2) && fiches.contains(&b));
        let c = connexion(&p, true, false).unwrap();
        assert_eq!(
            c.query_row("SELECT count(*) FROM suivi_v1", [], |r| r.get::<_, u32>(0))
                .unwrap(),
            3
        );
        c.execute("UPDATE suivi_v1 SET date='ancienne' WHERE revision=2", [])
            .unwrap();
        assert!(liste(&p).is_err());
    }
    #[test]
    fn concurrence_et_disparition_du_stockage() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().canonicalize().unwrap().join("fiches");
        let mut a = exemple();
        let v1 = enregistrer(&p, &a.to_string()).unwrap();
        a["revision"] = json!(2);
        a["parent"] = v1["sceau"].clone();
        let absent = p.with_file_name("absent");
        assert!(enregistrer(&absent, &a.to_string()).is_err());
        assert!(!absent.exists());
        let barriere = std::sync::Barrier::new(2);
        let resultats = std::thread::scope(|s| {
            let travail = |suite: &str| {
                let mut b = a.clone();
                b["suite"] = json!(suite);
                barriere.wait();
                enregistrer(&p, &b.to_string()).unwrap()
            };
            let autre = s.spawn(move || travail("Seconde proposition"));
            [travail("Première proposition"), autre.join().unwrap()]
        });
        let elu = &liste(&p).unwrap()[0];
        assert_eq!(elu["fiche"]["revision"], 2);
        assert!(resultats.contains(elu) && resultats.contains(&json!({"conflit":true})));
    }
    #[test]
    fn historique_incomplet_ou_modifie() {
        for cause in ["contenu", "lacune", "parent", "structure"] {
            let d = tempfile::tempdir().unwrap();
            let p = d.path().canonicalize().unwrap().join("fiches");
            let mut a = exemple();
            for revision in 1..=3 {
                a["revision"] = json!(revision);
                let r = enregistrer(&p, &a.to_string()).unwrap();
                a["parent"] = r["sceau"].clone();
            }
            a["revision"] = json!(4);
            let c = connexion(&p, true, false).unwrap();
            match cause {
                "contenu" => {
                    c.execute("UPDATE suivi_v1 SET contenu='{}' WHERE revision=1", [])
                        .unwrap();
                }
                "lacune" => {
                    c.execute("DELETE FROM suivi_v1 WHERE revision=2", [])
                        .unwrap();
                }
                "parent" => {
                    // Le contenu initial et son propre sceau sont cohérents entre eux,
                    // mais cette révision ne correspond plus au parent de la deuxième.
                    let mut b = exemple();
                    b["id"] = a["id"].clone();
                    b["titre"] = json!("Autre contenu");
                    let t = serde_json::to_string(&serde_json::from_value::<Fiche>(b).unwrap())
                        .unwrap();
                    let date: String = c
                        .query_row("SELECT date FROM suivi_v1 WHERE revision=1", [], |r| {
                            r.get(0)
                        })
                        .unwrap();
                    c.execute(
                        "UPDATE suivi_v1 SET contenu=?,sceau=? WHERE revision=1",
                        params![t, sceau(&date, &t)],
                    )
                    .unwrap();
                }
                _ => c.execute_batch("CREATE TABLE autre (i INTEGER)").unwrap(),
            }
            drop(c);
            assert!(liste(&p).is_err(), "{cause}");
            assert!(enregistrer(&p, &a.to_string()).is_err(), "{cause}");
            assert!(enregistrer(&p, &exemple().to_string()).is_err(), "{cause}");
        }
    }
    #[test]
    fn entrees_invalides_sans_effet() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().canonicalize().unwrap().join("fiches");
        for (k, v) in [
            ("ordre", "executer"),
            ("id", "../copie"),
            ("titre", " "),
            ("titre", "a\nb"),
            ("parent", "absent"),
            ("suite", &"a".repeat(351)),
        ] {
            let mut a = exemple();
            a[k] = json!(v);
            assert!(enregistrer(&p, &a.to_string()).is_err())
        }
        assert!(!p.exists());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(d.path(), &p).unwrap();
            assert!(enregistrer(&p, &exemple().to_string()).is_err());
            assert!(!d.path().join("suivi.sqlite").exists());
        }
    }
}
