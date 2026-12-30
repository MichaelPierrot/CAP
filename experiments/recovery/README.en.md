# Should you resend a task after a crash?

[Français](README.md) · [Architecture](../../ARCHITECTURE.en.md) · [CAP](../../README.en.md)

A result is saved but the reply is lost. Sending the order again could do the work twice. This experiment shows how the point of interruption changes the safe next step.

## CAP-150 · Driver interruption

From the repository root, use Node.js with its built-in `node:sqlite` module (tested with Node.js 26.15.0 on macOS). No packages, accounts or network access are required.

```sh
node experiments/recovery/check.mjs
```

The test creates two simulated endpoints named `mac` and `cloud` on one machine. It interrupts four processes and checks the evidence. Expect **32 + 29 checks passed**, F and G confirmed, H and I blocked. An assertion failure produces a nonzero exit code.

| Task | Simulated interruption | Decision |
|---|---|---|
| F | Prepared, no attempt yet | Send once. |
| H | Reserved at the destination, result not committed | Query, then block. |
| G | Committed at the destination, local save interrupted | Recover the result without resending. |
| I | Reserved locally, stopped before delivery | Query, then block. |

In case I the test knows the order never left. The restarted program only has its last durable record. It stops because it lacks proof. Blocking avoids repeating an order that might still take effect. For the six exchanges, open the temporary directory printed at startup, then open `trial/mac/parcours.json` inside it.

The first line names a fresh temporary directory containing the SQLite databases and disposable test keys. Keep it private and outside the repository. Each run starts from scratch. Never supply personal data or existing keys.

### Scope

The [rejection tests](temoins/preuves150.mjs) include stale replies, revoked access and restoration of an older copy. The [independent checks](temoins/constats150.mjs) verify expected states and evidence. The experiment assumes one destination, active supervision, reliable clocks and a reference outside the restored copy. Power failure and simultaneous rollback of both records remain untested. The 0.3.4 reader runs separately.

Original experimental CAP code under [CAP Licence 1.0](../../LICENSE.en.md). This example contains no third-party messaging code and uses no remote service.

## CAP-151

**What if the supervisor also stops?** Run this standalone example from the repository root on macOS or Linux. Use Python 3 with assertions enabled and Node.js with `node:sqlite` on PATH.

```sh
python3 -B experiments/recovery/check151.py
```

The [runner](check151.py) isolates two fictional hosts on one computer. It creates its own SQLite databases and disposable keys in a temporary directory that is removed on exit. Only its own child processes are interrupted. No account, network, export or additional package is needed. The scenario includes three stops and three races between two candidates. Expect `TOTAL SUPERVISION 44` followed by `TOTAL CONTRE-ÉPREUVE 2`. Jasmine and Lilac are confirmed. Kiwi and Mint stay blocked.

| Component | Purpose |
|---|---|
| [Supervisor](src/superviseur151.mjs) and [destination](src/destination151.mjs) | Record ownership changes, read evidence and match each effect to its order. Both use the [shared registry](src/registre150.mjs). |
| [Scenario](temoins/parcours151.py) and [checks](temoins/constats151.mjs) | Compare logs, owners and effects. The 44 checks include 22 checks of the [bilingual display](src/affichage151.mjs). |
| [Comparison cases](temoins/contre151.py) | Compare the intact code with a deliberately faulty variant created separately in the temporary directory. |

**Limit.** This comparison alone does not cover an identical regrant within a generation. The [development report](../../MISSION.en.md) describes that separate observation, supervised trials and the stopping point for CAP-152. This experimental code runs separately from reader 0.3.4.
