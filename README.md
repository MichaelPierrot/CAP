<div align="center">
  <p><strong>Français</strong>　·　<a href="README.en.md"><strong>English guide</strong></a>　·　<a href="https://michaelpierrot.github.io/CAP/en/">Try CAP in English</a></p>
  <a href="https://michaelpierrot.github.io/CAP/"><img src="demo/Ouverture-CAP.png" width="460" alt="CAP · L’avenir a une mémoire."></a>
  <p><a href="https://michaelpierrot.github.io/CAP/"><strong>Essayer CAP en ligne</strong></a>　·　<a href="https://michaelpierrot.github.io/CAP/#modes">Clair et sombre · 18 s</a>　·　<a href="https://michaelpierrot.github.io/CAP/#film">Recherche · 37 s</a>　·　<a href="https://michaelpierrot.github.io/CAP/retour.html">Répondre sans compte</a></p>
  <p><a href="https://github.com/MichaelPierrot/CAP/raw/refs/heads/main/demo/Essayer-CAP.html"><strong>Télécharger la démonstration</strong></a>　·　<a href="https://github.com/MichaelPierrot/CAP/issues/new?template=retour.yml"><strong>Donner un retour</strong></a></p>
</div>

**CAP · 0.3.4 · Version de démonstration en cours de développement**

