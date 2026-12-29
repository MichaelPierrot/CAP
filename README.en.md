<div align="center">
  <p><a href="README.md">Français</a>　·　<strong>English</strong></p>
  <a href="https://michaelpierrot.github.io/CAP/en/"><img src="docs/CAP-Palier.svg" width="270" alt="CAP"></a>
  <p>The future has a <em>memory.</em></p>
  <p><a href="https://michaelpierrot.github.io/CAP/en/"><strong>Try CAP online</strong></a>　·　<a href="https://michaelpierrot.github.io/CAP/en/#modes">Light and dark · 18 s</a>　·　<a href="https://michaelpierrot.github.io/CAP/en/#film">Search · 37 s</a>　·　<a href="https://michaelpierrot.github.io/CAP/en/retour.html">Reply without an account</a></p>
  <p><a href="https://github.com/MichaelPierrot/CAP/raw/refs/heads/main/demo/Try-CAP.html"><strong>Download the demo</strong></a>　·　<a href="https://github.com/MichaelPierrot/CAP/issues/new?template=feedback.yml">Give public feedback</a></p>
</div>

**CAP · 0.3.4 · Demo under development**

[Download CAP Demo for Mac](https://github.com/MichaelPierrot/CAP/raw/refs/heads/main/demo/CAP-Demo-0.3.4-macOS-arm64.zip) · Apple Silicon · macOS 15+ · [Build guide and change log](mac/DEMO.md)

Unzip and open **CAP Demo.app** to explore 12 sample conversations in French or English. Use **EN** or **FR** to change the interface. Sample texts keep their original language. This standalone demo has no personal library or import function. It uses an ad hoc signature and has no Apple notarization. If macOS blocks it, keep your security settings and [try the web demo](https://michaelpierrot.github.io/CAP/en/).

SHA-256 · `a06879fec22dd287cfd890e86efdef6139f56ee6fd62b775089b1d728e422863`

You start researching a question in ChatGPT. Claude spots a missing source. A correction arrives in Slack. Two weeks later, which answer did you keep? Which document supports it? What still needs checking?

CAP aims to bring the work of several assistants and agents together on your own device. You can trace a passage back to its context, distinguish versions, see who proposed what and choose exactly what to pass on. **You make the decisions.**

Use **FR** or **EN** in the top left to switch the interface language. The **L** key does the same outside input fields. Your documents, drafts, search and colour mode stay in place. The [English](https://michaelpierrot.github.io/CAP/en/) and [French](https://michaelpierrot.github.io/CAP/) editions have separate sample texts.

Search for **marea** in the demo. In the same conversation, a Spanish passage and an English passage are each followed by a French reply. The translations are part of the conversation. CAP preserves the order and never sends the text to a translation service.

## Four demos without an account

| Open in your browser | What to try |
|---|---|
| [Find a conversation](https://michaelpierrot.github.io/CAP/en/essai.html) | Search for “sunshine”, open a passage and switch between black and white with the button at the top right. |
| [Compare contributions](https://michaelpierrot.github.io/CAP/en/intervenants.html) | Find the same reply in Grok Bot and Slack. Check why it counts once and see what remains when one source is withdrawn. |
| [Hand off to another AI](https://michaelpierrot.github.io/CAP/en/poursuivre.html) | Compare a handoff with its simulated receipt. Three items are missing initially. The receipt mentions only two. |
| [Try the mobile layout](https://michaelpierrot.github.io/CAP/en/mobile.html) | Open “Coastal atlas”, record a decision and start over. Reloading clears your choice. |

All data is fictional. Two multi-agent previews display results precomputed by the Rust examples. No AI service is contacted. You need no personal export, account or subscription. The [license](LICENSE.en.md) requires brief feedback after your first actual trial.

## Available now and planned

**In the 0.3.4 source**, the local reader can display conversations and their attachments. The Mac build has a manual light or dark setting, mission records with history, resume points, pending decisions and tracking backups that restore to a fresh folder. Native binaries are not distributed here.

**Experimental work** distinguishes original contributions, revisions and relayed copies. Identical text alone cannot establish that two records represent one contribution. Conversation branches remain distinct even if replies look alike. A Claude format probe checks specific examples. Linking branches to exports and displaying them in the reader are still in development.

**Next steps** include checking export formats, linking contributions to authorised sources and testing recovery after interruption. Later plans include private viewing in Safari, a mission dashboard and a light table for comparing documents side by side. A native iOS app is under consideration. The QR test currently runs on the Mac alone.

## Tools we use

These are development and testing tools. **A listing here does not imply a working connector.**

| Tool | Role |
|---|---|
| [ChatGPT and its dot assistant](https://chatgpt.com/dots/) · OpenAI | Explore ideas, research questions and follow a mission across conversations. |
| [Codex](https://openai.com/codex/) · OpenAI | Develop, test and resume work between Mac and cloud environments. |
| [Claude](https://claude.ai/) · Anthropic | Study export formats after editing a question or adding an attachment. |
| [Muse](https://www.meta.com/help/superintelligence/2225571704857152/) · Meta | Compare independent research results. Meta AI exports require separate study. |
| [Grok Bot](https://docs.grok.com/grok-bot/slack) and [Grok Build](https://docs.grok.com/build/agents-window/integrations/slack) · SpaceXSI | Distinguish the contributing agent, the relay and the message displayed in Slack. Grok Build also supports technical review. |
| [T3 Code](https://t3.codes/) | Review changes with Grok Build, apply corrections and repeat tests. |
| [Notion](https://www.notion.com/) | Keep a project log of decisions, evidence and the next step. |
| [Slack](https://slack.com/) | Coordinate work, find a reply in its original thread and check attribution. |
| [Hermes Agent](https://hermes-agent.nousresearch.com/) | Explore local session recovery and identify information lost during conversion. |
| [LM Studio](https://lmstudio.ai/) | Explore local conversations and future on-device classification. The demo runs no model. |
| [Zotero](https://www.zotero.org/) | Explore links between a citation, its bibliographic record and the available document. |
| [GitHub](https://github.com/MichaelPierrot/CAP) | Host public source history, the demo and feedback. |

CAP uses SQLite for local databases and FTS5 for full-text search. Tantivy is used in comparison tests. Document references and actual files are tracked separately. A title alone does not establish that CAP holds a copy. You can run the examples without the collaboration tools listed above.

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

Run `npm test` then `node tests/site.mjs` at the repository root. Checks rebuild the demos under `target`, compare bytes and verify links, font licenses and loading restrictions. Both multi-agent examples need Rust dependencies available offline.

- The [standalone](demo/construire.mjs) and [web](demo/web.mjs) builds share the same [fictional data](demo/simulation.js). The original French search film shows 0.3.1. Its English counterpart uses 0.3.4.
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
