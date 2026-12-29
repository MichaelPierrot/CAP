//! Copie privée autonome. Une référence externe est nécessaire pour la relire.
//! Jamais de remplacement du suivi actif ni de remise en service d'un ordre.
use super::{Erreur, Resultat, connexion, historique};
use cap_coeur::{empreinte, observations::sha};
use cap_systeme::{
    Publication, creer_fichier, creer_prive, ouvrir_fichier, prive, publier_dossier, synchroniser,
};
use rusqlite::{
    Transaction,
    backup::{Backup, StepResult},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
};
use uuid::Uuid;

const BASE: &str = "suivi.sqlite";
const MANIFESTE: &str = "manifeste.json";
const COPIES: &str = "Cap-Demo-Copies-suivi-v1";
const REPRISES: &str = "Cap-Demo-Reprises-suivi-v1";
const MAX: u64 = 128 * 1024 * 1024;

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Tete {
    id: String,
    revision: u32,
    sceau: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifeste {
    schema: u32,
    generation: String,
    capture: String,
    octets: u64,
    sha256: String,
    fiches: usize,
    revisions: u64,
    tetes: Vec<Tete>,
}
fn exiger(b: bool) -> Resultat<()> {
    if b { Ok(()) } else { Err(Erreur::Repere) }
}
fn conteneur(parent: &Path, nom: &str, creer: bool) -> Resultat<PathBuf> {
    let d = parent.join(nom);
    if creer && !d.try_exists()? {
        match creer_prive(&d) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(e.into()),
            _ => {}
        }
    }
    prive(&d)?;
    exiger(d.canonicalize()? == d)?;
    Ok(d)
}
fn tetes(tx: &Transaction<'_>) -> Resultat<Vec<Tete>> {
    let t: Vec<_> = historique(tx)?
        .into_iter()
        .map(|(l, _)| Tete {
            id: l.id,
            revision: l.revision,
            sceau: l.sceau,
        })
        .collect();
    exiger(!t.is_empty())?;
    Ok(t)
}
fn controler(dir: &Path, attendu: &[Tete]) -> Resultat<()> {
    let mut c = connexion(dir, false, false)?;
    let tx = c.transaction()?;
    let bilan: String = tx.query_row("PRAGMA integrity_check(1)", [], |r| r.get(0))?;
    exiger(bilan == "ok" && tetes(&tx)? == attendu)
}
fn fichier(p: &Path, max: u64) -> Resultat<(fs::File, u64)> {
    let (f, n) = ouvrir_fichier(p)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let m = f.metadata()?;
        exiger(m.nlink() == 1 && m.mode() & 0o077 == 0)?;
    }
    exiger(n > 0 && n <= max)?;
    Ok((f, n))
}
fn mesurer(p: &Path, mut ecrire: impl Write) -> Resultat<(u64, String)> {
    let (mut f, n) = fichier(p, MAX)?;
    let mut bloc = [0; 65536];
    let mut h = Sha256::new();
    let mut total = 0;
    loop {
        let k = f.read(&mut bloc)?;
        if k == 0 {
            break;
        }
        total += k as u64;
        exiger(total <= n)?;
        h.update(&bloc[..k]);
        ecrire.write_all(&bloc[..k])?;
    }
    exiger(total == n)?;
    Ok((n, h.finalize().iter().map(|x| format!("{x:02x}")).collect()))
}
fn ecrire(p: &Path, b: &[u8]) -> Resultat<()> {
    let mut f = creer_fichier(p)?;
    f.write_all(b)?;
    f.sync_all()?;
    Ok(())
}
fn etape(d: &Path) -> Resultat<tempfile::TempDir> {
    let mut b = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        b.permissions(fs::Permissions::from_mode(0o700));
    }
    let tmp = b.prefix(".controle-").tempdir_in(d)?;
    prive(tmp.path())?;
    Ok(tmp)
}
fn publier(tmp: tempfile::TempDir, d: &Path) -> Resultat<bool> {
    synchroniser(tmp.path())?;
    let resultat = publier_dossier(tmp.path(), d)?;
    // Le répertoire a changé de nom. Ne plus agir sur son ancien chemin.
    let _ = tmp.keep();
    match resultat {
        Publication::Confirmee => Ok(true),
        Publication::DurabiliteInconnue => Ok(false),
    }
}
fn resume(m: &Manifeste, reference: &str, durable: bool, etat: &str) -> Value {
    json!({"reference":reference,"capture":m.capture,"fiches":m.fiches,"revisions":m.revisions,
    "generation":m.generation,"octets":m.octets,"sha256":m.sha256,"durable":durable,"etat":etat})
}
fn sauvegarder(dir: &Path) -> Resultat<Value> {
    let mut c = connexion(dir, false, false)?;
    let racine = conteneur(dir.parent().ok_or(Erreur::Format)?, COPIES, true)?;
    let tmp = etape(&racine)?;
    let p = tmp.path().join(BASE);
    let tx = c.transaction()?;
    let t = tetes(&tx)?;
    let capture: String = tx.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| {
        r.get(0)
    })?;
    let mut copie = connexion(tmp.path(), true, true)?;
    exiger(Backup::new(&tx, &mut copie)?.step(-1)? == StepResult::Done)?;
    tx.commit()?;
    let mode: String = copie.query_row("PRAGMA journal_mode=DELETE", [], |r| r.get(0))?;
    exiger(mode == "delete")?;
    drop(copie);
    controler(tmp.path(), &t)?;
    exiger(fs::read_dir(tmp.path())?.count() == 1)?;
    let (octets, sha256) = mesurer(&p, std::io::sink())?;
    fichier(&p, MAX)?.0.sync_all()?;
    let m = Manifeste {
        schema: 1,
        generation: Uuid::new_v4().to_string(),
        capture,
        octets,
        sha256,
        fiches: t.len(),
        revisions: t.iter().map(|x| u64::from(x.revision)).sum(),
        tetes: t,
    };
    let octets = serde_json::to_vec(&m)?;
    let reference = empreinte(&octets);
    ecrire(&tmp.path().join(MANIFESTE), &octets)?;
    let chemin = racine.join(&reference);
    let durable = publier(tmp, &chemin)?;
    // Le reçu n'est émis qu'après une nouvelle lecture de la destination.
    let (relu, _) = lire_manifeste(&chemin, &reference)?;
    verifier_octets(&chemin, &relu, std::io::sink())?;
    Ok(resume(&relu, &reference, durable, "capture"))
}
fn lire_manifeste(dir: &Path, reference: &str) -> Resultat<(Manifeste, Vec<u8>)> {
    prive(dir)?;
    exiger(dir.canonicalize()? == dir && fs::read_dir(dir)?.count() == 2)?;
    let (f, n) = fichier(&dir.join(MANIFESTE), 256 * 1024)?;
    let mut b = Vec::new();
    f.take(n + 1).read_to_end(&mut b)?;
    exiger(b.len() as u64 == n && empreinte(&b) == reference)?;
    let m: Manifeste = serde_json::from_slice(&b)?;
    exiger(
        m.schema == 1
            && super::identifiant(&m.generation)
            && sha(&m.sha256)
            && m.fiches == m.tetes.len()
            && m.revisions == m.tetes.iter().map(|x| u64::from(x.revision)).sum::<u64>(),
    )?;
    Ok((m, b))
}
fn verifier_octets(dir: &Path, m: &Manifeste, sortie: impl Write) -> Resultat<()> {
    let (n, h) = mesurer(&dir.join(BASE), sortie)?;
    exiger(n == m.octets && h == m.sha256)
}
fn comparer(actif: &Path, m: &Manifeste) -> Resultat<&'static str> {
    let mut c = connexion(actif, false, false)?;
    let tx = c.transaction()?;
    let t = tetes(&tx)?;
    if t == m.tetes {
        return Ok("identique");
    }
    for a in &m.tetes {
        let raccord: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM suivi_v1 WHERE id=? AND revision=? AND sceau=?)",
            rusqlite::params![a.id, a.revision, a.sceau],
            |r| r.get(0),
        )?;
        if !raccord {
            return Ok("divergente");
        }
    }
    Ok("anterieure")
}
fn restaurer(dir: &Path, reference: &str) -> Resultat<Value> {
    exiger(sha(reference))?;
    let parent = dir.parent().ok_or(Erreur::Format)?;
    let source = conteneur(parent, COPIES, false)?.join(reference);
    let (m, b) = lire_manifeste(&source, reference)?;
    let racine = conteneur(parent, REPRISES, true)?;
    let cible = racine.join(reference);
    let tmp = etape(&racine)?;
    let mut f = creer_fichier(&tmp.path().join(BASE))?;
    verifier_octets(&source, &m, &mut f)?;
    f.sync_all()?;
    drop(f);
    // N'ouvrir avec SQLite que les octets déjà comparés à la référence fournie.
    controler(tmp.path(), &m.tetes)?;
    verifier_octets(tmp.path(), &m, std::io::sink())?;
    ecrire(&tmp.path().join(MANIFESTE), &b)?;
    ecrire(&tmp.path().join("lecture-seule"), reference.as_bytes())?;
    let etat = comparer(dir, &m).unwrap_or("indeterminee");
    let durable = publier(tmp, &cible)?;
    controler(&cible, &m.tetes)?;
    verifier_octets(&cible, &m, std::io::sink())?;
    Ok(resume(&m, reference, durable, etat))
}
pub(super) fn traiter(dir: &Path, args: &[&str]) -> Resultat<Value> {
    match args {
        ["suivi", "sauvegarder"] => sauvegarder(dir),
        ["suivi", "restaurer", reference] => restaurer(dir, reference),
        _ => Err(Erreur::Format),
    }
}

