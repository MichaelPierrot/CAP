use cap_bibliotheque::intervenants::{Decision::*, *};
use cap_coeur::contributions::Origine;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use uuid::Uuid;

fn origine(compte: &str) -> Origine {
    Origine {
        application: "slack".into(),
        fournisseur: "relais".into(),
        compte: compte.into(),
        espace: "prive".into(),
        fil: "nord".into(),
        objet: "11.11".into(),
    }
}
fn fiche(o: &Origine) -> Vec<u8> {
    serde_json::to_vec(
        &json!({"format":1,"mission":"atlas","origine":o,"revision":1,
    "auteur_declare":{"nom":"Grok Bot","fournisseur":"Exemple","application":"Bot","role":"Relecture"},
    "relais_affiches":["Build"],"resultat":"Conforme","references":["notice"],"pieces_absentes":[],
    "couverture":"inconnue"}),
    )
    .unwrap()
}

struct Banc {
    _tmp: tempfile::TempDir,
    chemin: PathBuf,
    pin: String,
}
impl Banc {
    fn neuf() -> Self {
        let t = tempfile::tempdir().unwrap();
        let d = t.path().canonicalize().unwrap().join("prive");
        cap_systeme::creer_prive(&d).unwrap();
        let p = d.join("actif");
        let pin = creer(&p, "atlas").unwrap();
        Self {
            _tmp: t,
            chemin: p,
            pin,
        }
    }
    fn voisin(&self, s: &str) -> PathBuf {
        self.chemin.with_file_name(s)
    }
    fn faire(&mut self, ordre: Decision<'_>) {
        let m = preparer(&self.chemin, &self.pin, ordre).unwrap();
        let apres = m.temoin().to_owned();
        m.appliquer(&self.chemin).unwrap();
        self.pin = apres;
    }
    fn vue(&self) -> Value {
        consulter(&self.chemin, &self.pin).unwrap()
    }
    fn ajouter(&mut self, o: &Origine) {
        self.faire(Ouvrir(o));
        self.faire(Importer {
            origine: o,
            fiche: &fiche(o),
        });
    }
    fn figer(&self, chemin: &Path) -> String {
        archiver(&self.chemin, &self.pin, chemin).unwrap()
    }
    fn lier(&mut self) -> Uuid {
        let agent = Uuid::new_v4();
        self.faire(Inscrire { agent, nom: "Grok Bot" });
        let versions = self.vue()["contributions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["traces"][0]["empreinte"].as_str().unwrap().to_string())
            .collect();
        self.faire(Attribuer {
            agent,
            travail: "controle",
            preuve: "recu-1",
            versions,
        });
        agent
    }
}
#[test]
fn homonymes_deux_comptes_et_reprise_sur_disque() {
    let mut b = Banc::neuf();
    let a = origine("a");
    let z = origine("b");
    b.ajouter(&a);
    b.ajouter(&z);
    b.faire(Inscrire {
        agent: Uuid::new_v4(),
        nom: "Grok Bot",
    });
    assert_eq!(b.vue()["contributions"].as_array().unwrap().len(), 2);
    let personne = b.lier();
    let vue = b.vue();
    assert_eq!(vue["intervenants"].as_object().unwrap().len(), 2);
    assert_eq!(
        vue["contributions"][0]["traces"].as_array().unwrap().len(),
        2
    );
    assert_eq!(vue["contributions"][0]["agent"], personne.to_string());
    let copie = b.voisin("copie");
    let neuf = b.voisin("neuf");
    let reference = b.figer(&copie);
    reprendre(&neuf, &copie, &b.pin, &copie, &reference).unwrap();
    assert_eq!(vue, consulter(&neuf, &b.pin).unwrap());
    assert!(reprendre(&neuf, &copie, &b.pin, &copie, &reference).is_err());
    assert!(archiver(&b.chemin, &b.pin, &copie).is_err());
    assert_eq!(vue, b.vue());
}
#[test]
fn ancienne_copie_et_retrait_sans_retour_du_lien() {
    let mut b = Banc::neuf();
    let a = origine("a");
    let z = origine("b");
    b.ajouter(&a);
    b.ajouter(&z);
    let agent = b.lier();
    let avant = b.voisin("avant");
    let apres = b.voisin("apres");
    let neuf = b.voisin("neuf");
    let reference = b.figer(&avant);
    let stale = b.pin.clone();
    b.faire(Retirer(&a));
    b.figer(&apres);
    assert!(consulter(&b.chemin, &stale).is_err());
    assert!(reprendre(&neuf, &avant, &b.pin, &avant, &reference).is_err());
    assert!(!neuf.exists());
    reprendre(&neuf, &apres, &b.pin, &avant, &reference).unwrap();
    let vue = consulter(&neuf, &b.pin).unwrap();
    assert_eq!(vue, b.vue());
    let lignes = vue["contributions"].as_array().unwrap();
    assert_eq!(lignes.len(), 1);
    assert!(lignes[0]["agent"].is_null());
    let t = &lignes[0]["traces"][0];
    assert_eq!(t["fiche"]["origine"]["compte"], "b");
    assert!(preparer(&neuf, &b.pin, Ouvrir(&a)).is_err());
    assert!(
        preparer(
            &neuf,
            &b.pin,
            Importer {
                origine: &a,
                fiche: &fiche(&a)
            }
        )
        .is_err()
    );
    assert!(
        preparer(
            &neuf,
            &b.pin,
            Attribuer {
                agent,
                travail: "controle",
                preuve: "recu-1",
                versions: vec![t["empreinte"].as_str().unwrap().into()]
            }
        )
        .is_err()
    );
}
#[test]
fn perte_de_reponse_et_deux_ecritures_concurrentes() {
    let mut b = Banc::neuf();
    let a = origine("a");
    b.ajouter(&a);
    let avant = b.pin.clone();
    let plan = preparer(&b.chemin, &avant, Ouvrir(&origine("b"))).unwrap();
    let retard = preparer(&b.chemin, &avant, Retirer(&a)).unwrap();
    assert!(consulter(&b.chemin, plan.temoin()).is_err());
    assert!(consulter(&b.chemin, &avant).is_ok());
    let apres = plan.temoin().to_string();
    plan.appliquer(&b.chemin).unwrap();
    assert!(consulter(&b.chemin, &avant).is_err());
    assert!(retard.appliquer(&b.chemin).is_err());
    b.pin = apres.clone();
    b.faire(Importer {
        origine: &a,
        fiche: &fiche(&a),
    });
    assert_eq!(apres, b.pin);
}
#[test]
fn correction_invalide_preuve_et_bloque_ancienne_revision() {
    let mut b = Banc::neuf();
    let a = origine("a");
    b.ajouter(&a);
    b.lier();
    let copie = sauvegarder(&b.chemin, &b.pin).unwrap();
    let mut f: Value = serde_json::from_slice(&fiche(&a)).unwrap();
    f["revision"] = json!(2);
    f["parent"] = b.vue()["contributions"][0]["traces"][0]["empreinte"].clone();
    f["resultat"] = json!("À corriger");
    b.faire(Importer {
        origine: &a,
        fiche: &serde_json::to_vec(&f).unwrap(),
    });
    assert!(b.vue()["contributions"][0]["agent"].is_null());
    let actuel = sauvegarder(&b.chemin, &b.pin).unwrap();
    assert!(
        restaurer(
            &b.voisin("refus"),
            &actuel.autorite,
            &b.pin,
            &copie.contenu,
            &cap_coeur::empreinte(&copie.contenu)
        )
        .is_err()
    );
    assert!(!b.voisin("refus").exists());
}
#[test]
fn archives_tronquees_temoin_absent_ou_permute() {
    let mut b = Banc::neuf();
    b.ajouter(&origine("a"));
    let c = b.voisin("copie");
    let dest = b.voisin("refus");
    let h = b.figer(&c);
    assert!(reprendre(&dest, &c, "", &c, &h).is_err());
    assert!(reprendre(&dest, &c, &h, &c, &b.pin).is_err());
    let vue = b.vue();
    std::fs::write(c.join("contenu.json"), b"{").unwrap();
    assert!(reprendre(&dest, &c, &b.pin, &c, &h).is_err());
    assert!(!dest.exists());
    assert_eq!(vue, b.vue());
}
#[test]
fn preuve_dune_autre_origine_ou_reutilisee() {
    let mut b = Banc::neuf();
    b.ajouter(&origine("a"));
    let agent = b.lier();
    let v = b.vue()["contributions"][0]["traces"][0]["empreinte"]
        .as_str()
        .unwrap()
        .to_owned();
    b.faire(Delier("recu-1"));
    for (p, s) in [("recu-1", v), ("recu-2", "f".repeat(64))] {
        assert!(
            preparer(
                &b.chemin,
                &b.pin,
                Attribuer {
                    agent,
                    travail: "controle",
                    preuve: p,
                    versions: vec![s]
                }
            )
            .is_err()
        );
    }
}

#[test]
fn coupure_reelle_entre_commit_et_confirmation() {
    use temoin::*;
    const ESSAI: &str = "CAP_ESSAI_TEMOIN_128";
    if let Some(r) = std::env::var_os(ESSAI) {
        let dir = PathBuf::from(r);
        let actif = dir.join("actif");
        let garde = dir.join("garde");
        let pin = std::env::var("CAP_ESSAI_128_PIN").unwrap();
        let m = preparer(&actif, &pin, Retirer(&origine("a"))).unwrap();
        annoncer(&garde, &actif, &m).unwrap();
        m.appliquer(&actif).unwrap();
        std::process::exit(42);
    }
    let mut b = Banc::neuf();
    let a = origine("a");
    let g = b.voisin("garde");
    initialiser(&g, &b.chemin, &b.pin).unwrap();
    let m = preparer(&b.chemin, &b.pin, Ouvrir(&a)).unwrap();
    let id = annoncer(&g, &b.chemin, &m).unwrap();
    assert_eq!(
        diagnostic(&g, &b.chemin).unwrap(),
        Situation::AvantEcriture(id)
    );
    assert!(vue(&g, &b.chemin).is_err());
    assert!(confirmer(&g, &b.chemin, id).is_err());
    assert!(annoncer(&g, &b.chemin, &m).is_err());
    b.pin = m.temoin().to_string();
    m.appliquer(&b.chemin).unwrap();
    confirmer(&g, &b.chemin, id).unwrap();
    let m = preparer(
        &b.chemin,
        &b.pin,
        Importer {
            origine: &a,
            fiche: &fiche(&a),
        },
    )
    .unwrap();
    let id = annoncer(&g, &b.chemin, &m).unwrap();
    b.pin = m.temoin().to_string();
    m.appliquer(&b.chemin).unwrap();
    confirmer(&g, &b.chemin, id).unwrap();
    let c = b.voisin("ancienne");
    let h = b.figer(&c);
    let ancien = b.voisin("ancien");
    reprendre(&ancien, &c, &b.pin, &c, &h).unwrap();
    let statut = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "coupure_reelle_entre_commit_et_confirmation"])
        .env(ESSAI, b.chemin.parent().unwrap())
        .env("CAP_ESSAI_128_PIN", &b.pin)
        .status()
        .unwrap();
    assert_eq!(statut.code(), Some(42));
    assert!(vue(&g, &b.chemin).is_err());
    assert!(vue(&g, &ancien).is_err());
    let Situation::ApresEcriture(op) = diagnostic(&g, &b.chemin).unwrap() else {
        panic!()
    };
    assert!(confirmer(&g, &ancien, op).is_err());
    assert!(confirmer(&g, &b.chemin, id).is_err());
    confirmer(&g, &b.chemin, op).unwrap();
    assert!(confirmer(&g, &b.chemin, op).is_err());
    assert_eq!(vue(&g, &b.chemin).unwrap()["contributions"], json!([]));
    assert!(vue(&g, &ancien).is_err());
    std::fs::write(g.join("temoin.sqlite"), b"interrompu").unwrap();
    assert!(vue(&g, &b.chemin).is_err());
    assert!(vue(&g, &ancien).is_err());
}

