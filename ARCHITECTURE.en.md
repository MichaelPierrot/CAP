# From conversations to tasks

[Français](ARCHITECTURE.md) · [CAP](README.en.md) · [Roadmap](ROADMAP.en.md)

**The 0.3.4 reader** lets you find a passage in context. The Rust core, library and interface have separate roles. The web demo is built from [fictional texts](demo/simulation.js). CAP Demo for Mac contains a standalone demonstration. No AI connection is required.

**The multi-agent goal** is to keep originals, revisions, evidence, dissenting views and the human decision together for each task. Before a handoff, distinguish technical capability, the user’s instructions and current permission. Forwarding a reply twice does not give you two independent opinions.

## A separate experiment

1. The [driver](experiments/recovery/src/pilote150.mjs) records the order before any attempt. If delivery was possible, the restarted driver queries the destination.
2. The [registry](experiments/recovery/src/registre150.mjs) checks permissions, reserves the order and checks state again before committing the result. A reference is kept outside the copy of the results.
3. Each query carries a fresh random challenge. The signed reply includes the challenge and a digest of the request. The driver checks the receipt, result and acknowledgement. Without sufficient evidence the task stays blocked.
4. The [scenario](experiments/recovery/src/parcours150.mjs) triggers four interruptions. The [checks](experiments/recovery/README.en.md) compare both logs.

The experiment creates disposable Ed25519 keys. A signature links a message to a key. Initial enrolment, the clock and preservation of the reference remain trust assumptions. The 180-second window allows 5 seconds of clock lead. Power failure, simultaneous rollback and loss of the supervisor remain outside the verified scope.
