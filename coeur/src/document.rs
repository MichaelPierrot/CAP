//! Validation du lot 1. Les empreintes portent sur les octets d'origine,
//! avant tout décodage. Aucun contenu documentaire n'est exécuté.
use crate::{Erreur, Resultat, empreinte};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

pub const PIECES: [&str; 6] = [
    "dossier.json",
    "rapport.md",
    "S1.json",
    "S2.json",
    "S3.json",
    "S4.json",
];
const REFERENCES: [&str; 4] = ["S1", "S2", "S3", "S4"];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Niveau {
    m: f64,
    p: f64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Dossier {
    format: u32,
    mission: String,
    titre: String,
    objet: String,
    auteur: String,
    version: String,
    decision: String,
    synthese: String,
    acquis: String,
    ancien: String,
    profil: Vec<Niveau>,
    suite: String,
    references: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Note {
    #[serde(rename = "ref")]
    reference: String,
    organisme: String,
    titre: String,
    url: String,
    version: String,
    periode: String,
    lu: String,
    repere: String,
    texte: String,
}

#[derive(Serialize)]
struct Source {
    #[serde(flatten)]
    note: Note,
    sha256: String,
}

#[derive(Serialize)]
pub struct Document {
    dossier: Dossier,
    rapport: String,
    sources: Vec<Source>,
}

#[derive(Serialize)]
pub struct Recu {
    operation: String,
    tentative: String,
    attendue: u64,
    observee: u64,
    obtenue: u64,
    effet: String,
    sha256: String,
    pub inventaire: String,
    executant: String,
    mandat: String,
}

/// Une seule requête, dans la transaction du reçu. Même une septième
/// ligne illisible doit invalider le lot. L'inventaire suit l'ordre de PIECES.
fn verifier_pieces(db: &Connection) -> Resultat<(Document, String, String)> {
    let mut requete = db.prepare("SELECT nom, contenu, empreinte FROM pieces LIMIT 7")?;
    let mut lignes = requete.query([])?;
    let mut pieces = [const { None }; PIECES.len()];
    while let Some(ligne) = lignes.next()? {
        let champ = |n: usize| -> Resultat<&str> {
            ligne
                .get_ref(n)?
                .as_str()
                .map_err(|_| Erreur::Refus("Champ de pièce incorrect"))
        };
        let nom = champ(0)?;
        let i = PIECES
            .iter()
            .position(|&n| n == nom)
            .ok_or("Pièce inconnue")?;
        let texte = champ(1)?;
        let h = champ(2)?;
        if pieces[i].is_some()
            || !(1..=1_000_000).contains(&texte.len())
            || texte.contains('\0')
            || empreinte(texte.as_bytes()) != h
        {
            return Err("Doublon, contenu ou empreinte de pièce incorrects".into());
        }
        pieces[i] = Some((texte.to_owned(), h.to_owned()));
    }
    let mut liste = String::new();
    let mut piece = |i: usize| -> Resultat<(String, String)> {
        let (texte, h) = pieces[i].take().ok_or("Pièce absente")?;
        liste.push_str(&format!("{h}  {}\n", PIECES[i]));
        Ok((texte, h))
    };
    let dossier: Dossier = serde_json::from_str(&piece(0)?.0)?;
    if dossier.format != 1
        || dossier.mission != "demo"
        || dossier.references != REFERENCES
        || dossier.profil.is_empty()
    {
        return Err(Erreur::Refus("Dossier ou références non conformes"));
    }
    let (rapport, h) = piece(1)?;
    let mut sources = Vec::with_capacity(REFERENCES.len());
    for (i, reference) in REFERENCES.into_iter().enumerate() {
        let (texte, sha256) = piece(i + 2)?;
        let note: Note = serde_json::from_str(&texte)?;
        if note.reference != reference || !note.url.starts_with("https://doi.org/10.") {
            return Err(Erreur::Refus("Référence de source incohérente"));
        }
        sources.push(Source { note, sha256 });
    }
    Ok((
        Document {
            dossier,
            rapport,
            sources,
        },
        h,
        empreinte(liste.as_bytes()),
    ))
}

pub fn verifier(db: &Connection) -> Resultat<(Document, Recu)> {
    let (document, h, inventaire) = verifier_pieces(db)?;
    let recu = db.query_one(
        "SELECT r.operation,r.essai,r.attendue,r.observee,r.obtenue,r.effet,r.empreinte,i.inventaire,i.executant,i.mandat
         FROM intention i JOIN recu r USING(operation,essai)
         JOIN mission m ON m.generation=i.generation AND m.version=r.obtenue
         JOIN journal j ON j.seq=1 AND j.commande='DEMO-C01' AND j.action='admission'
             AND j.effet=r.effet AND j.reception=i.enregistrement AND j.emission IS NULL
         WHERE r.effet=strftime('%FT%T+00:00',r.effet,'+0 seconds')
           AND i.enregistrement=strftime('%FT%T+00:00',i.enregistrement,'+0 seconds')
           AND m.id='demo' AND m.generation=1 AND i.base=0
           AND (SELECT count(*) FROM recu)=1 AND (SELECT count(*) FROM intention)=1", [], |r| Ok(Recu{
            operation:r.get(0)?, tentative:r.get(1)?, attendue:r.get(2)?, observee:r.get(3)?,
            obtenue:r.get(4)?,effet:r.get(5)?,sha256:r.get(6)?,inventaire:r.get(7)?,
            executant:r.get(8)?,mandat:r.get(9)?,
        }))?;
    if recu.operation != "DEMO-DOC-01"
        || recu.tentative != "DEMO-T01"
        || recu.executant != "cap-pilote"
        || (recu.attendue, recu.observee, recu.obtenue) != (0, 0, 1)
        || recu.sha256 != h
        || recu.inventaire != inventaire
    {
        return Err(Erreur::Refus("Reçu ou inventaire non concordant"));
    }
    Ok((document, recu))
}