#[test]
fn parcours_sous_temoin_sans_rejeu_apres_restauration() {
    let b = Banc::neuf();
    let a = origine("a");
    let g = b.voisin("garde");
    temoin::initialiser(&g, &b.chemin, &b.pin).unwrap();
    assert!(temoin::modifier(&g, &b.chemin, Ouvrir(&a)).unwrap());
    for attendu in [true, false] {
        assert_eq!(
            temoin::modifier(
                &g,
                &b.chemin,
                Importer {
                    origine: &a,
                    fiche: &fiche(&a)
                }
            )
            .unwrap(),
            attendu
        );
    }
    let c = b.voisin("copie");
    let neuf = b.voisin("neuf");
    let (p, h) = temoin::figer(&g, &b.chemin, &c).unwrap();
    reprendre(&neuf, &c, &p, &c, &h).unwrap();
    assert_eq!(
        temoin::vue(&g, &b.chemin).unwrap(),
        temoin::vue(&g, &neuf).unwrap()
    );
    temoin::modifier(&g, &b.chemin, Retirer(&a)).unwrap();
    assert!(temoin::vue(&g, &neuf).is_err());
    assert!(temoin::figer(&g, &neuf, &b.voisin("bad")).is_err());
    assert_eq!(
        temoin::vue(&g, &b.chemin).unwrap()["contributions"],
        json!([])
    );
}

