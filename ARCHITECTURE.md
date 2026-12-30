# De l’échange à la mission

[English](ARCHITECTURE.en.md) · [CAP](README.md) · [Feuille de route](ROADMAP.md)

**Le lecteur 0.3.4** permet de retrouver un passage avec son contexte. Le cœur Rust, la bibliothèque et l’interface ont des rôles distincts. La démonstration web est construite à partir de [textes fictifs](demo/simulation.js). CAP Demo pour Mac embarque une démonstration autonome. Aucune connexion à une IA n’est requise.

**L’objectif multi-agents** est de garder les originaux, les versions, les preuves, les avis contradictoires et la décision humaine pour une même mission. Avant un transfert, il faut distinguer ce qu’un agent sait techniquement faire, ce qui lui a été demandé et ce qu’il a encore le droit de faire. Une réponse relayée deux fois ne constitue pas deux avis indépendants.

## Exemple séparé du lecteur

1. Le [pilote](experiments/recovery/src/pilote150.mjs) consigne l’ordre avant toute tentative. À la reprise, une tentative possible entraîne une consultation.
2. Le [registre](experiments/recovery/src/registre150.mjs) vérifie les droits, réserve l’ordre et revérifie l’état avant de valider le résultat. Un repère est conservé séparément de la copie des résultats.
3. Chaque consultation porte un défi aléatoire neuf. La réponse signée reprend le défi et l’empreinte de la demande. Le pilote vérifie le reçu, le résultat et l’accusé. Sans preuve suffisante, la mission reste bloquée.
4. Le [scénario](experiments/recovery/src/parcours150.mjs) provoque quatre interruptions. Les [contrôles](experiments/recovery/README.md) comparent les deux journaux.

Le banc crée des clés Ed25519 jetables. Une signature lie un message à une clé. L’inscription initiale, l’horloge et la conservation du repère restent des hypothèses de confiance. La fenêtre de 180 secondes tolère 5 secondes d’avance. Une panne électrique, un recul conjoint et la perte du superviseur restent hors du périmètre vérifié.
