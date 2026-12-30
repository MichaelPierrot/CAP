# Modifier CAP

[English](CONTRIBUTING.en.md)

Les contributions au code original de CAP sont proposées sous la [licence CAP 1.0](LICENSE.md). Vérifier que les droits nécessaires sont disponibles et déclarer les éléments tiers séparément. Pour un [retour d’essai](https://github.com/MichaelPierrot/CAP/issues/new?template=retour.yml), une observation fictive ou une phrase sur le fonctionnement suffit.

## Préparer une modification

1. Partir d’une version identifiée. Limiter le changement au problème annoncé.
2. Inscrire dans [CHANGELOG.md](CHANGELOG.md) la date, la version initiale et la référence modifiée, le nom ou pseudonyme, les composants, la modification et son effet concret. Mentionner les éventuelles incompatibilités.
3. Vérifier la provenance des ajouts et compléter les crédits des composants tiers.
4. Employer des données fictives. Exécuter les contrôles du [guide](README.md) et documenter les contrôles omis.
5. Pour une future variante diffusée, publier le code complet, les scripts de construction et le journal correspondant, selon l’article 5 de la licence. Identifier clairement la variante.

Une correction peut être proposée sans céder la propriété de sa contribution. Aucun changement de licence ne peut être présumé au nom d’un autre titulaire de droits.

## Si vous modifiez les expériences de reprise

[Guide des deux parcours](experiments/recovery/README.md). Pour une modification de la présentation, vérifiez les deux langues avec `node demo/reprise.mjs --check`. Conservez le texte original. Lors d’un retour, indiquez le jalon et le cas fictif concerné. N’incluez aucune base de test, clé temporaire ou transcription. Distinguez les vérifications reproduites en local des observations en environnement supervisé.
