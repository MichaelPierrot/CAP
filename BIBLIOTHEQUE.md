# CAP 0.3.4 · Bibliothèque locale

[English](BIBLIOTHEQUE.en.md)

## Échanges · Consultation isolée

La construction d’essai Mac s’obtient avec `CAP_ECHANGES=1` et le script `mac/build.sh`. Le lanceur vérifie le paquet et sa signature locale. Le programme exige ensuite `--echanges CHEMIN_ABSOLU SHA256_BASE` ou `--echanges CHEMIN_ABSOLU SHA256_BASE:SHA256_ANNEXES` pour ouvrir les pièces admises. Le contrôle du fichier local et l’ouverture de la transaction précèdent la lecture. Le paquet spécial refuse une ouverture ordinaire. Le mode de consultation ne fournit ni ordre de mission, ni préférences persistantes, ni chemin fourni par la page. Aucun accès réseau ou compte distant.

Le programme séparé `cap-echanges` prend un lot JSON préparé en privé et validé par l’opérateur. Il n’explore pas les répertoires. Les sources, la sélection, la validation des droits et le rapprochement des pièces restent externes à la fenêtre. Une donnée importée reste du texte, y compris si elle ressemble à une commande. Aucun document technique ou privé réel dans les tests.

```sh
cargo build --offline --locked --release -p cap-bibliotheque --no-default-features --features sqlite-integree --bin cap-echanges
outil=target/release/cap-echanges
"$outil" "$BASE" admettre "$LOT" "$SHA_LOT"
"$outil" "$SUIVANTE" prolonger "$BASE" "$SHA_BASE" "$AJOUT" "$SHA_AJOUT"
"$outil" "$BASE" "$SHA_BASE" echanges domaines
"$outil" "$BASE" "$SHA_BASE" echanges liste '' 'phare digue' 0
"$outil" "$BASE" "$SHA_BASE" echanges lire "$FIL" "$NOEUD" 'phare digue'
```

Les dossiers parents sont privés, locaux et de confiance. Les bases utilisent des chemins absolus, fermés à toute autre écriture. Vérifier séparément les empreintes des fichiers. La création initiale accepte 1 à 30 fils. Chaque prolongement accepte 1 à 750 fils dans la limite de 32 Mio par lot, 10 000 fils et 512 Mio par base. Ne jamais réunir des lots de périmètres différents. Le classement et les exclusions sont contrôlés par le préparateur externe avant tout appel.

Une génération est créée sur une nouvelle copie du fichier précédent, après vérification de son empreinte et de l’absence de fichiers SQLite annexes. Une transaction ajoute les fils, messages et entrées FTS. Les contrôles SQLite et la synchronisation du fichier précèdent sa mise à disposition sans écrasement. Une réponse `true` indique une nouvelle génération. Pour un lot déjà admis à l’identique, la réponse `false` laisse en place la base de départ et ne crée aucun fichier. Les conflits et recouvrements partiels sont refusés. Contrôler le nouveau fichier, comparer sa filiation et ses textes puis calculer son empreinte avant de l’utiliser comme point de départ. Après une interruption, contrôler le résultat sur disque avant de décider d’une reprise. La résistance à une perte complète du stockage ou à une panne d’alimentation n’est pas établie.

La consultation de la fenêtre exige l’empreinte au démarrage et garde la transaction en lecture seule ouverte. Le canal technique `"$outil" "$BASE" "$SHA_BASE" serie` lit sur l’entrée standard un tableau JSON de chaînes par ligne, limité à 8 192 octets avec sa fin de ligne. Il comprend les mêmes commandes de consultation que la fenêtre, par exemple `["echanges","domaines"]`. Les réponses doivent rester en privé.

Le test `bibliotheque/tests/echanges.rs` donne un exemple fictif complet. L’identifiant du fil source est un UUID canonique, les noms de nœuds sont propres à ce fil. Les tableaux de parties préservent les textes. Les relations restent présentes pour les nœuds sans texte visible. Chaque fil doit avoir une racine et un pointeur courant. Les identifiants internes sont des UUID v4. Un second passage du même lot sur cette base laisse les identifiants en place. Une reconstruction neuve en crée d’autres. En cas d’interruption ou de discordance, conserver la copie et utiliser un autre chemin neuf après contrôle. Une empreinte stockée localement ne garantit ni la provenance ni la fraîcheur. Aucune fusion ou migration sur la base de service.

