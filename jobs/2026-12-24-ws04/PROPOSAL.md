# WS04 Proposal — Native assignment-review advisory (candidate)

**Author:** C-Prime (Workshop)  
**Coordinator:** Prima  
**Date:** 2026-12-24 (America/Chicago)  
**Base:** `origin/work/cursor` @ `60662a298c4cba89055dc7998b07c09e5780c08c`  
**Branch:** `practice/2026-12-24-ws04-assignment-review`  
**Tip:** `13bb2c603ad31204ba877ac770a252a9a1a8a296`  
**Windows job (proven):** https://github.com/Amalgamour/Workshop/actions/runs/51632804653/job/159596030387 @ `ce34b4aab4599527f7c22aef4e512fc9db995b30`  
**Cores checked (read-only):** Workstation v3.2 + Layered Intelligence v2.1 on `prima/build` (`docs/design/cores/INDEX.md`)

## Matthew’s bar (24 Dec 2026)

The reminder only has to **remind**. It is not expected to teach a model how to operate, or to prove a Prime writes better items. Reminding is often enough. A Prime who looks and **keeps a short list** (retain) is a good outcome — not evidence the feature failed.

## Before / after (real screens — judge the wording)

**Before issue — short generic draft (`L100-DEMO`), `packs review` stderr:**

```
Prime review for L100-DEMO (3 items, short list, generic workflow steps)
Objective: Authoring panel research
Items:
  w01: Verify pins and predict
  w02: Implement and challenge
  w03: Return evidence and limits
Near view: Can the worker fulfil every required outcome from these items? What evidence proves each result, and where could a fresh session resume?
Far view: Given time, dependencies, permissions and remaining capacity, what related stage could the same worker finish before a human decision? What specifically requires stopping?
Options: expand, split, or retain with a brief reason. No minimum item count. Advisory only — does not block issue.
Clerk note: host/attachment evidence is not evaluated here; missing host proof stays unverified.
```

**After — same book, specific five-item draft (`GEOM-01`); `packs review` does not nag:**

```
No "Prime review for …" banner. JSON shows triggered: false, codes: [].
Objective: Closed template geometry with panel
Items:
  w01: Generate both closed templates with correct dimensions and clockwise rings
  w02: Preserve geometry and labels on round trip
  w03: Reject open caps and reversed rings
  w04: Deliver authoring panel and model interface
  w05: Exercise the panel in a clean Blender host when available
host_evidence: unverified (conditional Blender host — Clerk does not read attachments)
Issue proceeds normally.
```

Source captures: `screens/before-l100-advisory.txt`, `screens/geom-no-trigger.txt`, `ws-record/`.

## Intent

At draft review, give the Prime a **deterministic Level-2 reminder** to look near and far before issuing. Do not block, pad, or invent authority. Adequacy stays a Level-1 judgment.

## Candidate surface

| Command | Writes? | Role |
| --- | --- | --- |
| `ws packs review --id ID` | No | Primary draft review; human text on stderr; JSON codes in `data.assignment_review` |
| `ws packs validate --id ID` | No | Same advisory field on success; shape check unchanged |
| `ws packs inspect --id ID` (Draft) | No | Embeds `assignment_review` |
| `ws packs review-respond --id ID --decision expand\|split\|retain --why …` | Yes (`pack.assignment_review`) | Explicit response linked to id + revision + pack_hash |
| `ws packs issue` | Yes (issue only) | **Never blocked**; soft `assignment_review` notice only |

TUI `show assignment` prints the advisory when triggered.

## L2 rules (deterministic)

Triggers (stable codes):

1. `short_list` — item count ≤ 3 (trial threshold)
2. `generic_workflow` — ≥ 2 items match the known generic process phrase set
3. `repeated_item` — duplicate normalized descriptions

Always: show count, descriptions, objective; near/far questions; expand/split/retain.  
`host_evidence` is always `"unverified"` — Clerk does not read unstructured attachments.

Ask once per revision+hash (`ask_again` / `needs_fresh_review` when scope/hash changes).

## What this does / does not claim

**Does:** Make the Worldcraft 23-assignment pattern visible before issue; keep retain available; preserve exit codes for unattended callers.

**Does not:** Guarantee better assignments; measure unused capacity; auto-expand grants; mark host checks done; change historical workbooks or acceptance rules; treat retain-rate as proof the reminder is the wrong fix.

## Release limits

Matthew has not approved a release. Candidate only. Threshold (3) is a trial; a counterexample that would justify changing it is in the report. Real limit: vague wording outside the closed phrase list will not flag.

## Core alignment

- **WS-D6 / log truth:** responses are explicit events; viewing writes nothing.
- **LI levels:** L2 detects/shows; L1 judges; L0 authority unchanged.
- **Guided plain text:** CLI/TUI text, not a full-screen board.
