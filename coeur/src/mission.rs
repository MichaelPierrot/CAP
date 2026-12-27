//! La prise du verrou exclusif précède la décision. Le superviseur ne le prend jamais.
//! Une erreur avant commit annule la transaction par RAII.
use crate::{
    Erreur, Etat, Ordre, PROTOCOLE, Resultat, Validite,
    document::{self, Document, Recu},
    transition,
};
use rusqlite::{Connection, TransactionBehavior, params};
use serde::Serialize;

#[derive(Serialize)]
struct Evenement {
    sequence: u64,
    commande: String,
    action: String,
    canal: String,
    emission: Option<String>,
    reception: String,
    effet: String,
}

#[derive(Serialize)]
pub struct Vue {
    protocole: u32,
    #[serde(rename = "finSuivi")]
    fin_suivi: String,
    suivi: &'static str,
    etat: &'static str,
    pub revision: u64,
    generation: u64,
    pub(crate) contact: Option<String>,
    #[serde(flatten)]
    document: Document,
    recu: Recu,
    journal: Vec<Evenement>,
}

fn courant(db: &Connection) -> Resultat<(Etat, u64)> {
    let (nom, rev): (String, u64) = db.query_one(
        "SELECT etat,revision FROM mission
         WHERE id='demo' AND generation=1 AND version=1 AND revision>0",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let etat = match nom.as_str() {
        "pause" => Etat::Pause,
        "consultation" => Etat::Consultation,
        _ => return Err(Erreur::Refus("État inconnu")),
    };
    Ok((etat, rev))
}

