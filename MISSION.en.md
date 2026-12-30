# One task across several assistants

[Français](MISSION.md) · [Home](README.en.md) · [Explore four task records](https://michaelpierrot.github.io/CAP/en/reprise.html) · [Source and checks](experiments/recovery/README.en.md#cap-151)

**Development as of 30 December 2026** · Demo reader **0.3.4** · Last completed supervised trial **CAP-151**, with a known limitation · **CAP-152 paused**.

## What should survive a handover?

A team is preparing an atlas. One assistant compares two maps, another verifies a date and a third flags a discrepancy. The first opinion appears again in a different conversation. Counting it twice would distort the decision. After an interruption, asking for an operation that already succeeded could also duplicate work.

CAP aims to keep each task’s original passage, author, revisions, evidence, dissenting views and human decision together. The reader helps you find the conversation. The recovery experiments ask a further question. What may the next participant still do?

| Question | What CAP illustrates | Where to check |
|---|---|---|
| Where did this answer come from? | Recognise a copy and distinguish the author from the relay. | [Prepared example](https://michaelpierrot.github.io/CAP/en/intervenants.html) |
| What did the next participant receive? | Compare the intended handover with the receipt. Flag a missing item. | [Handover record](https://michaelpierrot.github.io/CAP/en/poursuivre.html) |
| What happened during the outage? | Match an order to its result before considering a retry. | [CAP-150](experiments/recovery/README.en.md) |
| Who may resume? | Select one of two candidates, query the destination and preserve uncertainty. | [CAP-151](ARCHITECTURE.en.md#cap-151) |

## Why check the agents?

A handover is useful only if the next participant can tell who made a contribution, identify the current decision and find evidence of its effects. Checks concern task records and participants’ permissions. The public experiments use fictional data and local processes. They require no AI account.

## CAP-151 · What happened

In a supervised trial between a Mac and a cloud environment, the supervisor stopped three times. Two candidates competed after each stop. Exactly one took over each time. Ten exchanges followed enrolment, including three submissions. Of the four tasks, one never reached the destination.

| Task | Evidence | Decision |
|---|---|---|
| J · Jasmine | The destination confirmed the order and its outcome. | Keep the result. |
| K · Kiwi | The process stopped after a local reservation and before delivery. The next supervisor cannot tell exactly where it stopped. | Keep the request blocked. |
| L · Lilac | The destination recorded the result. The reply was lost before it was logged locally. | Retrieve the evidence without resending the order. |
| M · Mint | An order from the second generation was still waiting. The destination had recognised the third generation by the time the order arrived. | Obsolete order, no effect. Keep the request blocked. |

**Mint’s limitation.** In a separate local trial, revoking and regranting the same permission within a single generation allowed the old order to take effect. A handover alone cannot establish that permission is still valid. This issue remains open.

### What the checks count

- **Public CAP-150** · 32 validity checks and 29 scenario checks. The supervisor stays active.
- **Public CAP-151** · 44 scenario and display checks, including 22 presentation checks, followed by two comparison cases. The second uses a deliberately faulty copy confined to a temporary directory.
- **Development record** · 461 checks recorded on the private setup before restoration, and the same number afterwards. Earlier checks overlap. The 44 and 22 are already included. The public commands do not reproduce the remote session.

## Where work stopped

CAP-152 began and was interrupted on 30 December. The open question is how to distinguish a regranted permission from the one behind the original order. No solution was validated at that stage. Reader 0.3.4 does not operate third-party services. Autonomous operation across devices remains unproven.

[Who did what](ECOSYSTEM.en.md) · [Roadmap](ROADMAP.en.md) · [Change log](CHANGELOG.en.md)
