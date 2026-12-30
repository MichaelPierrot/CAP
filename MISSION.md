# Une mission à travers plusieurs assistants

[English](MISSION.en.md) · [Accueil](README.md) · [Voir les quatre fiches](https://michaelpierrot.github.io/CAP/reprise.html) · [Sources et essais](experiments/recovery/README.md#cap-151)

**État du développement au 30 décembre 2026** · Lecteur de démonstration **0.3.4** · Dernier essai supervisé terminé **CAP-151**, avec une limite connue · **CAP-152 suspendu**.

## Ce que l’on cherche à conserver

Une équipe prépare un atlas. Un assistant compare deux cartes, un autre vérifie une date, un troisième relève une incohérence. Le premier avis réapparaît dans une autre conversation. Le compter deux fois fausserait la décision. Après une coupure, redemander une opération qui avait déjà abouti pourrait aussi la doubler.

CAP vise à réunir, pour chaque mission, le passage original, son auteur, ses versions, les preuves, les avis divergents et la décision humaine. Le lecteur sert à retrouver les échanges. Les expériences de reprise étudient une autre question. Que peut encore faire l’intervenant qui prend la suite ?

| Question | Ce que montre CAP | Où le vérifier |
|---|---|---|
| D’où vient la réponse ? | Reconnaître la copie d’une contribution et distinguer l’auteur de son relais. | [Exemple préparé](https://michaelpierrot.github.io/CAP/intervenants.html) |
| Que reçoit l’intervenant suivant ? | Comparer ce qui devait être transmis au reçu. Signaler une pièce manquante. | [Fiche de passation](https://michaelpierrot.github.io/CAP/poursuivre.html) |
| Que s’est-il passé pendant la coupure ? | Rapprocher un ordre et son résultat avant d’envisager une nouvelle tentative. | [CAP-150](experiments/recovery/README.md) |
| Qui peut reprendre ? | Départager deux candidats, consulter la destination et conserver les cas incertains. | [CAP-151](ARCHITECTURE.md#cap-151) |

## Pourquoi vérifier les agents

Une transmission n’est utile que si la personne qui reprend peut distinguer l’auteur d’une copie, retrouver la décision en vigueur et constater ses effets. Les contrôles portent sur les pièces de la mission et les droits des intervenants. Les expériences publiques se déroulent entre processus locaux, sur des données fictives, sans accès à un compte d’IA.

## CAP-151 · Ce qui s’est produit

Lors du parcours supervisé entre un Mac et un environnement Cloud, le superviseur s’est arrêté trois fois. Deux candidats se sont présentés à chaque relève. Un seul a pris la suite chaque fois. Dix échanges ont suivi l’inscription, dont trois dépôts. Les quatre dossiers n’ont donc pas tous atteint la destination.

| Mission | Trace observée | Décision |
|---|---|---|
| J · Jasmin | La destination a confirmé l’ordre et son résultat. | Conserver le résultat. |
| K · Kiwi | L’arrêt est survenu après la réservation locale, avant la remise. Le superviseur qui redémarre ne connaît pas le point exact de l’arrêt. | Garder la demande bloquée. |
| L · Lilas | La destination a enregistré le résultat. La réponse s’est perdue avant son inscription locale. | Retrouver la preuve sans renvoyer l’ordre. |
| M · Menthe | L’ordre de la deuxième génération attendait encore. La destination avait reconnu la troisième génération à son arrivée. | Ordre obsolète, aucun effet. Garder la demande bloquée. |

**La limite de Menthe.** Dans un essai local distinct, le retrait puis le retour du même droit sans changement de génération a permis à l’ancien ordre de produire un effet. Le passage de relais ne suffit donc pas à établir la validité d’un droit. Cette limite reste ouverte.

### Ce que comptent les contrôles

- **CAP-150 public** · 32 contrôles de validité et 29 contrôles du parcours. Le superviseur reste actif.
- **CAP-151 public** · 44 contrôles du parcours et de l’affichage, dont 22 de présentation, puis deux contre-épreuves. La seconde utilise une copie volontairement fautive, limitée au dossier temporaire.
- **Bilan de développement** · 461 contrôles consignés sur le banc privé avant restauration et autant après. Ce périmètre recouvre des contrôles antérieurs. Les 44 et les 22 sont déjà inclus. Les commandes publiques ne reproduisent pas la session distante.

## Point d’arrêt

CAP-152 a été amorcé puis interrompu le 30 décembre. La question est de savoir si une autorisation réattribuée peut être distinguée de celle qui avait justifié l’ordre initial. Aucune solution n’a été validée à cette étape. Le lecteur 0.3.4 ne pilote pas de services tiers, et l’autonomie entre appareils reste à démontrer.

[Qui a fait quoi](ECOSYSTEM.md) · [Feuille de route](ROADMAP.md) · [Historique](CHANGELOG.md)
