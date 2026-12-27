<div align="center">
  <img src="ui/signes/CAP-Seuil.svg" width="72" alt="Signe Seuil">
  <h1>CAP</h1>
  <p><em>L’avenir a une mémoire.</em></p>
  <p><a href="https://michaelpierrot.github.io/CAP/"><strong>Essayer CAP en ligne</strong></a>　·　<a href="https://michaelpierrot.github.io/CAP/#film">Voir la vidéo de 37 secondes</a>　·　<a href="https://michaelpierrot.github.io/CAP/retour.html">Répondre sans compte</a></p>
  <p><a href="https://github.com/MichaelPierrot/CAP/raw/refs/heads/main/demo/Essayer-CAP.html"><strong>Télécharger la démonstration</strong></a>　·　<a href="https://github.com/MichaelPierrot/CAP/issues/new?template=retour.yml"><strong>Donner un retour</strong></a></p>
</div>

CAP est un lecteur local de conversations. Retrouver un passage à partir de quelques mots, comparer deux réponses et revenir à la question d’origine se fait dans le même écran.

## Essayer en deux minutes

[Ouvrir le site de CAP](https://michaelpierrot.github.io/CAP/) puis choisir **Essayer CAP**. La simulation s’ouvre sur les neuf domaines. Elle fonctionne gratuitement, sans inscription et sans document personnel. Un seul bref retour est obligatoire après le premier essai effectif, conformément à la [licence](LICENSE.md). Un échec est aussi utile à signaler qu’une réussite.

**Une mission de deux minutes** — Dans une ancienne discussion sur un dessin en bord de mer, quel matériel était conseillé pour dessiner les reflets ? En cas de difficulté, indiquer simplement où la recherche s’est arrêtée.

[Répondre en privé sans compte](https://michaelpierrot.github.io/CAP/retour.html) par Google Forms ou répondre à l’invitation pour transmission au projet, sans nom ni donnée personnelle. L’autre possibilité est le formulaire public de GitHub. Pas de télémétrie de CAP. [GitHub Pages](https://docs.github.com/fr/pages/getting-started-with-github-pages/what-is-github-pages) enregistre les adresses IP pour la sécurité de son hébergement. Le site ne charge pas de formulaire externe en arrière-plan.

### Variante hors ligne et parcours guidé

1. **Avant de commencer**, lire la [licence CAP 1.0](LICENSE.md). L’essai est gratuit. Un bref retour est obligatoire après le premier essai effectif. La simple lecture du dépôt ou le téléchargement seul n’engage à aucun retour.
2. [Télécharger Essayer-CAP.html](https://github.com/MichaelPierrot/CAP/raw/refs/heads/main/demo/Essayer-CAP.html) et ouvrir le fichier dans un navigateur récent. Aucune installation ni connexion de compte n’est nécessaire pour essayer la démo. Si le navigateur affiche du texte, utiliser le bouton de téléchargement du [fichier sur GitHub](demo/Essayer-CAP.html).
3. Cliquer sur **CAP**, puis sur **Échanges**. Choisir **Mer** et ouvrir **Un phare dans la brume**. Essayer aussi la recherche avec le mot **phare**. Trois conversations apparaissent. La première contient une variante et une pièce de démonstration.
4. [Envoyer un retour](https://github.com/MichaelPierrot/CAP/issues/new?template=retour.yml). **Une phrase suffit**, y compris si tout a fonctionné. Par exemple, « J’ai retrouvé le phare, mais j’ai hésité avant de changer de branche. » Le formulaire GitHub demande une connexion et les réponses sont publiques. Un pseudonyme suffit. Ne communiquer aucune donnée personnelle.

La démonstration intègre **12 conversations entièrement fictives dans 9 domaines**. Elle utilise l’interface de CAP avec un moteur de recherche simplifié en mémoire. Aucun fichier personnel n’est lu et aucun retour n’est envoyé automatiquement. Seuls les liens activés volontairement ouvrent GitHub. Les performances et garanties du moteur Rust ne se déduisent pas de cette simulation.

## Conditions principales

La [licence CAP 1.0](LICENSE.md) autorise les modifications et l’usage professionnel interne gratuit. Toute modification doit être documentée. Toute version diffusée ou proposée à des tiers par réseau doit fournir publiquement son code complet et le journal des changements sous les mêmes conditions. Vente, publicité, monétisation des données, services payants associés et dérivés fermés sont interdits. Les [composants tiers](THIRD_PARTY_NOTICES.md) conservent leurs licences. Le texte complet prévaut.

## Sources de démonstration · 0.3.1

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
| `mac/` | Assemblage macOS, ressources d’icône et [construction pour le Dock](mac/DOCK.md) |
| `tests/` | Scénarios de contrôle, interface et navigation WebKit |

La consultation du Dock est une construction spécifique de la b19. Le script général Mac et les outils de secours restent à la construction 18. Aucun de ces outils ne doit viser un dossier d’exploitation pour les essais.

### Reproduire le site

Les fichiers statiques de [docs](docs/) sont la source du site GitHub Pages. Après les tests de l’interface, lancer `node tests/site.mjs` pour reconstruire une copie temporaire de la simulation web et contrôler sa conformité, les liens locaux, les polices et les restrictions de chargement. Le générateur [demo/web.mjs](demo/web.mjs) adapte le bandeau de la copie autonome, ouvre les échanges et recalcule l’empreinte du script. Le film est un montage muet de vues WebKit sur des données fictives. Son déroulé est aussi disponible en texte.

### Reproduire la page d’essai

Pour la copie autonome inchangée, utiliser l’édition [8d0c765](https://github.com/MichaelPierrot/CAP/tree/8d0c765085cd65c1a75cc8df24f7a656eabdc867), car son assemblage inclut le journal des modifications de cette édition.

Après `npm test`, exécuter `node demo/construire.mjs target/Essayer-CAP.html` dans le même dossier. La destination doit être neuve. Le fichier livré peut être comparé à la page reconstruite avec `cmp demo/Essayer-CAP.html target/Essayer-CAP.html`. Le moteur de simulation est dans [demo/simulation.js](demo/simulation.js).

## Participation

Les améliorations sont bienvenues. Lire les [changements](CHANGELOG.md), les [règles de contribution](CONTRIBUTING.md) et les [précautions de sécurité](SECURITY.md). Les retours d’essai peuvent être envoyés [ici](https://github.com/MichaelPierrot/CAP/issues/new?template=retour.yml).
