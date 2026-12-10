# Live board distinct log actors — checker report

Read-only checker · trial code not modified.

## References

| Field | Value |
| --- | --- |
| Trial branch | `firesale/live-board-distinct-actors-2026-12-10` |
| Trial tip | `f97f46d702935e83e1adf761e077929a524993be` |
| Parent branch | `firesale/live-board-claim-count-2026-12-10` |
| Parent tip | `4215da7d229ebad296d3194f2fc64c8b957eeb82` |
| Trial note | `docs/journal/firesale-2026-12-10/live-board-distinct-actors/NOTE.md` |
| Check branch | `firesale/live-board-distinct-actors-check-2026-12-10` |

## Fixture

- **16** fixture page logs under `scratch/wm-board-spike/fixture/pages` (confirmed by listing 16 `log.jsonl` paths).
- `gen-board-data.mjs` reported: **16 pages** from fixture fallback (not 0-page fallback).

## Automated run

Command: `node scratch/wm-live-board/run-checks.mjs` (cwd `scratch/wm-live-board`).

| Step | ok | fail |
| --- | ---: | ---: |
| `gen-board-data.mjs` | (16 pages) | — |
| `check-board.mjs` | 16 | 0 |
| `check-signin-log-names.mjs` | 9 | 0 |
| `check-last-event.mjs` | 24 | 0 |
| `check-step-tally.mjs` | 9 | 0 |
| `check-next-acts.mjs` | 10 | 0 |
| `check-claims-next.mjs` | 8 | 0 |
| `check-claimed-by.mjs` | 10 | 0 |
| `check-lock-held-by.mjs` | 9 | 0 |
| `check-last-event-kind.mjs` | 13 | 0 |
| `check-last-event-actor.mjs` | 13 | 0 |
| `check-prime.mjs` | 10 | 0 |
| `check-pass-count.mjs` | 12 | 0 |
| `check-latest-pass-holder.mjs` | 16 | 0 |
| `check-closed-count.mjs` | 13 | 0 |
| `check-last-log-date.mjs` | 12 | 0 |
| `check-entry-count.mjs` | 19 | 0 |
| `check-first-pass-holder.mjs` | 17 | 0 |
| `check-first-log-date.mjs` | 14 | 0 |
| `check-face-count.mjs` | 19 | 0 |
| `check-claim-count.mjs` | 17 | 0 |
| `check-distinct-actors.mjs` | 17 | 0 |
| **run-checks total** | **22** | **0** |

Exit code: **0**.

## Manual checklist

### 1. Tally panel: Pages by distinct log actors after claim entry count

**PASS.** In `scratch/wm-live-board/index.html`, `#claim-entry-count-groups` (lines 105–109) precedes `#distinct-log-actors-groups` (lines 110–114). Heading: **Pages by distinct log actors** with `#distinct-log-actors-list`.

### 2. Grouping: distinct actor names per page log; unreadable excluded

**PASS.** `pagesByDistinctLogActorsFromRows` in `board-core.mjs` skips `row.unreadable`, counts via `distinctLogActorCountFromRow`, returns `{ groups, readablePages, unreadablePages }`. Payload on fixture: 16 readable, 0 unreadable. Automated checks assert every readable row appears in exactly one group.

### 3. Not claimed by, last event actor, or prime

**PASS.** Tally copy in `index.html` states: “Not claimed by, lock held by, last event actor, or prime.” Implementation uses `logActorsFromEvents` / `distinctLogActorCount` on the row, separate from `pagesByClaimedBy`, `pagesByLastEventActor`, and `pagesByPrime` (all still present and passing their own checks).

### 4. Expected fixture groups (unreadable 0)

**PASS.** `check-distinct-actors.mjs` FIXTURE_GROUPS and payload match:

| Distinct log actors | Pages (count) |
| ---: | --- |
| 2 | 90.50.10.0426 (1) |
| 4 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0423, 90.50.10.0704, 90.50.10.0705 (9) |
| 5 | 90.50.10.0407, 90.50.10.0424, 90.50.10.0703 (3) |
| 6 | 90.50.10.0404, 90.50.10.0702 (2) |
| 7 | 90.50.10.0701 (1) |

Unreadable: **0**.

### 5. Sanity rows

**PASS.**

- `90.50.10.0701`: `distinctLogActorCount` **7**, `claimedBy` **none**.
- `90.50.10.0426`: `distinctLogActorCount` **2** (actors Claude and matthew per trial note), `claimedBy` **none**.

### 6. Book columns unchanged

**PASS.** Book `<thead>`: **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log** (`index.html` lines 119–124). `check-distinct-actors.mjs` and multiple prior checks assert separate Claimed by / Lock held by (no merged “Held / lock” column).

### 7. Earlier lists retained; `pagesByClaimEntryCountFromRows` intact

**PASS.** `pagesByClaimEntryCountFromRows` remains exported at `board-core.mjs` (lines 962–988) with the same return shape `{ groups, readablePages, unreadablePages }`. `load-board.mjs` still sets `pagesByClaimEntryCount` from it. `check-claim-count.mjs`: 17 ok, 0 fail. `check-distinct-actors.mjs` explicitly verifies `pagesByClaimEntryCountFromRows(payload.rows)` still matches `payload.pagesByClaimEntryCount`.

### 8. wf source unchanged

**PASS.** Trial diff `4215da7d..f97f46d` touches only live-board spike files and the trial journal note (`scratch/wm-live-board/*`, `docs/journal/.../NOTE.md`). **0** paths under `src/`, `crates/`, or `wf-bin/` changed. Shipped wf source not edited.

## Verdict

**PASS**

All eight checklist items satisfied; `run-checks` 22 passed / 0 failed; fixture 16 pages; `check-distinct-actors` 17 ok / 0 fail.