//! Même corpus en mémoire, même requête par mots, 20 UUID au maximum.
//! Une exécution par moteur pour isoler les pics mémoire.
use cap_bibliotheque::{Fiche, recherche::Recherche};
use rusqlite::{Connection, params};
use std::time::Instant;
use uuid::Uuid;
type Test<T> = Result<T, Box<dyn std::error::Error>>;

fn corpus() -> Vec<Fiche> {
    (1..=10000u128)
        .map(|i| {
            let champ = match i % 4 {
                0 => "Étude de l’océan, température de surface et courant marin.",
                1 => "Décisions publiques et politique du transport ferroviaire.",
                2 => "Architecture de façade, photographie et volume de l’édifice.",
                _ => "Calendrier des épreuves, championnat et résultats antérieurs.",
            };
            Fiche {
                id: Uuid::from_u128((4 << 76) | (2 << 62) | i),
                titre: format!("Dossier {i} secteur{}", i % 100),
                texte: format!(
                    "Énergie {} {} série{} {}",
                    champ.repeat(4),
                    if i == 123 { "cœur œuvre Æther" } else { "" },
                    i % 37,
                    i
                ),
            }
        })
        .collect()
}
fn plier(t: &str) -> String {
    t.replace('œ', "oe")
        .replace('Œ', "OE")
        .replace('æ', "ae")
        .replace('Æ', "AE")
}

trait Moteur {
    fn chercher(&self, texte: &str) -> Test<Vec<Uuid>>;
    fn retirer(&mut self, id: Uuid) -> Test<()>;
}
impl Moteur for Recherche {
    fn chercher(&self, t: &str) -> Test<Vec<Uuid>> {
        Ok(Recherche::chercher(self, t)?)
    }
    fn retirer(&mut self, id: Uuid) -> Test<()> {
        Ok(self.appliquer(&[], &[id])?)
    }
}
impl Moteur for Connection {
    fn chercher(&self, t: &str) -> Test<Vec<Uuid>> {
        let q = plier(t)
            .split_whitespace()
            .map(|m| format!("\"{}\"", m.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" AND ");
        let mut s = self.prepare("SELECT id FROM idx WHERE idx MATCH ?1 ORDER BY rank LIMIT 20")?;
        let ids = s.query_map([q], |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes))?;
        Ok(ids.collect::<Result<_, _>>()?)
    }
    fn retirer(&mut self, id: Uuid) -> Test<()> {
        // La production utilise une table source avec une clé indexée.
        let rowid = (id.as_u128() & 65535) as i64;
        assert_eq!(
            self.execute(
                "DELETE FROM idx WHERE rowid=?1 AND id=?2",
                params![rowid, id.as_bytes()]
            )?,
            1
        );
        Ok(())
    }
}
fn sqlite(fiches: &[Fiche]) -> Test<Connection> {
    let mut c = Connection::open_in_memory()?;
    c.execute_batch("CREATE VIRTUAL TABLE idx USING fts5(id UNINDEXED, titre, texte, tokenize='unicode61 remove_diacritics 2')")?;
    let tx = c.transaction()?;
    {
        let mut s = tx.prepare("INSERT INTO idx(id,titre,texte) VALUES(?1,?2,?3)")?;
        for f in fiches {
            s.execute(params![f.id.as_bytes(), plier(&f.titre), plier(&f.texte)])?;
        }
    }
    tx.commit()?;
    Ok(c)
}
fn main() -> Test<()> {
    let nom = std::env::args().nth(1).ok_or("sqlite ou tantivy")?;
    // Le banc réel reçoit sur son entrée standard des documents approuvés
    // et des ensembles de référence, sans les imprimer ni les embarquer.
    type Donnees = (Vec<Fiche>, Vec<(String, Vec<Uuid>)>);
    let donnees: Option<Donnees> = if std::env::args().nth(2).as_deref() == Some("lot") {
        Some(serde_json::from_reader(std::io::stdin().lock())?)
    } else {
        None
    };
    let (f, sondes) = donnees.unwrap_or_else(|| (corpus(), vec![]));
    let t = Instant::now();
    let mut m: Box<dyn Moteur> = match nom.as_str() {
        "sqlite" => Box::new(sqlite(&f)?),
        "tantivy" => {
            let mut x = Recherche::nouvelle()?;
            x.appliquer(&f, &[])?;
            Box::new(x)
        }
        _ => return Err("Moteur inconnu".into()),
    };
    let creation = t.elapsed().as_micros();
    if !sondes.is_empty() {
        let mut donnees = Vec::new();
        for (q, attendus) in sondes {
            let ids = m.chercher(&q)?;
            let n = attendus.len().min(20);
            let uniques = ids.iter().collect::<std::collections::HashSet<_>>();
            if ids.len() != n || uniques.len() != n || !ids.iter().all(|i| attendus.contains(i)) {
                return Err("Écart de résultats".into());
            }
            let mut mesures = Vec::new();
            for _ in 0..120 {
                let t = Instant::now();
                let ids = m.chercher(&q)?;
                mesures.push(t.elapsed().as_nanos() as u64);
                assert_eq!(ids.len(), n);
            }
            mesures.sort_unstable();
            donnees.push((n, mesures[113]))
        }
        println!(
            "{}",
            serde_json::json!({"moteur":nom,"index_us":creation as u64,"documents":f.len(),"mesures":donnees})
        );
        return Ok(());
    }
    let mut mesures = Vec::new();
    for (q, n) in [
        ("energie", 20),
        ("secteur23", 20),
        ("ocean courant", 20),
        ("serie12 secteur23", 3),
        ("coeur oeuvre", 1),
        ("inexistant", 0),
    ] {
        let ids = m.chercher(q)?;
        assert_eq!(ids.len(), n, "{q}");
        let mut attendus = Vec::new();
        for fiche in &f {
            let i = fiche.id.as_u128() & 65535;
            let ok = match q {
                "energie" => true,
                "secteur23" => i % 100 == 23,
                "ocean courant" => i % 4 == 0,
                "serie12 secteur23" => i % 37 == 12 && i % 100 == 23,
                "coeur oeuvre" => i == 123,
                _ => false,
            };
            if ok {
                attendus.push(fiche.id);
            }
        }
        let uniques = ids.iter().collect::<std::collections::HashSet<_>>();
        assert_eq!(uniques.len(), n);
        assert!(ids.iter().all(|id| attendus.contains(id)));
        let mut ns = Vec::new();
        for _ in 0..120 {
            let t = Instant::now();
            let ids = m.chercher(q)?;
            ns.push(t.elapsed().as_nanos() as u64);
            assert_eq!(ids.len(), n);
        }
        ns.sort_unstable();
        mesures.push((q, ns[113]));
    }
    let t = Instant::now();
    m.retirer(f[122].id)?;
    let retrait = t.elapsed().as_micros();
    assert!(m.chercher("coeur").is_ok_and(|v| v.is_empty()));
    println!(
        "{}",
        serde_json::json!({"moteur":nom,"index_us":creation as u64,"retrait_us":retrait as u64,"p95_ns":mesures})
    );
    Ok(())
}
