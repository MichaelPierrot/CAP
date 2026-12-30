<div align="center">
  <p><a href="README.md">Français</a>　·　<strong>English</strong></p>
  <a href="https://michaelpierrot.github.io/CAP/en/"><img src="docs/CAP-Palier.svg" width="270" alt="CAP"></a>
  <p>The future has a <em>memory.</em></p>
  <p><a href="https://michaelpierrot.github.io/CAP/en/"><strong>Try CAP online</strong></a>　·　<a href="https://michaelpierrot.github.io/CAP/en/#modes">Light and dark · 18 s</a>　·　<a href="https://michaelpierrot.github.io/CAP/en/#film">Search · 37 s</a>　·　<a href="https://michaelpierrot.github.io/CAP/en/retour.html">Reply without an account</a></p>
  <p><a href="https://github.com/MichaelPierrot/CAP/raw/refs/heads/main/demo/Try-CAP.html"><strong>Download the demo</strong></a>　·　<a href="https://github.com/MichaelPierrot/CAP/issues/new?template=feedback.yml">Give public feedback</a></p>
</div>

**CAP · A shared memory for work with several AI assistants**

**CAP · 0.3.4 · Demo under development**

**What can the next assistant pick up?** A result arrives just before the program tracking the task stops. Another assistant finds the result. May it send the request again? CAP aims to keep the source, the human decision and evidence of what already happened together. Permission to act is a separate question.

