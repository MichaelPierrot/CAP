# Contributing to CAP

[Français](CONTRIBUTING.md)

Contributions to original CAP code are offered under the [CAP License 1.0](LICENSE.en.md). Check that you have the necessary rights and declare third-party materials separately. For [trial feedback](https://github.com/MichaelPierrot/CAP/issues/new?template=feedback.yml), a fictional example or a sentence about your experience is enough.

1. Start from an identified version. Keep the change focused on the stated problem.
2. Update the [change log](CHANGELOG.md) with the date, starting and modified revisions, name or pseudonym, affected components, specific change, observable effect and any incompatibilities. Keep the [English version](CHANGELOG.en.md) in sync.
3. Check provenance and update third-party credits.
4. Use fictional data. Run the [documented checks](README.en.md) and list any you skipped.
5. For a distributed variant, clearly identify it and publish the complete source, build scripts and matching change log under Section 5.

You may propose a fix without assigning ownership of your contribution. Never assume another rights holder has agreed to a license change.

## Changing the recovery examples

[Guide to both scenarios](experiments/recovery/README.en.md). For display changes, check both languages with `node demo/reprise.mjs --check`. Preserve the original text. When reporting an issue, identify the milestone and fictional case. Exclude test databases, temporary keys and transcripts. Distinguish locally reproduced checks from observations in a supervised environment.
