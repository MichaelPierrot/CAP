# De l’échange à la mission

[English](ARCHITECTURE.en.md) · [CAP](README.md) · [Feuille de route](ROADMAP.md)

**Le lecteur 0.3.4** permet de retrouver un passage avec son contexte. Le cœur Rust, la bibliothèque et l’interface ont des rôles distincts. La démonstration web est construite à partir de [textes fictifs](demo/simulation.js). CAP Demo pour Mac embarque une démonstration autonome. Aucune connexion à une IA n’est requise.

**L’objectif multi-agents** est de garder les originaux, les versions, les preuves, les avis contradictoires et la décision humaine pour une même mission. Avant un transfert, il faut distinguer ce qu’un agent sait techniquement faire, ce qui lui a été demandé et ce qu’il a encore le droit de faire. Une réponse relayée deux fois ne constitue pas deux avis indépendants.

## Exemple séparé du lecteur

1. Le [pilote](experiments/recovery/src/pilote150.mjs) consigne l’ordre avant toute tentative. À la reprise, une tentative possible entraîne une consultation.
2. Le [registre](experiments/recovery/src/registre150.mjs) vérifie les droits, réserve l’ordre et revérifie l’état avant de valider le résultat. Un repère est conservé séparément de la copie des résultats.
3. Chaque consultation porte un défi aléatoire neuf. La réponse signée reprend le défi et l’empreinte de la demande. Le pilote vérifie le reçu, le résultat et l’accusé. Sans preuve suffisante, la mission reste bloquée.
4. Le [scénario](experiments/recovery/src/parcours150.mjs) provoque quatre interruptions. Les [contrôles](experiments/recovery/README.md) comparent les deux journaux.

Le banc crée des clés Ed25519 jetables. Une signature lie un message à une clé. L’inscription initiale, l’horloge et la conservation du repère restent des hypothèses de confiance. La fenêtre de 180 secondes tolère 5 secondes d’avance. Le premier banc, CAP-150, suppose le superviseur actif. La perte physique de la machine et le recul simultané des deux états restent hors du périmètre des deux expériences.

## CAP-151

Le superviseur coordonne la suite des opérations. La destination est le programme qui enregistre le résultat. Lorsqu’une interruption sépare les deux, leurs journaux peuvent décrire des moments différents de la même mission.

1. Le [superviseur](experiments/recovery/src/superviseur151.mjs) conserve la décision de départ et les états incertains dans SQLite. Après un arrêt, deux candidats constatent la même génération du registre. Un seul peut inscrire sa prise en charge.
2. La [destination](experiments/recovery/src/destination151.mjs) reconnaît le nouveau responsable. Dans ce banc, elle vérifie le titulaire et sa génération au moment d’inscrire l’effet. Un message reçu auparavant peut encore attendre dans la file.
3. Le superviseur rapproche les résultats du bon ordre. Une réponse perdue après l’exécution de Lilas est récupérable. Pour Kiwi, l’absence d’un résultat ne suffit pas à autoriser une seconde tentative.
4. Le [composant bilingue](experiments/recovery/src/affichage151.mjs) reçoit séparément le constat, l’action permise et le texte original. Les [fiches de mission](https://michaelpierrot.github.io/CAP/reprise.html) illustrent ce contrat sur des données préparées.

### Limite observée

Menthe a été confiée à la deuxième génération. Lorsque la destination avait reconnu la troisième, l’ancien ordre était obsolète. Dans un essai distinct, le droit a été retiré puis redonné à l’identique sans changement de génération. L’ancien ordre a alors produit un effet. Compter les effets ne suffit donc pas à établir que la décision encore valable en était l’origine. L’essai [CAP-152](ROADMAP.md) s’est interrompu avant validation d’une réponse à ce problème.
