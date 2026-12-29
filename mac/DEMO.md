# CAP Demo · Mac · 0.3.4 (24)

## Français

Sur un Mac Apple Silicon équipé de macOS 15 ou ultérieur, extraire le ZIP puis ouvrir **CAP Demo.app**. La signature est locale. La fenêtre utilise une session WebKit éphémère. L’application hôte ne dispose pas de l’isolation App Sandbox. Cette version ne possède ni certificat Developer ID ni notarisation Apple. Si macOS refuse de l’ouvrir, garder les protections actives et [essayer la version web](https://michaelpierrot.github.io/CAP/).

Cliquer sur CAP pour afficher les missions. Le bouton EN ou FR, ou la touche L hors des champs de saisie, change la langue de l’interface. Les exemples restent dans leur langue de départ. Le bouton de contraste change le thème. Quitter ferme la session de démonstration. La démo ne lit aucune bibliothèque personnelle. Les liens du projet ouvrent le navigateur par défaut sur demande. Après un premier essai, [donner un bref retour](https://github.com/MichaelPierrot/CAP/issues/new?template=retour.yml) sans information privée.

## English

On an Apple Silicon Mac running macOS 15 or later, unzip the archive and open **CAP Demo.app**. The window uses a temporary WebKit session. The host app does not use App Sandbox. This build has an ad hoc signature and no Developer ID certificate or Apple notarization. If macOS blocks it, keep the protections enabled and [try the web demo](https://michaelpierrot.github.io/CAP/en/).

Click CAP to see the missions. Use EN or FR, or press L outside text fields, to switch the interface language. Sample conversations keep their original language. The contrast button switches themes. Quitting ends the demo session. The demo does not read a personal library. Project links open in your default browser on request. After your first trial, [send brief feedback](https://github.com/MichaelPierrot/CAP/issues/new?template=feedback.yml) without private information.

## Journal complémentaire / Additional change log

2026-12-29 · MichaelPierrot · CAP 0.3.4 (00db17a) → CAP Demo 0.3.4 (24) · [Sources](https://github.com/MichaelPierrot/CAP)

- Ajout de la fenêtre macOS WebKit dans `mac/Demo.swift`, de la construction dans `mac/demo.sh`, du ZIP et des liens de téléchargement. Les deux exemples publics sont inchangés. Le Mac choisit l’exemple selon sa langue préférée parmi le français et l’anglais.
- Added the macOS WebKit window in `mac/Demo.swift`, the build in `mac/demo.sh`, the ZIP and download links. Both public samples are unchanged. The Mac selects the sample using its preferred language among English and French.

Depuis la racine du dépôt avec Xcode 26 ou ultérieur sur Apple Silicon, construire avec la commande ci-dessous. Le script crée un dossier neuf dans `target`, signe localement, extrait et compare le résultat.

From the repository root with Xcode 26 or later on Apple Silicon, run the following command. The script creates a fresh directory in `target`, signs locally, extracts the archive and compares the files.

```sh
sh mac/demo.sh
```

Licence et historique inclus dans `Contents/Resources` · License and history included in `Contents/Resources`.
