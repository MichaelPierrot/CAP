# Faut-il renvoyer une mission après une coupure ?

[English](README.en.md) · [Architecture](../../ARCHITECTURE.md) · [CAP](../../README.md)

Une réponse se perd après la validation d’un résultat. En renvoyant l’ordre, on risque de faire deux fois le travail. Ce banc permet de voir ce qui change selon le moment où le programme s’arrête.

## CAP-150 · Interruption du pilote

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

## CAP-151

**Que se passe-t-il si le superviseur s’arrête lui aussi ?** Depuis la racine du dépôt, sur macOS ou Linux avec Python 3, ses assertions actives, et Node.js avec `node:sqlite` dans le PATH, lancer ce deuxième exemple.

```sh
python3 -B experiments/recovery/check151.py
```

Le [lanceur](check151.py) isole deux postes fictifs sur le même ordinateur. Il crée ses propres bases SQLite et clés jetables dans un dossier temporaire supprimé à la fin. Il interrompt uniquement ses propres processus enfants. Aucun compte, réseau, export ou paquet supplémentaire. Le parcours provoque trois arrêts et trois courses entre deux candidats. Les résultats attendus sont `TOTAL SUPERVISION 44`, puis `TOTAL CONTRE-ÉPREUVE 2`. Jasmin et Lilas sont confirmées. Kiwi et Menthe restent bloquées.

| Pièce | Rôle |
|---|---|
| [Superviseur](src/superviseur151.mjs) et [destination](src/destination151.mjs) | Enregistrer la relève, relire les preuves et rattacher chaque effet à son ordre. Les deux utilisent le [registre commun](src/registre150.mjs). |
| [Parcours](temoins/parcours151.py) et [constats](temoins/constats151.mjs) | Comparer les journaux, les titulaires et les effets. Les 44 contrôles comprennent 22 vérifications de l’[affichage bilingue](src/affichage151.mjs). |
| [Contre-épreuves](temoins/contre151.py) | Comparer la version intacte et une variante volontairement fautive créée à part dans le répertoire temporaire. |

**Limite.** La comparaison ne couvre pas à elle seule une réattribution à l’identique sans changement de génération. Le [compte rendu](../../MISSION.md) décrit cette observation distincte, les essais supervisés et le point d’arrêt de CAP-152. Ce banc demeure expérimental et séparé du lecteur 0.3.4.
