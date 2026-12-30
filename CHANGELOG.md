# Journal des modifications

[English](CHANGELOG.en.md)

## 2026-12-31 · CAP-151 · Reprise après l’arrêt du superviseur

[cap-151-local](https://github.com/MichaelPierrot/CAP/tree/cap-151-local) · Révision de départ 11f3360. MichaelPierrot, avec assistance de Codex. [Répartition des contributions](ECOSYSTEM.md). État des travaux arrêté au 30 décembre 2026.

- Publication du sous-ensemble local de CAP-151, de ses six sources et d’un lanceur pour les 44 contrôles et les deux contre-épreuves. L’expérience CAP-150 reste reproductible séparément.
- Ajout des quatre fiches de mission en français et en anglais, produites par le composant d’affichage de CAP-151. Le bilan décrit la différence entre le résultat constaté et le droit actuel d’agir.
- Mise à jour des guides, du site, des modèles de retour et de la feuille de route. La limite observée lors de la réattribution d’un droit reste ouverte. CAP-152 a été interrompu. Aucune modification du lecteur 0.3.4, du paquet Mac, des formats de données ou de la licence.

## 2026-12-30 · CAP-150A · Expérience de reprise des missions

Révision de départ 88366f1. MichaelPierrot, avec assistance de Codex.

- Ajout d’une expérience autonome hors ligne et de 61 contrôles sur quatre interruptions. L’essai supervisé entre un Mac et le Cloud est décrit séparément.
- Révision des deux guides, du site et du film français de recherche. Ajout d’une feuille de route, d’une présentation de l’architecture et d’un guide des outils et agents.
- Démo 0.3.4, paquet Mac et format des données inchangés. Aucun compte à connecter ni migration à effectuer.

## 2026-12-29 · CAP 0.3.4 · Édition bilingue

**Origine** — 174efff. **Responsable** — MichaelPierrot, avec assistance de Codex.

- Accueil, lecteur de démonstration web et hors ligne, échanges fictifs, aperçus multi-agents, essai mobile, films, documentation et retours en anglais. Le français reste accessible. Les deux langues utilisent les mêmes exemples et contrôles de confidentialité.
- Ajout du dictionnaire et du générateur de démonstration en anglais. Vérifications de reconstruction, des liens, des empreintes de script et des parcours WebKit. Texte français de la licence et formats de données inchangés.
- Dans le lecteur et sur mobile, le bouton FR ou EN et la touche L changent les commandes et la phrase sous CAP. La recherche « marea » montre les textes d’origine suivis de leurs traductions, conservés dans le même ordre.

## 2026-12-29 · CAP 0.3.4 · Film des deux modes

**Origine** — fd4a43a. **Responsable** — MichaelPierrot, avec assistance de Codex.

- Un film muet de 18 secondes montre comment passer en mode sombre et revenir au mode clair sans perdre le passage. Le premier film de 37 secondes reste disponible.

## 2026-12-29 · CAP 0.3.4 · Démonstration multi-agents en développement

**Origine** — Édition publique 0.3.1, révision 4775e37. **Responsable** — MichaelPierrot, avec assistance de Codex et revue de code avec Grok Build dans T3 Code.

- Lecture et suivi sur Mac. Choix manuel du mode sombre, fiches et révisions locales, points de reprise, décisions attachées à une version, sauvegarde et restauration séparées, actualisation du bilan des échanges. Dossiers de démonstration distincts.
- Expériences sur données fictives. Contributions et intervenants, import manuel, transmission sélective, gestion des branches de conversation, contrôle de format Claude et reprise après interruption. Aperçu mobile et banc QR limité à la boucle locale.
- Site et documentation. Démonstration actualisée, trois nouveaux aperçus, présentation de l’objectif multi-agents et des outils utilisés. Le film initial et les voies de retour sont conservés.
- Contrôles sur Mac. Suites Rust, Python et TypeScript, essais mobiles, navigation WebKit, comparaison des pages reconstruites et vérification des contenus publiables. Aucun export de compte, connecteur actif ou binaire natif livré. Licence CAP 1.0 inchangée.

## 2026-12-27 · CAP 0.3.1 · Ouverture du site

**Origine** — Essai web 1, b80db32. **Responsable** — MichaelPierrot, avec assistance de Codex.

- Reprise du lettrage Palier et de la phrase « L’avenir a une *mémoire.* » sur fond blanc pour l’accueil et la vidéo. Le signe Seuil accompagne Palier sur la page de retour. L’illustration tirée d’un échange fictif quitte la présentation.
- Capture de l’ouverture dans le bandeau du dépôt. Actualisation des exemples du guide de démarrage et du modèle de retour GitHub. Ajout de tests de conformité. Comparaison WebKit de l’ouverture sur sept formats. Le contenu de l’essai, les liens d’invitation, le formulaire, le lecteur et la licence restent inchangés.

## 2026-12-27 · CAP 0.3.1 · Essai web 1

**Origine** — Édition publique 8d0c765. **Responsable** — MichaelPierrot, avec assistance de Codex.

- Ajout des pages de présentation et de retour, de la démonstration web, de l’illustration du phare et d’un film sous-titré de 37 secondes. Accès direct aux neuf domaines. Les douze conversations sont fictives.
- Ajout des possibilités de retour sans compte par formulaire externe ou par réponse privée à une invitation. Aucun envoi automatique. Le formulaire GitHub reste public et la licence CAP 1.0 reste inchangée.
- Ajout du générateur web, du contrôle du site et de la documentation. Contrôles de l’interface, de la reproduction et de la navigation WebKit sur cinq largeurs. Aucun changement de la démonstration téléchargeable, du cœur ou de l’interface native.

## 2026-12-27 · CAP 0.3.1 · Copie de démonstration 1

**Origine** — CAP 0.3.1 b19. **Responsable de la préparation** — MichaelPierrot, avec assistance de Codex.

- **Cœur, interface, outils et scénarios.** Remplacement de la cible d’exploitation et de ses identifiants par une mission fictive de démonstration. Les vérifications SQL, les commandes et les tests utilisent cette cible commune. Cet instantané ne doit pas servir à piloter une installation existante.
- **Documentation.** Nouvelle présentation du dépôt et consignes de secours génériques. Les instructions propres à l’installation d’origine et son historique Git restent hors de la copie.
- **Distribution.** Ajout de la licence CAP 1.0, des crédits, des consignes de contribution et des contrôles de confidentialité. Aucun changement de licence sur les composants tiers.
- **Validation.** Les scénarios de démonstration et la compilation de l’interface restent séparés de tout corpus réel. Aucun binaire natif n’est distribué.
- **Essai public.** Ajout d’une page HTML autonome, de douze conversations fictives et d’un formulaire de retour. La simulation remplace la connexion au moteur natif. Aucun fichier privé n’est nécessaire.

## Format des prochaines entrées

Indiquer la date, la version de départ, la référence modifiée, le nom ou pseudonyme responsable, les composants touchés, ce qui a changé, l’effet observable et les contrôles exécutés.
