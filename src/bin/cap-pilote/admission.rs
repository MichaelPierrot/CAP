//! Réservé à la première création dans une destination absente.
//! Aucune tentative automatique en cas d'intention orpheline.
use cap::{
    Erreur, Resultat, Validite,
    document::{self, PIECES},
    empreinte,
    systeme::*,
};
use rusqlite::{TransactionBehavior, params};
use std::path::Path;

fn valider(lot: &Path, attendue: &str) -> Resultat<Vec<(String, String)>> {
    let liste = lire(&lot.join("INVENTAIRE"))?;
    if empreinte(liste.as_bytes()) != attendue {
        return Err("Inventaire non conforme".into());
    }
    let mut pieces = Vec::new();
    let mut verifie = String::new();
    for nom in PIECES {
        let valeur = lire(&lot.join(nom))?;
        let sha = empreinte(valeur.as_bytes());
        verifie.push_str(&format!("{sha}  {nom}\n"));
        pieces.push((valeur, sha));
    }
    if liste != verifie {
        return Err("Copie manquante ou altérée".into());
    }
    Ok(pieces)
}
fn valide(debut: u64, fin: u64) -> bool {
    let n = maintenant();
    fin.saturating_sub(debut) <= 900
        && Validite {
            plage: Some((n.saturating_sub(2), n.saturating_add(2))),
            debut,
            fin,
        }
        .certaine()
}
// Le profil de test ordinaire ne dispose pas de la commande d’admission.
// Cette ouverture minimale ne sert qu’aux jeux de données temporaires.
pub(super) fn base_neuve(chemin: &Path) -> Resultat<rusqlite::Connection> {
    #[cfg(feature = "admission")]
    {
        cap::sql::ouvrir(chemin, cap::sql::Acces::Creation)
    }
    #[cfg(all(test, not(feature = "admission")))]
    {
        Ok(rusqlite::Connection::open(chemin)?)
    }
}
pub fn admettre(dir: &Path, lot: &Path, sha: &str, debut: u64, fin: u64) -> Resultat<bool> {
    let t0 = continu();
    let pieces = valider(lot, sha)?;
    if !valide(debut, fin) {
        return Err("Fenêtre locale de validation fermée".into());
    }
    let parent = dir.parent().ok_or("Dossier absent")?;
    if !parent.try_exists()? {
        creer_prive(parent)?;
    }
    prive(parent)?;
    creer_prive(dir)
        .map_err(|_| "Destination déjà réservée ou indisponible. Consulter le reçu.")?;
    let mut db = base_neuve(&dir.join("missions.sqlite"))?;
    let intention = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for ligne in cap_coeur::sql::SCHEMA_V1.lines() {
        intention.execute(ligne, [])?;
    }
    intention.execute(
        "INSERT INTO mission VALUES('demo',1,'consultation',1,0)",
        [],
    )?;
    intention.execute("INSERT INTO intention VALUES('DEMO-DOC-01','DEMO-T01','Cap lot 1, dossier local privé',?1,1,0,?2,'cap-pilote',strftime('%FT%T+00:00','now'))",params![sha,fin])?;
    intention.commit()?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for (nom, (valeur, h)) in PIECES.iter().zip(&pieces) {
        tx.execute(
            "INSERT INTO pieces VALUES(?1,?2,?3)",
            params![nom, valeur, h],
        )?;
    }
    if tx.execute(cap_coeur::sql::ADMISSION_V1, [sha])? != 1 {
        return Err(Erreur::Conflit);
    }
    tx.execute("INSERT INTO recu SELECT operation,essai,?1,base,0,1,strftime('%FT%T+00:00','now') FROM intention WHERE operation='DEMO-DOC-01'",[&pieces[1].1])?;
    tx.execute("INSERT INTO journal SELECT 1,'DEMO-C01','admission','Mac local',NULL,enregistrement,effet FROM intention JOIN recu USING(operation)",[])?;
    document::verifier(&tx)?;
    if bloque(dir) || !valide(debut, fin) || continu().saturating_sub(t0) > 10_000_000_000 {
        return Err("Admission suspendue".into());
    }
    tx.commit()?;
    Ok(sauvegarder(&db, &dir.join("sauvegarde-1.sqlite")))
}
pub(super) fn sauvegarder(db: &rusqlite::Connection, cible: &Path) -> bool {
    cible
        .to_str()
        .is_some_and(|p| db.execute("VACUUM INTO ?1", [p]).is_ok())
}
