# Live board trial check: last event actor

**Verdict: PASS**

**Trial branch:** `firesale/live-board-last-event-actor-2026-12-10`  
**Trial tip:** `80309fd6c00383fa88b55c9556763b7f4888832e`  
**Parent:** `firesale/live-board-last-event-kind-2026-12-10` @ `96e067f620b870e98641fd9b15a607056c3ae2e4`  
**Checker branch:** `firesale/live-board-last-event-actor-check-2026-12-10`  
**Checked at:** 2026-12-10 (UTC)

## Criterion 1 — Diff scope (no wf source)

`git diff --name-only 96e067f6..80309fd6` lists 9 paths, all under `scratch/wm-live-board/` or `docs/journal/firesale-2026-12-10/live-board-last-event-actor/NOTE.md`:

- `docs/journal/firesale-2026-12-10/live-board-last-event-actor/NOTE.md`
- `scratch/wm-live-board/board-core.mjs`
- `scratch/wm-live-board/board-data.js` (generated snapshot)
- `scratch/wm-live-board/board.js`
- `scratch/wm-live-board/check-last-event-actor.mjs`
- `scratch/wm-live-board/index.html`
- `scratch/wm-live-board/load-board.mjs`
- `scratch/wm-live-board/run-checks.mjs`
- `scratch/wm-live-board/styles.css`

`git diff 96e067f6..80309fd6 -- 'wf/**'` is empty. No wf source changes.

## Criterion 2 — Fixture pages (16 directories)

`scratch/wm-board-spike/fixture/pages` exists with **16** page directories (not 0-page fallback):

`90.50.00.0001`, `90.50.10.0403`, `90.50.10.0404`, `90.50.10.0407`, `90.50.10.0408`, `90.50.10.0415`, `90.50.10.0416`, `90.50.10.0419`, `90.50.10.0423`, `90.50.10.0424`, `90.50.10.0426`, `90.50.10.0701`–`0705`.

`run-checks` reported: `16 pages from .../fixture/pages`.

## Criterion 3 — `run-checks.mjs`

```
node scratch/wm-live-board/run-checks.mjs
```

Exit code **0**. Summary: `run-checks: 11 passed, 0 failed`, including `check-last-event-actor: 13 ok, 0 fail` and all prior suites (sign-in-log-names, last-event, step-tally, next-acts, claims-next, claimed-by, lock-held-by, last-event-kind).

## Criterion 4 — Independent `lastEventActor` grouping

Recomputed with `pagesByLastEventActorFromRows(loadBoardPayload().rows)` (uses `row.lastEventActor` only; missing actor → `none`). Compared to required fixture map:

| Actor | Pages |
|-------|--------|
| Claude | `90.50.10.0426` |
| Grok-5 | `90.50.10.0424` |
| matthew | `90.50.10.0423` |
| prima | `90.50.10.0404`, `0407`, `0408`, `0415`, `0416`, `0419`, `0701`–`0705` (11) |
| wf | `90.50.00.0001`, `90.50.10.0403` |

`unreadablePages: 0`. Independent verify: **PASS** (matches trial checker `FIXTURE_GROUPS` in `check-last-event-actor.mjs`).

`board-core.mjs` documents actor grouping does not use claimed by or lock held by.

## Criterion 5 — UI order and book columns

In `index.html`, section order includes **Pages by last event kind** (`#last-event-kind`, lines 50–54) immediately before **Pages by last event actor** (`#last-event-actor`, lines 55–59). Earlier lists (pass counts, pages by step, next act, claimed by, lock held by, last event kind) remain.

Book table headers: **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log** (`index.html` thead).

`board.js` `applyData` renders `pagesByLastEventKind` then `pagesByLastEventActor` (lines 292–293).

## Criterion 6 — `pagesByLastEventKindFromRows` intact

On trial tip, `pagesByLastEventKindFromRows` in `board-core.mjs` (lines 477–507) is a complete function: groups readable rows by `lastEventKind` (`unknown` if missing), sorts groups, returns `{ groups, readablePages, unreadablePages }`. Trial diff closed the kind function before adding `pagesByLastEventActorFromRows`; kind logic unchanged aside from adding the proper `return` and closing `}` that were previously merged with the following export.

`check-last-event-kind` passed in `run-checks` (13 ok, 0 fail), including payload match to `pagesByLastEventKindFromRows(rows)`.