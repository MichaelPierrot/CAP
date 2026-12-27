//! Format historique CAP013. Le décodage ne rétablit aucun pouvoir de commande.
use crate::{
    Resultat,
    bilan::{Bilan, Effet, orpheline},
    empreinte, mission, observations,
};
use rusqlite::{Connection, config::DbConfig};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub const MAX: u64 = 64 * 1024 * 1024;
pub const ENTETE: &[u8; 8] = b"CAP013\r\n";
pub const SUIVI: [&str; 5] = [
    "suivi-g1",
    "sortie-suivi-g1",
    "fin-suivi-g1",
    "arret-suivi-g1",
    "arret-g1",
];
pub type Traces = BTreeMap<String, String>;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifeste {
    pub version: u32,
    pub mission: String,
    pub generation: u64,
    pub capture: u64,
    pub sha256_sqlite: String,
    pub repere: String,
    pub bilan: Bilan,
    pub traces: Traces,
    pub registre: Traces,
    #[serde(default)]
    pub observations: Vec<String>,
}
pub fn decoder<'a>(data: &'a [u8], reference: &str) -> Resultat<(Manifeste, &'a [u8])> {
    if data.len() as u64 > MAX || empreinte(data) != reference {
        return Err("Empreinte extérieure absente ou non concordante".into());
    }
    if data.len() < 16 || !data.starts_with(ENTETE) {
        return Err("En-tête de secours inconnu".into());
    }
    let taille = u64::from_le_bytes(data[8..16].try_into().map_err(|_| "Taille absente")?);
    if taille >= (data.len() - 16) as u64 {
        return Err("Secours tronqué".into());
    }
    let (json, base) = data[16..].split_at(taille as usize);
    let m: Manifeste = serde_json::from_slice(json)?;
    if !matches!(m.version, 1 | 2)
        || (m.version == 1 && !m.observations.is_empty())
        || m.mission != "demo"
        || m.generation != 1
        || m.capture == 0
        || m.bilan.relance
        || (m.version == 1 && m.bilan.restauration)
        || m.sha256_sqlite != empreinte(base)
        || !base.starts_with(b"SQLite format 3\0")
    {
        return Err("Identité, format ou base non concordants".into());
    }
    Ok((m, base))
}
pub fn integrite(db: &Connection) -> Resultat<()> {
    let etat: String = db.query_one("PRAGMA integrity_check", [], |r| r.get(0))?;
    if etat != "ok" {
        return Err("Intégrité SQLite non confirmée".into());
    }
    Ok(())
}
/// Empreinte de la décision SQL. Les interdictions sont lues séparément.
/// Cette preuve couvre les identifiants, les reçus et les décisions
/// de ce lot local. Aucune livraison externe n'y est admise.
pub fn preuve(db: &Connection) -> Resultat<String> {
    let mut entree = String::from("cap-v1 demo g1 local sans livraison extérieure\n");
    for q in [
        "SELECT json_array(id,generation,etat,revision,version) FROM mission ORDER BY id",
        "SELECT json_array(seq,commande,action,canal,emission,reception,effet) FROM journal ORDER BY seq",
        "SELECT json_array(operation,essai,mandat,inventaire,generation,base,fin,executant,enregistrement) FROM intention ORDER BY operation",
        "SELECT json_array(operation,essai,empreinte,attendue,observee,obtenue,effet) FROM recu ORDER BY operation",
    ] {
        let mut s = db.prepare(q)?;
        for ligne in s.query_map([], |r| r.get::<_, String>(0))? {
            entree.push_str(&ligne?);
            entree.push('\n')
        }
    }
    Ok(empreinte(entree.as_bytes()))
}

/// Seule la date de capture situe cette lecture. Elle ne vaut pas contact
/// avec un exécutant ni ordre de restauration sur la machine courante.
#[derive(Serialize)]
pub struct Consultation {
    pub capture: u64,
    pub bilan: Bilan,
    pub vue: Option<mission::Vue>,
    pub observations: observations::Synthese,
}

/// L'appelant fournit une référence de confiance indépendante du fichier.
/// Aucun chemin, aucun changement de droits, aucune commande locale.
pub fn consulter(data: &[u8], reference: &str) -> Resultat<Consultation> {
    let (m, base) = decoder(data, reference)?;
    let observations = observations::analyser(&m.observations)?;
    let arret = m.traces.contains_key("arret-g1") || m.registre.contains_key("arret-g1");
    let mut bilan = Bilan::inconnu(arret, true);
    if m.bilan.arret != arret
        || m.bilan.operation != bilan.operation
        || m.bilan.tentative != bilan.tentative
    {
        return Err("Identité ou interdiction incohérente".into());
    }
    let mut db = Connection::open_in_memory()?;
    db.deserialize_read_exact("main", base, base.len(), true)?;
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    db.pragma_update(None, "temp_store", "MEMORY")?;
    db.pragma_update(None, "query_only", true)?;
    crate::sql::verifier_schema(&db)?;
    integrite(&db)?;
    if preuve(&db)? != m.repere {
        return Err("Historique du secours discordant".into());
    }
    let vue = if orpheline(&db)?.is_some() {
        bilan.effet = Effet::IntentionSeule;
        None
    } else {
        let mut vue = mission::instantane(&db, String::new(), false, || arret)?;
        vue.contact = None;
        bilan.effet = Effet::Rattache;
        bilan.revision = Some(vue.revision);
        Some(vue)
    };
    if m.bilan.revision != bilan.revision || m.bilan.effet != bilan.effet {
        return Err("Révision ou effet incohérent".into());
    }
    if !arret && m.bilan.autorite.incertaine() {
        bilan.autorite = m.bilan.autorite;
    }
    Ok(Consultation {
        capture: m.capture,
        bilan,
        vue,
        observations,
    })
}
