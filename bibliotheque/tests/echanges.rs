use cap_bibliotheque::echanges::{Lecteur, admettre, consulter, ouvrir, reviser};
use cap_coeur::empreinte;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::fs;
use tempfile::tempdir;
use uuid::Uuid;
fn fil() -> Value {
    let noeud = |s: &str, p: Option<&str>, parties: Value| json!({"source":s,"parent":p,"message":s,"date":1.123456789,"forme":"text","role":"assistant","parties":parties,"pieces":[]});
    json!({"source":Uuid::new_v4().to_string(),"titre":"Phare","domaine":"Mer","date":2.0,"creation":1.0,
 "origine":"local","courant":"b","partiel":false,"noeuds":[noeud("a",None,json!(["Récif"])),
 noeud("b",Some("a"),json!(["marée ".repeat(12000)+"horizon"])),
 noeud("c",Some("a"),json!(["æ 𐐷","Cœur de la digue"]))]})
}
fn essais(v: Value) -> (tempfile::TempDir, std::path::PathBuf) {
    let d = tempdir().unwrap();
    let p = d.path().join("lecture");
    let b = serde_json::to_vec(&v).unwrap();
    assert!(admettre(&p, &b, &empreinte(&b)).unwrap());
    (d, p)
}
#[test]
fn branches_extrait_fidele_et_coordonnees() {
    let (_d, p) = essais(json!([fil()]));
    let c = ouvrir(&p).unwrap();
    let liste = |q| consulter(&c, &["echanges", "liste", "", q, "0"]).unwrap();
    let v = liste("coeur digue");
    let f = &v["fils"][0];
    assert_eq!(v["total"], 1);
    assert_eq!(f["extrait"], "æ 𐐷\nCœur de la digue");
    let lire = |v: &Value, q| {
        consulter(
            &c,
            &[
                "echanges",
                "lire",
                v["id"].as_str().unwrap(),
                v["cibles"][0].as_str().unwrap_or(""),
                q,
            ],
        )
        .unwrap()
    };
    let t = lire(f, "coeur digue");
    let n = &t["noeuds"][2];
    assert_eq!(n["position"], 5);
    assert_eq!(n["longueur"], 4);
    assert_eq!(n["actif"], false);
    assert_eq!(t["noeuds"][1]["actif"], true);
    assert_eq!(
        lire(&liste("horizon")["fils"][0], "horizon")["noeuds"][1]["position"],
        72000
    );
    assert_eq!(lire(&liste("phare")["fils"][0], "phare")["titre"], "Phare");
    assert_eq!(liste("horizon OR digue")["total"], 0);
    let multiple = liste("digue horizon");
    assert_eq!(multiple["total"], 1);
    let trouve = &multiple["fils"][0];
    assert_eq!(trouve["repartis"], true);
    assert_eq!(trouve["cibles"].as_array().unwrap().len(), 2);
    assert!(
        lire(trouve, "digue horizon")["noeuds"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n["position"].is_number())
    );
    assert_eq!(lire(f, "phare")["noeuds"][2]["position"], Value::Null);
    assert!(consulter(&c, &["echanges", "liste", "", "***", "0"]).is_err());
}
#[test]
fn idempotence_et_identites_separees() {
    let f = fil();
    let v = json!([f]);
    let (_d, p) = essais(v.clone());
    let b = serde_json::to_vec(&v).unwrap();
    let original = fs::read(&p).unwrap();
    assert!(!admettre(&p, &b, &empreinte(&b)).unwrap());
    assert!(admettre(&p, &b, "autre").is_err());
    assert_eq!(original, fs::read(&p).unwrap());
    let l = Lecteur::nouveau(&p, &empreinte(&original)).unwrap();
    assert!(Lecteur::nouveau(&p, "faux").is_err());
    assert!(l.lire(&["v1", "lire"]).is_err());
    assert!(l.lire(&["echanges", "ecrire"]).is_err());
    let v = l.lire(&["echanges", "liste", "Mer", "", "0"]).unwrap();
    let id = v["fils"][0]["id"].as_str().unwrap();
    assert_ne!(id, f["source"]);
    assert_eq!(Uuid::parse_str(id).unwrap().get_version_num(), 4);
}
#[test]
fn pagination_sans_doublons() {
    let mut lot = vec![];
    for i in 1..=30 {
        let mut f = fil();
        f["date"] = json!(i);
        f["noeuds"][1]["parties"] = json!(["phare phare"]);
        lot.push(f)
    }
    let (_d, p) = essais(json!(lot));
    let c = ouvrir(&p).unwrap();
    let mut ids = std::collections::HashSet::new();
    for i in 0..3 {
        let v = consulter(&c, &["echanges", "liste", "", "phare", &i.to_string()]).unwrap();
        assert_eq!(v["total"], 30);
        for f in v["fils"].as_array().unwrap() {
            assert_eq!(f["date"].as_f64().unwrap(), (30 - ids.len()) as f64);
            assert!(ids.insert(f["id"].clone()));
        }
    }
    assert_eq!(ids.len(), 30);
}
#[test]
fn refus_avant_admission() {
    for (champ, valeur) in [
        ("source", "b"),
        ("parent", "absent"),
        ("parent", "c"),
        ("role", "system"),
    ] {
        let mut f = fil();
        f["noeuds"][2][champ] = json!(valeur);
        let d = tempdir().unwrap();
        let p = d.path().join("test");
        let b = serde_json::to_vec(&vec![f]).unwrap();
        assert!(admettre(&p, &b, &empreinte(&b)).is_err());
        assert!(!p.exists());
    }
    let d = tempdir().unwrap();
    let p = d.path().join("interruption");
    fs::File::create_new(&p).unwrap();
    let b = serde_json::to_vec(&vec![fil()]).unwrap();
    assert!(admettre(&p, &b, &empreinte(&b)).is_err());
    assert!(admettre(&d.path().join("autre"), &b, &empreinte(&b)).unwrap());
}
#[test]
fn revision_sur_copie_conflit_et_fts() {
    let (_d, p) = essais(json!([fil()]));
    let mut c = Connection::open(&p).unwrap();
    let (uid, s): (String, String) = c
        .query_row("SELECT id,donnees FROM noeud WHERE source='a'", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    let h = empreinte(s.as_bytes());
    reviser(&mut c, &uid, &h, "Balisage").unwrap();
    assert!(reviser(&mut c, &uid, &h, "Conflit").is_err());
    for (q, n) in [("balisage", 1), ("recif", 0), ("conflit", 0)] {
        assert_eq!(
            consulter(&c, &["echanges", "liste", "", q, "0"]).unwrap()["total"],
            n
        );
    }
    assert_eq!(
        c.query_row("SELECT ancienne FROM revisions", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        s
    );
}
#[test]
#[cfg(unix)]
fn lot_symbolique_refuse() {
    let d = tempdir().unwrap();
    let p = d.path().join("lot");
    let lien = d.path().join("lien");
    let b = serde_json::to_vec(&vec![fil()]).unwrap();
    fs::write(&p, &b).unwrap();
    std::os::unix::fs::symlink(&p, &lien).unwrap();
    let s = std::process::Command::new(env!("CARGO_BIN_EXE_cap-echanges"))
        .arg(d.path().join("base"))
        .arg("admettre")
        .arg(lien)
        .arg(empreinte(&b))
        .output()
        .unwrap();
    assert!(!s.status.success());
    assert!(!d.path().join("base").exists())
}

#[test]
fn progression_sans_mutation_et_reprise() {
    use cap_bibliotheque::echanges::prolonger;
    let initial = fil();
    let (_d, p) = essais(json!([initial.clone()]));
    let avant = fs::read(&p).unwrap();
    let h = empreinte(&avant);
    let suivant = p.with_file_name("suite");
    let autre = p.with_file_name("autre");
    let faire = |source: &std::path::Path, hash: &str, dest: &std::path::Path, lot: Value| {
        let b = serde_json::to_vec(&lot).unwrap();
        prolonger(source, hash, dest, &b, &empreinte(&b))
    };
    let second = fil();
    assert!(faire(&p, "faux", &suivant, json!([second])).is_err());
    assert!(faire(&p, &h, &suivant, json!([second, initial])).is_err());
    assert!(!suivant.exists());
    assert!(faire(&p, &h, &p, json!([second])).is_err());
    assert!(faire(&p, &h, &suivant, json!([second])).unwrap());
    assert_eq!(fs::read(&p).unwrap(), avant);
    let apres = fs::read(&suivant).unwrap();
    let ref2 = empreinte(&apres);
    assert!(!faire(&suivant, &ref2, &autre, json!([second])).unwrap());
    assert!(!faire(&suivant, &ref2, &autre, json!([initial])).unwrap());
    assert!(!autre.exists());
    assert!(faire(&p, &h, &suivant, json!([fil()])).is_err());
    assert_eq!(fs::read(&suivant).unwrap(), apres);
    let lire = |base: &std::path::Path| {
        consulter(
            &ouvrir(base).unwrap(),
            &["echanges", "liste", "", "phare", "0"],
        )
        .unwrap()
    };
    let ancien = lire(&p);
    let courant = lire(&suivant);
    assert_eq!(courant["total"], 2);
    assert!(
        courant["fils"]
            .as_array()
            .unwrap()
            .contains(&ancien["fils"][0])
    );
    let journal = p.with_file_name("lecture-wal");
    fs::write(journal, b"test").unwrap();
    assert!(faire(&p, &h, &autre, json!([fil()])).is_err());
    assert!(!autre.exists());
}
#[test]
fn pagination_profonde_et_filtre() {
    use cap_bibliotheque::echanges::prolonger;
    let (_d, p) = essais(json!([fil()]));
    let generer = |i| {
        let mut f = fil();
        f["noeuds"][1]["parties"] = json!(["digue"]);
        f["date"] = json!(100 + i);
        f["domaine"] = json!("Terre");
        f
    };
    let mut base = p;
    for depart in [0, 500] {
        let v: Vec<_> = (depart..depart + 500).map(generer).collect();
        let data = serde_json::to_vec(&v).unwrap();
        let cible = base.with_file_name(format!("lot-{depart}"));
        let h = empreinte(&fs::read(&base).unwrap());
        assert!(prolonger(&base, &h, &cible, &data, &empreinte(&data)).unwrap());
        base = cible;
    }
    let c = ouvrir(&base).unwrap();
    let l = |d, q, n| consulter(&c, &["echanges", "liste", d, q, n]).unwrap();
    let fin = l("", "", "100");
    assert_eq!(fin["total"], 1001);
    assert_eq!(fin["fils"].as_array().unwrap().len(), 1);
    assert_eq!(fin["fils"][0]["domaine"], "Mer");
    assert_eq!(
        l("Terre", "digue", "99")["fils"].as_array().unwrap().len(),
        10
    );
    assert_eq!(l("Mer", "digue", "0")["total"], 1);
    assert!(l("Terre", "", "100")["fils"].as_array().unwrap().is_empty());
}

#[test]
fn serie_json_unicode_et_limite() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let (_d, p) = essais(json!([fil()]));
    let h = empreinte(&fs::read(&p).unwrap());
    let essai = |texte: &str| {
        let mut enfant = Command::new(env!("CARGO_BIN_EXE_cap-echanges"))
            .arg(&p)
            .args([&h, "serie"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        enfant
            .stdin
            .take()
            .unwrap()
            .write_all(texte.as_bytes())
            .unwrap();
        enfant.wait_with_output().unwrap()
    };
    let sortie = essai(
        r#"["echanges","liste","","r\u00e9cif","0"]
["echanges","liste","","récif","0"]"#,
    );
    assert!(sortie.status.success());
    let lignes = String::from_utf8(sortie.stdout).unwrap();
    let v: Vec<_> = lignes.lines().collect();
    assert_eq!(v.len(), 2);
    assert_eq!(v[0], v[1]);
    assert_eq!(serde_json::from_str::<Value>(v[0]).unwrap()["total"], 1);
    assert!(
        !essai(&(" ".repeat(8193) + r#"["echanges","domaines"]"#))
            .status
            .success()
    );
}

fn fil_avec_piece() -> Value {
    let mut f = fil();
    f["noeuds"][2]["pieces"] = json!(["Carnet.txt", "Carte.png", "Annexe.pdf"]);
    f["noeuds"][2]["role"] = json!("user");
    f["partiel"] = json!(true);
    f
}
fn avec_piece() -> (tempfile::TempDir, std::path::PathBuf, Value) {
    let f = fil_avec_piece();
    let (d, p) = essais(json!([f]));
    let (id, uid, brut): (String, String, String) = ouvrir(&p)
        .unwrap()
        .query_row(
            "SELECT fil,id,donnees FROM noeud WHERE source='c'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    let lot = json!([{"fil":id,"noeud":uid,"parent":empreinte(brut.as_bytes()),"documents":[
        {"position":0,"nom":"Carnet.txt","mode":"texte","copie":empreinte(b"fictif"),"texte":"Balise <script> mer"},
        {"position":1,"nom":"Carte.png","mode":"ocr","copie":empreinte(b"carte"),"texte":"𐐷 Œillet lagon"},
        {"position":2,"nom":"Annexe.pdf","mode":"reference","copie":null,"texte":""}
    ]}]);
    (d, p, lot)
}
#[test]
fn document_variante_texte_et_copie_scelles() {
    use cap_bibliotheque::echanges::documenter;
    let (_d, p, a) = avec_piece();
    let avant = fs::read(&p).unwrap();
    let sortie = p.with_file_name("avec");
    let b = serde_json::to_vec(&a).unwrap();
    assert!(documenter(&p, &empreinte(&avant), &sortie, &b, &empreinte(&b)).unwrap());
    assert_eq!(fs::read(&p).unwrap(), avant);
    let v = fs::read(&sortie).unwrap();
    let h = empreinte(&v);
    let suite = p.with_file_name("rejeu");
    assert!(!documenter(&sortie, &h, &suite, &b, &empreinte(&b)).unwrap());
    let autre = serde_json::to_vec_pretty(&a).unwrap();
    assert!(documenter(&sortie, &h, &suite, &autre, &empreinte(&autre)).is_err());
    assert!(!suite.exists());
    let l = Lecteur::nouveau(&sortie, &h).unwrap();
    for mot in ["carnet", "balise", "lagon", "annexe", "coeur"] {
        let q = l.lire(&["echanges", "liste", "", mot, "0"]).unwrap();
        assert_eq!(q["total"], 1);
        assert_eq!(q["fils"][0]["cibles"], json!([a[0]["noeud"]]));
    }
    let fil = a[0]["fil"].as_str().unwrap();
    let uid = a[0]["noeud"].as_str().unwrap();
    let t = l.lire(&["echanges", "lire", fil, uid, "lagon"]).unwrap();
    let n = &t["noeuds"][2];
    let txt = n["parties"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(txt.contains("<script>") && txt.contains("lecture automatique à vérifier"));
    assert_eq!(
        n["position"],
        txt.split_once("lagon").unwrap().0.encode_utf16().count()
    );
    assert_eq!(n["longueur"], 5);
    assert_eq!(n["actif"], false);
    assert!(n.get("documents").is_none());
    drop(l);
    let mut c = Connection::open(&sortie).unwrap();
    let original: String = c
        .query_row("SELECT donnees FROM noeud WHERE id=?", [uid], |r| r.get(0))
        .unwrap();
    let n: Value = serde_json::from_str(&original).unwrap();
    assert_eq!(n["parties"], fil_original());
    assert_eq!(n["documents"], a[0]["documents"]);
    assert!(reviser(&mut c, uid, &empreinte(original.as_bytes()), "remplacement").is_err());
    assert_eq!(fs::read(&sortie).unwrap(), v);
}
fn fil_original() -> Value {
    fil()["noeuds"][2]["parties"].clone()
}
#[test]
fn document_incoherent_refuse_sans_publication() {
    use cap_bibliotheque::echanges::documenter;
    let (_d, p, a) = avec_piece();
    let avant = fs::read(&p).unwrap();
    let cible = p.with_file_name("interdit");
    let refuser = |x: Value| {
        let b = serde_json::to_vec(&x).unwrap();
        assert!(documenter(&p, &empreinte(&avant), &cible, &b, &empreinte(&b)).is_err());
        assert!(!cible.exists());
    };
    refuser(json!([a[0], a[0]]));
    for (cle, v) in [
        ("fil", json!(Uuid::new_v4())),
        ("noeud", json!(Uuid::new_v4())),
        ("parent", json!("faux")),
        ("documents", json!([])),
    ] {
        let mut x = a.clone();
        x[0][cle] = v;
        refuser(x);
    }
    for (cle, v) in [
        ("position", json!(1)),
        ("nom", json!("autre")),
        ("mode", json!("reference")),
        ("copie", json!("faux")),
        ("texte", json!("faux\u{1e}")),
        ("texte", json!("x".repeat(1048577))),
        ("chemin", json!("externe")),
    ] {
        let mut x = a.clone();
        x[0]["documents"][0][cle] = v;
        refuser(x);
    }
    let mut f = fil();
    f["noeuds"][0]["documents"] = a[0]["documents"].clone();
    let b = serde_json::to_vec(&json!([f])).unwrap();
    assert!(admettre(&cible, &b, &empreinte(&b)).is_err());
    assert_eq!(fs::read(&p).unwrap(), avant);
}

#[test]
fn ponctuation_privee_et_reprise_des_anciens_index() {
    use cap_bibliotheque::echanges::documenter;
    let (_d, p, a) = avec_piece();
    let mut x = a.clone();
    x[0]["documents"][0]["texte"] = json!("a𐐷\u{e200}acte.pdf\u{e201}suite");
    // Simuler le stockage antérieur, avant séparation des marqueurs privés.
    let brut = "æ 𐐷\nCœur de la digue.pdf\u{e201}suite";
    let c = Connection::open(&p).unwrap();
    let u: String = c
        .query_row("SELECT id FROM noeud WHERE source='a'", [], |r| r.get(0))
        .unwrap();
    let s: String = c
        .query_row("SELECT donnees FROM noeud WHERE id=?", [&u], |r| r.get(0))
        .unwrap();
    let mut n: Value = serde_json::from_str(&s).unwrap();
    n["parties"] = json!([brut]);
    c.execute(
        "UPDATE noeud SET donnees=? WHERE id=?",
        rusqlite::params![n.to_string(), &u],
    )
    .unwrap();
    c.execute(
        "UPDATE mots SET texte=? WHERE noeud=?",
        rusqlite::params![brut.replace('æ', "ae").replace('œ', "oe"), &u],
    )
    .unwrap();
    drop(c);
    let av = fs::read(&p).unwrap();
    let q = p.with_file_name("reprise");
    let b = serde_json::to_vec(&x).unwrap();
    assert!(documenter(&p, &empreinte(&av), &q, &b, &empreinte(&b)).unwrap());
    assert_eq!(av, fs::read(&p).unwrap());
    let c = ouvrir(&q).unwrap();
    let v = consulter(&c, &["echanges", "liste", "", "pdf", "0"]).unwrap();
    assert_eq!(v["total"], 1);
    let f = &v["fils"][0];
    assert_eq!(f["cibles"].as_array().unwrap().len(), 2);
    for uid in [&u[..], a[0]["noeud"].as_str().unwrap()] {
        let t = consulter(
            &c,
            &["echanges", "lire", f["id"].as_str().unwrap(), uid, "pdf"],
        )
        .unwrap();
        let m = t["noeuds"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["uid"] == uid)
            .unwrap();
        let s = m["parties"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(s.contains("pdf\u{e201}suite"));
        assert_eq!(
            m["position"],
            s.split_once("pdf").unwrap().0.encode_utf16().count()
        );
        assert_eq!(m["longueur"], 3);
    }
}

fn placer(
    p: &std::path::Path,
    base: &str,
    lot: Value,
) -> Result<Lecteur, Box<dyn std::error::Error + Send + Sync>> {
    let b = serde_json::to_vec(&json!({"version":1,"base":base,"acces":lot})).unwrap();
    fs::write(p.with_extension("annexes"), &b).unwrap();
    Lecteur::nouveau(p, &format!("{}:{}", base, empreinte(&b)))
}
fn dossier_document() -> (tempfile::TempDir, std::path::PathBuf, String, Value) {
    use cap_bibliotheque::echanges::documenter;
    let (d, source, mut a) = avec_piece();
    let p = d.path().join("suite.sqlite");
    let objets = d.path().join("objets");
    fs::create_dir(&objets).unwrap();
    let texte = "Digue <script> fictif";
    let pdf = b"%PDF-temoin".to_vec();
    let image = b"\x89PNG\r\n\x1a\n".to_vec();
    for b in [texte.as_bytes(), &pdf, &image] {
        fs::write(objets.join(empreinte(b)), b).unwrap();
    }
    let x = &mut a[0]["documents"];
    x[0]["copie"] = json!(empreinte(texte.as_bytes()));
    x[0]["texte"] = json!(texte);
    x[1]["copie"] = json!(empreinte(&image));
    x[2]["mode"] = json!("pdf");
    x[2]["copie"] = json!(empreinte(&pdf));
    x[2]["texte"] = json!("page fictive");
    let b = serde_json::to_vec(&a).unwrap();
    documenter(
        &source,
        &empreinte(&fs::read(&source).unwrap()),
        &p,
        &b,
        &empreinte(&b),
    )
    .unwrap();
    let lot: Vec<_> = ["texte", "png", "pdf"]
        .iter()
        .enumerate()
        .map(|(i, g)| {
            json!({
                "fil":a[0]["fil"],"noeud":a[0]["noeud"],"position":i,"genre":g,
                "copie":a[0]["documents"][i]["copie"],
                "pages":if i==2{vec![empreinte(&image)]}else{vec![]}
            })
        })
        .collect();
    let h = empreinte(&fs::read(&p).unwrap());
    (d, p, h, json!(lot))
}
#[test]
fn ouverture_liee_au_message_et_recontrolee() {
    let (d, p, h, v) = dossier_document();
    let f = v[0]["fil"].as_str().unwrap();
    let u = v[0]["noeud"].as_str().unwrap();
    let l = placer(&p, &h, v.clone()).unwrap();
    let lire = |pos, page| l.lire(&["echanges", "ouvrir", f, u, pos, page]);
    let n = l.lire(&["echanges", "lire", f, u, ""]).unwrap();
    assert_eq!(n["noeuds"][2]["acces"][2]["pages"], 1);
    assert!(!n.to_string().contains(v[0]["copie"].as_str().unwrap()));
    assert_eq!(lire("0", "0").unwrap()["texte"], "Digue <script> fictif");
    assert_eq!(lire("1", "0").unwrap()["mime"], "image/png");
    assert_eq!(lire("2", "0").unwrap()["mime"], "image/png");
    for (pos, page) in [
        ("../", "0"),
        ("0", "-1"),
        ("1", "1"),
        ("2", "1"),
        ("02", "0"),
        ("3", "0"),
    ] {
        assert!(lire(pos, page).is_err());
    }
    assert!(l.lire(&["echanges", "ouvrir", u, f, "0", "0"]).is_err());
    assert!(
        Lecteur::nouveau(&p, &h)
            .unwrap()
            .lire(&["echanges", "ouvrir", f, u, "0", "0"])
            .is_err()
    );
    let objets = d.path().join("objets");
    fs::write(objets.join(v[1]["copie"].as_str().unwrap()), b"autre").unwrap();
    assert!(lire("1", "0").is_err() && lire("2", "0").is_err());
    fs::write(
        objets.join(v[1]["copie"].as_str().unwrap()),
        b"\x89PNG\r\n\x1a\n",
    )
    .unwrap();
    fs::write(objets.join(v[2]["copie"].as_str().unwrap()), b"autre").unwrap();
    assert!(lire("2", "0").is_err());
}
#[test]
fn annexe_incoherente_refusee() {
    let (_d, p, h, v) = dossier_document();
    assert!(placer(&p, &h, json!([v[0], v[0]])).is_err());
    for (k, x) in [
        ("fil", json!(Uuid::new_v4())),
        ("noeud", json!(Uuid::new_v4())),
        ("position", json!(1)),
        ("copie", json!("../autre")),
        ("genre", json!("pdf")),
        ("pages", json!(["../"])),
        ("chemin", json!("test")),
    ] {
        let mut a = v.clone();
        a[0][k] = x;
        assert!(placer(&p, &h, a).is_err());
    }
    assert!(Lecteur::nouveau(&p, &format!("{h}:{}", empreinte(b"autre"))).is_err());
}
#[cfg(unix)]
#[test]
fn fichier_et_dossier_symboliques_refuses() {
    use std::os::unix::fs::symlink;
    let (d, p, h, v) = dossier_document();
    let l = placer(&p, &h, v.clone()).unwrap();
    let lire = || {
        l.lire(&[
            "echanges",
            "ouvrir",
            v[0]["fil"].as_str().unwrap(),
            v[0]["noeud"].as_str().unwrap(),
            "0",
            "0",
        ])
    };
    let objets = d.path().join("objets");
    let texte = objets.join(v[0]["copie"].as_str().unwrap());
    let q = d.path().join("reserve");
    fs::rename(&texte, &q).unwrap();
    symlink(&q, &texte).unwrap();
    assert!(lire().is_err());
    let alt = d.path().join("autre");
    fs::create_dir(&alt).unwrap();
    fs::copy(q, alt.join(texte.file_name().unwrap())).unwrap();
    fs::rename(&objets, d.path().join("precedent")).unwrap();
    symlink(alt, &objets).unwrap();
    assert!(lire().is_err());
}

fn exemple_son() -> Value {
    let mut f = fil();
    let n = &mut f["noeuds"][0];
    n["role"] = json!("user");
    n["forme"] = json!("multimodal_text");
    n["pieces"] = json!(["Audio · transcription disponible"]);
    f
}
fn fic_son(v: Value) -> (tempfile::TempDir, std::path::PathBuf, String, Value) {
    let (d, p) = essais(json!([v]));
    let h = empreinte(&fs::read(&p).unwrap());
    let c = ouvrir(&p).unwrap();
    let (f, u): (String, String) = c
        .query_row("SELECT fil,id FROM noeud WHERE source='a'", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    let a =
        json!([{"fil":f,"noeud":u,"genre":"audio","copie":"a".repeat(64),"pages":[],"position":0}]);
    (d, p, h, a)
}
#[test]
fn son_avec_transcription_et_controle_pcm() {
    let (d, p, h, mut a) = fic_son(exemple_son());
    let dir = d.path().join("objets");
    fs::create_dir(&dir).unwrap();
    let wav=b"RIFF\x26\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\xc0\x5d\0\0\x80\xbb\0\0\x02\0\x10\0data\x02\0\0\0\x01\0";
    for i in [
        None,
        Some(0),
        Some(4),
        Some(20),
        Some(24),
        Some(34),
        Some(36),
        Some(40),
        Some(46),
    ] {
        let mut b = wav.to_vec();
        if let Some(idx) = i {
            if idx == b.len() {
                b.pop();
            } else {
                b[idx] ^= 1;
            }
        }
        let cle = empreinte(&b);
        fs::write(dir.join(&cle), &b).unwrap();
        a[0]["copie"] = json!(cle);
        let l = placer(&p, &h, a.clone()).unwrap();
        let demande = [
            "echanges",
            "ouvrir",
            a[0]["fil"].as_str().unwrap(),
            a[0]["noeud"].as_str().unwrap(),
            "0",
            "0",
        ];
        let res = l.lire(&demande);
        if i.is_none() {
            assert_eq!(res.unwrap()["mime"], "audio/wav");
            fs::write(dir.join(cle), b"faux").unwrap();
            assert!(l.lire(&demande).is_err());
        } else {
            assert!(res.is_err());
        }
    }
}
#[test]
fn son_non_attribuable_refuse() {
    for (champ, valeur) in [
        ("role", json!("assistant")),
        ("parties", json!([" "])),
        ("forme", json!("text")),
        ("pieces", json!(["Audio · transcription vide"])),
        (
            "pieces",
            json!(["Audio · transcription disponible", "Image"]),
        ),
    ] {
        let mut v = exemple_son();
        v["noeuds"][0][champ] = valeur;
        let (_d, p, h, a) = fic_son(v);
        assert!(placer(&p, &h, a).is_err());
    }
    let (_d, p, h, a) = fic_son(exemple_son());
    for (champ, valeur) in [
        ("position", json!(1)),
        ("pages", json!(["a".repeat(64)])),
        ("genre", json!("texte")),
    ] {
        let mut autre = a.clone();
        autre[0][champ] = valeur;
        assert!(placer(&p, &h, autre).is_err());
    }
}

fn sauver_json(p: &std::path::Path, t: &Value) -> String {
    let b = serde_json::to_vec(t).unwrap();
    fs::write(p, &b).unwrap();
    empreinte(&b)
}
fn kit_fictif() -> (tempfile::TempDir, Value, Value) {
    let (d, db, h, a) = dossier_document();
    let (_da, db_a) = essais(json!([fil()]));
    let root = d.path();
    let mut origines = Vec::new();
    let mut meta = json!({"version":1});
    for (nom, p, lot) in [("courant", db, a), ("archives", db_a, json!([]))] {
        let cible = root.join(format!("{nom}.sqlite"));
        fs::copy(&p, &cible).unwrap();
        let base = empreinte(&fs::read(&cible).unwrap());
        if nom == "courant" {
            assert_eq!(base, h);
        }
        let c = ouvrir(&cible).unwrap();
        let (f, s): (String, String) = c
            .query_row("SELECT id,source FROM fil", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        for x in lot.as_array().unwrap() {
            let uid = x["noeud"].as_str().unwrap();
            let nn: String = c
                .query_row("SELECT source FROM noeud WHERE id=?", [uid], |r| r.get(0))
                .unwrap();
            origines.push(json!({"base":nom,"fil":f,"source":s,"message_source":nn,"noeud":uid,"position":x["position"],"sha256":x["copie"]}));
        }
        let doc = json!({"version":1,"base":base,"acces":lot});
        let ann = sauver_json(&cible.with_extension("annexes"), &doc);
        let lien = if nom == "courant" {
            format!("https://chatgpt.com/c/{s}")
        } else {
            format!("https://chatgpt.com/g/essai/c/{s}")
        };
        meta[nom] = json!({"base":base,"annexes":ann,"liens":[{"fil":f,"source":s,"lien":lien}]});
    }
    let inventaire = json!({"version":1,"references":origines});
    meta["origines"] = json!(sauver_json(&root.join("origines.json"), &inventaire));
    (d, meta, inventaire)
}
fn verifier_kit(
    p: &std::path::Path,
    m: &Value,
) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
    cap_bibliotheque::echanges::verifier_conservation(
        p,
        &sauver_json(&p.join("provenance.json"), m),
    )
}
#[test]
fn controle_autonome_de_deux_bases_et_objets() {
    let (d, m, _) = kit_fictif();
    let p = d.path();
    assert_eq!(
        verifier_kit(p, &m).unwrap(),
        json!({"courant":1,"archives":1,"references":3,"acces":3,"pages":1,"objets":3})
    );
    assert!(cap_bibliotheque::echanges::verifier_conservation(p, &"0".repeat(64)).is_err());
    let original = fs::read(p.join("courant.sqlite")).unwrap();
    fs::write(p.join("objets").join("a".repeat(64)), b"objet non admis").unwrap();
    assert!(verifier_kit(p, &m).is_err());
    assert_eq!(fs::read(p.join("courant.sqlite")).unwrap(), original);
}
#[test]
fn incoherences_de_provenance_refusees() {
    let (d, m, v) = kit_fictif();
    let p = d.path();
    for champ in ["fil", "source", "lien"] {
        let mut autre = m.clone();
        autre["courant"]["liens"][0][champ] = m["archives"]["liens"][0][champ].clone();
        assert!(verifier_kit(p, &autre).is_err());
    }
    let mut autre = m.clone();
    autre["courant"] = m["archives"].clone();
    assert!(verifier_kit(p, &autre).is_err());
    for champ in ["fil", "source", "noeud", "message_source", "base", "sha256"] {
        let mut copie = v.clone();
        copie["references"][0][champ] = json!("autre");
        let mut autre = m.clone();
        autre["origines"] = json!(sauver_json(&p.join("origines.json"), &copie));
        assert!(verifier_kit(p, &autre).is_err());
    }
    for refs in [
        json!([]),
        json!([v["references"][0], v["references"][0], v["references"][2]]),
    ] {
        let mut autre = m.clone();
        autre["origines"] = json!(sauver_json(
            &p.join("origines.json"),
            &json!({"references":refs,"version":1})
        ));
        assert!(verifier_kit(p, &autre).is_err());
    }
}
#[test]
fn verification_autonome_des_copies_et_annexes() {
    for nom in [
        "origines.json",
        "archives.annexes",
        "courant.sqlite",
        "courant.sqlite-wal",
        "archives.sqlite-shm",
    ] {
        let (d, m, _) = kit_fictif();
        fs::write(d.path().join(nom), b"faux").unwrap();
        assert!(verifier_kit(d.path(), &m).is_err());
    }
    let (d, m, v) = kit_fictif();
    fs::write(
        d.path()
            .join("objets")
            .join(v["references"][1]["sha256"].as_str().unwrap()),
        b"modification",
    )
    .unwrap();
    assert!(verifier_kit(d.path(), &m).is_err());
}

fn version_fil(f: &Value) -> Value {
    let b = serde_json::to_vec(&json!([f])).unwrap();
    cap_bibliotheque::echanges::empreintes(&b, &empreinte(&b)).unwrap()[0]["empreinte"].clone()
}
fn delta(
    p: &std::path::Path,
    dest: &std::path::Path,
    lot: Value,
    attendus: Value,
    retraits: Value,
) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
    let b = serde_json::to_vec(&lot)?;
    let inv = serde_json::to_vec(
        &json!({"format":1,"lot":empreinte(&b),"attendus":attendus,"retraits":retraits}),
    )?;
    cap_bibliotheque::echanges::actualiser(
        p,
        &empreinte(&fs::read(p)?),
        dest,
        &b,
        &inv,
        &empreinte(&inv),
    )
}
#[test]
fn actualisation_selective_stable_et_rejouable() {
    let mut f = fil();
    f["noeuds"][0]["parties"][0] = json!("ancienmot");
    let mut retire = fil();
    retire["titre"] = json!("retiremot");
    let stable = fil();
    let nouveau = fil();
    let (d, p) = essais(json!([f, retire, stable]));
    let original = fs::read(&p).unwrap();
    let id = |p: &std::path::Path, x: &Value| -> (String, String) {
        ouvrir(p).unwrap().query_row("SELECT fil,noeud.id FROM noeud JOIN fil ON fil.id=noeud.fil WHERE fil.source=? AND noeud.source='a'",[x["source"].as_str().unwrap()],|r|Ok((r.get(0)?,r.get(1)?))).unwrap()
    };
    let mut g = f.clone();
    g["noeuds"][0]["parties"][0] = json!("nouveaumot");
    g["date"] = json!(3.0);
    let lot = json!([nouveau, g]);
    let attendu = json!([{"source":f["source"],"avant":version_fil(&f),"apres":version_fil(&g)},{"source":nouveau["source"],"avant":null,"apres":version_fil(&nouveau)}]);
    let retraits = json!([retire["source"]]);
    let q = d.path().join("suite");
    let z = d.path().join("rejeu");
    let jouer = |p: &std::path::Path, q: &std::path::Path| {
        delta(p, q, lot.clone(), attendu.clone(), json!([])).unwrap()
    };
    let purge = d.path().join("exclusions");
    let retrait = delta(&p, &purge, json!([]), json!([]), retraits).unwrap();
    assert_eq!(retrait["nouveauxRetraits"], 1);
    let recu = jouer(&purge, &q);
    assert_eq!(recu["sha256"], empreinte(&fs::read(&q).unwrap()));
    assert_eq!(
        (recu["modifies"].as_u64(), recu["total"].as_u64()),
        (Some(2), Some(3))
    );
    assert_eq!(id(&p, &f), id(&q, &g));
    assert_eq!(id(&p, &stable), id(&q, &stable));
    let c = ouvrir(&q).unwrap();
    let nb = |s| consulter(&c, &["echanges", "liste", "", s, "0"]).unwrap()["total"].clone();
    assert_eq!(nb("nouveaumot"), 1);
    assert_eq!(nb("ancienmot"), 0);
    assert_eq!(nb("retiremot"), 0);
    assert_eq!(
        consulter(&c, &["echanges", "bilan"]).unwrap()["retraits"],
        1
    );
    assert_eq!(jouer(&q, &z)["publication"], false);
    assert_eq!(fs::read(&p).unwrap(), original);
    let b = serde_json::to_vec(&json!([retire])).unwrap();
    assert!(
        cap_bibliotheque::echanges::prolonger(
            &q,
            &empreinte(&fs::read(&q).unwrap()),
            &z,
            &b,
            &empreinte(&b)
        )
        .is_err()
    );
    assert!(
        delta(
            &q,
            &z,
            json!([retire]),
            json!([{"source":retire["source"],"apres":version_fil(&retire)}]),
            json!([])
        )
        .is_err()
    );
    assert!(!z.exists());
}
#[test]
fn divergence_omission_retrait_et_collision() {
    let f = fil();
    let (d, p) = essais(json!([f]));
    let q = d.path().join("suite");
    let avant = fs::read(&p).unwrap();
    let mut g = f.clone();
    g["titre"] = json!("Second");
    let a = json!({"source":f["source"],"avant":version_fil(&f),"apres":version_fil(&g)});
    let r = json!([f["source"]]);
    let refus = |l, h, s| {
        assert!(delta(&p, &q, l, h, s).is_err());
        assert!(!q.exists());
    };
    refus(json!([]), json!([a]), json!([]));
    refus(json!([g, g]), json!([a, a]), json!([]));
    refus(json!([]), json!([]), json!([f["source"], f["source"]]));
    let mut ancien = a.clone();
    ancien["avant"] = json!(empreinte(b"autre"));
    refus(json!([g]), json!([ancien]), json!([]));
    g["noeuds"].as_array_mut().unwrap().pop();
    let mut incomplet = a.clone();
    incomplet["apres"] = version_fil(&g);
    refus(json!([g]), json!([incomplet]), json!([]));
    let recu = delta(&p, &q, json!([]), json!([]), r.clone()).unwrap();
    assert_eq!(recu["total"], 0);
    let c = ouvrir(&q).unwrap();
    assert_eq!(consulter(&c, &["echanges", "domaines"]).unwrap(), json!([]));
    assert!(delta(&p, &q, json!([]), json!([]), r).is_err());
    assert_eq!(fs::read(&p).unwrap(), avant);
}
#[test]
fn actualiser_conserve_les_pieces_validees_et_refuse_leur_substitution() {
    let (d, p, ajouts) = avec_piece();
    let mut f = fil_avec_piece();
    f["source"] = ouvrir(&p)
        .unwrap()
        .query_row("SELECT source FROM fil", [], |r| r.get::<_, String>(0))
        .unwrap()
        .into();
    let b = serde_json::to_vec(&ajouts).unwrap();
    let q = d.path().join("documente");
    assert!(
        cap_bibliotheque::echanges::documenter(
            &p,
            &empreinte(&fs::read(&p).unwrap()),
            &q,
            &b,
            &empreinte(&b)
        )
        .unwrap()
    );
    let mut g = f.clone();
    g["titre"] = json!("Autre titre");
    let z = d.path().join("nouveau");
    let appliquer = |g: &Value| {
        delta(
            &q,
            &z,
            json!([g]),
            json!([{"source":g["source"],"avant":version_fil(&f),"apres":version_fil(g)}]),
            json!([]),
        )
    };
    let mut autre = g.clone();
    autre["noeuds"][2]["pieces"][0] = json!("Inconnu.txt");
    assert!(appliquer(&autre).is_err());
    assert!(!z.exists());
    assert_eq!(appliquer(&g).unwrap()["publication"], true);
    let trouve = consulter(
        &ouvrir(&z).unwrap(),
        &["echanges", "liste", "", "lagon", "0"],
    )
    .unwrap();
    assert_eq!(trouve["total"], 1);
    assert_eq!(trouve["fils"][0]["titre"], "Autre titre");
}
#[test]
fn retrait_prioritaire_meme_si_ajout_invalide_et_ancienne_reference() {
    let (d, p, h, v) = dossier_document();
    let f = v[0]["fil"].as_str().unwrap();
    let u = v[0]["noeud"].as_str().unwrap();
    let lire = ["echanges", "lire", f, u, ""];
    let piece = ["echanges", "ouvrir", f, u, "0", "0"];
    let avant = placer(&p, &h, v.clone()).unwrap();
    assert!(avant.lire(&lire).is_ok() && avant.lire(&piece).is_ok());
    drop(avant);
    let source: String = ouvrir(&p)
        .unwrap()
        .query_row("SELECT source FROM fil", [], |r| r.get(0))
        .unwrap();
    let q = d.path().join("filtre.sqlite");
    let z = d.path().join("rejeu.sqlite");
    let retirer = |p: &std::path::Path, q: &std::path::Path| {
        delta(
            p,
            q,
            json!([{"errone":true}]),
            json!([{"source":source,"apres":"invalide"}]),
            json!([source]),
        )
        .unwrap()
    };
    let recu = retirer(&p, &q);
    assert_eq!(recu["retraitsSeuls"], true);
    assert_eq!(recu["differes"], 1);
    assert_eq!(recu["modifies"], 0);
    let sha = recu["sha256"].as_str().unwrap();
    assert!(Lecteur::nouveau(&p, sha).is_err());
    assert!(placer(&q, sha, v.clone()).is_err());
    let apres = placer(&q, sha, json!([])).unwrap();
    assert!(apres.lire(&lire).is_err());
    assert!(apres.lire(&piece).is_err());
    assert_eq!(
        apres
            .lire(&["echanges", "liste", "", "digue", "0"])
            .unwrap()["total"],
        0
    );
    assert_eq!(retirer(&q, &z)["publication"], false);
    assert!(!z.exists());
}
