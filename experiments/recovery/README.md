# Faut-il renvoyer une mission après une coupure ?

[English](README.en.md) · [Architecture](../../ARCHITECTURE.md) · [CAP](../../README.md)

Une réponse se perd après la validation d’un résultat. En renvoyant l’ordre, on risque de faire deux fois le travail. Ce banc permet de voir ce qui change selon le moment où le programme s’arrête.

### Rejouer en local

À la racine du dépôt, avec Node.js et son module intégré `node:sqlite` (vérifié avec Node.js 26.15.0 sur macOS), lancer une seule commande. Aucun paquet à télécharger, aucun compte ni réseau requis.

```sh
node experiments/recovery/check.mjs
```

Le test crée deux postes fictifs, appelés `mac` et `cloud`, sur la même machine. Il interrompt quatre processus et relit les preuves. Les résultats attendus sont **32 + 29 contrôles réussis**, F et G confirmées, H et I bloquées. Toute assertion en échec entraîne un code de sortie non nul.

| Mission | Coupure provoquée | Décision |
|---|---|---|
| F | Après préparation, avant toute tentative | Envoyer une fois. |
| H | Après réservation distante, avant validation du résultat | Interroger, puis bloquer. |
| G | Après validation distante, avant enregistrement local | Récupérer le résultat sans renvoi. |
| I | Réservation locale faite, dépôt interrompu | Interroger, puis bloquer. |

Dans I, le scénario sait que le dépôt n’a pas eu lieu. Le programme qui redémarre ne dispose que de sa dernière trace durable. Faute de preuve suffisante, il s’arrête. Un blocage évite de répéter un ordre qui pourrait encore aboutir. Pour lire les six échanges, ouvrez le dossier temporaire indiqué au lancement, puis `trial/mac/parcours.json` dans ce dossier.

Le premier message indique le dossier temporaire neuf qui conserve les bases SQLite et les clés jetables de l’essai. Garder ce dossier privé et hors du dépôt. Chaque lancement repart à zéro. N’utiliser ni données personnelles ni clés existantes.

### Portée

Les [tests de refus](temoins/preuves150.mjs) incluent des réponses périmées, un retrait de droit et la restauration d’une copie ancienne. Les [constats](temoins/constats150.mjs) vérifient indépendamment les états et les preuves. L’exercice suppose une destination unique, une supervision active, des horloges fiables et un repère hors de la copie restaurée. Il ne couvre ni une panne électrique ni le recul simultané des deux registres. Le lecteur 0.3.4 fonctionne séparément.

Code expérimental original de CAP, [licence CAP 1.0](../../LICENSE.md). Aucun code tiers de messagerie ni accès à un service distant dans cet exemple.