La recherche groupe les mots entiers du titre et des messages par fil. Tous les mots sont requis. Les correspondances dans un même titre ou message précèdent celles réparties à travers plusieurs messages, variantes comprises. Les premières sont ordonnées par rang puis date, les autres par date. Le répertoire suit la date de modification décroissante. Dix fils par page et huit messages par vue. Les passages d’un résultat correspondent aux messages trouvés et le premier mot correspondant est repéré dans chacun. La requête est limitée à 256 octets. La recherche inclut les noms et textes de documents admis dans cette copie. La fenêtre conserve sa mention générique « Pièces référencées uniquement ». Elle ne donne aucun accès direct aux fichiers binaires. Les liens de provenance sont copiables sans ouverture automatique. Dernier domaine en tête pendant la séance.

Les opérations de révision et de comparaison des moteurs sont des expériences locales. `chrono` utilise une copie temporaire. L’exemple `comparaison` garde son jeu synthétique par défaut. L’argument supplémentaire `lot` lit sur l’entrée standard un couple JSON réunissant les documents et les ensembles d’identifiants attendus, sans les restituer. Les données réelles et les preuves de sélection restent hors du dépôt.

## Ajouter des documents à une copie

```sh
"$outil" "$SUIVANTE" documenter "$BASE" "$SHA_BASE" "$DOCUMENTS" "$SHA_DOCUMENTS"
```

Le lot est un tableau JSON de 1 à 2 000 ajouts, limité à 32 Mio. Chaque ajout désigne un seul message utilisateur admissible par les UUID internes `fil` et `noeud`. Le champ `parent` est le SHA-256 des octets UTF-8 exacts de la colonne `donnees` avant ajout. Le tableau `documents` contient 1 à 256 entrées, dans l’ordre strict des positions de la liste des pièces du message, en commençant à zéro. Chaque entrée donne `position`, `nom`, `copie`, `mode` et `texte`. Une seule admission documentaire par message. Pour reprendre une extraction, repartir de la génération sans documents avec un lot complet et une nouvelle destination.

Le mode `reference` exige une copie nulle et un texte vide. Le mode `copie` exige le SHA-256 du fichier en hexadécimal minuscule et un texte vide. Les modes `texte`, `pdf`, `ocr` et `mixte` exigent une empreinte et un texte non vide limité à 1 Mio. Le nœud sérialisé est limité à 4 Mio. Le préparateur local contrôle la référence externe, les octets, la visibilité, les droits et la concordance avec le message d’origine. Conserver les fichiers dans un emplacement privé distinct. Une correspondance de nom et de taille reste insuffisante pour authentifier une pièce.

Les parties originales et les textes dérivés restent séparés en base. Les extraits, l’index et la lecture utilisent le même assemblage par sauts de ligne. Les marqueurs Unicode à usage privé deviennent des séparateurs dans la recherche, y compris lors de la reprise des anciens index sur copie. Le texte source reste intact. Le banc de révision refuse les messages documentés. Les tests fictifs illustrent les conflits de filiation, le rattachement à une variante, les positions UTF-16, le rejeu et les refus sans publication.

## Consultation des annexes

Un instantané clos se compose d’une base, du manifeste de même nom avec extension `.annexes` et du dossier voisin `objets`. Les deux empreintes attendues sont fournies par le lanceur privé. La chaîne de confiance repose sur le préparateur, le lanceur et un répertoire privé sans écriture concurrente. Ni une empreinte isolée ni un libellé ne prouvent la provenance d’un fichier. Les anciennes bases restent lisibles avec une empreinte seule, sans accès aux annexes.

Le manifeste JSON de version 1 associe `base` (SHA-256 de la base) et `acces` (au plus 10 000 entrées et 4 Mio pour le manifeste). Chaque entrée fournit `fil` et `noeud` internes, `position` à partir de zéro, `genre`, `copie` et `pages`. Utiliser la commande de consultation `echanges ouvrir FIL NOEUD POSITION PAGE`, avec zéro pour la première page ou un document sans pages. Les objets portent leur empreinte SHA-256 minuscule comme seul nom. Aucun chemin n’est reçu de la fenêtre. Chaque ouverture relit et vérifie les octets demandés, limités à 16 Mio par objet.

- Les formats `jpeg`, `png`, `webp` et `texte` utilisent la copie admise à la position du document. Le texte UTF-8 est affiché littéralement.
- Pour `pdf`, vérifier le fichier original et l’image PNG de la page demandée. Le préparateur produit une à 500 pages fixes, dans l’ordre. Le lecteur ne reçoit ni les actions ni les liens interactifs du PDF.
- Pour `audio`, le préparateur doit contrôler l’identifiant du fichier, sa taille, son empreinte, sa durée, le message et la transcription dans la source. Seuls les messages utilisateur multimodaux avec un seul son et une seule transcription non vide sont admis. La base ne contient pas les octets du son. Le manifeste scellé garantit l’association préparée, que le lecteur ne peut pas reconstruire seul. Le seul format admis est WAV PCM mono 16 bits à 24 kHz avec en-tête de 44 octets. L’ouverture reste silencieuse, la fermeture arrête l’écoute.

