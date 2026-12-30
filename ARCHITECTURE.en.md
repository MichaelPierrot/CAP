# From conversations to tasks

[Français](ARCHITECTURE.md) · [CAP](README.en.md) · [Roadmap](ROADMAP.en.md)

**The 0.3.4 reader** lets you find a passage in context. The Rust core, library and interface have separate roles. The web demo is built from [fictional texts](demo/simulation.js). CAP Demo for Mac contains a standalone demonstration. No AI connection is required.

**The multi-agent goal** is to keep originals, revisions, evidence, dissenting views and the human decision together for each task. Before a handoff, distinguish technical capability, the user’s instructions and current permission. Forwarding a reply twice does not give you two independent opinions.

## A separate experiment

1. The [driver](experiments/recovery/src/pilote150.mjs) records the order before any attempt. If delivery was possible, the restarted driver queries the destination.
2. The [registry](experiments/recovery/src/registre150.mjs) checks permissions, reserves the order and checks state again before committing the result. A reference is kept outside the copy of the results.
3. Each query carries a fresh random challenge. The signed reply includes the challenge and a digest of the request. The driver checks the receipt, result and acknowledgement. Without sufficient evidence the task stays blocked.
4. The [scenario](experiments/recovery/src/parcours150.mjs) triggers four interruptions. The [checks](experiments/recovery/README.en.md) compare both logs.

The experiment creates disposable Ed25519 keys. A signature links a message to a key. Initial enrolment, the clock and preservation of the reference remain trust assumptions. The 180-second window allows 5 seconds of clock lead. CAP-150 assumes that the supervisor stays active. Neither experiment covers physical loss of the machine or simultaneous rollback of both records.

## CAP-151

The supervisor coordinates the work. The destination records the result. If the exchange is interrupted, the two logs may describe different moments in the same task.

1. The [supervisor](experiments/recovery/src/superviseur151.mjs) records the decision to send and any uncertainty in SQLite. After a stop, two candidates see the same generation in the registry. Only one can record its takeover.
2. The [destination](experiments/recovery/src/destination151.mjs) acknowledges the new owner. It checks the owner and generation when recording an effect. An earlier message may still be waiting in the queue.
3. The supervisor matches results to the original order. Lilac’s result survives a lost reply. For Kiwi, an absent result is insufficient evidence to authorise another attempt.
4. The [bilingual component](experiments/recovery/src/affichage151.mjs) receives the finding, permitted action and original text separately. The [task records](https://michaelpierrot.github.io/CAP/en/reprise.html) illustrate this interface with prepared data.

### Observed limitation

The second generation submitted Mint. Once the destination recognised the third generation, the old order was obsolete. In a separate trial, the same permission was revoked and regranted within one generation. The old order then took effect. Counting effects alone cannot establish that the current decision caused the outcome. [CAP-152](ROADMAP.en.md) was interrupted before a solution could be validated.