[Télécharger CAP Demo pour Mac](https://github.com/MichaelPierrot/CAP/raw/refs/heads/main/demo/CAP-Demo-0.3.4-macOS-arm64.zip) · Apple Silicon · macOS 15 ou ultérieur · [Construction et historique](mac/DEMO.md)

Décompressez l’archive et ouvrez **CAP Demo.app** pour parcourir 12 échanges fictifs en français ou en anglais. Le bouton **EN** ou **FR** change la langue de l’interface. Les textes gardent leur langue d’origine. Cette démo autonome ne contient aucune bibliothèque personnelle et ne propose aucun import. Sa signature est locale, sans notarisation Apple. Si macOS bloque l’ouverture, gardez vos protections actives et [essayez la version web](https://michaelpierrot.github.io/CAP/).

SHA-256 · `a06879fec22dd287cfd890e86efdef6139f56ee6fd62b775089b1d728e422863`

Une recherche commence dans ChatGPT. Claude relève une source manquante. Une correction arrive dans Slack. Deux semaines plus tard, quelle réponse a été retenue, sur quel document s’appuie-t-elle et que reste-t-il à vérifier ?

CAP vise à réunir, sur l’appareil de l’utilisateur, le travail d’une même mission mené avec plusieurs assistants et agents. On doit pouvoir retrouver un passage dans son contexte, distinguer les versions, voir qui a proposé quoi et choisir les seuls éléments à transmettre pour poursuivre ailleurs. **La personne qui mène la mission garde la décision.**

Dans le lecteur, **EN** ou **FR** en haut à gauche change la langue de l’interface, y compris la phrase sous CAP. La touche **L** fait la même chose hors des champs de saisie. Les textes consultés, les brouillons, la recherche et le choix clair ou sombre restent en place. Chaque édition propose ses propres exemples fictifs, en [français](https://michaelpierrot.github.io/CAP/) ou en [anglais](https://michaelpierrot.github.io/CAP/en/).

Cherche **marea** dans la démonstration. Dans le même échange, deux passages en espagnol et en anglais sont chacun suivis de la réponse en français. Ces traductions font déjà partie de la conversation. CAP les restitue dans l’ordre et ne transmet aucun texte à un traducteur.

## Quatre essais sans compte

| Ouvrir dans le navigateur | À essayer |
|---|---|
| [Chercher un échange](https://michaelpierrot.github.io/CAP/essai.html) | Rechercher « soleil », rouvrir le passage, inverser le noir et le blanc avec le bouton en haut à droite. |
| [Comparer les contributions](https://michaelpierrot.github.io/CAP/intervenants.html) | Retrouver la même réponse dans Grok Bot et Slack. Examiner ce qui permet de la compter une seule fois, puis ce qui reste après le retrait d’une source. |
| [Poursuivre avec une autre IA](https://michaelpierrot.github.io/CAP/poursuivre.html) | Suivre une fiche jusqu’au reçu simulé. Trois éléments manquent au départ. Le reçu n’en mentionne que deux. |
| [Essayer le format mobile](https://michaelpierrot.github.io/CAP/mobile.html) | Ouvrir « Atlas des littoraux », donner un avis, puis recommencer. La décision disparaît au rechargement. |

Ces parcours utilisent des données fictives. Les deux vues multi-agents illustrent des résultats calculés à l’avance par les exemples Rust. Aucune IA n’est appelée en ligne. Aucun compte, export personnel ou abonnement aux outils cités n’est nécessaire. Un bref retour est obligatoire après le premier essai effectif, conformément à la [licence](LICENSE.md).

## Ce qui fonctionne et ce qui reste à faire

**Dans les sources 0.3.4**, le lecteur local permet de consulter des échanges et leurs pièces. Le paquet Mac comprend le choix manuel clair ou sombre, des fiches de mission avec historique, un point de reprise, les questions « À décider » et la sauvegarde du suivi avec restauration dans un dossier neuf. Les exécutables natifs ne sont pas distribués ici.

**En expérimentation**, le registre distingue une contribution originale, ses versions et ses copies relayées. Un texte identique ne suffit pas à prouver qu’il s’agit du même travail. Une branche de conversation reste distincte même si deux réponses se ressemblent. La sonde Claude vérifie un format sur des exemples précis. Le rapprochement des branches avec les exports et l’affichage dans le lecteur sont encore à développer.

**Prochaines étapes** — Vérifier les formats d’export, relier les contributions aux sources autorisées et tester les reprises après interruption. Viendront ensuite une consultation privée dans Safari, un pupitre pour suivre les missions et une table lumineuse pour comparer des documents côte à côte. Une application iOS native est envisagée. Le banc QR actuel se limite au Mac.

## Dans quel cadre CAP est testé

Les outils ci-dessous ont des rôles différents dans les essais et la fabrication de CAP. **Cette liste ne décrit pas des connecteurs déjà disponibles.**

| Outil | Usage dans le projet |
|---|---|
| [ChatGPT et son assistant dot](https://chatgpt.com/dots/) · OpenAI | Échanges, recherche et suivi d’une mission entre plusieurs conversations. |
| [Codex](https://openai.com/codex/) · OpenAI | Développement, tests et reprise du travail entre le Mac et le Cloud. |
| [Claude](https://claude.ai/) · Anthropic | Étude des exports, notamment après modification d’une question et en présence d’une pièce jointe. |
| [Muse](https://www.meta.com/help/superintelligence/2225571704857152/) · Meta | Recherche complémentaire et comparaison des résultats de plusieurs assistants. Les exports de Meta AI sont à étudier séparément. |
| [Grok Bot](https://docs.grok.com/grok-bot/slack) et [Grok Build](https://docs.grok.com/build/agents-window/integrations/slack) · SpaceXSI | Distinguer le travail de l’agent, l’outil qui le relaie et le message visible dans Slack. Grok Build sert également à la revue technique. |
| [T3 Code](https://t3.codes/) | Soumettre les changements à une seconde lecture avec Grok Build, corriger si nécessaire et rejouer les tests. |
| [Notion](https://www.notion.com/) | Tenir un journal par projet avec les décisions, les preuves et le prochain point de reprise. |
| [Slack](https://slack.com/) | Coordonner les travaux, retrouver une réponse dans son fil et vérifier son attribution. |
| [Hermes Agent](https://hermes-agent.nousresearch.com/) | Étudier la reprise de sessions locales et signaler les éléments laissés de côté lors de la conversion. |
| [LM Studio](https://lmstudio.ai/) | Piste pour les conversations locales et une future aide au classement sur l’appareil. Aucun modèle lancé par la démonstration. |
| [Zotero](https://www.zotero.org/) | Étudier le lien entre une citation, sa notice bibliographique et le document réellement disponible. |
| [GitHub](https://github.com/MichaelPierrot/CAP) | Historique des sources publiques, démonstration et retours d’essai. |

**Où sont les données ?** CAP s’appuie sur SQLite pour les bases locales et FTS5 pour la recherche dans le texte. Tantivy sert à des essais comparatifs. Les documents et les références sont suivis séparément. Connaître le titre d’une pièce ne signifie pas que CAP en possède une copie. Les outils de collaboration ci-dessus ne sont pas requis pour ouvrir les exemples.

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

Après `npm test`, exécuter `node tests/site.mjs` depuis la racine. Le contrôle reconstruit les pages dans un dossier temporaire sous `target`, compare leurs octets et vérifie les liens, les licences des polices et les restrictions de chargement. Les deux exemples multi-agents nécessitent également les dépendances Rust disponibles hors ligne.

- [Essai autonome](demo/construire.mjs) et [version web](demo/web.mjs) utilisent le même [jeu fictif](demo/simulation.js). Le film muet de 37 secondes présente la recherche telle qu’elle apparaissait en 0.3.1.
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
