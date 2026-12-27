//! Ce contrôle n'ouvre aucune base de production et ne simule aucun envoi.
//! Il confronte la condition SQL réellement utilisée au risque d'une base périmée.
use rusqlite::Connection;

#[test]
fn une_base_depassee_ou_une_autorite_expiree_bloquent_lecriture() {
    let db = Connection::open_in_memory().unwrap();
    for sql in cap_coeur::sql::SCHEMA_V1.lines() {
        db.execute(sql, []).unwrap();
    }
    db.execute(
        "INSERT INTO mission VALUES('demo',1,'consultation',1,1)",
        [],
    )
    .unwrap();
    db.execute("INSERT INTO intention VALUES('DEMO-DOC-01','T','local','lot',1,0,unixepoch()+60,'cap-pilote','date')", []).unwrap();
    let garde = cap_coeur::sql::ADMISSION_V1;
    db.execute(garde, ["lot"]).unwrap();
    assert_eq!(db.changes(), 0, "une version existe déjà");
    db.execute("UPDATE mission SET version=0", []).unwrap();
    db.execute(garde, ["autre contenu"]).unwrap();
    assert_eq!(db.changes(), 0);
    db.execute("UPDATE intention SET fin=unixepoch()", [])
        .unwrap();
    db.execute(garde, ["lot"]).unwrap();
    assert_eq!(db.changes(), 0);
    db.execute("UPDATE intention SET fin=unixepoch()+60", [])
        .unwrap();
    db.execute(garde, ["lot"]).unwrap();
    assert_eq!(db.changes(), 1);
    db.execute("UPDATE mission SET version=0", []).unwrap();
    // Une seconde fixe évite de franchir une frontière entre les deux appels.
    let fixe = garde.replace("unixepoch()", "100");
    assert_ne!(fixe, garde);
    for (fin, changements) in [(102, 0), (103, 1)] {
        db.execute("UPDATE intention SET fin=?1", [fin]).unwrap();
        db.execute(&fixe, ["lot"]).unwrap();
        assert_eq!(db.changes(), changements);
    }
}