L’interface garde un seul panneau et révoque l’adresse temporaire à sa fermeture. La recherche ne dépend pas du chargement des pièces. Les documents et les sons non admis restent hors de ce mécanisme.

## Vérifier une conservation autonome des échanges

```sh
"$outil" "$BIBLIOTHEQUE" "$SHA_PROVENANCE" verifier
```

Utiliser le chemin absolu du dossier privé restauré `Bibliotheque` et le SHA-256 attendu de `provenance.json`, issu du relevé de préparation conservé séparément. Le programme ouvre uniquement les copies fermées. Il ne consulte aucun lien et ne lance aucune fenêtre. Conserver les dossiers parents privés et sans autre écrivain pendant toute l’opération.

Le manifeste de version 1 relie `courant` et `archives` aux empreintes des fichiers `.sqlite` et `.annexes`, aux liens de chaque fil et à l’empreinte de `origines.json`. Le contrôle vérifie les deux bases SQLite, leurs clés étrangères, les identifiants locaux distincts, les liens d’origine, les positions de pièces déclarées et la correspondance avec les accès admis. Il relit les objets et les pages. Le répertoire `objets` doit correspondre à l’inventaire attendu, à l’exception du fichier ordinaire `.DS_Store`. En sortie, les compteurs JSON distinguent les références, les accès, les pages par occurrence et les objets distincts.

Restaurer dans un nouveau dossier sur un volume privé chiffré. Contrôler au préalable l’archive et le lanceur avec des empreintes de confiance. Sur Mac Apple Silicon, le lanceur de restauration vérifie les fichiers, le paquet applicatif et la bibliothèque. Le paquet applicatif est extrait dans un répertoire temporaire privé à chaque ouverture. Les données restent dans le dossier restauré. En cas d’écart, conserver le diagnostic et reprendre la lecture sur la copie précédente. Aucun changement de la base de service.

La réussite établit la cohérence de la copie avec les références fournies. La complétude du compte, les droits distants, l’authenticité des sources et la disponibilité d’une sauvegarde indépendante se contrôlent séparément. Les données locales ne sont pas chiffrées par CAP.

## Catalogue de fiches

Le catalogue est distinct du dossier opérationnel. Dans la fenêtre principale du paquet, le sommaire réunit les missions et les notices de la bibliothèque privée `Cap-Demo-Bibliotheque` du répertoire local des données de l’utilisateur. Le lecteur de sauvegardes `--lecture` ignore cette bibliothèque. Pour un essai sans pilote, lancer le binaire avec les deux seuls arguments `--bibliotheque /chemin/absolu/vers/Fiches`. Cette fenêtre ne mémorise rien, ne restaure rien et ne peut transmettre aucun ordre. Le refus à l’ouverture exige de vérifier la base et ses repères.

## Parcours

Le sommaire se lit de haut en bas, puis de gauche à droite. En fenêtre étroite, il passe à une colonne. La dernière fiche consultée apparaît une seule fois, en tête et en italique. Dans l’essai isolé, ce repère disparaît à la fermeture. Le menu **Bibliothèque** indique l’heure du contrôle local et les limites de couverture.

Le lanceur privé peut fournir des libellés de lecture. Le quatrième argument de `essai.py` est alors le SHA-256 du fichier privé `libelles.json`, à côté du répertoire des fiches. Chaque entrée du tableau JSON réunit l’identifiant, le titre original et le libellé. Seul le mode `--bibliotheque` utilise ces correspondances. Elles restent hors du paquet et passent à la fenêtre dans son environnement de processus. Si le titre source change, la fiche affiche ce nouveau titre. La recherche dans la liste accepte les deux noms et la lecture vérifie toujours le titre source.

Ouvrir CAP, puis le sommaire. Les titres sont filtrés à la saisie. Le texte intégral accepte plusieurs mots qui doivent tous être présents. La recherche traite les opérateurs comme des mots ordinaires et assimile œ à oe et æ à ae. Le contrôle porte sur les dernières admissions locales, à l’ouverture, au retour au premier plan et avec **Actualiser**. Une consultation ouverte peut rester visible jusqu’au prochain contrôle. Une modification hors connexion reste inconnue jusqu’à livraison.

