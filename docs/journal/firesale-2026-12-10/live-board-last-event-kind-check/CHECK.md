# Checker review — live board last event kind trial

**Verdict:** **PASS**

Read-only review of trial branch `firesale/live-board-last-event-kind-2026-12-10` @ `96e067f620b870e98641fd9b15a607056c3ae2e4` (parent `firesale/live-board-lock-held-by-2026-12-10` @ `ebc75c5a6502958dce32ed4026b9acfcf0fed12c`). Trial only · not seated · not merged into `main` (`git merge-base --is-ancestor` against `origin/main` → not ancestor).

## 1. Diff scope (parent → tip)

Only live-board scratch files, generated snapshot, journal note, and the new checker doc path are in scope for the trial diff:

| Path |
| --- |
| `docs/journal/firesale-2026-12-10/live-board-last-event-kind/NOTE.md` |
| `scratch/wm-live-board/board-core.mjs` |
| `scratch/wm-live-board/board-data.js` |
| `scratch/wm-live-board/board.js` |
| `scratch/wm-live-board/check-last-event-kind.mjs` |
| `scratch/wm-live-board/index.html` |
| `scratch/wm-live-board/load-board.mjs` |
| `scratch/wm-live-board/run-checks.mjs` |
| `scratch/wm-live-board/styles.css` |

No `wf` / workflow source paths appear in the diff (`git diff --name-only ebc75c5..96e067f` filtered for `wf` / `workflow` → empty).

## 2. Fixture pages

`scratch/wm-board-spike/fixture/pages/` exists with **16** page directories (`ls | wc -l` → 16). `gen-board-data.mjs` / checks use fixture fallback and report 16 pages (not a 0-page fallback).

## 3. `run-checks.mjs`

Command: `node scratch/wm-live-board/run-checks.mjs` (exit 0).

| Check | Result |
| --- | --- |
| run-checks | **10 passed, 0 failed** |
| check-board | 16 ok |
| check-signin-log-names | 9 ok |
| check-last-event | 24 ok |
| check-step-tally | 9 ok |
| check-next-acts | 10 ok |
| check-claims-next | 8 ok |
| check-claimed-by | 10 ok |
| check-lock-held-by | 9 ok |
| check-last-event-kind | 13 ok |

## 4. Independent `lastEventKind` grouping

Grouped readable payload rows by `row.lastEventKind` (not actor). **Unreadable: 0.**

| Last event kind | Pages |
| --- | --- |
| close | 90.50.10.0404, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 |
| elevate | 90.50.00.0001, 90.50.10.0403 |
| grant | 90.50.10.0423 |
| pack | 90.50.10.0426 |
| return | 90.50.10.0424 |

Implementation in `pagesByLastEventKindFromRows` keys groups on `lastEventKind` only (docstring: does not use last event actor). Example: 90.50.10.0423 remains under `grant` though step fold ignores grant for display step.

## 5. Board UI unchanged except new tally block

Book columns (unchanged): Page, Step, Claimed by, Lock held by, Next, Log.

Tally / related UI preserved: Pass counts, Pages by current step, Pages by next act, Pages by claimed by, Pages by lock held by; claims table still has Next column; sign-in banner and wf log actors list; Log column last-event rendering.

New block order: **Pages by last event kind** immediately after **Pages by lock held by** (`index.html` `#last-event-kind-list`).

## Checker branch

This file is committed on `firesale/live-board-last-event-kind-check-2026-12-10` from trial tip `96e067f6`. Trial branch was not modified.