# Ressources et licences de tiers

Ce document accompagne les sources. Il recense les ressources copiées dans cette édition et les déclarations de licence accessibles localement. Les composants tiers conservent leurs conditions propres. La [licence CAP 1.0](LICENSE.md) ne les remplace pas.

## Fichiers présents dans les sources

| Ressource | Provenance et conditions | Texte conservé |
|---|---|---|
| Libre Baskerville, normal et italique | Libre Baskerville Project Authors · SIL OFL 1.1 | [Notice de la police](ui/polices/librebaskerville-OFL.txt) |
| Source Sans 3 | Adobe · SIL OFL 1.1 | [Notice de la police](ui/polices/sourcesans3-OFL.txt) |
| Dix pictogrammes de l’interface | Lucide · ISC, avec les mentions MIT des dessins issus de Feather | [Mentions et conditions complètes](ui/signes/LICENCE.txt) |

L’assemblage de l’interface conserve ces trois textes dans la rubrique des crédits. Le lettrage Palier et le signe Seuil de CAP sont distincts des pictogrammes tiers. Le fichier vectoriel du signe est également repris dans la ressource d’icône du Mac.

## Dépendances référencées

L’[inventaire des versions](DEPENDENCIES.csv) complète les verrous [Cargo](Cargo.lock) et [npm](package-lock.json). Il ne contient pas les sources des dépendances.

- 377 entrées Cargo externes, dont 193 déclarations vérifiées dans le graphe macOS arm64 avec toutes les fonctionnalités. Les 193 comprennent des dépendances de test ou de construction. Elles ne constituent pas la liste des bibliothèques liées à un exécutable précis.
- Treize déclarations supplémentaires lues dans les manifestes disponibles sur la machine. Pour 171 entrées hors du graphe macOS contrôlé, la licence reste à vérifier. Une cellule vide indique que la vérification n’a pas été effectuée.
- 22 entrées npm pour TypeScript et ses variantes de plateforme, indiquées Apache-2.0 par le verrou.

Les expressions des manifestes sont reproduites telles quelles. Elles décrivent parfois des obligations cumulatives ou un choix de licence. Par exemple, la dépendance indirecte [option-ext 0.2.0](https://crates.io/crates/option-ext/0.2.0) déclare la [MPL 2.0](https://www.mozilla.org/en-US/MPL/2.0/). Conserver le régime de ses fichiers. En cas de distribution d’un exécutable l’incorporant, signaler comment obtenir la source couverte sous MPL, avec les modifications éventuelles.

## Avant toute livraison binaire

Identifier le graphe exact de la cible et les bibliothèques embarquées. Recueillir les textes de licence, attributions, avis, offres de source et conditions applicables pour les versions réellement livrées. Inclure les notices nécessaires dans le paquet. Vérifier également les droits des contributeurs et des ressources visuelles, ainsi que les conditions des plateformes. L’inventaire déclaratif ne vaut pas autorisation de livrer un binaire.
