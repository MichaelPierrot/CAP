# Third-party materials and licenses

[Français](THIRD_PARTY_NOTICES.md)

This inventory covers materials copied into this edition and license declarations available locally. Third-party terms continue to apply independently of the [CAP License 1.0](LICENSE.en.md).

## Included materials

| Resource | Origin and terms | Text included |
|---|---|---|
| Libre Baskerville, regular and italic | Libre Baskerville Project Authors · SIL OFL 1.1 | [Font notice](ui/polices/librebaskerville-OFL.txt) |
| Source Sans 3 | Adobe · SIL OFL 1.1 | [Font notice](ui/polices/sourcesans3-OFL.txt) |
| Ten interface icons | Lucide · ISC, including MIT notices for Feather-derived designs | [Full notices](ui/signes/LICENCE.txt) |

The interface bundles these three texts in its credits. The CAP Palier wordmark and Seuil symbol are separate from the third-party icons. The Mac app icon asset also uses the vector symbol.

## Referenced dependencies

The [version inventory](DEPENDENCIES.csv) complements the [Cargo](Cargo.lock) and [npm](package-lock.json) lockfiles. It contains no dependency source.

- Of 377 external Cargo entries, 193 declarations were checked in the all-features macOS arm64 graph. These include build and test dependencies. They do not identify the libraries linked into any specific executable.
- Thirteen further declarations came from locally available manifests. Licenses for 171 entries outside the verified macOS graph still need checking. A blank cell indicates an unchecked entry.
- The lockfile lists TypeScript and its platform variants as 22 npm entries under Apache-2.0.

Manifest expressions are reproduced verbatim. Some indicate cumulative requirements or a license choice. For example, indirect dependency [option-ext 0.2.0](https://crates.io/crates/option-ext/0.2.0) declares [MPL 2.0](https://www.mozilla.org/en-US/MPL/2.0/). Keep its files under their applicable terms. If distributing an executable containing it, indicate how to get the MPL-covered source, including any changes.

## Before distributing binaries

Identify the exact target graph and embedded libraries. Collect license texts, attributions, notices, source offers and conditions for the versions actually shipped. Bundle the necessary notices. Check contributor and visual asset rights and platform terms. This inventory alone does not authorise binary distribution.
