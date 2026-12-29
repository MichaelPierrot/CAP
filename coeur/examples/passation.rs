//! Banc hors application. Une mission fictive et deux générations de relais.
//! SQLite en mémoire ou sur disque isolé. Preuves simulées et aucun envoi d’ordre.
//! L'identité de l'exécutant devra venir d'un canal authentifié indépendant.
#[path = "passation/disque.rs"]
mod disque;
use cap_coeur::{Resultat, empreinte, observations::Identite};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Etat {
    Recue,
    Enregistree,
    Attente,
    Incertaine,
    Appliquee,
    ArretConfirme,
}
impl Etat {
    fn libelle(self) -> &'static str {
        match self {
            Self::Recue => "Demande reçue",
            Self::Enregistree => "Demande enregistrée",
            Self::Attente => "Application en attente",
            Self::Incertaine => "Effet ou arrêt incertain",
            Self::Appliquee => "Demande appliquée",
            Self::ArretConfirme => "Arrêt confirmé",
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
enum Acte {
    Pause,
    Arret,
}
#[derive(Clone, Serialize)]
struct Demande {
    // La génération de la cible reste celle du travail à interrompre.
    id: Identite,
    relais: u32,
    // Rang de la demande dans la chronologie fictive de la cible.
    emission: u64,
    acte: Acte,
}
impl Demande {
    fn recevoir(&self) -> Resultat<Etat> {
        if self.id.mission != "atlas"
            || self.id.generation == 0
            || self.relais == 0
            || self.emission == 0
            || [&self.id.operation, &self.id.tentative, &self.id.destination]
                .iter()
                .any(|s| {
                    s.is_empty()
                        || s.len() > 96
                        || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                })
        {
            return Err("Demande invalide".into());
        }
        Ok(Etat::Recue)
    }
    fn reference(&self) -> Resultat<String> {
        Ok(empreinte(&serde_json::to_vec(self)?))
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Point {
    Pause,
    Revocation,
    FinProcessus,
    FermetureRelais,
    Annulation,
    Vidage,
}
const ARRET: [Point; 5] = [
    Point::Revocation,
    Point::FinProcessus,
    Point::FermetureRelais,
    Point::Annulation,
    Point::Vidage,
];
struct Marque {
    demande: String,
    point: Point,
    rang: u64,
}
impl Marque {
    fn valable(&self, d: &Demande, point: Point) -> Resultat<bool> {
        Ok(self.point == point && self.rang > d.emission && self.demande == d.reference()?)
    }
}
enum Constat {
    Accuse,
    Coupure,
    PauseVerifiee(Marque),
    Fin([Option<Marque>; 5]),
}
fn preuve_complete(d: &Demande, preuves: &[Option<Marque>; 5]) -> Resultat<bool> {
    let mut rangs = [0; 5];
    for (i, p) in preuves.iter().enumerate() {
        let Some(m) = p else { return Ok(false) };
        if !m.valable(d, ARRET[i])? {
            return Ok(false);
        }
        rangs[i] = m.rang;
    }
    // Après révocation et extinction des sources, recompter les files en dernier.
    let [revocation, processus, relais, annulation, vidage] = rangs;
    Ok([processus, relais, annulation]
        .iter()
        .all(|n| revocation < *n && *n < vidage))
}
fn lire(c: &Connection, d: &Demande) -> Resultat<Option<Etat>> {
    // La référence lie les champs de la demande d'origine. Vérifier également
    // les colonnes utilisées pour sélectionner la cible et les arrêts.
    let ligne: Option<(String, String, bool)> = c
        .query_row(
            "SELECT reference,etat,(relais=? AND cible=? AND generation=? AND arret=?)
         FROM demandes WHERE operation=?",
            params![
                d.relais,
                d.id.destination,
                d.id.generation,
                d.acte == Acte::Arret,
                d.id.operation
            ],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((reference, etat, meme_cible)) = ligne else {
        return Ok(None);
    };
    if !meme_cible || d.reference()? != reference {
        return Err("Opération déjà liée à une autre demande".into());
    }
    [
        Etat::Enregistree,
        Etat::Attente,
        Etat::Incertaine,
        Etat::Appliquee,
        Etat::ArretConfirme,
    ]
    .into_iter()
    .find(|e| {
        e.libelle() == etat
            && !matches!(
                (d.acte, e),
                (Acte::Pause, Etat::ArretConfirme) | (Acte::Arret, Etat::Appliquee)
            )
    })
    .map(Some)
    .ok_or_else(|| "État inconnu".into())
}
fn initialiser() -> Resultat<Connection> {
    let c = Connection::open_in_memory()?;
    creer_tables(&c)?;
    Ok(c)
}
fn creer_tables(c: &Connection) -> Resultat<()> {
    c.execute_batch("CREATE TABLE relais(numero INTEGER NOT NULL);
        INSERT INTO relais VALUES (1);
        CREATE TABLE demandes(operation TEXT PRIMARY KEY,reference TEXT NOT NULL,relais INTEGER NOT NULL,
        cible TEXT NOT NULL,generation INTEGER NOT NULL,arret INTEGER NOT NULL,etat TEXT NOT NULL) STRICT;")?;
    Ok(())
}
fn generation(c: &Connection) -> Resultat<u32> {
    Ok(c.query_row("SELECT numero FROM relais", [], |r| r.get(0))?)
}
fn retenir(c: &mut Connection, d: &Demande) -> Resultat<Etat> {
    let t = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    inscrire(&t, d)?;
    t.commit()?;
    lire(c, d)?.ok_or_else(|| "Enregistrement non confirmé".into())
}
// Conserver le même point de validation pour le banc mémoire et les coupures.
fn inscrire(t: &Transaction<'_>, d: &Demande) -> Resultat<()> {
    d.recevoir()?;
    if lire(t, d)?.is_some() {
        return Ok(());
    }
    if generation(t)? != d.relais {
        return Err("Ancien relais".into());
    }
    if d.acte == Acte::Pause
        && t.query_row(
            "SELECT EXISTS(SELECT 1 FROM demandes WHERE cible=? AND generation=? AND arret=1)",
            params![d.id.destination, d.id.generation],
            |r| r.get(0),
        )?
    {
        return Err("Arrêt prioritaire".into());
    }
    if d.acte == Acte::Arret {
        t.execute(
            "UPDATE demandes SET etat=? WHERE cible=? AND generation=? AND arret=0 AND etat IN (?,?)",
            params![Etat::Incertaine.libelle(),d.id.destination,d.id.generation,Etat::Enregistree.libelle(),Etat::Attente.libelle()],
        )?;
    }
    t.execute(
        "INSERT INTO demandes VALUES(?,?,?,?,?,?,?)",
        params![
            d.id.operation,
            d.reference()?,
            d.relais,
            d.id.destination,
            d.id.generation,
            d.acte == Acte::Arret,
            Etat::Enregistree.libelle()
        ],
    )?;
    Ok(())
}
// Aucun accusé, délai ou changement de relais ne prouve un effet.
fn constater(c: &mut Connection, d: &Demande, executant: &str, fait: Constat) -> Resultat<Etat> {
    let t = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if generation(&t)? != d.relais || d.id.destination != executant {
        return Err("Retour isolé".into());
    }
    let avant = lire(&t, d)?.ok_or("Demande non enregistrée")?;
    if matches!(avant, Etat::Appliquee | Etat::ArretConfirme) {
        return Ok(avant);
    }
    let arret: bool = t.query_row(
        "SELECT EXISTS(SELECT 1 FROM demandes WHERE cible=? AND generation=? AND arret=1)",
        params![d.id.destination, d.id.generation],
        |r| r.get(0),
    )?;
    if arret && d.acte != Acte::Arret {
        return Err("Retour antérieur à un arrêt".into());
    }
    let apres = match (d.acte, fait) {
        (_, Constat::Accuse) if avant == Etat::Enregistree => Etat::Attente,
        (_, Constat::Accuse) => avant,
        (_, Constat::Coupure) => Etat::Incertaine,
        (Acte::Pause, Constat::PauseVerifiee(m)) => {
            if m.valable(d, Point::Pause)? {
                Etat::Appliquee
            } else {
                Etat::Incertaine
            }
        }
        (Acte::Arret, Constat::Fin(preuves)) => {
            if preuve_complete(d, &preuves)? {
                Etat::ArretConfirme
            } else {
                Etat::Incertaine
            }
        }
        _ => return Err("Preuve hors cible".into()),
    };
    t.execute(
        "UPDATE demandes SET etat=? WHERE operation=?",
        params![apres.libelle(), d.id.operation],
    )?;
    t.commit()?;
    Ok(apres)
}
fn prendre_suite(base: &[u8], attendu: &str, precedent: u32) -> Resultat<Connection> {
    if empreinte(base) != attendu {
        return Err("Copie périmée ou non vérifiée".into());
    }
    let mut c = Connection::open_in_memory()?;
    c.deserialize_read_exact("main", base, base.len(), false)?;
    passer_relais(&mut c, precedent)?;
    Ok(c)
}
fn passer_relais(c: &mut Connection, precedent: u32) -> Resultat<()> {
    let t = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if generation(&t)? != precedent {
        return Err("Génération inattendue".into());
    }
    let suite = precedent.checked_add(1).ok_or("Relais épuisés")?;
    t.execute("UPDATE relais SET numero=?", [suite])?;
    t.execute(
        "UPDATE demandes SET etat=? WHERE etat IN (?,?)",
        params![
            Etat::Incertaine.libelle(),
            Etat::Enregistree.libelle(),
            Etat::Attente.libelle()
        ],
    )?;
    t.commit()?;
    Ok(())
}
fn demande(acte: Acte, relais: u32) -> Demande {
    Demande {
        id: Identite {
            mission: "atlas".into(),
            generation: 1,
            destination: "A".into(),
            operation: if acte == Acte::Pause {
                "pause-1"
            } else {
                "arret-1"
            }
            .into(),
            tentative: "T1".into(),
        },
        acte,
        relais,
        emission: if acte == Acte::Pause { 1 } else { 10 },
    }
}
fn pause_verifiee(d: &Demande) -> Resultat<Constat> {
    Ok(Constat::PauseVerifiee(Marque {
        demande: d.reference()?,
        point: Point::Pause,
        rang: 2,
    }))
}
fn preuves(d: &Demande) -> Resultat<[Option<Marque>; 5]> {
    let demande = d.reference()?;
    Ok(std::array::from_fn(|i| {
        Some(Marque {
            demande: demande.clone(),
            point: ARRET[i],
            rang: 11 + i as u64,
        })
    }))
}
fn simulation() -> Resultat<Vec<Etat>> {
    let mut a = initialiser()?;
    let pause = demande(Acte::Pause, 1);
    let mut etapes = vec![
        pause.recevoir()?,
        retenir(&mut a, &pause)?,
        constater(&mut a, &pause, "A", Constat::Accuse)?,
    ];
    // L'effet fictif est connu de A seulement. Son retour est perdu.
    let tardif = pause_verifiee(&pause)?;
    etapes.push(constater(&mut a, &pause, "A", Constat::Coupure)?);
    let copie = a.serialize("main")?.to_vec();
    drop(a);
    // Le repère indépendant est simulé ici, sans garantie de fraîcheur réelle.
    let mut b = prendre_suite(&copie, &empreinte(&copie), 1)?;
    let arret = demande(Acte::Arret, 2);
    etapes.push(retenir(&mut b, &arret)?);
    etapes.push(constater(&mut b, &arret, "A", Constat::Accuse)?);
    assert!(constater(&mut b, &pause, "A", tardif).is_err());
    assert!(constater(&mut b, &arret, "B", Constat::Fin(preuves(&arret)?)).is_err());
    assert_eq!(retenir(&mut b, &pause)?, Etat::Incertaine);
    let mut partiel = preuves(&arret)?;
    partiel[2] = None;
    etapes.push(constater(&mut b, &arret, "A", Constat::Fin(partiel))?);
    etapes.push(constater(
        &mut b,
        &arret,
        "A",
        Constat::Fin(preuves(&arret)?),
    )?);
    Ok(etapes)
}
fn main() -> Resultat<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !args.is_empty() {
        return disque::lancer(&args);
    }
    println!("Simulation locale · aucune commande envoyée");
    for e in simulation()? {
        println!("{}", e.libelle())
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chaque_preuve_manquante_interdit_la_confirmation() -> Resultat<()> {
        for absent in 0..5 {
            let mut c = initialiser()?;
            let stop = demande(Acte::Arret, 1);
            retenir(&mut c, &stop)?;
            let mut pieces = preuves(&stop)?;
            pieces[absent] = None;
            let fait = Constat::Fin(pieces);
            assert_eq!(constater(&mut c, &stop, "A", fait)?, Etat::Incertaine);
            assert_eq!(
                constater(&mut c, &stop, "A", Constat::Accuse)?,
                Etat::Incertaine
            );
            assert_eq!(
                constater(&mut c, &stop, "A", Constat::Fin(preuves(&stop)?))?,
                Etat::ArretConfirme
            );
            assert_eq!(retenir(&mut c, &stop)?, Etat::ArretConfirme);
        }
        Ok(())
    }
    #[test]
    fn preuve_perimee_melangee_ou_prematuree() -> Resultat<()> {
        let mut c = initialiser()?;
        let d = demande(Acte::Arret, 1);
        retenir(&mut c, &d)?;
        for cas in 0..5 {
            let mut pieces = preuves(&d)?;
            let mut autre = d.clone();
            match cas {
                0 => pieces[0].as_mut().unwrap().rang = d.emission,
                1 => pieces[4].as_mut().unwrap().rang = 12,
                2 => {
                    autre.id.tentative = "T2".into();
                    pieces[1] = preuves(&autre)?[1].take()
                }
                3 => {
                    autre.id.generation = 2;
                    pieces[2] = preuves(&autre)?[2].take()
                }
                _ => pieces.swap(1, 3),
            }
            assert_eq!(
                constater(&mut c, &d, "A", Constat::Fin(pieces))?,
                Etat::Incertaine
            );
        }
        Ok(())
    }
    #[test]
    fn passation_sur_interruption_sans_retour() -> Resultat<()> {
        let mut c = initialiser()?;
        let d = demande(Acte::Pause, 1);
        assert_eq!(d.recevoir()?, Etat::Recue);
        assert!(lire(&c, &d)?.is_none());
        retenir(&mut c, &d)?;
        constater(&mut c, &d, "A", Constat::Accuse)?;
        let b = c.serialize("main")?.to_vec();
        let mut reprise = prendre_suite(&b, &empreinte(&b), 1)?;
        assert_eq!(lire(&reprise, &d)?, Some(Etat::Incertaine));
        let autre = demande(Acte::Pause, 2);
        assert!(retenir(&mut reprise, &autre).is_err());
        assert!(constater(&mut reprise, &d, "A", pause_verifiee(&d)?).is_err());
        assert_eq!(lire(&reprise, &d)?, Some(Etat::Incertaine));
        Ok(())
    }
    #[test]
    fn coupure_passation_et_arret() -> Resultat<()> {
        use Etat::*;
        assert_eq!(
            simulation()?,
            [
                Recue,
                Enregistree,
                Attente,
                Incertaine,
                Enregistree,
                Attente,
                Incertaine,
                ArretConfirme
            ]
        );
        Ok(())
    }
    #[test]
    fn aucun_doublon_ni_confusion_de_tentative() -> Resultat<()> {
        let mut c = initialiser()?;
        let d = demande(Acte::Pause, 1);
        assert!(constater(&mut c, &d, "A", pause_verifiee(&d)?).is_err());
        retenir(&mut c, &d)?;
        let mut autre = d.clone();
        autre.id.tentative = "T2".into();
        assert!(retenir(&mut c, &autre).is_err());
        assert!(constater(&mut c, &autre, "A", pause_verifiee(&d)?).is_err());
        autre = d.clone();
        autre.id.generation = 2;
        assert!(constater(&mut c, &autre, "A", pause_verifiee(&d)?).is_err());
        assert_eq!(
            constater(&mut c, &d, "A", pause_verifiee(&d)?)?,
            Etat::Appliquee
        );
        assert_eq!(retenir(&mut c, &d)?, Etat::Appliquee);
        assert_eq!(
            c.query_row("SELECT count(*) FROM demandes", [], |r| r
                .get::<_, usize>(0))?,
            1
        );
        Ok(())
    }
    #[test]
    fn arret_prime_et_reprise_sans_relance() -> Resultat<()> {
        let mut c = initialiser()?;
        let d = demande(Acte::Pause, 1);
        retenir(&mut c, &d)?;
        let vieille = c.serialize("main")?.to_vec();
        let stop = demande(Acte::Arret, 1);
        retenir(&mut c, &stop)?;
        assert!(constater(&mut c, &d, "A", pause_verifiee(&d)?).is_err());
        assert!(constater(&mut c, &stop, "A", pause_verifiee(&d)?).is_err());
        let copie = c.serialize("main")?.to_vec();
        let h = empreinte(&copie);
        assert!(prendre_suite(&vieille, &h, 1).is_err());
        assert!(prendre_suite(&copie, &h, 2).is_err());
        let mut suite = prendre_suite(&copie, &h, 1)?;
        assert_eq!(lire(&suite, &stop)?, Some(Etat::Incertaine));
        let mut autre = demande(Acte::Pause, 2);
        autre.id.operation = "pause-2".into();
        assert!(retenir(&mut suite, &autre).is_err());
        Ok(())
    }
}