[Read the four task records](https://michaelpierrot.github.io/CAP/en/reprise.html) · [Inspect the supervisor](experiments/recovery/src/superviseur151.mjs) · [Understand the observed limitation](ARCHITECTURE.en.md#cap-151)

[Roadmap](ROADMAP.en.md) · [Architecture](ARCHITECTURE.en.md) · [Tools and agents](ECOSYSTEM.en.md) · [Run the recovery experiment](experiments/recovery/README.en.md)

[Experiment snapshot · cap-151-local](https://github.com/MichaelPierrot/CAP/tree/cap-151-local) · [Change log](CHANGELOG.en.md) · [Instructions](experiments/recovery/README.en.md)

[Download CAP Demo for Mac](https://github.com/MichaelPierrot/CAP/raw/refs/heads/main/demo/CAP-Demo-0.3.4-macOS-arm64.zip) · Apple Silicon · macOS 15+ · [Build guide and change log](mac/DEMO.md)

Unzip and open **CAP Demo.app** to explore 12 sample conversations in French or English. Use **EN** or **FR** to change the interface. Sample texts keep their original language. This standalone demo has no personal library or import function. It uses an ad hoc signature and has no Apple notarization. If macOS blocks it, keep your security settings and [try the web demo](https://michaelpierrot.github.io/CAP/en/).

SHA-256 · `a06879fec22dd287cfd890e86efdef6139f56ee6fd62b775089b1d728e422863`

You start researching a question in ChatGPT. Claude spots a missing source. A correction arrives in Slack. Two weeks later, which answer did you keep? Which document supports it? What still needs checking?

CAP aims to keep a project moving across assistants, conversations and devices. Keep the original sources on your device, compare conflicting proposals, record what you decided and choose what the next agent may receive. If a task stops, you should be able to tell what was done before authorising another attempt. **You decide who can act and what can be shared.**

Use **FR** or **EN** in the top left to switch the interface language. The **L** key does the same outside input fields. Your documents, drafts, search and colour mode stay in place. The [English](https://michaelpierrot.github.io/CAP/en/) and [French](https://michaelpierrot.github.io/CAP/) editions have separate sample texts.

Search for **marea** in the demo. In the same conversation, a Spanish passage and an English passage are each followed by a French reply. The translations are part of the conversation. CAP preserves the order and never sends the text to a translation service.

## Five ways to explore CAP without an account

| Open in your browser | What to try |
|---|---|
| [Find a conversation](https://michaelpierrot.github.io/CAP/en/essai.html) | Search for “sunshine”, open a passage and switch between black and white with the button at the top right. |
| [Compare contributions](https://michaelpierrot.github.io/CAP/en/intervenants.html) | Find the same reply in Grok Bot and Slack. Check why it counts once and see what remains when one source is withdrawn. |
| [Hand off to another AI](https://michaelpierrot.github.io/CAP/en/poursuivre.html) | Compare a handoff with its simulated receipt. Three items are missing initially. The receipt mentions only two. |
| [Try the mobile layout](https://michaelpierrot.github.io/CAP/en/mobile.html) | Open “Coastal atlas”, record a decision and start over. Reloading clears your choice. |
| [Recover after an interruption](https://michaelpierrot.github.io/CAP/en/reprise.html) | Compare Jasmine, Kiwi, Lilac and Mint. Two outcomes are confirmed. Two requests stay blocked for different reasons. |

All data is fictional. Two multi-agent previews display results precomputed by the Rust examples. No AI service is contacted. You need no personal export, account or subscription. The [license](LICENSE.en.md) requires brief feedback after your first actual trial.

## Available now and planned

| Status | What you can check |
|---|---|
| Available · 0.3.4 | Explore 12 fictional conversations, switch language and colour mode. The web and Mac demos use sample data. |
| Experimental · public code | [Replay four interruptions](experiments/recovery/README.en.md) using two local processes. Run 61 checks offline. |
| Experimental · CAP-151 | [Stop the supervisor and observe the handover](experiments/recovery/README.en.md#cap-151). 44 checks and two comparison cases on one computer. |
| Observed on Mac and in the cloud | CAP-150 involved six exchanges. CAP-151 involved ten after enrolment and three supervisor interruptions. Four tasks led to three submissions, two confirmed effects and two blocked tasks. |
| In development | Connect the contribution history, evidence and current permissions to the reader. |
| Paused · CAP-152 | An old order can still take effect if the same permission is granted again. Work on permission lifetime was interrupted. No fix has been validated. |
| Under consideration | A native iOS app. The mobile preview uses sample data. |

The supervised trials used a shared account and fictional data. The Mac stayed on. The reader sends no tasks to external agents. The [development report](MISSION.en.md) explains the results, each contributor’s role and the limits of the demo.

**In the 0.3.4 source**, the local reader can display conversations and their attachments. The Mac build has a manual light or dark setting, mission records with history, resume points, pending decisions and tracking backups that restore to a fresh folder. The public ZIP contains CAP Demo with a subset of the full reader’s features.

**Experimental work** distinguishes original contributions, revisions and relayed copies. Identical text alone cannot establish that two records represent one contribution. Conversation branches remain distinct even if replies look alike. A Claude format probe checks specific examples. Linking branches to exports and displaying them in the reader are still in development.

See the [roadmap](ROADMAP.en.md) for what each trial established and which questions remain open.

## Tools we use

[Roles and tools](ECOSYSTEM.en.md) · ChatGPT and its dot assistant, Codex, Claude, Google Antigravity, Gemini, Muse, Grok, Grok Bot, Grok Build, T3 Code, Hermes Agent, LM Studio, Notion, Slack, Zotero and GitHub. **These tools contribute to development or research. The demo requires no connected account.**

## Your first two minutes

[Visit CAP](https://michaelpierrot.github.io/CAP/en/) and choose **Try CAP**. The simulation opens on nine topics without registration or personal files. One short response after your first actual trial is required by the [license](LICENSE.en.md). An unsuccessful search is just as useful to report as a successful one.

**A small challenge.** A conversation about bookbinding mentioned a notebook cover. Which material was recommended? If you cannot find it, tell us where you got stuck.

[Reply privately without an account](https://michaelpierrot.github.io/CAP/en/retour.html) through the external Google Form in French, or reply to your invitation so your feedback can be passed on without your name or contact details. GitHub feedback is public. CAP sends no telemetry. [GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages) logs IP addresses for hosting security. The site loads no external form in the background.

### Offline demo

1. Read the [CAP License 1.0 translation](LICENSE.en.md). The trial is free. Simply browsing or downloading does not require feedback.
2. [Download Try-CAP.html](https://github.com/MichaelPierrot/CAP/raw/refs/heads/main/demo/Try-CAP.html) and open it in a recent browser. No installation or sign-in required. If you see source text, use the download control on the [GitHub file page](demo/Try-CAP.html).
3. Click **CAP**, then **Conversations**. Search for **sunshine**. Two conversations appear. Open **A corner for pollinators** to read the suggestion in context.
4. [Give feedback](https://github.com/MichaelPierrot/CAP/issues/new?template=feedback.yml). One sentence is enough, even if everything worked. For example, “I found the advice on flowers. It took me a moment to get back to the results.” GitHub requires a sign-in. Your feedback and username are public. Use a pseudonym and leave out personal information.

The reader contains **12 fictional conversations across 9 topics**. It uses a simplified in-memory search engine. It reads no personal files, submits no feedback automatically and opens external links only when you choose. This simulation cannot establish the performance or guarantees of the Rust engine.

## Main terms

The [CAP License 1.0](LICENSE.md) permits modifications and free internal professional use. Document all changes. Versions distributed or offered to others online must publish their complete source and change log under the same conditions. Sales, advertising, data monetisation, paid related services and closed derivatives are prohibited. [Third-party components](THIRD_PARTY_NOTICES.en.md) keep their licenses. The full French text is the reference.

## Demo source · 0.3.4

The code uses the fictional mission `demo`. No remote account, collection, keychain, library marker, database, restore kit or preconfigured executable is included. Keep real libraries outside this tree. Do not use this sample to take over an existing installation.

## Offline verification

Use a Rust 2024-compatible toolchain, Node.js, npm, Python 3, platform libraries and locally available dependencies matching both lockfiles. The reference environment is an Apple silicon Mac with Cargo 1.101.0, Node.js 26.15.0 and TypeScript 7.1.2. Other platforms still require testing. Run these checks from the root of a fresh working copy with dependencies ready.

```sh
npm test
cargo test --locked --offline --workspace --features cap-bureau/hote-mac,cap-bureau/essai-echanges
python3 -B tests/sauvegardes.py
```

The notification test needs access to native temporary directory events. A compatibility test requiring an older private snapshot is skipped by default. Never supply personal data to complete the demo suite.

### Reader

On a development Mac, `node bureau/assembler.mjs` builds the standalone reader in a fresh `dist/lecteur` directory. It opens an explicitly chosen copy. [Library tests](bibliotheque/tests/echanges.rs) demonstrate import and search with fictional material. The [library guide](BIBLIOTHEQUE.en.md) distinguishes records, conversations and attachments.

### Layout

| Directory | Purpose |
|---|---|
| `bibliotheque/` | Conversations, parent links, SQLite FTS5 index and attachments |
| `coeur/` and `src/` | Reading, operation consistency and local tools |
| `systeme/` | Platform adapters and independent stop |
| `bureau/` and `ui/` | Rust window, common TypeScript interface and offline language controls |
| `mac/` | macOS packaging, icons and app build |
| `tests/` | Checks, interface and WebKit navigation |

The [Dock guide](mac/DOCK.en.md) describes a historical 0.3.1 build. The general package is build 24. Dedicated tracking, copy and restore folders start with Cap-Demo-. Keep work data out of these tests. See also [another Mac](AUTRE-MAC.en.md) and [recovery](SECOURS.en.md).

### Reproduce the demos

- [Task records](demo/reprise.mjs) use the bilingual CAP-151 display component. Build both pages with `node demo/reprise.mjs` and compare them to the tracked files with `node demo/reprise.mjs --check`.

Run `npm test` then `node tests/site.mjs` at the repository root. Checks rebuild the demos under `target`, compare bytes and verify links, font licenses and loading restrictions. Both multi-agent examples need Rust dependencies available offline.

- The [standalone](demo/construire.mjs) and [web](demo/web.mjs) builds share the same [fictional data](demo/simulation.js). Both 37-second search films show 0.3.4.
- [Previews](demo/apercus.mjs) run the Rust [contribution](coeur/examples/contributions.rs) and [handoff](bibliotheque/examples/poursuivre.rs) examples using fictional data, including the [sample record](demo/fiche.json). Results omit the random receipt identifier. The third preview uses four missions in memory.
- Run `node demo/english.mjs target/english` with a fresh destination to reproduce the [English edition](demo/english.mjs) from the French demos. The [interface dictionary](ui/en.json) is bundled locally. It works offline and leaves source material in its original language.
- The [mobile test bench](mobile/) checks temporary pairing over Mac loopback. The published preview connects to no device.
- [Claude format tests](tests/sonde_claude.py) create temporary ZIP files. The [probe](maintenance/sonde_claude.py) recognises only the fictional markers and writes nothing to the library.

Run individual experiments below with dependencies ready. The last one requires macOS, Swift and WebKit.

```sh
cargo test --locked --offline -p cap-coeur -p cap-bibliotheque --no-default-features --features sqlite-integree --all-targets
cargo run --locked --offline -p cap-coeur --example passation
python3 -B tests/sonde_claude.py
node --test mobile/essai.test.mjs
node mobile/webkit.mjs
```

[Branch checks](coeur/src/branches.rs) run offline. Handoff interruption tests (append `-- --disque` or `-- --effet` to the example command) use temporary files on one computer. Communication between two devices remains unverified.

## Participate

Read the [change log](CHANGELOG.en.md), [contribution guide](CONTRIBUTING.en.md) and [security guidance](SECURITY.en.md). [Report your experience here](https://github.com/MichaelPierrot/CAP/issues/new?template=feedback.yml).
