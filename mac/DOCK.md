# CAP 0.3.1 b19 · Consultation locale depuis le Dock

[English](DOCK.en.md)

Cette construction macOS sur Apple Silicon ouvre uniquement la collection courante de lecture. Le produit installé et les autres constructions conservent leurs points d’entrée. Le dossier de travail, les empreintes des données et la collection restent en dehors du dépôt.

## Préparation

Créer dans un espace privé du compte un fichier JSON UTF-8 d’au plus 4 096 octets, sans champ supplémentaire. Les champs obligatoires sont `base` (chemin relatif au dossier personnel canonique, terminé par `courant.sqlite`), `donnees` (SHA-256 de cette base) et `annexes` (SHA-256 du fichier voisin `courant.annexes`). Les empreintes sont en hexadécimal minuscule. Utiliser une génération fermée sans autre écrivain, des répertoires de confiance et des chemins directs, sans lien symbolique.

Exporter pour la seule compilation `CAP_DOCK_REPERE` (chemin du JSON relatif au dossier personnel) et `CAP_DOCK_EMPREINTE` (SHA-256 de ses octets exacts). Sans ces deux variables, les arguments ordinaires restent disponibles. Une configuration incomplète ou des arguments supplémentaires avec le repère actif empêchent l’ouverture. Le lecteur contrôle à son tour les deux empreintes du contenu. Tout changement de génération ou d’emplacement doit faire l’objet d’une nouvelle construction validée.

## Construction isolée

Depuis la racine du dépôt, avec les outils Rust locaux et Xcode, choisir un dossier privé neuf hors synchronisation pour `build`. L’exemple suppose que les deux variables du repère sont déjà définies.

```sh
set -eu
umask 077
: "${build:?}" "${CAP_DOCK_REPERE:?}" "${CAP_DOCK_EMPREINTE:?}"
mkdir "$build/sortie"
CARGO_BUILD_JOBS=4 RUSTFLAGS="--remap-path-prefix=$HOME=/local" \
  cargo build --offline --locked --target-dir "$build/cible" -p cap-bureau \
  --features hote-mac,essai-echanges --release --bin cap-bureau
xcrun actool "$PWD/mac/CAP.icon" --compile "$build/sortie" --app-icon CAP \
  --enable-on-demand-resources NO --minimum-deployment-target 15.0 \
  --platform macosx --target-device mac --output-partial-info-plist "$build/actifs.plist"
```

Le signe source est une copie exacte de `ui/signes/CAP-Seuil.svg`. Vérifier sa concordance avec `cmp`. Conserver les deux sorties du compilateur d’icônes, `Assets.car` et `CAP.icns`. Préparer une application distincte `CAP.app`, avec le seul exécutable `cap-bureau` sous `Contents/MacOS/CAP`. Les deux ressources d’icône et le fichier `index.html` vérifié de la b18 vont sous `Contents/Resources`. Reprendre le manifeste b18, fixer l’identifiant à `local.cap.lecture.dock03`, la construction à 19 et le minimum à 15.0. Nom, nom d’affichage, exécutable, nom et fichier d’icône valent `CAP`. La classe principale est `NSApplication`.

Signer localement le nouveau paquet avec `codesign --sign -`, puis contrôler avec `codesign --verify --deep --strict`. Vérifier à nouveau après la copie et après extraction de l’archive. La signature locale ne certifie pas un éditeur. Une archive de l’application seule ne restaure aucune donnée personnelle.

## Recette et retour

Tester le refus des arguments, la lecture courante, le total des fils, la recherche et la navigation autour d’un passage. Comparer les empreintes des bases et annexes avant et après. Laisser les archives à part. Pour revenir à la version précédente, quitter cette application et rouvrir le lanceur précédent. Aucune migration de données n’est nécessaire.
