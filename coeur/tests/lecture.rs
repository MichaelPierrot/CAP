use cap_coeur::{
    empreinte,
    sauvegarde::{ENTETE, consulter, preuve},
    sql::SCHEMA_V1,
};
use rusqlite::Connection;
use serde_json::{Value, json};

fn sauvegarde() -> (Value, Vec<u8>) {
    let mut db = Connection::open_in_memory().unwrap();
    for ligne in SCHEMA_V1.lines() {
        db.execute(ligne, []).unwrap();
    }
    db.execute(
        "INSERT INTO mission VALUES('demo',1,'consultation',1,0)",
        [],
    )
    .unwrap();
    db.execute("INSERT INTO intention VALUES('DEMO-DOC-01','DEMO-T01','Cap lot 1, dossier local privé',?1,1,0,100,'cap-pilote','2026-01-03T10:00:00+00:00')",["b".repeat(64)]).unwrap();
    let repere = preuve(&db).unwrap();
    let base = db.serialize("main").unwrap().to_vec();
    let m = json!({"version":2,"mission":"demo","generation":1,"capture":42,
        "sha256_sqlite":empreinte(&base),"repere":repere,"traces":{},"registre":{},
        "bilan":{"operation":"DEMO-DOC-01","tentative":"DEMO-T01","revision":null,
        "effet":"intention_seule","autorite":"discordante","relance":false,
        "arret":false,"restauration":false}});
    (m, base)
}

fn paquet(m: &Value, base: &[u8]) -> Vec<u8> {
    let data = serde_json::to_vec(m).unwrap();
    [
        ENTETE.as_slice(),
        &(data.len() as u64).to_le_bytes(),
        &data,
        base,
    ]
    .concat()
}

#[test]
fn deux_formats_sans_recu_sans_droit_et_sans_rejeu() {
    let (mut m, base) = sauvegarde();
    for version in [1, 2] {
        m["version"] = json!(version);
        let b = paquet(&m, &base);
        let c = consulter(&b, &empreinte(&b)).unwrap();
        assert!(c.vue.is_none());
        assert_eq!(c.bilan.effet, cap_coeur::bilan::Effet::IntentionSeule);
        assert!(c.bilan.restauration && !c.bilan.relance);
        assert_eq!(c.bilan.autorite, cap_coeur::bilan::Autorite::Restauration);
    }
}
#[test]
fn arret_enregistre_conserve_et_divergence_refusee() {
    let (mut m, base) = sauvegarde();
    m["registre"]["arret-g1"] = json!("interdiction");
    let b = paquet(&m, &base);
    assert!(consulter(&b, &empreinte(&b)).is_err());
    m["bilan"]["arret"] = json!(true);
    let b = paquet(&m, &base);
    let c = consulter(&b, &empreinte(&b)).unwrap();
    assert!(c.bilan.arret && !c.bilan.relance);
    assert_eq!(c.bilan.autorite, cap_coeur::bilan::Autorite::Arret);
}
#[test]
fn un_fichier_intact_ne_suffit_pas_si_son_contenu_diverge() {
    let (m, base) = sauvegarde();
    for (cle, valeur) in [
        ("/version", json!(3)),
        ("/repere", json!("f".repeat(64))),
        ("/bilan/relance", json!(true)),
        ("/mission", json!("autre")),
        ("/bilan/operation", json!("autre")),
        ("/bilan/revision", json!(1)),
        ("/bilan/effet", json!("rattache")),
        ("/sha256_sqlite", json!("a".repeat(64))),
    ] {
        let mut faux = m.clone();
        *faux.pointer_mut(cle).unwrap() = valeur;
        let b = paquet(&faux, &base);
        assert!(consulter(&b, &empreinte(&b)).is_err(), "{cle}");
    }
    let mut f = m.clone();
    f["observations"] = json!(["{}"]);
    let b = paquet(&f, &base);
    assert!(consulter(&b, &empreinte(&b)).is_err());
}

#[test]
fn refus_avant_lecture_d_une_base_non_reconnue() {
    let (m, base) = sauvegarde();
    let b = paquet(&m, &base);
    assert!(consulter(&b, "").is_err());
    for coupe in [0, 7, 15, 16, b.len() - 1] {
        let tranche = &b[..coupe];
        assert!(consulter(tranche, &empreinte(tranche)).is_err());
    }
    let mut faux = b.clone();
    faux[8..16].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(consulter(&faux, &empreinte(&faux)).is_err());
}
