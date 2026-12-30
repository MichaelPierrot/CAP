<div align="center">
  <p><strong>Français</strong>　·　<a href="README.en.md"><strong>English guide</strong></a>　·　<a href="https://michaelpierrot.github.io/CAP/en/">Try CAP in English</a></p>
  <a href="https://michaelpierrot.github.io/CAP/"><img src="demo/Ouverture-CAP.png" width="460" alt="CAP · L’avenir a une mémoire."></a>
  <p><a href="https://michaelpierrot.github.io/CAP/"><strong>Essayer CAP en ligne</strong></a>　·　<a href="https://michaelpierrot.github.io/CAP/#modes">Clair et sombre · 18 s</a>　·　<a href="https://michaelpierrot.github.io/CAP/#film">Recherche · 37 s</a>　·　<a href="https://michaelpierrot.github.io/CAP/retour.html">Répondre sans compte</a></p>
  <p><a href="https://github.com/MichaelPierrot/CAP/raw/refs/heads/main/demo/Essayer-CAP.html"><strong>Télécharger la démonstration</strong></a>　·　<a href="https://github.com/MichaelPierrot/CAP/issues/new?template=retour.yml"><strong>Donner un retour</strong></a></p>
</div>

**CAP · La mémoire d’une mission menée avec plusieurs IA**

**CAP · 0.3.4 · Version de démonstration en cours de développement**

**Que peut reprendre le prochain assistant ?** Un résultat est arrivé, puis le programme chargé de suivre la mission s’est arrêté. Un autre assistant retrouve le résultat. Peut-il renvoyer la demande ? CAP vise à conserver la source, la décision humaine et la preuve de ce qui a déjà eu lieu. Le droit d’agir se vérifie séparément.