La liste initiale est limitée à 1 000 notices, les résultats du texte intégral aux 20 premiers, en plus des correspondances locales de la liste. Une recherche peut viser une fiche absente de la première page. La limite de la requête est de 96 octets UTF-8. La mention **Couverture non vérifiée** rappelle que le lecteur ne dispose d’aucun inventaire indépendant des espaces distants.

## Administration sur des copies

Le programme de réception se construit séparément. Exemple pour un dossier neuf dont le parent est privé, local, fiable et hors synchronisation.

```sh
cargo build --release --offline --locked -p cap-bibliotheque --no-default-features --features sqlite-integree --bin cap-catalogue
outil=target/release/cap-catalogue
"$outil" "$DOSSIER" init
"$outil" "$DOSSIER" admettre "$LOT"
"$outil" "$DOSSIER" verifier "$INVENTAIRE"
"$outil" "$DOSSIER" liste
"$outil" "$DOSSIER" chercher 'océan courant'
"$outil" "$DOSSIER" fiche "$UUID"
```

Le producteur déclare l’UUID v4, conserve le lien avec sa source et vérifie les droits de transmission. L’opérateur contrôle la provenance et les restrictions avant l’admission explicite d’une copie. Le lecteur n’accède à aucun compte. Ni la découverte par `ignore` ni un signal de `notify` ne valent autorisation. Aucune surveillance permanente ne tourne avec la fenêtre. Un lot JSON UTF-8 et un inventaire distinct font chacun au plus 1 000 000 octets. L’exemple décrit une première admission.

```json
{"format":1,"fiches":[{"id":"11111111-2222-4333-8444-555555555555","revision":1,"titre":"Phare","texte":"Courant marin"}],"retraits":[]}
```

```json
{"format":1,"attendus":[{"id":"11111111-2222-4333-8444-555555555555","revision":1}]}
```

Pour la révision suivante, conserver le même UUID, avancer de un et inclure dans la fiche le champ `parent` contenant l’empreinte de la version commune vérifiée, obtenue par `fiche`. Ne pas substituer l’empreinte locale actuelle à un parent inconnu. Conserver les propositions divergentes dans leur dépôt d’origine. Un numéro identique avec un autre contenu ou un parent discordant laisse la version admise en place. Titre de 1 à 240 octets sans caractère de contrôle, texte de 65 536 octets au maximum. Un lot structurellement invalide est refusé en entier, retraits compris. Transmettre les retraits urgents séparément, avec `fiches` vide et les UUID concernés dans `retraits`. Le retrait est durable, y compris face à une nouvelle révision. Aucune réadmission automatique.

Une transaction enregistre les modifications admissibles du lot, les retraits, l’index FTS5 et un reçu contenant l’empreinte du lot, la génération et les compteurs. Conserver le bilan JSON. Le code de sortie 2 indique des conflits, exclusions, anciennes versions ou écarts d’inventaire. Les autres changements admissibles peuvent déjà être acquis. Le code 1 exige vérification de l’état. Le contrôle d’inventaire compare l’ensemble des UUID et révisions du périmètre local. Il ne prouve ni l’origine des données, ni la complétude du producteur, ni l’identité du texte.

## Interruption et récupération

Le répertoire frère suffixé `.reperes` accompagne la base active et reste indépendant des copies de celle-ci. Chaque génération lie le repère précédent à l’empreinte des octets du lot. Si une publication est interrompue entre le repère et la transaction, comparer les sources et réappliquer uniquement le lot strictement identique. Un rejeu déjà validé ne change pas la génération. Si le contrôle échoue, garder les fichiers et vérifier les restrictions avec le producteur. Ne jamais effacer les repères ni les reconstituer à partir de la base. Si une première initialisation vide a été interrompue, conserver le diagnostic et reprendre dans un autre dossier neuf.

Après perte de l’appareil, la restauration conjointe de la base et d’un ancien répertoire de repères ne permet pas de détecter un retour en arrière. Exiger une vérification indépendante des retraits avant toute consultation. Ce lot suppose un compte local fiable et des chemins privés. Les données locales restent lisibles par ce compte. Le retrait des résultats ne garantit pas la disparition de toutes les copies physiques. Les kits de secours du dossier de démonstration ne couvrent pas la bibliothèque.

## Vérification comparative

`cargo build --release --offline --locked -p cap-bibliotheque --example comparaison` produit le banc. Lancer `target/release/examples/comparaison sqlite` puis la même commande avec `tantivy` dans deux processus distincts. Inverser le premier moteur à chaque paire. Sur macOS, placer `/usr/bin/time -l` devant chaque invocation pour relever le pic résident du processus. Les temps de réponse de ce banc en mémoire diffèrent de ceux du chemin complet sur disque. Le paquet de consultation ne lie pas Tantivy.
