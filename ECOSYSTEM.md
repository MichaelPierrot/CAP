# Qui contribue à CAP ?

[English](ECOSYSTEM.en.md) · [CAP](README.md)

Les outils ci-dessous ont des rôles différents dans les essais et la fabrication de CAP. **Cette liste ne décrit pas des connecteurs déjà disponibles.**

| Outil | Usage dans le projet |
|---|---|
| [ChatGPT et son assistant dot](https://chatgpt.com/dots/) · OpenAI | Échanges, recherche et suivi d’une mission entre plusieurs conversations. |
| [Codex](https://openai.com/codex/) · OpenAI | Développement, tests et reprise du travail entre le Mac et le Cloud. |
| [Claude](https://claude.ai/) · Anthropic | Confronter les interprétations et étudier les réponses et pièces jointes après modification d’une question dans un export. |
| [Google Antigravity](https://antigravity.google/) · Google | Étudier la reprise d’une mission par un agent dans un environnement de développement distant. |
| [Gemini](https://gemini.google.com/) · Google | Comparer l’interprétation d’une consigne par un modèle avec les propositions d’autres assistants. |
| [Muse](https://www.meta.com/help/superintelligence/2225571704857152/) · Meta | Recherche complémentaire et comparaison des résultats de plusieurs assistants. Les exports de Meta AI sont à étudier séparément. |
| [Grok](https://grok.com/), [Grok Bot](https://docs.grok.com/grok-bot/slack) et [Grok Build](https://docs.grok.com/build/agents-window/integrations/slack) | Distinguer le travail de l’agent, l’outil qui le relaie et le message visible dans Slack. Grok Build sert également à la revue technique. |
| [T3 Code](https://t3.codes/) | Soumettre les changements à une seconde lecture avec Grok Build, corriger si nécessaire et rejouer les tests. |
| [Notion](https://www.notion.com/) | Tenir un journal par projet avec les décisions, les preuves et le prochain point de reprise. |
| [Slack](https://slack.com/) | Coordonner les travaux, retrouver une réponse dans son fil et vérifier son attribution. |
| [Hermes Agent](https://hermes-agent.nousresearch.com/) | Étudier la reprise de sessions locales et signaler les éléments laissés de côté lors de la conversion. |
| [LM Studio](https://lmstudio.ai/) | Piste pour les conversations locales et une future aide au classement sur l’appareil. Aucun modèle lancé par la démonstration. |
| [Zotero](https://www.zotero.org/) | Étudier le lien entre une citation, sa notice bibliographique et le document réellement disponible. |
| [GitHub](https://github.com/MichaelPierrot/CAP) | Historique des sources publiques, démonstration et retours d’essai. |

**Où sont les données ?** CAP s’appuie sur SQLite pour les bases locales et FTS5 pour la recherche dans le texte. Tantivy sert à des essais comparatifs. Les documents et les références sont suivis séparément. Connaître le titre d’une pièce ne signifie pas que CAP en possède une copie. Les outils de collaboration ci-dessus ne sont pas requis pour ouvrir les exemples.


## Comment ces outils se complètent

Une décision est consignée dans Notion. La discussion passe par Slack. Une notice Zotero identifie une source. Le but est de remonter, avec autorisation, de la décision au passage d’origine, en distinguant la référence du document. Si deux assistants citent le même texte, on dispose toujours d’une seule source.

Rust porte le cœur du logiciel. TypeScript et JavaScript servent aux interfaces et aux expériences. Python prépare les données fictives et exécute des contrôles. SQLite conserve l’état local. L’expérience publique de reprise utilise uniquement les modules intégrés à Node.js. Les modèles, versions et accès varient. La mention d’un produit n’implique aucun soutien de son éditeur.

## Répartition du travail sur CAP-151

Michaël a choisi une intervention ponctuelle sur deux questions distinctes. Les noms ci-dessous désignent des rôles dans le développement. Le lecteur ne se connecte pas à ces assistants.

| Intervenant | Apport et limite |
|---|---|
| Michaël | Détermine le périmètre et décide des suites. |
| Orion · Codex | Conçoit le banc, adapte les contributions, intègre les contrôles et documente les résultats. |
| Mintaka | Précise les critères de reprise et confronte les résultats aux attentes. Une destination vide ne suffit pas à exclure un ordre en transit. La contre-lecture porte sur les constats fournis. |
| Rigel · Antigravity | Propose de vérifier quelle décision a produit l’effet, même lorsqu’il n’y a qu’un seul résultat. Cette idée a conduit au cas [Menthe](MISSION.md). |
| Saiph · Claude | Propose de distinguer le constat, l’action permise et le texte original. Orion adapte cette séparation dans le [composant bilingue](experiments/recovery/src/affichage151.mjs). |
| Grok Build dans T3 Code | Relecture statique ciblée d’extraits. Sa portée se limite au code présenté. |