[Lire les quatre fiches de mission](https://michaelpierrot.github.io/CAP/reprise.html) · [Voir le code du superviseur](experiments/recovery/src/superviseur151.mjs) · [Comprendre la limite observée](ARCHITECTURE.md#cap-151)

[Feuille de route](ROADMAP.md) · [Architecture](ARCHITECTURE.md) · [Outils et agents](ECOSYSTEM.md) · [Rejouer une interruption](experiments/recovery/README.md)

[Édition des essais · cap-151-local](https://github.com/MichaelPierrot/CAP/tree/cap-151-local) · [Journal](CHANGELOG.md) · [Instructions](experiments/recovery/README.md)

[Télécharger CAP Demo pour Mac](https://github.com/MichaelPierrot/CAP/raw/refs/heads/main/demo/CAP-Demo-0.3.4-macOS-arm64.zip) · Apple Silicon · macOS 15 ou ultérieur · [Construction et historique](mac/DEMO.md)

Décompressez l’archive et ouvrez **CAP Demo.app** pour parcourir 12 échanges fictifs en français ou en anglais. Le bouton **EN** ou **FR** change la langue de l’interface. Les textes gardent leur langue d’origine. Cette démo autonome ne contient aucune bibliothèque personnelle et ne propose aucun import. Sa signature est locale, sans notarisation Apple. Si macOS bloque l’ouverture, gardez vos protections actives et [essayez la version web](https://michaelpierrot.github.io/CAP/).

SHA-256 · `a06879fec22dd287cfd890e86efdef6139f56ee6fd62b775089b1d728e422863`

Une recherche commence dans ChatGPT. Claude relève une source manquante. Une correction arrive dans Slack. Deux semaines plus tard, quelle réponse a été retenue, sur quel document s’appuie-t-elle et que reste-t-il à vérifier ?

CAP vise à garder le fil d’une mission entre plusieurs assistants, conversations et appareils. Retrouvez les sources sur votre appareil, comparez les avis contradictoires, conservez vos décisions et choisissez ce que l’agent suivant pourra recevoir. Après une interruption, vous devez pouvoir savoir ce qui a été fait avant d’autoriser une nouvelle tentative. **Vous décidez qui peut agir et ce qui peut être transmis.**

Dans le lecteur, **EN** ou **FR** en haut à gauche change la langue de l’interface, y compris la phrase sous CAP. La touche **L** fait la même chose hors des champs de saisie. Les textes consultés, les brouillons, la recherche et le choix clair ou sombre restent en place. Chaque édition propose ses propres exemples fictifs, en [français](https://michaelpierrot.github.io/CAP/) ou en [anglais](https://michaelpierrot.github.io/CAP/en/).

Cherche **marea** dans la démonstration. Dans le même échange, deux passages en espagnol et en anglais sont chacun suivis de la réponse en français. Ces traductions font déjà partie de la conversation. CAP les restitue dans l’ordre et ne transmet aucun texte à un traducteur.

## Cinq parcours sans compte

| Ouvrir dans le navigateur | À essayer |
|---|---|
| [Chercher un échange](https://michaelpierrot.github.io/CAP/essai.html) | Rechercher « soleil », rouvrir le passage, inverser le noir et le blanc avec le bouton en haut à droite. |
| [Comparer les contributions](https://michaelpierrot.github.io/CAP/intervenants.html) | Retrouver la même réponse dans Grok Bot et Slack. Examiner ce qui permet de la compter une seule fois, puis ce qui reste après le retrait d’une source. |
| [Poursuivre avec une autre IA](https://michaelpierrot.github.io/CAP/poursuivre.html) | Suivre une fiche jusqu’au reçu simulé. Trois éléments manquent au départ. Le reçu n’en mentionne que deux. |
| [Essayer le format mobile](https://michaelpierrot.github.io/CAP/mobile.html) | Ouvrir « Atlas des littoraux », donner un avis, puis recommencer. La décision disparaît au rechargement. |
| [Reprendre après une coupure](https://michaelpierrot.github.io/CAP/reprise.html) | Comparer Jasmin, Kiwi, Lilas et Menthe. Deux résultats sont confirmés. Deux demandes restent bloquées pour des raisons différentes. |

Ces parcours utilisent des données fictives. Les vues de comparaison et de passation illustrent des résultats calculés à l’avance par les exemples Rust. Aucune IA n’est appelée en ligne. Aucun compte, export personnel ou abonnement aux outils cités n’est nécessaire. Un bref retour est obligatoire après le premier essai effectif, conformément à la [licence](LICENSE.md).

## Ce qui fonctionne et ce qui reste à faire

| État | Ce que vous pouvez vérifier |
|---|---|
| Disponible · 0.3.4 | Explorer 12 échanges fictifs, changer de langue et de mode d’affichage dans les démos web et Mac. |
| Expérimental · sources publiques | [Rejouer quatre interruptions](experiments/recovery/README.md) entre deux postes locaux. Exécuter 61 contrôles hors ligne. |
| Expérimental · CAP-151 | [Arrêter le superviseur et observer la relève](experiments/recovery/README.md#cap-151). 44 contrôles et deux contre-épreuves sur un seul ordinateur. |
| Observé sur Mac et dans le Cloud | CAP-150 a compté six échanges. CAP-151 en a compté dix après inscription, avec trois interruptions du superviseur. Trois demandes déposées, deux effets confirmés et deux dossiers bloqués sur quatre. |
| En développement | Relier au lecteur l’historique des contributions, les preuves et les droits en vigueur. |
| Suspendu · CAP-152 | Un ancien ordre peut encore aboutir si le même droit est réattribué. Le travail sur la durée de validité de ce droit a été interrompu. Aucune correction validée. |
| À étudier | Une application iOS native. L’aperçu mobile utilise des données fictives. |

Les essais supervisés ont utilisé un compte commun et des données fictives. Le Mac est resté allumé. Le lecteur ne confie aucune mission à un agent externe. La [fiche de développement](MISSION.md) distingue les résultats du banc, le rôle de chaque intervenant et les limites de la démonstration.

**Dans les sources 0.3.4**, le lecteur local permet de consulter des échanges et leurs pièces. Le paquet Mac comprend le choix manuel clair ou sombre, des fiches de mission avec historique, un point de reprise, les questions « À décider » et la sauvegarde du suivi avec restauration dans un dossier neuf. Le ZIP public contient uniquement CAP Demo. Les fonctions du lecteur complet ne sont pas toutes incluses.

**En expérimentation**, le registre distingue une contribution originale, ses versions et ses copies relayées. Un texte identique ne suffit pas à prouver qu’il s’agit du même travail. Une branche de conversation reste distincte même si deux réponses se ressemblent. La sonde Claude vérifie un format sur des exemples précis. Le rapprochement des branches avec les exports et l’affichage dans le lecteur sont encore à développer.

La [feuille de route](ROADMAP.md) détaille les résultats de chaque étape et les questions ouvertes.

## Dans quel cadre CAP est testé

[Rôles et outils](ECOSYSTEM.md) · ChatGPT et son assistant dot, Codex, Claude, Google Antigravity, Gemini, Muse, Grok, Grok Bot, Grok Build, T3 Code, Hermes Agent, LM Studio, Notion, Slack, Zotero et GitHub. **Ces outils participent au travail ou aux recherches sur CAP. La démonstration ne demande aucun compte connecté.**

## Parcours guidé dans le lecteur

[Ouvrir le site de CAP](https://michaelpierrot.github.io/CAP/) puis choisir **Essayer CAP**. La simulation s’ouvre sur les neuf domaines. Elle fonctionne gratuitement, sans inscription et sans document personnel. Un seul bref retour est obligatoire après le premier essai effectif, conformément à la [licence](LICENSE.md). Un échec est aussi utile à signaler qu’une réussite.

**Une mission de deux minutes** — Un échange évoquait la reliure d’un carnet. Quelle matière était conseillée pour la couverture ? En cas de difficulté, indiquer simplement où la recherche s’est arrêtée.

[Répondre en privé sans compte](https://michaelpierrot.github.io/CAP/retour.html) par Google Forms ou répondre à l’invitation pour transmission au projet, sans nom ni donnée personnelle. L’autre possibilité est le formulaire public de GitHub. Pas de télémétrie de CAP. [GitHub Pages](https://docs.github.com/fr/pages/getting-started-with-github-pages/what-is-github-pages) enregistre les adresses IP pour la sécurité de son hébergement. Le site ne charge pas de formulaire externe en arrière-plan.

### Variante hors ligne et parcours guidé

1. **Avant de commencer**, lire la [licence CAP 1.0](LICENSE.md). L’essai est gratuit. Un bref retour est obligatoire après le premier essai effectif. La simple lecture du dépôt ou le téléchargement seul n’engage à aucun retour.
2. [Télécharger Essayer-CAP.html](https://github.com/MichaelPierrot/CAP/raw/refs/heads/main/demo/Essayer-CAP.html) et ouvrir le fichier dans un navigateur récent. Aucune installation ni connexion de compte n’est nécessaire pour essayer la démo. Si le navigateur affiche du texte, utiliser le bouton de téléchargement du [fichier sur GitHub](demo/Essayer-CAP.html).
3. Cliquer sur **CAP**, puis sur **Échanges**. Lancer la recherche avec le mot **soleil**. Deux conversations apparaissent. Ouvrir **Un coin pour les pollinisateurs** pour relire le conseil dans son contexte.
4. [Envoyer un retour](https://github.com/MichaelPierrot/CAP/issues/new?template=retour.yml). **Une phrase suffit**, y compris si tout a fonctionné. Par exemple, « J’ai retrouvé le conseil sur les fleurs. J’ai hésité avant de revenir aux résultats. » Le formulaire GitHub demande une connexion et les réponses sont publiques. Un pseudonyme suffit. Ne communiquer aucune donnée personnelle.

La démonstration intègre **12 conversations entièrement fictives dans 9 domaines**. Elle utilise l’interface de CAP avec un moteur de recherche simplifié en mémoire. Aucun fichier personnel n’est lu et aucun retour n’est envoyé automatiquement. Les liens externes ne s’ouvrent que sur action volontaire. Les performances et garanties du moteur Rust ne se déduisent pas de cette simulation.

## Conditions principales

La [licence CAP 1.0](LICENSE.md) autorise les modifications et l’usage professionnel interne gratuit. Toute modification doit être documentée. Toute version diffusée ou proposée à des tiers par réseau doit fournir publiquement son code complet et le journal des changements sous les mêmes conditions. Vente, publicité, monétisation des données, services payants associés et dérivés fermés sont interdits. Les [composants tiers](THIRD_PARTY_NOTICES.md) conservent leurs licences. Le texte complet prévaut.

## Sources de démonstration · 0.3.4

Les sources utilisent la mission fictive `demo`. Aucun compte distant, corpus, trousseau, repère de bibliothèque, base, kit de restauration ou exécutable préconfiguré n’est livré. Les scénarios autonomes utilisent des données fictives. Conserver toute bibliothèque réelle hors de cette arborescence. Ce jeu de démonstration n’est pas destiné à reprendre une installation existante.

## Vérification hors ligne

Les commandes ci-dessous supposent une chaîne Rust compatible avec l’édition 2024, Node.js, npm, Python 3, les bibliothèques natives de la plateforme et les dépendances des deux verrous déjà disponibles. Environnement de référence pour cette édition, Mac Apple Silicon, Cargo 1.101.0, Node.js 26.15.0 et TypeScript 7.1.2. Les plateformes non exécutées restent à valider.

Exécuter les contrôles depuis la racine d’une copie de travail neuve dont les dépendances sont prêtes.

```sh
npm test
cargo test --locked --offline --workspace --features cap-bureau/hote-mac,cap-bureau/essai-echanges
python3 -B tests/sauvegardes.py
```

Le test des notifications exige l’accès aux événements natifs du répertoire temporaire. Le test de compatibilité nécessitant un ancien instantané privé est exclu par défaut. Ne pas fournir de données personnelles pour compléter la suite de démonstration.

### Essai du lecteur

Sur un Mac de développement, `node bureau/assembler.mjs` produit le lecteur autonome dans un nouveau dossier `dist/lecteur`. Cette construction ouvre une copie explicitement choisie. Les contrôles fictifs de [la bibliothèque](bibliotheque/tests/echanges.rs) permettent d’examiner l’import et la recherche sans document personnel. Le [guide de la bibliothèque](BIBLIOTHEQUE.md) distingue les fiches, les conversations et les pièces.

### Organisation

| Dossier | Rôle |
|---|---|
| `bibliotheque/` | Conversations, liens de parenté, index SQLite FTS5 et pièces |
| `coeur/` et `src/` | Lecture, cohérence des opérations et outils locaux |
| `systeme/` | Adaptateurs de plateforme et arrêt indépendant |
| `bureau/` et `ui/` | Fenêtre Rust et interface commune TypeScript |
| `mac/` | Assemblage macOS, ressources d’icône et construction du paquet |
| `tests/` | Scénarios de contrôle, interface et navigation WebKit |

Le [guide du Dock](mac/DOCK.md) décrit une construction historique de la 0.3.1. Le paquet général est en construction 24. Le suivi, les copies et les restaurations utilisent des dossiers dédiés dont le nom commence par Cap-Demo-. Conserver les données de travail réelles hors de ces essais.

### Reproduire les démonstrations

- Le générateur des [fiches de reprise](demo/reprise.mjs) utilise le composant bilingue du banc CAP-151. Générer les deux pages avec `node demo/reprise.mjs`, puis les comparer aux versions suivies avec `node demo/reprise.mjs --check`.

Après `npm test`, exécuter `node tests/site.mjs` depuis la racine. Le contrôle reconstruit les pages dans un dossier temporaire sous `target`, compare leurs octets et vérifie les liens, les licences des polices et les restrictions de chargement. Les deux exemples multi-agents nécessitent également les dépendances Rust disponibles hors ligne.

- [Essai autonome](demo/construire.mjs) et [version web](demo/web.mjs) utilisent le même [jeu fictif](demo/simulation.js). Les deux films de recherche montrent la version 0.3.4 en 37 secondes.
- [Aperçus](demo/apercus.mjs) exécute les exemples Rust [contributions](coeur/examples/contributions.rs) et [poursuivre](bibliotheque/examples/poursuivre.rs) avec des données fictives, dont la [fiche à transmettre](demo/fiche.json). Les pages reprennent leurs résultats à l’exception de l’identifiant aléatoire du reçu. Le troisième aperçu utilise quatre missions en mémoire.
- [Version anglaise](demo/english.mjs) — `node demo/english.mjs target/anglais` dans une destination neuve génère le lecteur et les trois aperçus à partir des démonstrations françaises et des exemples traduits. Le [lexique de l’interface](ui/en.json) est embarqué localement. Les [guides en anglais](README.en.md) couvrent aussi la compilation et les conditions d’utilisation.
- Le [banc mobile](mobile/) sert à vérifier l’association temporaire sur la boucle locale du Mac. L’aperçu publié ne se connecte à aucun appareil.
- Les [tests du format Claude](tests/sonde_claude.py) fabriquent leurs propres ZIP temporaires. La [sonde](maintenance/sonde_claude.py) reconnaît seulement les repères de ce jeu fictif et ne charge rien dans la bibliothèque.

Pour rejouer les expériences séparément dans une copie de travail dotée des dépendances nécessaires, utiliser les commandes suivantes. Le dernier parcours demande macOS, Swift et WebKit.

```sh
cargo test --locked --offline -p cap-coeur -p cap-bibliotheque --no-default-features --features sqlite-integree --all-targets
cargo run --locked --offline -p cap-coeur --example passation
python3 -B tests/sonde_claude.py
node --test mobile/essai.test.mjs
node mobile/webkit.mjs
```

Le contrôle hors ligne des branches est dans [coeur/src/branches.rs](coeur/src/branches.rs). Les essais de passation après interruption (`--disque` et `--effet` après `--` dans la commande de l’exemple) s’exécutent sur un seul ordinateur avec des fichiers temporaires. Ils ne valident pas encore la communication entre deux appareils.

## Participation

Les améliorations sont bienvenues. Lire les [changements](CHANGELOG.md), les [règles de contribution](CONTRIBUTING.md) et les [précautions de sécurité](SECURITY.md). Les retours d’essai peuvent être envoyés [ici](https://github.com/MichaelPierrot/CAP/issues/new?template=retour.yml).
