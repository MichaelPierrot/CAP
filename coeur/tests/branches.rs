use cap_coeur::branches::{Branches, Erreur, Message};

fn message<'a>(id: &'a str, parent: Option<&'a str>, texte: &'a str) -> Message<'a> {
    Message { id, parent, texte }
}

#[test]
fn deux_questions_independantes() {
    let messages = [
        message("Q2", None, "Où ?"),
        message("R1", Some("Q1"), "Demain"),
        message("Q1", None, "Quand ?"),
        message("R2", Some("Q2"), "Ici"),
    ];
    let b = Branches::construire(&messages, None).unwrap();
    assert_eq!(b.racines(), ["Q1", "Q2"]);
    assert_eq!(b.enfants("Q1").unwrap(), ["R1"]);
    assert_eq!(b.enfants("Q2").unwrap(), ["R2"]);
    assert_eq!(b.actif(), None);
}

#[test]
fn memes_textes_et_descendances_distinctes() {
    let mut messages = [
        message("A", None, "Question"),
        message("B", Some("A"), "Même texte"),
        message("C", Some("A"), "Même texte"),
        message("D", Some("B"), "Un"),
        message("E", Some("C"), "Deux"),
    ];
    for _ in 0..2 {
        let b = Branches::construire(&messages, Some("B")).unwrap();
        assert_eq!(b.actif(), Some("B"));
        assert_eq!(b.enfants("A").unwrap(), ["B", "C"]);
        assert_eq!(b.enfants("B").unwrap(), ["D"]);
        assert_eq!(b.enfants("C").unwrap(), ["E"]);
        assert!(b.enfants("E").unwrap().is_empty());
        assert_eq!(b.enfants("?"), None);
        for m in &messages {
            assert!(std::ptr::eq(b.message(m.id).unwrap(), m));
        }
        assert_eq!(Branches::construire(&messages, None).unwrap().actif(), None);
        messages.reverse();
    }
}

#[test]
fn identifiants_opaques() {
    let messages = [message(" a ", None, ""), message("a", Some(" a "), "")];
    let b = Branches::construire(&messages, Some("a")).unwrap();
    assert_eq!(b.racines(), [" a "]);
    assert_eq!(b.enfants(" a ").unwrap(), ["a"]);
    assert_eq!(b.actif(), Some("a"));
}

#[test]
fn jeu_vide() {
    let b = Branches::construire(&[], None).unwrap();
    assert!(b.racines().is_empty());
    assert_eq!(b.actif(), None);
    assert!(b.message("A").is_none());
}

#[test]
fn choix_inconnu() {
    let messages = [message("A", None, "x")];
    for choix in ["", "B"] {
        assert_eq!(
            Branches::construire(&messages, Some(choix)).err(),
            Some(Erreur::ActifInconnu)
        );
    }
}

fn refus(messages: &[Message<'_>], erreur: Erreur) {
    assert_eq!(Branches::construire(messages, None).err(), Some(erreur));
}

#[test]
fn identifiant_vide() {
    refus(&[message("", None, "x")], Erreur::IdentifiantVide);
}

#[test]
fn doublon() {
    refus(
        &[message("A", None, "x"), message("A", None, "y")],
        Erreur::Doublon,
    );
}

#[test]
fn parent_absent() {
    refus(&[message("A", Some("B"), "x")], Erreur::ParentAbsent);
    refus(&[message("A", Some(""), "x")], Erreur::ParentAbsent);
}

#[test]
fn boucle() {
    refus(&[message("A", Some("A"), "x")], Erreur::Cycle);
}

#[test]
fn cycle_disjoint() {
    refus(
        &[
            message("A", None, "x"),
            message("B", Some("C"), "y"),
            message("C", Some("B"), "z"),
        ],
        Erreur::Cycle,
    );
}

#[test]
fn longue_chaine() {
    let ids: Vec<_> = (0..50_000).map(|i| i.to_string()).collect();
    let mut messages = vec![message(&ids[0], None, "")];
    for paire in ids.windows(2) {
        messages.push(message(&paire[1], Some(&paire[0]), ""));
    }
    messages.reverse();
    let b = Branches::construire(&messages, Some("49999")).unwrap();
    assert_eq!(b.racines(), ["0"]);
    for paire in ids.windows(2) {
        assert_eq!(b.enfants(&paire[0]).unwrap(), [paire[1].as_str()]);
    }
}
