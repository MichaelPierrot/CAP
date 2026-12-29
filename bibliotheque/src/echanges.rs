//! Instantané local indépendant du catalogue et des missions.
//! Un nœud conserve son parent même sans texte communicable.
mod actualisation;
use crate::catalogue::{identifiant, plier};
pub use actualisation::{actualiser, empreintes};
use cap_coeur::empreinte;
use rusqlite::{Connection, OpenFlags, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
};
use uuid::Uuid;

const MAX_FILS: usize = 10_000;
const MAX_BASE: u64 = 512 * 1024 * 1024;
const MAX_LOT: usize = 32 * 1024 * 1024;

fn fichier(db: &Path) -> R<()> {
    exiger(db.is_absolute() && db.symlink_metadata()?.is_file() && db.metadata()?.len() <= MAX_BASE)
}
fn sans_annexe(db: &Path) -> R<()> {
    for fin in ["-wal", "-shm", "-journal"] {
        let mut nom = db.as_os_str().to_owned();
        nom.push(fin);
        exiger(
            matches!(fs::symlink_metadata(nom),Err(e) if e.kind()==std::io::ErrorKind::NotFound),
        )?;
    }
    Ok(())
}
// Hachage par blocs, y compris lors de la copie vers une nouvelle génération.
fn controler(db: &Path, sha: &str, sortie: impl Write) -> R<()> {
    exiger(calculer(db, sortie)? == sha)
}
fn calculer(db: &Path, mut sortie: impl Write) -> R<String> {
    fichier(db)?;
    sans_annexe(db)?;
    let (mut source, _) = cap_systeme::ouvrir_fichier(db)?;
    let mut calcul = Sha256::new();
    let mut total = 0u64;
    let mut bloc = [0u8; 65536];
    loop {
        let n = source.read(&mut bloc)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        exiger(total <= MAX_BASE)?;
        calcul.update(&bloc[..n]);
        sortie.write_all(&bloc[..n])?;
    }
    let mut hex = String::with_capacity(64);
    for octet in calcul.finalize() {
        use std::fmt::Write as _;
        write!(hex, "{octet:02x}")?;
    }
    exiger(total > 0)?;
    Ok(hex)
}