#[test]
fn poursuivre_avec_selection_et_recu_a_usage_unique() {
    let b = Banc::neuf();
    let o = origine("compte-prive");
    let g = b.voisin("garde");
    let cible = Uuid::new_v4();
    temoin::initialiser(&g, &b.chemin, &b.pin).unwrap();
    let mut f: Value = serde_json::from_slice(&fiche(&o)).unwrap();
    f["pieces_absentes"] = json!(["dossier-prive.pdf"]);
    f["couverture"] = json!("partielle");
    let octets = serde_json::to_vec(&f).unwrap();
    for d in [
        Ouvrir(&o),
        Inscrire {
            agent: cible,
            nom: "Claude",
        },
        Importer {
            origine: &o,
            fiche: &octets,
        },
    ] {
        temoin::modifier(&g, &b.chemin, d).unwrap();
    }
    let v = temoin::vue(&g, &b.chemin).unwrap();
    let h = v["contributions"][0]["traces"][0]["empreinte"]
        .as_str()
        .unwrap()
        .to_string();
    let proposer = |choix: &[String]| passation::poursuivre(&g, &b.chemin, cible, choix);
    assert!(proposer(&[]).is_err());
    assert!(proposer(&[h.clone(), h.clone()]).is_err());
    let s = [h];
    let p = proposer(&s).unwrap();
    assert!(p.relire(&g, &b.chemin, Uuid::nil()).is_err());
    let (t, r) = p.relire(&g, &b.chemin, cible).unwrap();
    let envoi: Value = serde_json::from_slice(t).unwrap();
    assert_eq!(cap_coeur::empreinte(t), r);
    assert_eq!(envoi["extraits"][0]["elements_absents"], 1);
    assert_eq!(envoi["documents_fournis"], 0);
    for valeur in ["compte-prive", "dossier-prive", "notice", "Build", "Claude"] {
        assert!(!envoi.to_string().contains(valeur));
    }
    let reponse = json!({"format":1,"envoi":envoi["envoi"],"paquet":r,"lecture_declaree":true,"manques_signales":1});
    let rep = serde_json::to_vec(&reponse).unwrap();
    assert!(p.accuser(&g, &b.chemin, Uuid::nil(), &rep).is_err());
    assert!(
        proposer(&s)
            .unwrap()
            .accuser(&g, &b.chemin, cible, &rep)
            .is_err()
    );
    let mut faux = reponse.clone();
    faux["paquet"] = json!("autre");
    assert!(
        p.accuser(&g, &b.chemin, cible, faux.to_string().as_bytes())
            .is_err()
    );
    p.accuser(&g, &b.chemin, cible, &rep).unwrap();
    assert!(p.accuser(&g, &b.chemin, cible, &rep).is_err());
    let p2 = proposer(&s).unwrap();
    let (t2, r2) = p2.relire(&g, &b.chemin, cible).unwrap();
    let envoi2: Value = serde_json::from_slice(t2).unwrap();
    let mut tard = reponse;
    tard["paquet"] = json!(r2);
    tard["envoi"] = envoi2["envoi"].clone();
    temoin::modifier(&g, &b.chemin, Retirer(&o)).unwrap();
    assert!(p2.relire(&g, &b.chemin, cible).is_err());
    assert!(
        p2.accuser(&g, &b.chemin, cible, tard.to_string().as_bytes())
            .is_err()
    );
    assert!(proposer(&s).is_err());
}
