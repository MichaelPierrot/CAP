//! Un dépôt de fichier hors de SQLite matérialise l'effet du banc.
//! Le parent observe le dépôt indépendamment du registre des demandes.
use super::*;
use std::io::Write;

fn preparer(dir: &Path) -> Resultat<Connection> {
    let c = creer(dir)?;
    c.execute_batch("CREATE TABLE recus(reference TEXT PRIMARY KEY) STRICT;")?;
    Ok(c)
}

fn controler_registre(dir: &Path, d: &Demande, recu: bool) -> Resultat<()> {
    let c = ouvrir(dir)?;
    controler(&c, 1)?;
    let (total, concordants): (u32, u32) = c.query_row(
        "SELECT count(*), count(*) FILTER(WHERE reference=?) FROM recus",
        [d.reference()?],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    verifier(
        lire(&c, d)? == Some(Etat::Incertaine) && total == u32::from(recu) && concordants == total,
        "État d’arrêt ou reçu de dépôt inattendu",
    )
}

// Pour cette demande d'arrêt du banc, préférer un doute durable à un second
// envoi. Le passage à Incertaine n'atteste aucune exécution.
fn emettre(
    c: &mut Connection,
    d: &Demande,
    action: impl FnOnce() -> Resultat<()>,
) -> Resultat<bool> {
    let t = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    verifier(
        d.acte == Acte::Arret && d.id.destination == "A" && generation(&t)? == d.relais,
        "Émetteur hors périmètre",
    )?;
    let etat = lire(&t, d)?.ok_or("Arrêt absent")?;
    if etat != Etat::Enregistree {
        return Ok(false);
    }
    let n = t.execute(
        "UPDATE demandes SET etat=? WHERE operation=? AND etat=?",
        params![
            Etat::Incertaine.libelle(),
            d.id.operation,
            Etat::Enregistree.libelle()
        ],
    )?;
    verifier(n == 1, "Réservation impossible")?;
    t.commit()?;
    // La réservation doit survivre à la perte de cette seconde transaction.
    // Seul le dépôt local borné de cet exemple se fait sous verrou SQLite.
    // Une passation entre les deux transactions invalide l'autorisation.
    let t = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    verifier(
        generation(&t)? == d.relais && lire(&t, d)? == Some(Etat::Incertaine),
        "Dépôt hors génération ou hors état",
    )?;
    action()?;
    // Le reçu ne concerne que le dépôt, jamais l'arrêt complet.
    t.execute("INSERT INTO recus VALUES(?)", [d.reference()?])?;
    t.commit()?;
    Ok(true)
}

fn contenu(dir: &Path, d: &Demande, pid: u32) -> Resultat<String> {
    Ok(format!("{} {} {pid}\n", nom_essai(dir)?, d.reference()?))
}
fn deposer(dir: &Path, d: &Demande) -> Resultat<()> {
    ecrire(dir, d, false)
}
fn ecrire(dir: &Path, d: &Demande, couper: bool) -> Resultat<()> {
    // Un nouveau fichier par appel, sans remplacement possible.
    let mut f = Builder::new().prefix("preparation-").tempfile_in(dir)?;
    f.write_all(contenu(dir, d, std::process::id())?.as_bytes())?;
    if couper {
        signal(dir, "pendant-effet")?;
        thread::sleep(DELAI + DELAI);
    }
    f.as_file().sync_all()?;
    // Un fichier entièrement lisible peut encore précéder le retour de sync_all.
    let mut nom = OsString::from("depot-");
    nom.push(f.path().file_name().ok_or("Nom de préparation absent")?);
    f.persist_noclobber(dir.join(nom)).map_err(|e| e.error)?;
    Ok(())
}
#[derive(Debug, PartialEq, Eq)]
enum Depot {
    Absent,
    // Les octets concordent mais le dépôt n’est pas validé.
    PreparationLisible,
    Unique,
    Douteux,
}
fn observer(dir: &Path, d: &Demande, pid: u32) -> Resultat<Depot> {
    let attendu = contenu(dir, d, pid)?;
    let mut trouve = Depot::Absent;
    for entree in fs::read_dir(dir)? {
        let e = entree?;
        let nom = e.file_name();
        let nom = nom.to_string_lossy();
        let nature = if nom.starts_with("preparation-") {
            Depot::PreparationLisible
        } else if nom.starts_with("depot-") {
            Depot::Unique
        } else {
            continue;
        };
        let m = e.path().symlink_metadata()?;
        if trouve != Depot::Absent || !m.is_file() || m.len() != attendu.len() as u64 {
            return Ok(Depot::Douteux);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if m.nlink() != 1 {
                return Ok(Depot::Douteux);
            }
        }
        if fs::read(e.path())? != attendu.as_bytes() {
            return Ok(Depot::Douteux);
        }
        trouve = nature;
    }
    Ok(trouve)
}

pub(super) fn temoin(c: &mut Connection, dir: &Path, role: &str) -> Resultat<()> {
    let d = demande(Acte::Arret, 1);
    if role == "reprendre-effet" {
        verifier(
            retenir(c, &d)? == Etat::Incertaine && !emettre(c, &d, || deposer(dir, &d))?,
            "Réémission après interruption",
        )?;
        return verifier(
            lire(c, &d)? == Some(Etat::Incertaine),
            "Arrêt indûment confirmé",
        );
    }
    verifier(
        emettre(c, &d, || {
            if role == "avant-effet" {
                signal(dir, role)?;
                thread::sleep(DELAI + DELAI);
            }
            ecrire(dir, &d, role == "pendant-effet")?;
            if role == "apres-effet" {
                signal(dir, role)?;
                thread::sleep(DELAI + DELAI);
            }
            Ok(())
        })?,
        "Émission initiale refusée",
    )
}

pub(super) fn scenario() -> Resultat<()> {
    let d = demande(Acte::Arret, 1);
    for role in [
        "normal-effet",
        "avant-effet",
        "pendant-effet",
        "apres-effet",
    ] {
        let rep = dossier()?;
        let dir = rep.path();
        let mut c = preparer(dir)?;
        verifier(
            retenir(&mut c, &d)? == Etat::Enregistree,
            "Arrêt non inscrit",
        )?;
        drop(c);
        let enfant = Temoin::lancer(dir, role)?;
        let pid = enfant.processus.id();
        if role == "pendant-effet" {
            verifier(
                observer(dir, &d, pid)? == Depot::PreparationLisible,
                "Contenu non vérifié avant interruption",
            )?;
        }
        let recu = role == "normal-effet";
        if recu {
            enfant.terminer()?;
        } else {
            enfant.interrompre()?;
        }
        let attendu = if role == "avant-effet" {
            Depot::Absent
        } else if role == "pendant-effet" {
            Depot::PreparationLisible
        } else {
            Depot::Unique
        };
        verifier(observer(dir, &d, pid)? == attendu, "Dépôt inattendu")?;
        controler_registre(dir, &d, recu)?;
        Temoin::lancer(dir, "reprendre-effet")?.terminer()?;
        controler_registre(dir, &d, recu)?;
        verifier(
            observer(dir, &d, pid)? == attendu,
            "Dépôt modifié à la reprise",
        )?;
        rep.close()?;
        match role {
            "normal-effet" => println!("Sans coupure · dépôt unique et reçu enregistré"),
            "avant-effet" => println!("Avant l’effet · aucun dépôt observé, aucun reçu"),
            "pendant-effet" => {
                println!("Écriture interrompue · contenu vérifié, dépôt non validé, aucun reçu")
            }
            _ => println!("Après l’effet · dépôt unique reconnu, reçu perdu"),
        }
    }
    println!("Quatre reprises · aucun second envoi, arrêt toujours à vérifier");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn le_doute_survit_a_un_echec_et_bloque_la_reemission() -> Resultat<()> {
        let rep = dossier()?;
        let d = demande(Acte::Arret, 1);
        let mut c = preparer(rep.path())?;
        retenir(&mut c, &d)?;
        let mut appels = 0;
        assert!(
            emettre(&mut c, &d, || {
                appels += 1;
                Err("Reçu perdu".into())
            })
            .is_err()
        );
        drop(c);
        let mut c = ouvrir(rep.path())?;
        assert!(!emettre(&mut c, &d, || {
            appels += 1;
            Ok(())
        })?);
        assert_eq!(appels, 1);
        assert_eq!(lire(&c, &d)?, Some(Etat::Incertaine));
        Ok(())
    }
    #[test]
    fn aucun_depot_sur_demande_absente_modifiee_ou_perimee() -> Resultat<()> {
        let rep = dossier()?;
        let d = demande(Acte::Arret, 1);
        let mut c = preparer(rep.path())?;
        assert!(emettre(&mut c, &d, || panic!()).is_err());
        retenir(&mut c, &d)?;
        let mut autre = d.clone();
        autre.id.tentative = "T2".into();
        assert!(emettre(&mut c, &autre, || panic!()).is_err());
        passer_relais(&mut c, 1)?;
        assert!(emettre(&mut c, &d, || panic!()).is_err());
        Ok(())
    }
    #[test]
    fn pas_de_passation_entre_controle_et_depot() -> Resultat<()> {
        let rep = dossier()?;
        let dir = rep.path();
        let d = demande(Acte::Arret, 1);
        let mut c = preparer(dir)?;
        retenir(&mut c, &d)?;
        let mut autre = ouvrir(dir)?;
        autre.busy_timeout(Duration::ZERO)?;
        assert!(emettre(&mut c, &d, || {
            assert!(passer_relais(&mut autre, 1).is_err());
            deposer(dir, &d)
        })?);
        passer_relais(&mut autre, 1)?;
        assert_eq!(observer(dir, &d, std::process::id())?, Depot::Unique);
        controler_registre(dir, &d, true)
    }
    #[test]
    fn deux_fichiers_ne_confirment_rien_et_ne_permettent_aucun_rejeu() -> Resultat<()> {
        let rep = dossier()?;
        let dir = rep.path();
        let d = demande(Acte::Arret, 1);
        let mut c = preparer(dir)?;
        retenir(&mut c, &d)?;
        assert!(
            emettre(&mut c, &d, || {
                deposer(dir, &d)?;
                Err("Perte du retour".into())
            })
            .is_err()
        );
        drop(c);
        deposer(dir, &d)?;
        assert_eq!(observer(dir, &d, std::process::id())?, Depot::Douteux);
        let mut autre = ouvrir(dir)?;
        assert!(!emettre(&mut autre, &d, || panic!())?);
        controler_registre(dir, &d, false)
    }
    #[test]
    fn une_preparation_lisible_reste_distincte_d_un_residu_vide() -> Resultat<()> {
        let rep = dossier()?;
        let dir = rep.path();
        let d = demande(Acte::Arret, 1);
        let pid = std::process::id();
        let path = dir.join("preparation-test");
        fs::write(&path, contenu(dir, &d, pid)?)?;
        assert_eq!(observer(dir, &d, pid)?, Depot::PreparationLisible);
        for bytes in [
            b"".as_slice(),
            b"fragment",
            &vec![b'x'; contenu(dir, &d, pid)?.len()],
        ] {
            fs::write(&path, bytes)?;
            assert_eq!(observer(dir, &d, pid)?, Depot::Douteux);
        }
        fs::write(&path, contenu(dir, &d, pid)?)?;
        deposer(dir, &d)?;
        assert_eq!(observer(dir, &d, pid)?, Depot::Douteux);
        Ok(())
    }
    #[test]
    fn un_depot_doit_etre_unique_et_lie_au_bon_essai() -> Resultat<()> {
        let rep = dossier()?;
        let dir = rep.path();
        let d = demande(Acte::Arret, 1);
        let pid = std::process::id();
        assert_eq!(observer(dir, &d, pid)?, Depot::Absent);
        deposer(dir, &d)?;
        assert_eq!(observer(dir, &d, pid)?, Depot::Unique);
        assert_eq!(observer(dir, &d, pid.wrapping_add(1))?, Depot::Douteux);
        assert_eq!(
            observer(dir, &demande(Acte::Arret, 2), pid)?,
            Depot::Douteux
        );
        let autre = dossier()?;
        fs::write(autre.path().join("depot-ancien"), contenu(dir, &d, pid)?)?;
        assert_eq!(observer(autre.path(), &d, pid)?, Depot::Douteux);
        deposer(dir, &d)?;
        assert_eq!(observer(dir, &d, pid)?, Depot::Douteux);
        Ok(())
    }
}