type R<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
fn exiger(b: bool) -> R<()> {
    if !b {
        return Err("Instantané ou requête non conforme".into());
    }
    Ok(())
}
fn id() -> String {
    Uuid::new_v4().to_string()
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Fil {
    source: String,
    titre: String,
    domaine: String,
    origine: String,
    creation: f64,
    date: f64,
    courant: String,
    partiel: bool,
    noeuds: Vec<Noeud>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Noeud {
    source: String,
    parent: Option<String>,
    message: Option<String>,
    role: String,
    date: Option<f64>,
    forme: String,
    parties: Vec<String>,
    pieces: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    documents: Vec<Document>,
}
#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
struct Document {
    position: usize,
    nom: String,
    copie: Option<String>,
    mode: Mode,
    texte: String,
}
#[derive(Deserialize, Serialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Reference,
    Copie,
    Texte,
    Pdf,
    Ocr,
    Mixte,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ajout {
    fil: String,
    noeud: String,
    parent: String,
    documents: Vec<Document>,
}
impl Document {
    fn verifier(&self, n: &Noeud) -> R<()> {
        exiger(
            n.pieces.get(self.position) == Some(&self.nom)
                && (1..=1024).contains(&self.nom.len())
                && !self.nom.trim().is_empty()
                && !self.nom.chars().any(char::is_control)
                && self.texte.len() <= 1024 * 1024
                && texte_ok(&self.texte),
        )?;
        let vide = self.texte.is_empty();
        let copie = self.copie.as_ref().is_some_and(|s| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        });
        exiger(match self.mode {
            Mode::Reference => self.copie.is_none() && vide,
            Mode::Copie => copie && vide,
            _ => copie && !self.texte.trim().is_empty(),
        })
    }
    fn rendu(&self) -> String {
        let etat = match self.mode {
            Mode::Reference => "référence seule",
            Mode::Copie => "copie conservée, contenu non indexé",
            Mode::Texte => "texte du fichier",
            Mode::Pdf => "texte extrait du PDF",
            Mode::Ocr => "lecture automatique à vérifier",
            Mode::Mixte => "texte du PDF et lecture automatique à vérifier",
        };
        let mut r = format!("\nDocument joint · {} · {etat}", self.nom);
        if !self.texte.is_empty() {
            r.push('\n');
            r.push_str(&self.texte);
        }
        r
    }
}
impl Noeud {
    // Même projection pour FTS, l’extrait et les positions UTF-16 dans la fenêtre.
    // Les parties originales restent distinctes des documents sur disque.
    fn afficher(&mut self) {
        self.parties
            .extend(self.documents.drain(..).map(|d| d.rendu()));
    }
    fn texte(mut self) -> String {
        self.afficher();
        self.parties.join("\n")
    }
}
// unicode61 rattache les caractères à usage privé aux mots voisins.
// Conserver un caractère par marqueur pour le repérage dans la source.
fn prive(c: char) -> bool {
    matches!(c,'\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{ffffd}' | '\u{100000}'..='\u{10fffd}')
}
fn projection(s: &str) -> String {
    let t = plier(s);
    if t.contains(prive) {
        t.replace(prive, " ")
    } else {
        t
    }
}
fn reprendre_marqueurs(t: &rusqlite::Transaction<'_>) -> R<()> {
    // Parcours en lecture, puis mises à jour par rowid dans la copie seule.
    let mut ids = Vec::new();
    {
        let mut st = t.prepare("SELECT rowid,texte FROM mots")?;
        let mut lignes = st.query([])?;
        while let Some(l) = lignes.next()? {
            if l.get_ref(1)?.as_str()?.contains(prive) {
                ids.push(l.get::<_, i64>(0)?)
            }
        }
    }
    for id in ids {
        let s: String = t.query_row("SELECT texte FROM mots WHERE rowid=?", [id], |r| r.get(0))?;
        exiger(
            t.execute(
                "UPDATE mots SET texte=? WHERE rowid=?",
                params![projection(&s), id],
            )? == 1,
        )?;
    }
    Ok(())
}
fn texte_ok(s: &str) -> bool {
    !s.contains(['\0', '\u{1e}', '\u{1f}'])
}
fn valider(f: &Fil) -> R<HashSet<&str>> {
    exiger(
        Uuid::parse_str(&f.source)?.to_string() == f.source
            && !f.titre.trim().is_empty()
            && f.titre.len() <= 1024
            && texte_ok(&f.titre)
            && !f.domaine.is_empty()
            && f.domaine.len() <= 160
            && !f.origine.is_empty()
            && (1..=20000).contains(&f.noeuds.len()),
    )?;
    let mut parents = HashMap::new();
    for n in &f.noeuds {
        exiger(
            n.documents.is_empty()
                && !n.source.is_empty()
                && n.source.len() <= 160
                && parents
                    .insert(n.source.as_str(), n.parent.as_deref())
                    .is_none(),
        )?;
        exiger(
            n.parties.is_empty()
                || (matches!(n.role.as_str(), "user" | "assistant")
                    && matches!(n.forme.as_str(), "text" | "multimodal_text")
                    && n.parties.iter().all(|s| texte_ok(s))),
        )?;
    }
    exiger(parents.values().filter(|v| v.is_none()).count() == 1)?;
    // Le premier parcours donne la branche courante. Chaque chemin suivant
    // doit rejoindre la partie déjà validée sans cycle ni parent manquant.
    let mut vus = HashSet::new();
    let mut actifs = HashSet::new();
    for depart in std::iter::once(f.courant.as_str()).chain(parents.keys().copied()) {
        let mut chemin = HashSet::new();
        let mut k = Some(depart);
        while let Some(x) = k {
            if vus.contains(x) {
                break;
            }
            exiger(chemin.insert(x))?;
            k = *parents.get(x).ok_or("Parent manquant")?;
        }
        if vus.is_empty() {
            actifs = chemin.clone()
        }
        vus.extend(chemin)
    }
    Ok(actifs)
}
const SCHEMA:&str="
CREATE TABLE lot(empreinte TEXT PRIMARY KEY, version INTEGER NOT NULL);
CREATE TABLE fil(id TEXT PRIMARY KEY,source TEXT UNIQUE,titre TEXT,domaine TEXT,date REAL,courant TEXT,partiel INTEGER,origine TEXT,creation REAL);
CREATE TABLE noeud(id TEXT PRIMARY KEY,fil TEXT REFERENCES fil(id),source TEXT,parent TEXT,actif INTEGER,donnees TEXT,UNIQUE(fil,source),
 FOREIGN KEY(fil,parent) REFERENCES noeud(fil,source) DEFERRABLE INITIALLY DEFERRED);
CREATE VIRTUAL TABLE mots USING fts5(fil UNINDEXED,noeud UNINDEXED,texte,tokenize='unicode61 remove_diacritics 2');
CREATE TABLE revisions(noeud TEXT,ancienne TEXT,nouvelle TEXT);";
fn parser(octets: &[u8], attendu: &str, maximum: usize) -> R<Vec<Fil>> {
    exiger(octets.len() <= MAX_LOT && empreinte(octets) == attendu)?;
    let lot: Vec<Fil> = serde_json::from_slice(octets)?;
    exiger((1..=maximum).contains(&lot.len()))?;
    let mut ids = HashSet::new();
    for f in &lot {
        exiger(ids.insert(&f.source))?;
        valider(f)?;
    }
    Ok(lot)
}
/// Création initiale. La commande historique reste limitée à trente fils.
pub fn admettre(db: &Path, octets: &[u8], attendu: &str) -> R<bool> {
    let lot = parser(octets, attendu, 30)?;
    if db.try_exists()? {
        let c = ouvrir(db).map_err(
            |_| "Base existante non reconnue. Conserver cette copie et choisir un nouveau chemin.",
        )?;
        let deja: bool = c.query_row(
            "SELECT EXISTS(SELECT 1 FROM lot WHERE empreinte=? AND version=1)",
            [attendu],
            |r| r.get(0),
        )?;
        exiger(deja)?;
        return Ok(false);
    }
    publier(db, &lot, attendu, None, &[])?;
    Ok(true)
}
/// Étendre une copie scellée, sans modifier la génération précédente.
/// Un lot déjà enregistré ne produit aucun nouveau fichier. Un recouvrement
/// partiel ou une autre version du même fil entraîne le refus du lot entier.
pub fn prolonger(
    source: &Path,
    reference: &str,
    db: &Path,
    octets: &[u8],
    attendu: &str,
) -> R<bool> {
    let lot = parser(octets, attendu, 750)?;
    etendre(source, reference, db, attendu, &lot, &[])
}
/// Documents prévalidés par le préparateur externe. La copie binaire reste
/// hors base. Le SHA du nœud lie les positions à la liste admise de pièces.
pub fn documenter(
    source: &Path,
    reference: &str,
    db: &Path,
    octets: &[u8],
    attendu: &str,
) -> R<bool> {
    exiger(octets.len() <= MAX_LOT && empreinte(octets) == attendu)?;
    let ajouts: Vec<Ajout> = serde_json::from_slice(octets)?;
    exiger((1..=2000).contains(&ajouts.len()))?;
    etendre(source, reference, db, attendu, &[], &ajouts)
}
fn etendre(
    source: &Path,
    reference: &str,
    db: &Path,
    attendu: &str,
    lot: &[Fil],
    ajouts: &[Ajout],
) -> R<bool> {
    let lecteur = Lecteur::nouveau(source, reference)?;
    {
        let c = lecteur.0.lock().map_err(|_| "Lecture interrompue")?;
        exiger(c.query_row(
            "SELECT count(*)>0 AND min(version)=1 AND max(version)=1 FROM lot",
            [],
            |r| r.get(0),
        )?)?;
        if c.query_row(
            "SELECT EXISTS(SELECT 1 FROM lot WHERE empreinte=?)",
            [attendu],
            |r| r.get(0),
        )? {
            return Ok(false);
        }
        let nb: usize = c.query_row("SELECT count(*) FROM fil", [], |r| r.get(0))?;
        exiger(nb + lot.len() <= MAX_FILS)?;
    }
    publier(db, lot, attendu, Some((source, reference)), ajouts)?;
    Ok(true)
}
fn joindre(t: &rusqlite::Transaction<'_>, ajouts: &[Ajout]) -> R<()> {
    if ajouts.is_empty() {
        return Ok(());
    }
    let mut vus = HashSet::new();
    // Résoudre les rowid une seule fois pour tout le lot.
    let mut lignes = HashMap::<String, i64>::new();
    let mut st = t.prepare("SELECT noeud,rowid FROM mots WHERE noeud<>''")?;
    let mut rows = st.query([])?;
    while let Some(r) = rows.next()? {
        exiger(lignes.insert(r.get(0)?, r.get(1)?).is_none())?;
    }
    for a in ajouts {
        exiger(
            identifiant(&a.fil)
                && identifiant(&a.noeud)
                && vus.insert(&a.noeud)
                && (1..=256).contains(&a.documents.len()),
        )?;
        let brut: String = t.query_row(
            "SELECT donnees FROM noeud WHERE id=? AND fil=?",
            params![a.noeud, a.fil],
            |r| r.get(0),
        )?;
        exiger(empreinte(brut.as_bytes()) == a.parent)?;
        let mut n: Noeud = serde_json::from_str(&brut)?;
        exiger(
            n.documents.is_empty()
                && n.role == "user"
                && !n.parties.is_empty()
                && matches!(n.forme.as_str(), "text" | "multimodal_text"),
        )?;
        for (i, d) in a.documents.iter().enumerate() {
            d.verifier(&n)?;
            exiger(i == 0 || a.documents[i - 1].position < d.position)?;
        }
        n.documents.clone_from(&a.documents);
        let donnees = serde_json::to_string(&n)?;
        exiger(donnees.len() <= 4 * 1024 * 1024)?;
        let ligne = lignes.get(&a.noeud).ok_or("Passage absent")?;
        exiger(
            t.execute(
                "UPDATE noeud SET donnees=? WHERE id=?",
                params![donnees, a.noeud],
            )? == 1,
        )?;
        exiger(
            t.execute(
                "UPDATE mots SET texte=? WHERE rowid=? AND fil=? AND noeud=?",
                params![projection(&n.texte()), ligne, a.fil, a.noeud],
            )? == 1,
        )?;
    }
    Ok(())
}
fn publier(
    dest: &Path,
    lot: &[Fil],
    attendu: &str,
    parent: Option<(&Path, &str)>,
    ajouts: &[Ajout],
) -> R<()> {
    exiger(dest.is_absolute() && !dest.try_exists()?)?;
    sans_annexe(dest)?;
    let mut temp = tempfile::NamedTempFile::new_in(dest.parent().ok_or("Dossier absent")?)?;
    if let Some((source, reference)) = parent {
        controler(source, reference, temp.as_file_mut())?;
        temp.as_file_mut().flush()?;
    }
    let db = temp.path();
    let mut c = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    c.execute_batch("PRAGMA foreign_keys=ON; PRAGMA temp_store=MEMORY; PRAGMA trusted_schema=OFF")?;
    let t = c.transaction()?;
    if parent.is_none() {
        t.execute_batch(SCHEMA)?;
    }
    t.execute_batch("PRAGMA max_page_count=131072;")?;
    t.execute("INSERT INTO lot VALUES (?,1)", [attendu])?;
    for f in lot {
        exiger(!actualisation::interdit(&t, &f.source)?)?;
        let actifs = valider(f)?;
        let fid = id();
        t.execute(
            "INSERT INTO fil VALUES (?,?,?,?,?,?,?,?,?)",
            params![
                fid, f.source, f.titre, f.domaine, f.date, f.courant, f.partiel, f.origine,
                f.creation
            ],
        )?;
        t.execute(
            "INSERT INTO mots VALUES (?,'',?)",
            params![fid, projection(&f.titre)],
        )?;
        for n in &f.noeuds {
            let uid = id();
            t.execute(
                "INSERT INTO noeud VALUES (?,?,?,?,?,?)",
                params![
                    uid,
                    fid,
                    n.source,
                    n.parent,
                    actifs.contains(n.source.as_str()),
                    serde_json::to_string(n)?
                ],
            )?;
            if !n.parties.is_empty() {
                t.execute(
                    "INSERT INTO mots(fil,noeud,texte) VALUES (?,?,?)",
                    params![fid, uid, projection(&n.parties.join("\n"))],
                )?;
            }
        }
    }
    joindre(&t, ajouts)?;
    if parent.is_some() {
        reprendre_marqueurs(&t)?;
    }
    t.commit()?;
    exiger(c.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))? == "ok")?;
    exiger(!c.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_foreign_key_check)",
        [],
        |r| r.get(0),
    )?)?;
    c.close().map_err(|(_, e)| e)?;
    fichier(db)?;
    sans_annexe(db)?;
    temp.as_file().sync_all()?;
    sans_annexe(dest)?;
    temp.persist_noclobber(dest)?;
    Ok(())
}
pub fn ouvrir(db: &Path) -> R<Connection> {
    fichier(db)?;
    sans_annexe(db)?;
    let c = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    c.execute_batch(
        "PRAGMA temp_store=MEMORY; PRAGMA query_only=ON; PRAGMA trusted_schema=OFF; BEGIN;",
    )?;
    let nb: i64 = c.query_row("SELECT count(*) FROM fil", [], |r| r.get(0))?;
    exiger(
        (1..=MAX_FILS as i64).contains(&nb)
            || (nb == 0
                && c.query_row(
                    "SELECT EXISTS(SELECT 1 FROM lot WHERE empreinte GLOB 'retrait/*')",
                    [],
                    |r| r.get(0),
                )?),
    )?;
    Ok(c)
}
fn mots(s: &str) -> R<String> {
    exiger(s.len() <= 256 && texte_ok(s))?;
    let r = projection(s)
        .split(|c: char| !c.is_alphanumeric() && !('\u{300}'..='\u{36f}').contains(&c))
        .filter(|m| !m.is_empty())
        .map(|m| format!("\"{m}\""))
        .collect::<Vec<_>>()
        .join(" AND ");
    exiger(!r.is_empty())?;
    Ok(r)
}
fn sommaire(c: &Connection) -> R<Value> {
    let mut st = c.prepare("SELECT domaine,count(*) FROM fil GROUP BY domaine")?;
    let domaines = st
        .query_map([], |r| {
            Ok(json!([r.get::<_, String>(0)?, r.get::<_, i64>(1)?]))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(json!(domaines))
}
// Un seul parcours de l’index par expression pour les cibles de la page.
// L'ordre (rang, rowid) de chaque fil est conservé.
type Cibles = HashMap<String, Vec<(i64, String)>>;
fn cibles(c: &Connection, expression: &str) -> R<Cibles> {
    let mut st = c.prepare(
        "SELECT fil,rowid,noeud FROM mots WHERE mots MATCH ? AND noeud<>'' ORDER BY rank,rowid",
    )?;
    let mut rows = st.query([expression])?;
    let mut groupes = Cibles::new();
    while let Some(r) = rows.next()? {
        groupes
            .entry(r.get(0)?)
            .or_default()
            .push((r.get(1)?, r.get(2)?));
    }
    Ok(groupes)
}
fn liste(c: &Connection, d: &str, q: &str, page: usize) -> R<Value> {
    exiger(page < MAX_FILS / 10 && d.len() <= 160)?;
    let critere = if q.is_empty() {
        String::new()
    } else {
        mots(q)?
    };
    // Chaque mot doit être présent dans le même fil. Les passages complets
    // précèdent les correspondances réparties entre messages ou variantes.
    let mut communs: Option<HashSet<String>> = None;
    if critere.contains(" AND ") {
        let mut st = c.prepare("SELECT DISTINCT fil FROM mots WHERE mots MATCH ?")?;
        for mot in critere.split(" AND ") {
            let mut ids = st
                .query_map([mot], |r| r.get(0))?
                .collect::<rusqlite::Result<HashSet<String>>>()?;
            if let Some(precedents) = communs.take() {
                ids.retain(|i| precedents.contains(i))
            }
            communs = Some(ids);
        }
    }
    let mut s = c.prepare(
        "SELECT id,titre,domaine,date,partiel,score FROM fil LEFT JOIN
         (SELECT fil,min(rank) AS score FROM mots WHERE mots MATCH ?2 GROUP BY fil) AS hits ON fil.id=hits.fil
         WHERE (?1='' OR domaine=?1)
         ORDER BY score IS NULL,score,date DESC,source",
    )?;
    let mut exacts = None;
    let mut disperses = None;
    let mut resultats = vec![];
    let mut total = 0;
    let vide = "\"\"".to_string();
    let mut rows = s.query(params![d, if q.is_empty() { &vide } else { &critere }])?;
    while let Some(r) = rows.next()? {
        let id: String = r.get(0)?;
        let repartis = !q.is_empty() && r.get::<_, Option<f64>>(5)?.is_none();
        if repartis && !communs.as_ref().is_some_and(|ids| ids.contains(&id)) {
            continue;
        }
        total += 1;
        if total <= page * 10 || resultats.len() == 10 {
            continue;
        }
        let titre: String = r.get(1)?;
        let mut extrait = String::new();
        let mut reperes = Vec::new();
        if !q.is_empty() {
            let groupes = if repartis {
                &mut disperses
            } else {
                &mut exacts
            };
            if groupes.is_none() {
                let recherche = if repartis {
                    critere.replace(" AND ", " OR ")
                } else {
                    critere.clone()
                };
                *groupes = Some(cibles(c, &recherche)?);
            }
            let trouves = groupes
                .as_mut()
                .and_then(|g| g.remove(&id))
                .unwrap_or_default();
            if let Some((ligne, uid)) = trouves.first() {
                let donnees: String =
                    c.query_row("SELECT donnees FROM noeud WHERE id=?", [uid], |r| r.get(0))?;
                let texte = serde_json::from_str::<Noeud>(&donnees)?.texte();
                let (debut, fin) = passage(c, uid, q, &texte, Some(*ligne))?;
                reperes = trouves.into_iter().map(|(_, uid)| uid).collect();
                let avant = &texte[..debut];
                let apres = &texte[fin..];
                let gauche = avant.char_indices().rev().nth(59).map_or(0, |(i, _)| i);
                let droite = apres
                    .char_indices()
                    .nth(100)
                    .map_or(texte.len(), |(i, _)| fin + i);
                if gauche > 0 {
                    extrait.push('…')
                }
                extrait.push_str(&texte[gauche..droite]);
                if droite < texte.len() {
                    extrait.push('…')
                }
            } else {
                extrait = "Correspondance dans le titre".into();
            }
        }
        resultats.push(json!({"id":id,"titre":titre,"domaine":r.get::<_,String>(2)?,"date":r.get::<_,f64>(3)?,"partiel":r.get::<_,bool>(4)?,"extrait":extrait,"cibles":reperes,"repartis":repartis}))
    }
    Ok(json!({"total":total,"fils":resultats}))
}
// Bornes en octets dans le texte source. Les marqueurs sont réservés à FTS.
fn passage(
    c: &Connection,
    uid: &str,
    q: &str,
    texte: &str,
    ligne: Option<i64>,
) -> R<(usize, usize)> {
    let recherche = mots(q)?.replace(" AND ", " OR ");
    let balise:String=match ligne{
        Some(i)=>c.query_row("SELECT highlight(mots,2,char(30),char(31)) FROM mots WHERE mots MATCH ? AND noeud=? AND rowid=?",params![recherche,uid,i],|r|r.get(0))?,
        None=>c.query_row("SELECT highlight(mots,2,char(30),char(31)) FROM mots WHERE mots MATCH ? AND noeud=?",params![recherche,uid],|r|r.get(0))?,
    };
    let (avant, reste) = balise.split_once('\u{1e}').ok_or("Passage absent")?;
    let (mot, _) = reste.split_once('\u{1f}').ok_or("Fin absente")?;
    let mut caracteres = texte.char_indices().peekable();
    let mut avancer = |mut n: usize| {
        while n > 0 {
            let Some((_, ch)) = caracteres.next() else {
                break;
            };
            n = n.saturating_sub(if "œŒæÆ".contains(ch) { 2 } else { 1 });
        }
        caracteres.peek().map_or(texte.len(), |(i, _)| *i)
    };
    Ok((avancer(avant.chars().count()), avancer(mot.chars().count())))
}
fn lire(c: &Connection, id: &str, cible: &str, q: &str) -> R<Value> {
    exiger(identifiant(id) && (cible.is_empty() || identifiant(cible)))?;
    let mut fil=c.query_row("SELECT source,titre,domaine,date,courant,partiel,origine,creation FROM fil WHERE id=?",[id],|r|
 Ok(json!({"source":r.get::<_,String>(0)?,"titre":r.get::<_,String>(1)?,"domaine":r.get::<_,String>(2)?,"date":r.get::<_,f64>(3)?,"courant":r.get::<_,String>(4)?,"partiel":r.get::<_,bool>(5)?,"origine":r.get::<_,String>(6)?,"creation":r.get::<_,f64>(7)?})))?;
    let mut st = c.prepare("SELECT id,donnees,actif FROM noeud WHERE fil=? ORDER BY rowid")?;
    let mut rows = st.query([id])?;
    let mut nodes = vec![];
    let mut trouve = false;
    while let Some(row) = rows.next()? {
        let uid: String = row.get(0)?;
        let mut n: Noeud = serde_json::from_str(&row.get::<_, String>(1)?)?;
        n.afficher();
        let mut v = serde_json::to_value(&n)?;
        v["uid"] = json!(uid);
        v["actif"] = json!(row.get::<_, bool>(2)?);
        if uid == cible {
            trouve = true;
            if !q.is_empty() {
                let texte = n.parties.join("\n");
                let existe: bool = c.query_row(
                    "SELECT EXISTS(SELECT 1 FROM mots WHERE mots MATCH ? AND noeud=?)",
                    params![mots(q)?.replace(" AND ", " OR "), uid],
                    |r| r.get(0),
                )?;
                if existe {
                    let (debut, fin) = passage(c, &uid, q, &texte, None)?;
                    v["position"] = json!(texte[..debut].encode_utf16().count());
                    v["longueur"] = json!(texte[debut..fin].encode_utf16().count());
                }
            }
        }
        nodes.push(v)
    }
    exiger(cible.is_empty() || trouve)?;
    fil["noeuds"] = Value::Array(nodes);
    Ok(fil)
}
pub fn consulter(c: &Connection, args: &[&str]) -> R<Value> {
    match args {
        ["echanges", "domaines"] => sommaire(c),
        ["echanges", "bilan"] => actualisation::bilan(c),
        ["echanges", "liste", d, q, p] => liste(c, d, q, p.parse()?),
        ["echanges", "lire", id, cible, q] => lire(c, id, cible, q),
        _ => Err("Commande de consultation inconnue".into()),
    }
}
/// Expérience de mise à jour sur copie. Pas de voie IPC ni de fusion implicite.
/// L'empreinte doit provenir de la version commune. Conserver la révision antérieure.
pub fn reviser(c: &mut Connection, uid: &str, parent: &str, texte: &str) -> R<()> {
    exiger(identifiant(uid) && texte_ok(texte) && !texte.is_empty() && texte.len() <= 1024 * 1024)?;
    let t = c.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let ancienne: String =
        t.query_row("SELECT donnees FROM noeud WHERE id=?", [uid], |r| r.get(0))?;
    exiger(empreinte(ancienne.as_bytes()) == parent)?;
    let mut n: Noeud = serde_json::from_str(&ancienne)?;
    exiger(n.documents.is_empty() && n.parties.len() == 1 && n.parties[0] != texte)?;
    n.parties[0] = texte.to_owned();
    let nouvelle = serde_json::to_string(&n)?;
    t.execute(
        "INSERT INTO revisions VALUES (?,?,?)",
        params![uid, ancienne, nouvelle],
    )?;
    exiger(
        t.execute(
            "UPDATE noeud SET donnees=? WHERE id=?",
            params![nouvelle, uid],
        )? == 1,
    )?;
    exiger(
        t.execute(
            "UPDATE mots SET texte=? WHERE noeud=?",
            params![projection(texte), uid],
        )? == 1,
    )?;
    t.execute("UPDATE lot SET version=version+1", [])?;
    t.commit()?;
    Ok(())
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Genre {
    Jpeg,
    Png,
    Webp,
    Audio,
    Texte,
    Pdf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Acces {
    fil: String,
    noeud: String,
    position: usize,
    genre: Genre,
    copie: String,
    pages: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Inventaire {
    base: String,
    version: u32,
    acces: Vec<Acces>,
}
struct Annexes {
    objets: std::path::PathBuf,
    index: HashMap<String, Vec<Acces>>,
}
fn hex(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
fn relire(p: &Path, h: &str, limite: u64) -> R<Vec<u8>> {
    exiger(hex(h))?;
    let m = p.symlink_metadata()?;
    exiger(m.is_file() && m.len() > 0 && m.len() <= limite)?;
    let mut b = Vec::with_capacity(m.len() as usize);
    fs::File::open(p)?.take(limite + 1).read_to_end(&mut b)?;
    exiger(b.len() as u64 == m.len() && empreinte(&b) == h)?;
    Ok(b)
}
// Seul format admis dans l'instantané, PCM mono 16 bits à 24 kHz,
// sans métadonnées ni blocs supplémentaires.
fn wav(b: &[u8]) -> bool {
    b.len() >= 46
        && b.len().is_multiple_of(2)
        && &b[..4] == b"RIFF"
        && b[4..8] == ((b.len() - 8) as u32).to_le_bytes()
        && &b[8..36] == b"WAVEfmt \x10\0\0\0\x01\0\x01\0\xc0\x5d\0\0\x80\xbb\0\0\x02\0\x10\0"
        && &b[36..40] == b"data"
        && b[40..44] == ((b.len() - 44) as u32).to_le_bytes()
}
impl Annexes {
    // Répertoire local privé et fermé aux écritures concurrentes.
    // Les deux empreintes attendues proviennent du lanceur, jamais de la page.
    fn charger(db: &Path, c: &Connection, base: &str, sha: &str) -> R<Self> {
        let octets = relire(&db.with_extension("annexes"), sha, 4 * 1024 * 1024)?;
        let lot: Inventaire = serde_json::from_slice(&octets)?;
        exiger(lot.version == 1 && lot.base == base && lot.acces.len() <= 10000)?;
        let objets = db.with_file_name("objets");
        let mut index: HashMap<String, Vec<Acces>> = HashMap::new();
        let mut st = c.prepare("SELECT donnees FROM noeud WHERE id=? AND fil=?")?;
        for a in lot.acces {
            exiger(identifiant(&a.fil) && identifiant(&a.noeud) && hex(&a.copie))?;
            let s: String = st.query_row(params![a.noeud, a.fil], |r| r.get(0))?;
            let n: Noeud = serde_json::from_str(&s)?;
            if a.genre == Genre::Audio {
                exiger(
                    a.position == 0
                        && a.pages.is_empty()
                        && n.role == "user"
                        && n.forme == "multimodal_text"
                        && n.documents.is_empty()
                        && n.pieces == ["Audio · transcription disponible"]
                        && matches!(n.parties.as_slice(),[t] if !t.trim().is_empty()),
                )?;
            } else {
                let doc = n
                    .documents
                    .iter()
                    .find(|d| d.position == a.position)
                    .ok_or("Référence absente")?;
                exiger(
                    n.role == "user"
                        && doc.copie.as_ref() == Some(&a.copie)
                        && n.pieces.get(a.position) == Some(&doc.nom),
                )?;
                exiger(match a.genre {
                    Genre::Pdf => {
                        matches!(doc.mode, Mode::Pdf | Mode::Mixte)
                            && (1..=500).contains(&a.pages.len())
                            && a.pages.iter().all(|p| hex(p))
                    }
                    Genre::Texte => matches!(doc.mode, Mode::Texte) && a.pages.is_empty(),
                    _ => matches!(doc.mode, Mode::Ocr | Mode::Copie) && a.pages.is_empty(),
                })?;
            }
            let liste = index.entry(a.noeud.clone()).or_default();
            exiger(liste.iter().all(|x| x.position != a.position))?;
            liste.push(a);
        }
        Ok(Self { objets, index })
    }
    fn completer(&self, v: &mut Value) {
        if let Some(noeuds) = v["noeuds"].as_array_mut() {
            for n in noeuds {
                if let Some(acc) = n["uid"].as_str().and_then(|u| self.index.get(u)) {
                    n["acces"]=Value::Array(acc.iter().map(|a|
                        json!({"position":a.position,"genre":a.genre,"pages":a.pages.len()})
                    ).collect());
                }
            }
        }
    }
    fn ouvrir(&self, fil: &str, uid: &str, pos: &str, page: &str) -> R<Value> {
        use base64::{Engine as _, engine::general_purpose::STANDARD};
        let position = pos.parse::<usize>()?;
        let i = page.parse::<usize>()?;
        exiger(position.to_string() == pos && i.to_string() == page)?;
        let a = self
            .index
            .get(uid)
            .and_then(|liste| {
                liste
                    .iter()
                    .find(|x| x.fil == fil && x.position == position)
            })
            .ok_or("Pièce non admise")?;
        exiger(if a.genre == Genre::Pdf {
            i < a.pages.len()
        } else {
            i == 0
        })?;
        exiger(self.objets.symlink_metadata()?.is_dir())?;
        let lire = |h: &str| relire(&self.objets.join(h), h, 16 * 1024 * 1024);
        let b = lire(&a.copie)?;
        let (mime, contenu) = match a.genre {
            Genre::Audio if wav(&b) => ("audio/wav", b),
            Genre::Texte => return Ok(json!({"texte":std::str::from_utf8(&b)?})),
            Genre::Jpeg if b.starts_with(b"\xff\xd8\xff") => ("image/jpeg", b),
            Genre::Png if b.starts_with(b"\x89PNG\r\n\x1a\n") => ("image/png", b),
            Genre::Webp if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP") => {
                ("image/webp", b)
            }
            Genre::Pdf if b.starts_with(b"%PDF-") => {
                let image = lire(&a.pages[i])?;
                exiger(image.starts_with(b"\x89PNG\r\n\x1a\n"))?;
                ("image/png", image)
            }
            _ => return Err("Format non admis".into()),
        };
        Ok(json!({"mime":mime,"contenu":STANDARD.encode(contenu)}))
    }
}

/// La fenêtre garde la même transaction de lecture, même si le chemin est remplacé.
#[derive(Clone)]
pub struct Lecteur(
    std::sync::Arc<std::sync::Mutex<Connection>>,
    Option<std::sync::Arc<Annexes>>,
);
impl Lecteur {
    pub fn nouveau(db: &Path, sha: &str) -> R<Self> {
        let (base, annexes) = sha
            .split_once(':')
            .map_or((sha, None), |(b, h)| (b, Some(h)));
        controler(db, base, std::io::sink())?;
        let c = ouvrir(db)?;
        controler(db, base, std::io::sink())?;
        let a = annexes
            .map(|h| Annexes::charger(db, &c, base, h))
            .transpose()?;
        Ok(Self(
            std::sync::Arc::new(std::sync::Mutex::new(c)),
            a.map(std::sync::Arc::new),
        ))
    }
    pub fn lire(&self, args: &[&str]) -> R<Value> {
        if let ["echanges", "ouvrir", fil, uid, pos, page] = args {
            return self
                .1
                .as_ref()
                .ok_or("Annexes absentes")?
                .ouvrir(fil, uid, pos, page);
        }
        let c = self.0.lock().map_err(|_| "Lecture interrompue")?;
        let mut v = consulter(&c, args)?;
        if let Some(a) = &self.1
            && args.get(1) == Some(&"lire")
        {
            a.completer(&mut v);
        }
        Ok(v)
    }
}

// Consultation hors interface. L'empreinte attendue est extérieure au dossier.
// Le kit est préparé sur une génération fermée sans autre écrivain.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Conservation {
    version: u32,
    courant: Collection,
    archives: Collection,
    origines: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Collection {
    base: String,
    annexes: String,
    liens: Vec<Lien>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lien {
    fil: String,
    source: String,
    lien: String,
}
#[derive(Deserialize)]
struct Origines {
    version: u32,
    references: Vec<Renvoi>,
}
// Les autres champs de provenance sont documentaires et couverts par le SHA.
#[derive(Deserialize)]
struct Renvoi {
    base: String,
    fil: String,
    noeud: String,
    source: String,
    message_source: String,
    position: usize,
    sha256: Option<String>,
}

fn lien_valide(l: &Lien) -> bool {
    if !identifiant(&l.fil) || !Uuid::parse_str(&l.source).is_ok_and(|u| u.to_string() == l.source)
    {
        return false;
    }
    let Some(fin) = l.lien.strip_prefix("https://chatgpt.com/") else {
        return false;
    };
    let chemin = fin.split('/').collect::<Vec<_>>();
    match chemin.as_slice() {
        ["c", id] => *id == l.source,
        ["g", g, "c", id] => {
            *id == l.source
                && !g.is_empty()
                && g.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        }
        _ => false,
    }
}

/// Vérifie les deux collections, la provenance et tous les objets consultables.
/// La vérification ne lance ni fenêtre, ni synchronisation, ni ouverture externe.
pub fn verifier_conservation(racine: &Path, reference: &str) -> R<Value> {
    exiger(racine.is_absolute() && racine.symlink_metadata()?.is_dir())?;
    let lire = |nom: &str, h: &str, taille| relire(&racine.join(nom), h, taille);
    let meta: Conservation =
        serde_json::from_slice(&lire("provenance.json", reference, 8 * 1024 * 1024)?)?;
    let origines: Origines =
        serde_json::from_slice(&lire("origines.json", &meta.origines, 32 * 1024 * 1024)?)?;
    exiger(meta.version == 1 && origines.version == 1)?;
    let dir = racine.join("objets");
    exiger(dir.symlink_metadata()?.is_dir())?;
    let mut sources = HashSet::new();
    let mut internes = HashSet::new();
    let mut objets = HashSet::new();
    let mut acces = 0;
    let mut pages = 0;
    let mut fils = Vec::new();
    let mut renvois = HashSet::new();
    for r in &origines.references {
        exiger(
            matches!(r.base.as_str(), "courant" | "archives")
                && renvois.insert((&r.base, &r.fil, &r.noeud, r.position)),
        )?;
    }
    for (nom, partie) in [("courant", &meta.courant), ("archives", &meta.archives)] {
        exiger(hex(&partie.base) && hex(&partie.annexes))?;
        let db = racine.join(format!("{nom}.sqlite"));
        let lecteur = Lecteur::nouveau(&db, &format!("{}:{}", partie.base, partie.annexes))?;
        let a = lecteur.1.as_ref().ok_or("Annexes absentes")?;
        let c = lecteur.0.lock().map_err(|_| "Lecture interrompue")?;
        exiger(c.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))? == "ok")?;
        exiger(
            c.prepare("PRAGMA foreign_key_check")?
                .query([])?
                .next()?
                .is_none(),
        )?;
        let nombre: usize = c.query_row("SELECT count(*) FROM fil", [], |r| r.get(0))?;
        exiger(nombre == partie.liens.len())?;
        fils.push(nombre);
        let mut fil = c.prepare("SELECT source FROM fil WHERE id=?")?;
        for l in &partie.liens {
            exiger(
                lien_valide(l)
                    && sources.insert(&l.source)
                    && internes.insert(&l.fil)
                    && fil.query_row([&l.fil], |r| r.get::<_, String>(0))? == l.source,
            )?;
        }
        let mut noeud=c.prepare("SELECT f.source,n.source,n.donnees FROM noeud n JOIN fil f ON n.fil=f.id WHERE n.fil=? AND n.id=?")?;
        let mut lies = 0;
        for r in origines.references.iter().filter(|r| r.base == nom) {
            let (s, m, brut): (String, String, String) = noeud
                .query_row(params![r.fil, r.noeud], |l| {
                    Ok((l.get(0)?, l.get(1)?, l.get(2)?))
                })?;
            let n: Noeud = serde_json::from_str(&brut)?;
            exiger(s == r.source && m == r.message_source && r.position < n.pieces.len())?;
            let entree = a.index.get(&r.noeud).and_then(|liste| {
                liste
                    .iter()
                    .find(|x| x.fil == r.fil && x.position == r.position)
            });
            exiger(entree.map(|x| &x.copie) == r.sha256.as_ref())?;
            if entree.is_some() {
                lies += 1;
            }
        }
        exiger(lies == a.index.values().map(Vec::len).sum::<usize>())?;
        acces += lies;
        for x in a.index.values().flatten() {
            objets.insert(x.copie.clone());
            objets.extend(x.pages.iter().cloned());
            pages += x.pages.len();
            for i in 0..x.pages.len().max(1) {
                a.ouvrir(&x.fil, &x.noeud, &x.position.to_string(), &i.to_string())?;
            }
        }
    }
    let total = objets.len();
    for chemin in fs::read_dir(dir)? {
        let entree = chemin?;
        let nom = entree
            .file_name()
            .into_string()
            .map_err(|_| "Nom inattendu")?;
        exiger(entree.file_type()?.is_file() && (nom == ".DS_Store" || objets.remove(&nom)))?;
    }
    exiger(objets.is_empty())?;
    Ok(
        json!({"courant":fils[0],"archives":fils[1],"objets":total,"acces":acces,"pages":pages,"references":renvois.len()}),
    )
}
