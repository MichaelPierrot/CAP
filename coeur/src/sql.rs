//! Ouverture bornée de SQLite. Une consultation ne crée jamais de fichier.
use crate::{Erreur, Resultat};
use rusqlite::{Connection, OpenFlags, config::DbConfig};
use std::{
    path::Path,
    time::{Duration, Instant},
};

pub const SCHEMA_V1: &str = include_str!("schema.sql");
pub const ADMISSION_V1: &str = include_str!("admission.sql");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acces {
    Lecture,
    Ecriture,
    #[cfg(feature = "admission")]
    Creation,
}

pub fn ouvrir(path: &Path, acces: Acces) -> Resultat<Connection> {
    ouvrir_depuis(path, acces, Instant::now())
}

fn restant(debut: Instant) -> Duration {
    Duration::from_secs(1).saturating_sub(debut.elapsed())
}

/// La consultation et son bilan de repli partagent la même seconde d'attente.
/// À expiration SQLite peut encore réussir immédiatement, sans nouvelle attente.
pub fn lecture_depuis(path: &Path, debut: Instant) -> Resultat<Connection> {
    let db = ouvrir_depuis(path, Acces::Lecture, debut)?;
    // La lecture du schéma peut déjà avoir consommé une partie du budget.
    db.busy_timeout(restant(debut))?;
    Ok(db)
}

fn ouvrir_depuis(path: &Path, acces: Acces, debut: Instant) -> Resultat<Connection> {
    let mode = match acces {
        Acces::Lecture => OpenFlags::SQLITE_OPEN_READ_ONLY,
        Acces::Ecriture => OpenFlags::SQLITE_OPEN_READ_WRITE,
        #[cfg(feature = "admission")]
        Acces::Creation => OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
    };
    let db = Connection::open_with_flags(path, mode | OpenFlags::SQLITE_OPEN_NOFOLLOW)?;
    // Attente bornée sous la limite monotone des ordres. Aucun renvoi.
    db.busy_timeout(match acces {
        Acces::Lecture => restant(debut),
        Acces::Ecriture => Duration::from_secs(3),
        #[cfg(feature = "admission")]
        Acces::Creation => Duration::from_secs(1),
    })?;
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    if acces == Acces::Lecture {
        db.pragma_update(None, "query_only", true)?;
    } else {
        db.pragma_update(None, "synchronous", "FULL")?;
    }
    #[cfg(feature = "admission")]
    if acces == Acces::Creation {
        return Ok(db);
    }
    verifier_schema(&db)?;
    Ok(db)
}

pub(crate) fn verifier_schema(db: &Connection) -> Resultat<()> {
    let version: u32 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
    // Vérifier les définitions du format fermé, indépendamment de leur ordre.
    // Les index automatiques sans SQL sont créés par les contraintes des tables.
    let mut attendus: std::collections::BTreeSet<_> = SCHEMA_V1.lines().skip(1).collect();
    let mut stmt = db.prepare("SELECT sql FROM main.sqlite_schema WHERE sql IS NOT NULL")?;
    let mut lignes = stmt.query([])?;
    while let Some(ligne) = lignes.next()? {
        if !attendus.remove(
            ligne
                .get_ref(0)?
                .as_str()
                .map_err(|_| Erreur::Refus("Définition SQL invalide"))?,
        ) {
            return Err(Erreur::Refus("Définition SQL inattendue"));
        }
    }
    if version != 1 || !attendus.is_empty() {
        return Err(Erreur::Refus(
            "Schéma inconnu, aucune migration automatique",
        ));
    }
    Ok(())
}

#[test]
fn schema_incomplet_malgre_la_version() {
    for instruction in [
        "DROP TABLE recu",
        "DROP TRIGGER garder_journal",
        "ALTER TABLE mission ADD COLUMN x TEXT",
    ] {
        let db = Connection::open_in_memory().unwrap();
        for s in SCHEMA_V1.lines() {
            db.execute(s, []).unwrap();
        }
        verifier_schema(&db).unwrap();
        db.execute(instruction, []).unwrap();
        assert!(verifier_schema(&db).is_err());
    }
}
