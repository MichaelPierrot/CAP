# CAP · Feuille de route

[English](ROADMAP.en.md) · [Accueil](README.md) · [Architecture](ARCHITECTURE.md) · [Outils](ECOSYSTEM.md)

30 décembre 2026 · La démo reste en **0.3.4**. Les numéros CAP identifient les étapes du projet. Ils ne correspondent pas aux versions à installer.

## Ce que vous pouvez essayer

- **Disponible.** [Lecteur web](https://michaelpierrot.github.io/CAP/) et CAP Demo pour Mac. Cherchez « marea », passez en anglais et vérifiez que les messages restent dans leur langue initiale. Les traductions visibles font partie des exemples.
- **Expérimental.** [Reprise hors ligne](experiments/recovery/README.md). Suivez un ordre dont le résultat est enregistré juste avant une coupure. Vérifiez pourquoi il serait dangereux de le renvoyer.

## Ce que les essais sur données fictives ont établi

| Étapes | Résultats et limites |
|---|---|
| CAP-135 | Démonstration bilingue sur Mac. Les exemples multi-agents sur le site présentent des résultats préparés. |
| CAP-136 à 140 | Étude des branches, des copies et des contributions. Une copie relayée ne suffit pas à identifier son auteur. Vérification des accès et examen des cas ambigus. |
| CAP-141 à 144 | Contrôle de la provenance et du droit actuel. Une restauration ancienne ne doit pas annuler un retrait conservé séparément. |
| CAP-145 à 147 | Une destination distincte garde la trace des remises. Essais de restauration à part et d’ordres concurrents sur un même Mac. |
| CAP-148 | Deux producteurs, Mac et Cloud, avec une seule destination sur le Mac. Les échanges ont été relayés. |
| CAP-149 | Transport privé initié par le Mac. Une intervention technique avant un envoi est restée nécessaire. |
| CAP-150 | Six échanges supervisés sans intervention intermédiaire. Quatre interruptions, deux résultats confirmés et deux blocages. Le superviseur est resté actif. |

Seul le scénario local de reprise est fourni ici avec ses 61 contrôles. Les résultats des autres essais sont des observations de développement. Le compte commun ne prouve pas l’identité de deux personnes indépendantes.

## Suite

**En développement.** Relier les contributions à leurs sources autorisées et présenter les versions et désaccords dans le lecteur.

**Prévu.** Tester la perte du superviseur, préserver les missions incertaines et empêcher une reprise concurrente. Explorer ensuite un tableau des missions, la consultation privée dans Safari et la comparaison de documents côte à côte.

**À étudier.** Application iOS native, assistance locale au classement et reprise entre appareils avec des droits indépendants. L’aperçu mobile utilise des exemples. Le fonctionnement autonome Mac éteint reste à démontrer.
