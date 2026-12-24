# WS04 Proposal — Native assignment-review advisory (candidate)

**Author:** C-Prime (Workshop)  
**Coordinator:** Prima  
**Date:** 2026-12-24 (America/Chicago)  
**Base:** `origin/work/cursor` @ `60662a298c4cba89055dc7998b07c09e5780c08c`  
**Branch:** `practice/2026-12-24-ws04-assignment-review`  
**Cores checked (read-only):** Workstation v3.2 + Layered Intelligence v2.1 on `prima/build` (`docs/design/cores/INDEX.md`)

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

**Does not:** Guarantee better assignments; measure unused capacity; auto-expand grants; mark host checks done; change historical workbooks or acceptance rules.

## Release limits

Matthew has not approved a release. Candidate only. Threshold (3) is a trial; a counterexample that would justify changing it is in the report.

## Core alignment

- **WS-D6 / log truth:** responses are explicit events; viewing writes nothing.
- **LI levels:** L2 detects/shows; L1 judges; L0 authority unchanged.
- **Guided plain text:** CLI/TUI text, not a full-screen board.
