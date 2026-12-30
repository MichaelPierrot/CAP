# Who contributes to CAP?

[Français](ECOSYSTEM.md) · [CAP](README.en.md)

These are development and testing tools. **A listing here does not imply a working connector.**

| Tool | Role |
|---|---|
| [ChatGPT and its dot assistant](https://chatgpt.com/dots/) · OpenAI | Explore ideas, research questions and follow a mission across conversations. |
| [Codex](https://openai.com/codex/) · OpenAI | Develop, test and resume work between Mac and cloud environments. |
| [Claude](https://claude.ai/) · Anthropic | Compare interpretations and examine how an edited question, its replies and attachments appear in an export. |
| [Google Antigravity](https://antigravity.google/) · Google | Explore how an agent resumes work in a remote development environment. |
| [Gemini](https://gemini.google.com/) · Google | Compare a model’s interpretation of a task with the proposals from other assistants. |
| [Muse](https://www.meta.com/help/superintelligence/2225571704857152/) · Meta | Compare research results from several assistants. Meta AI exports require separate study. |
| [Grok](https://grok.com/), [Grok Bot](https://docs.grok.com/grok-bot/slack) and [Grok Build](https://docs.grok.com/build/agents-window/integrations/slack) | Distinguish the contributing agent, the relay and the message displayed in Slack. Grok Build also supports technical review. |
| [T3 Code](https://t3.codes/) | Review changes with Grok Build, apply corrections and repeat tests. |
| [Notion](https://www.notion.com/) | Keep a project log of decisions, evidence and the next step. |
| [Slack](https://slack.com/) | Coordinate work, find a reply in its original thread and check attribution. |
| [Hermes Agent](https://hermes-agent.nousresearch.com/) | Explore local session recovery and identify information lost during conversion. |
| [LM Studio](https://lmstudio.ai/) | Explore local conversations and future on-device classification. The demo runs no model. |
| [Zotero](https://www.zotero.org/) | Explore links between a citation, its bibliographic record and the available document. |
| [GitHub](https://github.com/MichaelPierrot/CAP) | Host public source history, the demo and feedback. |

CAP uses SQLite for local databases and FTS5 for full-text search. Tantivy is used in comparison tests. Document references and actual files are tracked separately. A title alone does not establish that CAP holds a copy. You can run the examples without the collaboration tools listed above.


## How the parts fit together

A project journal records a decision in Notion. Slack carries the discussion. A Zotero record identifies a source. The aim is to trace the decision back to the original passage, with permission, while keeping a reference distinct from a document. Two assistants quoting the same source provide one source of evidence.

Rust implements the core. TypeScript and JavaScript support the interfaces and experiments. Python runs checks and prepares sample data. SQLite persists local state. The public recovery experiment uses only Node.js built-ins. Model names, access and versions vary. Products listed here have different roles and do not imply vendor endorsement.

## Division of work on CAP-151

Michaël selected two specific questions for additional input. Names below describe development roles. The reader does not connect to these assistants.

| Participant | Contribution and scope |
|---|---|
| Michaël | Defines scope and decides what happens next. |
| Orion · Codex | Designs the experiment, adapts contributions, integrates checks and records results. |
| Mintaka | Sets recovery criteria and compares reported outcomes with expectations. An empty destination cannot rule out an order in transit. The review covers the supplied observations. |
| Rigel · Antigravity | Suggested checking which decision caused the effect, even when there was only one result. This led to the [Mint](MISSION.en.md) case. |
| Saiph · Claude | Suggested separating the finding, permitted action and original text. Orion adapted this distinction in the [bilingual component](experiments/recovery/src/affichage151.mjs). |
| Grok Build in T3 Code | Targeted static review limited to the excerpts supplied. |