#[cfg(test)]
mod tests {
    use super::super::{enregistrer, liste, tests::exemple};
    use super::*;
    fn valider(v: &Value) -> &str {
        assert_eq!(v["durable"], true);
        v["reference"].as_str().unwrap()
    }
    #[test]
    fn deux_generations_sans_ecrasement() {
        let t = tempfile::tempdir().unwrap();
        let base = t.path().canonicalize().unwrap();
        let dir = base.join("suivi");
        assert!(sauvegarder(&dir).is_err());
        assert!(!dir.exists());
        let mut a = exemple();
        let un = enregistrer(&dir, &a.to_string()).unwrap();
        let debut = liste(&dir).unwrap();
        let premier = sauvegarder(&dir).unwrap();
        a["parent"] = un["sceau"].clone();
        a["revision"] = json!(2);
        a["resultat"] = json!("Résultat corrigé");
        enregistrer(&dir, &a.to_string()).unwrap();
        enregistrer(&dir, &exemple().to_string()).unwrap();
        let fin = liste(&dir).unwrap();
        let second = sauvegarder(&dir).unwrap();
        assert_ne!(premier["generation"], second["generation"]);
        assert_eq!(second["fiches"], 2);
        assert_eq!(second["revisions"], 3);
        let avant = fs::read(dir.join(BASE)).unwrap();
        for (r, etat, lignes) in [(&premier, "anterieure", debut), (&second, "identique", fin)] {
            let h = valider(r);
            let ret = restaurer(&dir, h).unwrap();
            assert_eq!(ret["etat"], etat);
            assert_eq!(valider(&ret), h);
            let copie = base.join(REPRISES).join(h);
            assert_eq!(liste(&copie).unwrap(), lignes);
            assert!(enregistrer(&copie, &exemple().to_string()).is_err());
            assert!(restaurer(&dir, h).is_err());
            assert_eq!(liste(&copie).unwrap(), lignes);
        }
        assert_eq!(fs::read(dir.join(BASE)).unwrap(), avant);
    }
    #[test]
    fn capture_avec_transaction_non_validee() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().canonicalize().unwrap().join("suivi");
        let a = exemple();
        let recu = enregistrer(&dir, &a.to_string()).unwrap();
        let c = connexion(&dir, true, false).unwrap();
        c.execute_batch(
            "PRAGMA journal_mode=WAL; BEGIN IMMEDIATE; UPDATE suivi_v1 SET contenu='{}'",
        )
        .unwrap();
        let r = sauvegarder(&dir).unwrap();
        c.execute_batch("ROLLBACK").unwrap();
        let h = valider(&r);
        assert_eq!(restaurer(&dir, h).unwrap()["etat"], "identique");
        assert_eq!(
            liste(&dir.parent().unwrap().join(REPRISES).join(h)).unwrap(),
            json!([recu])
        );
    }
    #[test]
    fn refus_alteration_ou_reference_etrangere() {
        for cause in ["base", "recu", "annexe", "identite", "lien"] {
            let t = tempfile::tempdir().unwrap();
            let base = t.path().canonicalize().unwrap();
            let d = base.join("suivi");
            enregistrer(&d, &exemple().to_string()).unwrap();
            let r = sauvegarder(&d).unwrap();
            let h = valider(&r);
            let copie = base.join(COPIES).join(h);
            match cause {
                "base" => fs::write(copie.join(BASE), b"tronquee").unwrap(),
                "recu" => fs::write(copie.join(MANIFESTE), b"{}").unwrap(),
                "annexe" => fs::write(copie.join("suivi.sqlite-wal"), b"reste").unwrap(),
                "lien" => {
                    fs::hard_link(copie.join(BASE), base.join("autre")).unwrap();
                }
                _ => {
                    let autre = sauvegarder(&d).unwrap();
                    fs::copy(
                        base.join(COPIES).join(valider(&autre)).join(MANIFESTE),
                        copie.join(MANIFESTE),
                    )
                    .unwrap();
                }
            }
            assert!(restaurer(&d, h).is_err(), "{cause}");
            assert!(restaurer(&d, "../").is_err());
            assert!(!base.join(REPRISES).join(h).exists());
        }
    }
    #[test]
    fn perte_du_profil_et_historiques_divergents() {
        let t = tempfile::tempdir().unwrap();
        let base = t.path().canonicalize().unwrap();
        let d = base.join("original");
        let mut a = exemple();
        enregistrer(&d, &a.to_string()).unwrap();
        let r = sauvegarder(&d).unwrap();
        let absent = base.join("vide");
        assert_eq!(
            restaurer(&absent, valider(&r)).unwrap()["etat"],
            "indeterminee"
        );
        assert!(!absent.exists());
        a["resultat"] = json!("Version différente");
        let autre = base.join("autre");
        enregistrer(&autre, &a.to_string()).unwrap();
        let r2 = sauvegarder(&d).unwrap();
        assert_eq!(
            restaurer(&autre, valider(&r2)).unwrap()["etat"],
            "divergente"
        );
    }
}
