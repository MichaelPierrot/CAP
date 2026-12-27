//! Raccourcis système d’édition et de fermeture du Mac. Aucun accès aux missions.
use objc2::{MainThreadMarker, sel};
use objc2_app_kit::{NSApplication, NSMenu, NSMenuItem};
use objc2_foundation::NSString;
pub fn installer() {
    let mtm = MainThreadMarker::new().expect("Menu sur le fil principal");
    let barre = NSMenu::new(mtm);
    for (titre, actions) in [
        ("Cap", vec![("Quitter Cap", sel!(terminate:), "q")]),
        (
            "Édition",
            vec![
                ("Couper", sel!(cut:), "x"),
                ("Copier", sel!(copy:), "c"),
                ("Coller", sel!(paste:), "v"),
                ("Tout sélectionner", sel!(selectAll:), "a"),
            ],
        ),
        (
            "Fenêtre",
            vec![
                ("Fermer", sel!(performClose:), "w"),
                ("Réduire", sel!(performMiniaturize:), "m"),
            ],
        ),
    ] {
        let rubrique = NSMenuItem::new(mtm);
        let menu = NSMenu::new(mtm);
        menu.setTitle(&NSString::from_str(titre));
        for (label, selecteur, touche) in actions {
            // SAFETY: liste fermée de sélecteurs AppKit à un argument, tous obtenus par sel!.
            let _ = unsafe {
                menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(label),
                    Some(selecteur),
                    &NSString::from_str(touche),
                )
            };
        }
        barre.addItem(&rubrique);
        rubrique.setSubmenu(Some(&menu));
    }
    NSApplication::sharedApplication(mtm).setMainMenu(Some(&barre));
}
