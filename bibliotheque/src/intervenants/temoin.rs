//! Témoin local conservé hors du dépôt et des sauvegardes. Une seule
//! autorité par mission. L'hôte doit protéger ce dossier d'un retour en arrière.
use super::{Modification, Resultat, base, consulter, empreinte, exiger, lire, sha};
use cap_systeme::{creer_fichier, creer_prive, prive, synchroniser};
use rusqlite::{Connection, TransactionBehavior, params};
use std::path::Path;
use uuid::Uuid;

const NOM: &str = "temoin.sqlite";

#[derive(Debug, PartialEq, Eq)]
pub enum Situation {
    Confirme,
    AvantEcriture(Uuid),
    ApresEcriture(Uuid),
}

struct Etat {
    operation: Uuid,
    courant: String,
    prochain: String,
}
impl Etat {
    fn sceau(&self) -> String {
        empreinte(
            format!(
                "temoin-v1\n{}\n{}\n{}",
                self.operation, self.courant, self.prochain
            )
            .as_bytes(),
        )
    }
    fn ecrire(&self, c: &Connection) -> Resultat<()> {
        exiger(
            c.execute(
                "INSERT OR REPLACE INTO temoin_v1 VALUES(1,?1,?2,?3,?4)",
                params![
                    self.operation.to_string(),
                    self.courant,
                    self.prochain,
                    self.sceau()
                ],
            )? == 1,
        )
    }
    fn charger(c: &Connection) -> Resultat<Self> {
        let (op, courant, prochain, sceau): (String, String, String, String) = c.query_row(
            "SELECT operation,courant,prochain,sceau FROM temoin_v1 WHERE id=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )?;
        let e = Self {
            operation: Uuid::parse_str(&op).map_err(|_| "Opération illisible")?,
            courant,
            prochain,
        };
        exiger(
            e.sceau() == sceau && sha(&e.courant) && (e.prochain.is_empty() || sha(&e.prochain)),
        )?;
        Ok(e)
    }

    fn situation(&self, actif: &Path) -> Resultat<Situation> {
        let db = super::connexion(actif, false)?;
        if self.prochain.is_empty() {
            lire(&db, &self.courant)?;
            return Ok(Situation::Confirme);
        }
        if lire(&db, &self.prochain).is_ok() {
            return Ok(Situation::ApresEcriture(self.operation));
        }
        lire(&db, &self.courant)?;
        Ok(Situation::AvantEcriture(self.operation))
    }
}

/// Seulement pour la création initiale, jamais pour réparer une perte du témoin.
pub fn initialiser(dir: &Path, actif: &Path, reference: &str) -> Resultat<()> {
    let (a, _) = lire(&super::connexion(actif, false)?, reference)?;
    exiger(a.generation == 1)?;
    let parent = dir.parent().ok_or("Emplacement manquant")?;
    prive(parent)?;
    exiger(parent.canonicalize()? == parent)?;
    creer_prive(dir)?;
    creer_fichier(&dir.join(NOM))?;
    let mut c = base(dir, NOM, true)?;
    let tx = c.transaction()?;
    tx.execute_batch("CREATE TABLE temoin_v1(id INTEGER PRIMARY KEY CHECK(id=1),operation TEXT NOT NULL,courant TEXT NOT NULL,prochain TEXT NOT NULL,sceau TEXT NOT NULL) STRICT;")?;
    Etat {
        operation: Uuid::new_v4(),
        courant: reference.into(),
        prochain: String::new(),
    }
    .ecrire(&tx)?;
    tx.commit()?;
    drop(c);
    synchroniser(dir)?;
    synchroniser(parent)?;
    Ok(())
}

pub fn diagnostic(dir: &Path, actif: &Path) -> Resultat<Situation> {
    let mut c = base(dir, NOM, false)?;
    let tx = c.transaction()?;
    Etat::charger(&tx)?.situation(actif)
}

/// L'hôte ne doit pas servir de vues mises en cache. Le verrou de lecture
/// couvre la relecture du dépôt. Un changement impose de jeter la vue.
pub fn vue(dir: &Path, actif: &Path) -> Resultat<serde_json::Value> {
    let mut c = base(dir, NOM, false)?;
    let tx = c.transaction()?;
    let e = Etat::charger(&tx)?;
    exiger(e.prochain.is_empty())?;
    consulter(actif, &e.courant)
}

pub fn annoncer(dir: &Path, actif: &Path, m: &Modification) -> Resultat<Uuid> {
    let mut c = base(dir, NOM, true)?;
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut e = Etat::charger(&tx)?;
    exiger(e.prochain.is_empty() && e.courant == m.avant && m.avant != m.apres)?;
    lire(&super::connexion(actif, false)?, &e.courant)?;
    e.operation = Uuid::new_v4();
    e.prochain = m.apres.clone();
    e.ecrire(&tx)?;
    tx.commit()?;
    Ok(e.operation)
}

/// Seulement après contrôle du mandat. Absence d'effet ou désaccord : suspendre.
pub fn confirmer(dir: &Path, actif: &Path, operation: Uuid) -> Resultat<()> {
    let mut c = base(dir, NOM, true)?;
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut e = Etat::charger(&tx)?;
    exiger(e.operation == operation && e.situation(actif)? == Situation::ApresEcriture(operation))?;
    e.courant = std::mem::take(&mut e.prochain);
    e.ecrire(&tx)?;
    tx.commit()?;
    Ok(())
}

/// Parcours ordinaire sous le témoin courant, pour un hôte à écrivain unique.
/// En cas d'erreur, consulter diagnostic avant toute nouvelle décision.
pub fn modifier(dir: &Path, actif: &Path, decision: super::Decision<'_>) -> Resultat<bool> {
    let e = Etat::charger(&base(dir, NOM, false)?)?;
    exiger(e.prochain.is_empty())?;
    let m = super::preparer(actif, &e.courant, decision)?;
    if m.avant == m.apres {
        return Ok(false);
    }
    let op = annoncer(dir, actif, &m)?;
    m.appliquer(actif)?;
    confirmer(dir, actif, op)?;
    Ok(true)
}

/// Retourne les deux références à conserver hors de la copie.
pub fn figer(dir: &Path, actif: &Path, neuf: &Path) -> Resultat<(String, String)> {
    let mut c = base(dir, NOM, false)?;
    let tx = c.transaction()?;
    let e = Etat::charger(&tx)?;
    exiger(e.prochain.is_empty())?;
    let contenu = super::archiver(actif, &e.courant, neuf)?;
    Ok((e.courant, contenu))
}

pub(super) fn reference(dir: &Path) -> Resultat<String> {
    let e = Etat::charger(&base(dir, NOM, false)?)?;
    exiger(e.prochain.is_empty())?;
    Ok(e.courant)
}