fn journal(db: &Connection, revision: u64, etat: Etat) -> Resultat<Vec<Evenement>> {
    let mut stmt = db.prepare(
        "SELECT seq,commande,action,canal,emission,reception,effet FROM journal ORDER BY seq DESC",
    )?;
    let events = stmt
        .query_map([], |r| {
            Ok(Evenement {
                sequence: r.get(0)?,
                commande: r.get(1)?,
                action: r.get(2)?,
                canal: r.get(3)?,
                emission: r.get(4)?,
                reception: r.get(5)?,
                effet: r.get(6)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut attendu = etat;
    if events.len() as u64 != revision {
        return Err(Erreur::Refus("Historique incomplet"));
    }
    for (i, e) in events.iter().enumerate() {
        if e.sequence != revision - i as u64 {
            return Err(Erreur::Refus("Séquence incohérente"));
        }
        if e.sequence > 1
            && (e.commande != format!("DEMO-G1-{}", e.sequence)
                || !matches!(e.canal.as_str(), "bureau" | "terminal"))
        {
            return Err(Erreur::Refus("Commande ou canal incohérent"));
        }
        attendu = match (e.sequence, e.action.as_str(), attendu) {
            (1, "admission", Etat::Consultation) if e.commande == "DEMO-C01" => Etat::Consultation,
            (2.., "pause", Etat::Pause) => Etat::Consultation,
            (2.., "confirmer-pause", Etat::Pause) => Etat::Pause,
            (2.., "reprendre", Etat::Consultation) => Etat::Pause,
            _ => return Err(Erreur::Refus("État et historique incompatibles")),
        };
    }
    Ok(events)
}

pub fn lire(
    db: &mut Connection,
    fin_suivi: String,
    enregistre: bool,
    bloque: impl Fn() -> bool,
) -> Resultat<Vue> {
    let tx = db.transaction()?;
    let vue = instantane(&tx, fin_suivi, enregistre, bloque)?;
    tx.commit()?;
    Ok(vue)
}
pub fn instantane(
    tx: &Connection,
    fin_suivi: String,
    enregistre: bool,
    bloque: impl Fn() -> bool,
) -> Resultat<Vue> {
    let (etat, revision) = courant(tx)?;
    let (document, recu) = document::verifier(tx)?;
    let journal = journal(tx, revision, etat)?;
    let contact = tx.query_one("SELECT strftime('%FT%T+00:00','now')", [], |r| r.get(0))?;
    let etat = if bloque() {
        "arrêt"
    } else if etat == Etat::Pause {
        "pause"
    } else {
        "consultation"
    };
    Ok(Vue {
        protocole: PROTOCOLE,
        fin_suivi,
        suivi: if enregistre { "enregistré" } else { "inconnu" },
        etat,
        revision,
        generation: 1,
        contact,
        document,
        recu,
        journal,
    })
}

pub struct Commande<'a> {
    pub action: &'a str,
    pub base: u64,
    pub emission: u64,
    pub canal: &'a str,
}

/// Contrat de continuité fourni par le système hôte. Ces deux opérations
/// s'exécutent sous le même verrou SQLite, avant toute confirmation.
pub trait Continuite {
    fn verifier(&self, db: &Connection, revision: u64) -> Resultat<()>;
    fn reserver(&self, db: &Connection, revision: u64) -> Resultat<()>;
    fn confirmer(&self, revision: u64) -> Resultat<()>;
}
#[derive(Debug, PartialEq, Eq)]
pub enum Issue {
    Confirmee,
    Supplantee,
    AVerifier,
}
/// L’horloge renvoie les secondes Unix et la durée monotone écoulée en ns.
pub fn appliquer(
    db: &mut Connection,
    c: Commande,
    registre: &impl Continuite,
    horloge: impl Fn() -> (u64, u64),
    bloque: impl Fn() -> bool,
) -> Resultat<Issue> {
    let (n, _) = horloge();
    if !matches!(c.canal, "bureau" | "terminal") {
        return Err("Canal inconnu".into());
    }
    let ordre = match c.action {
        "pause" => Ordre::Pause,
        "reprendre" => Ordre::Reprendre,
        _ => return Err("Ordre inconnu".into()),
    };
    let tx = db.transaction_with_behavior(TransactionBehavior::Exclusive)?;
    let (etat, rev) = courant(&tx)?;
    if rev != c.base {
        return Err(Erreur::Conflit);
    }
    let validite = |fin: u64| Validite {
        plage: Some((n.saturating_sub(1), fin.saturating_add(1))),
        debut: c.emission.saturating_sub(2),
        fin: c.emission.saturating_add(30),
    };
    let suite = transition(etat, ordre, 1, 1, rev, c.base, validite(horloge().0))?;
    if bloque() {
        return Err("Génération arrêtée".into());
    }
    registre.verifier(&tx, rev)?;
    if ordre == Ordre::Reprendre {
        document::verifier(&tx)?;
        journal(&tx, rev, etat)?;
    }
    let nom = if suite == Etat::Pause {
        "pause"
    } else {
        "consultation"
    };
    let lignes = tx.execute(
        "UPDATE mission SET etat=?1,revision=revision+1
        WHERE id='demo' AND revision=?2 AND generation=1 AND version=1",
        params![nom, c.base],
    )?;
    if lignes != 1 {
        return Err(Erreur::Conflit);
    }
    let ajouts = tx.execute(
        "INSERT INTO journal SELECT revision,'DEMO-G1-'||revision,?1,?2,
        strftime('%FT%T+00:00',?3,'unixepoch'),strftime('%FT%T+00:00',?4,'unixepoch'),
        strftime('%FT%T+00:00','now') FROM mission WHERE id='demo'",
        params![
            if etat == suite {
                "confirmer-pause"
            } else {
                c.action
            },
            c.canal,
            c.emission,
            n
        ],
    )?;
    if ajouts != 1 {
        return Err(Erreur::Conflit);
    }
    if ordre == Ordre::Reprendre {
        let (t, duree) = horloge();
        if !validite(t).certaine() || t < n || duree > 5_000_000_000 {
            return Err("Validité à reconfirmer".into());
        }
    }
    if bloque() {
        return Err("Ordre d’arrêt prioritaire".into());
    }
    // Décision durable avant la matérialisation SQL. Un échec après réservation
    // laisse un écart visible et bloque toute réutilisation de la révision.
    registre.reserver(&tx, rev + 1)?;
    if bloque() {
        return Err("Ordre d’arrêt prioritaire".into());
    }
    if ordre == Ordre::Reprendre {
        let (t, duree) = horloge();
        if !validite(t).certaine() || t < n || duree > 5_000_000_000 {
            return Err("Validité à reconfirmer".into());
        }
    }
    tx.commit()?;
    // Une ligne SQL est un fait historique. Son autorité requiert une seconde
    // publication après commit. L'arrêt ne dépend d'aucune de ces écritures.
    if bloque() {
        return Ok(Issue::Supplantee);
    }
    if registre.confirmer(rev + 1).is_err() {
        return Ok(Issue::AVerifier);
    }
    Ok(if bloque() {
        Issue::Supplantee
    } else {
        Issue::Confirmee
    })
}
