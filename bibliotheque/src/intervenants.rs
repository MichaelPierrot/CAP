//! Dépôt d'essai par mission. L'hôte garde le dernier témoin hors de la copie.
//! Les ordres locaux ne se désérialisent jamais depuis les documents importés.
use cap_coeur::{
    Erreur, Resultat,
    contributions::{Admission, Attribution, Cadre, Origine, Registre},
    empreinte,
    observations::sha,
};
use cap_systeme::{creer_fichier, creer_prive, prive, synchroniser};
use rusqlite::{Connection, OpenFlags, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    time::Duration,
};
use uuid::Uuid;

const MAX_DROITS: usize = 4 * 1024 * 1024;
const MAX_TEXTE: usize = 17 * 1024 * 1024;
const LIMITE: usize = 4096;

fn exiger(b: bool) -> Resultat<()> {
    if b { Ok(()) } else { Err(Erreur::Conflit) }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lien {
    agent: Uuid,
    travail: String,
    versions: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Autorite {
    format: u32,
    registre: Uuid,
    mission: String,
    generation: u64,
    personnes: BTreeMap<Uuid, String>,
    acces: BTreeSet<Origine>,
    retraits: BTreeSet<Origine>,
    preuves_utilisees: BTreeSet<String>,
    liens: BTreeMap<String, Lien>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    receptions: BTreeMap<Uuid, String>,
    donnees: String,
}

impl Autorite {
    fn cadre(&self) -> Cadre {
        Cadre {
            execution: Uuid::new_v4().to_string(),
            mission: self.mission.clone(),
            acces: self.acces.clone(),
            retraits: self.retraits.clone(),
        }
    }

    // Seules des décisions locales conservées dans l'autorité courante
    // peuvent être réévaluées. Aucun reçu de session n'est restauré.
    fn liens_actifs(&self, cadre: &Cadre) -> Resultat<Vec<Attribution>> {
        let controle = cadre.repere()?;
        self.liens
            .iter()
            .map(|(preuve, lien)| {
                exiger(
                    self.personnes.contains_key(&lien.agent)
                        && self.preuves_utilisees.contains(preuve),
                )?;
                Ok(Attribution {
                    controle: controle.clone(),
                    travail: lien.travail.clone(),
                    agent: lien.agent.to_string(),
                    preuve: preuve.clone(),
                    versions: lien.versions.clone(),
                })
            })
            .collect()
    }
    fn verifier(&self, octets: &[u8]) -> Resultat<()> {
        exiger(
            self.format == 1
                && !self.registre.is_nil()
                && self.generation > 0
                && self.acces.is_disjoint(&self.retraits)
                && self.acces.len() + self.retraits.len() <= LIMITE
                && self.personnes.len() <= LIMITE
                && self.preuves_utilisees.len() <= LIMITE,
        )?;
        let c = self.cadre();
        let r = Registre::restaurer(&c, octets, &self.donnees)?;
        exiger(r.sauvegarder()? == octets)?;
        r.vue(&self.liens_actifs(&c)?)?;
        Ok(())
    }
}

/// Deux flux privés, en clair. Conserver le témoin courant séparément.
/// La copie de contenu seule ne confère aucun droit.
pub struct Copie {
    pub autorite: Vec<u8>,
    pub contenu: Vec<u8>,
}

impl Copie {
    fn verifier(&self, temoin: &str) -> Resultat<Autorite> {
        exiger(
            self.autorite.len() <= MAX_DROITS
                && self.contenu.len() <= MAX_TEXTE
                && sha(temoin)
                && empreinte(&self.autorite) == temoin,
        )?;
        let a: Autorite = serde_json::from_slice(&self.autorite)?;
        a.verifier(&self.contenu)?;
        Ok(a)
    }
}

/// Sélection de l'hôte local après contrôle du mandat et des justificatifs.
pub enum Decision<'a> {
    Inscrire {
        agent: Uuid,
        nom: &'a str,
    },
    Reception(&'a passation::Recu),
    Ouvrir(&'a Origine),
    Retirer(&'a Origine),
    Importer {
        origine: &'a Origine,
        fiche: &'a [u8],
    },
    Attribuer {
        agent: Uuid,
        travail: &'a str,
        preuve: &'a str,
        versions: Vec<String>,
    },
    Delier(&'a str),
}

/// Conserver les deux repères avant validation. En cas d'interruption,
/// relire avec ces repères pour déterminer si la transaction a abouti.
pub struct Modification {
    avant: String,
    apres: String,
    copie: Copie,
}

impl Modification {
    pub fn temoin(&self) -> &str {
        &self.apres
    }
    pub fn appliquer(self, dir: &Path) -> Resultat<()> {
        let mut db = connexion(dir, true)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        lire(&tx, &self.avant)?;
        if self.avant != self.apres {
            exiger(
                tx.execute(
                    "UPDATE intervenants_v1 SET autorite=?1, contenu=?2 WHERE id=1",
                    params![self.copie.autorite, self.copie.contenu],
                )? == 1,
            )?;
            lire(&tx, &self.apres)?;
        }
        tx.commit()?;
        Ok(())
    }
}

pub mod passation;
pub mod temoin;
fn connexion(dir: &Path, ecriture: bool) -> Resultat<Connection> {
    base(dir, "intervenants.sqlite", ecriture)
}
fn base(dir: &Path, nom: &str, ecriture: bool) -> Resultat<Connection> {
    prive(dir)?;
    let p = dir.join(nom);
    let m = p.symlink_metadata()?;
    exiger(m.is_file())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        exiger(m.mode() & 0o077 == 0 && m.nlink() == 1)?;
    }
    let acces = if ecriture {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let db = Connection::open_with_flags(p, acces | OpenFlags::SQLITE_OPEN_NOFOLLOW)?;
    db.busy_timeout(Duration::from_secs(2))?;
    db.execute_batch(
        "PRAGMA trusted_schema=OFF; PRAGMA temp_store=MEMORY; PRAGMA synchronous=FULL;",
    )?;
    Ok(db)
}

fn lire(db: &Connection, temoin: &str) -> Resultat<(Autorite, Copie)> {
    let copie=db.query_row("SELECT autorite, contenu FROM intervenants_v1 WHERE id=1 AND length(autorite)<=?1 AND length(contenu)<=?2",
         params![MAX_DROITS as i64, MAX_TEXTE as i64],|r|Ok(Copie{autorite:r.get(0)?,contenu:r.get(1)?}))?;
    Ok((copie.verifier(temoin)?, copie))
}

fn installer(dir: &Path, copie: Copie, temoin: &str) -> Resultat<()> {
    copie.verifier(temoin)?;
    let parent = dir.parent().ok_or("Emplacement manquant")?;
    prive(parent)?;
    exiger(parent.canonicalize()? == parent)?;
    creer_prive(dir)?;
    creer_fichier(&dir.join("intervenants.sqlite"))?;
    let mut db = connexion(dir, true)?;
    let tx = db.transaction()?;
    tx.execute_batch("CREATE TABLE intervenants_v1(id INTEGER PRIMARY KEY CHECK(id=1),autorite BLOB NOT NULL,contenu BLOB NOT NULL) STRICT;")?;
    tx.execute(
        "INSERT INTO intervenants_v1 VALUES (1,?1,?2)",
        params![copie.autorite, copie.contenu],
    )?;
    lire(&tx, temoin)?;
    tx.commit()?;
    drop(db);
    synchroniser(dir)?;
    synchroniser(parent)?;
    Ok(())
}

pub fn creer(dir: &Path, mission: &str) -> Resultat<String> {
    let mut a = Autorite {
        format: 1,
        registre: Uuid::new_v4(),
        mission: mission.into(),
        generation: 1,
        personnes: BTreeMap::new(),
        acces: BTreeSet::new(),
        retraits: BTreeSet::new(),
        liens: BTreeMap::new(),
        preuves_utilisees: BTreeSet::new(),
        receptions: BTreeMap::new(),
        donnees: String::new(),
    };
    let contenu = Registre::nouveau(&a.cadre())?.sauvegarder()?;
    a.donnees = empreinte(&contenu);
    let autorite = serde_json::to_vec(&a)?;
    let temoin = empreinte(&autorite);
    installer(dir, Copie { autorite, contenu }, &temoin)?;
    Ok(temoin)
}

pub fn preparer(dir: &Path, temoin: &str, decision: Decision<'_>) -> Resultat<Modification> {
    let (mut a, mut copie) = lire(&connexion(dir, false)?, temoin)?;
    match decision {
        Decision::Inscrire { agent, nom } => {
            exiger(
                !agent.is_nil()
                    && !nom.trim().is_empty()
                    && nom.len() <= 256
                    && !nom.chars().any(char::is_control)
                    && a.personnes.insert(agent, nom.into()).is_none(),
            )?;
        }
        Decision::Reception(r) => {
            exiger(
                a.receptions.len() < LIMITE
                    && r.autorite == temoin
                    && a.receptions.insert(r.id, r.empreinte.clone()).is_none(),
            )?;
        }
        Decision::Ouvrir(o) => {
            exiger(!a.retraits.contains(o) && a.acces.insert(o.clone()))?;
        }
        Decision::Retirer(o) => {
            exiger(a.acces.remove(o) && a.retraits.insert(o.clone()))?;
            let c = a.cadre();
            copie.contenu = Registre::restaurer(&c, &copie.contenu, &a.donnees)?.sauvegarder()?;
            a.liens.clear();
        }
        Decision::Importer { origine, fiche } => {
            let c = a.cadre();
            let mut r = Registre::restaurer(&c, &copie.contenu, &a.donnees)?;
            if r.importer(origine, fiche)? == Admission::DejaVue {
                return Ok(Modification {
                    avant: temoin.into(),
                    apres: temoin.into(),
                    copie,
                });
            }
            let actifs: BTreeSet<_> = r
                .vue(&[])?
                .iter()
                .flat_map(|x| x.traces.iter().map(|t| t.empreinte))
                .collect();
            a.liens
                .retain(|_, l| l.versions.iter().all(|v| actifs.contains(v.as_str())));
            copie.contenu = r.sauvegarder()?;
        }
        Decision::Attribuer {
            agent,
            travail,
            preuve,
            versions,
        } => {
            exiger(a.preuves_utilisees.insert(preuve.into()))?;
            a.liens.insert(
                preuve.into(),
                Lien {
                    agent,
                    travail: travail.into(),
                    versions,
                },
            );
        }
        Decision::Delier(preuve) => {
            exiger(a.liens.remove(preuve).is_some())?;
        }
    }
    a.generation = a.generation.checked_add(1).ok_or(Erreur::Conflit)?;
    a.donnees = empreinte(&copie.contenu);
    copie.autorite = serde_json::to_vec(&a)?;
    let apres = empreinte(&copie.autorite);
    copie.verifier(&apres)?;
    Ok(Modification {
        avant: temoin.into(),
        apres,
        copie,
    })
}

pub fn sauvegarder(dir: &Path, temoin: &str) -> Resultat<Copie> {
    Ok(lire(&connexion(dir, false)?, temoin)?.1)
}

/// La référence du contenu est celle de la génération sauvegardée. L'autorité
/// et son témoin sont ceux d'aujourd'hui. Aucun écrasement du dépôt actif.
pub fn restaurer(
    neuf: &Path,
    autorite: &[u8],
    courant: &str,
    contenu: &[u8],
    reference: &str,
) -> Resultat<()> {
    exiger(
        autorite.len() <= MAX_DROITS
            && empreinte(autorite) == courant
            && contenu.len() <= MAX_TEXTE,
    )?;
    let a: Autorite = serde_json::from_slice(autorite)?;
    let c = a.cadre();
    let filtre = Registre::restaurer(&c, contenu, reference)?.sauvegarder()?;
    // Une ancienne révision encore visible ne peut remplacer la plus récente.
    installer(
        neuf,
        Copie {
            autorite: autorite.to_vec(),
            contenu: filtre,
        },
        courant,
    )
}

pub fn consulter(dir: &Path, temoin: &str) -> Resultat<serde_json::Value> {
    let (a, copie) = lire(&connexion(dir, false)?, temoin)?;
    let c = a.cadre();
    let r = Registre::restaurer(&c, &copie.contenu, &a.donnees)?;
    let liens = a.liens_actifs(&c)?;
    Ok(
        serde_json::json!({"mission":a.mission,"generation":a.generation,
                           "intervenants":a.personnes,"contributions":r.vue(&liens)?}),
    )
}

fn ecrire(dir: &Path, nom: &str, octets: &[u8]) -> Resultat<()> {
    use std::io::Write;
    let mut f = creer_fichier(&dir.join(nom))?;
    f.write_all(octets)?;
    f.sync_all()?;
    Ok(())
}
fn relire(dir: &Path, nom: &str, max: usize) -> Resultat<Vec<u8>> {
    use std::io::Read;
    prive(dir)?;
    let (f, len) = cap_systeme::ouvrir_fichier(&dir.join(nom))?;
    exiger(len <= max as u64)?;
    let mut b = Vec::new();
    f.take(max as u64 + 1).read_to_end(&mut b)?;
    exiger(b.len() as u64 == len)?;
    Ok(b)
}

/// Destination privée neuve. Le témoin d'autorité est conservé par l'hôte.
/// Un répertoire interrompu ne doit jamais être repris en écriture.
pub fn archiver(dir: &Path, temoin: &str, neuf: &Path) -> Resultat<String> {
    let copie = sauvegarder(dir, temoin)?;
    let parent = neuf.parent().ok_or("Emplacement manquant")?;
    prive(parent)?;
    exiger(parent.canonicalize()? == parent)?;
    creer_prive(neuf)?;
    ecrire(neuf, "autorite.json", &copie.autorite)?;
    ecrire(neuf, "contenu.json", &copie.contenu)?;
    synchroniser(neuf)?;
    synchroniser(parent)?;
    exiger(
        relire(neuf, "autorite.json", MAX_DROITS)? == copie.autorite
            && relire(neuf, "contenu.json", MAX_TEXTE)? == copie.contenu,
    )?;
    Ok(empreinte(&copie.contenu))
}

pub fn reprendre(
    neuf: &Path,
    droits: &Path,
    courant: &str,
    donnees: &Path,
    reference: &str,
) -> Resultat<()> {
    let autorite = relire(droits, "autorite.json", MAX_DROITS)?;
    let contenu = relire(donnees, "contenu.json", MAX_TEXTE)?;
    restaurer(neuf, &autorite, courant, &contenu, reference)
}
