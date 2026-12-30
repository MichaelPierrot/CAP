# CAP · Roadmap

[Français](ROADMAP.md) · [Home](README.en.md) · [Architecture](ARCHITECTURE.en.md) · [Tools](ECOSYSTEM.en.md)

30 December 2026 · The demo remains at **0.3.4**. CAP numbers identify development milestones. They are separate from installable versions.

## What you can try

- **Available.** [Web reader](https://michaelpierrot.github.io/CAP/en/) and CAP Demo for Mac. Search for “marea”, switch to French and check that messages keep their original language. The translations are part of the examples.
- **Experimental.** [Offline recovery](experiments/recovery/README.en.md). Follow an order whose result is saved just before a crash. See why resending it could be unsafe.

## What trials with fictional data established

| Milestones | Findings and limits |
|---|---|
| CAP-135 | Bilingual Mac demo. The multi-agent examples on the website show prepared results. |
| CAP-136 to 140 | Studied branches, copies and contributions. A forwarded copy alone cannot identify its author. Checked access and examined ambiguous cases. |
| CAP-141 to 144 | Checked provenance and current permissions. Restoring an old copy should preserve a revocation recorded separately. |
| CAP-145 to 147 | A separate destination records deliveries. Tested isolated restores and concurrent orders on one Mac. |
| CAP-148 | Two producers, Mac and cloud, with one destination on the Mac. Exchanges were relayed. |
| CAP-149 | Private transport initiated on the Mac. Technical intervention was still needed before one submission. |
| CAP-150 | Six supervised exchanges with no manual intervention in between. Four interruptions, two confirmed results and two blocked tasks. The supervisor stayed active. |
| CAP-151 | Three supervisor stops. Two candidates competed each time and one took over. Ten exchanges after enrolment. Two confirmed results. An old order could still take effect when the same permission returned within a generation. |
| CAP-152 · interrupted on 30 December 2026 | The validity of an order after permission is revoked and regranted remains an open question. No final result or release. |

The [two local experiments](experiments/recovery/README.en.md) offer 61 checks for CAP-150, then 44 checks and two comparison cases for CAP-151. The [supervised trials](MISSION.en.md) have a different scope. A shared account does not establish two independent human identities.

## Next steps

**In development.** Link contributions to authorised sources and show differing views and revisions in the reader.

**Open question.** A supervisor handover and the withdrawal of permission can happen independently. Uncertain tasks must stay on hold. A task dashboard, private viewing in Safari and side-by-side document comparison remain under consideration.

**Under consideration.** Native iOS app, local classification assistance and recovery across devices with independent permissions. The mobile preview uses sample data. Autonomous operation with the Mac off remains unproven.
