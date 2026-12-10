# Independent check — live board next acts

| Field | Value |
| --- | --- |
| **Verdict** | **PASS** |
| **Checker branch** | `firesale/live-board-next-acts-check-2026-12-10` |
| **Checker tip** | _(set at commit — see git log on checker branch)_ |
| **Trial branch** | `firesale/live-board-next-acts-2026-12-10` |
| **Trial tip** | `f9f77d60ae89145414f0b4f09605571bb1f22e6a` |
| **Parent trial** | `firesale/live-board-step-tally-2026-12-10` @ `0ae4cb31af395e121d7633e0c2118fb352e2cc4b` |
| **Checked at** | 2026-12-10 (UTC) |
| **Model** | Cursor (checker) |

## Scope

Read-only verification of the trial that adds **Pages by next act** in the tally panel above the book table: readable rows grouped by each row’s existing **Next** sentence, with page address and wf pass number removed from the group label. The trial was not edited during this check.

## Fixture pages (required)

Path: `scratch/wm-board-spike/fixture/pages`

| Count | Addresses |
| --- | --- |
| **16** | 90.50.00.0001, 90.50.10.0403, 90.50.10.0404, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0416, 90.50.10.0419, 90.50.10.0423, 90.50.10.0424, 90.50.10.0426, 90.50.10.0701, 90.50.10.0702, 90.50.10.0703, 90.50.10.0704, 90.50.10.0705 |

Each has `log.jsonl`. `resolvePagesRoot()` used the fixture fallback (no repo `pages/`). **Not a 0-page run.**

## Automated checks

Command (from repo root):

```text
node scratch/wm-live-board/run-checks.mjs
```

Exit code: **0**

| Step | Result |
| --- | --- |
| `gen-board-data.mjs` | 16 pages (fixture) |
| `check-board.mjs` | 16 ok, 0 fail |
| `check-signin-log-names.mjs` | 9 ok, 0 fail |
| `check-last-event.mjs` | 24 ok, 0 fail |
| `check-step-tally.mjs` | 9 ok, 0 fail |
| `check-next-acts.mjs` | 10 ok, 0 fail |
| **run-checks** | **6 passed, 0 failed** |

Matches Prima rerun expectations from the check brief.

## Independent grouping (checker, not builder scripts alone)

Recomputed with `nextActsFromRows(loadBoardPayload().rows)` in Node (same exports as `board-core.mjs`):

| Normalized next-act kind | Pages |
| --- | --- |
| `a checker (not the builder) runs wf check` | 90.50.00.0001, 90.50.10.0403, 90.50.10.0424 |
| `Prime issues it: wf issue --as Claude` | 90.50.10.0426 |
| `Prime writes a 06 note, then wf draft` | 12 pages (0404, 0407, 0408, 0415, 0416, 0419, 0423, 0701–0705) |

- **Readable:** 16  
- **Unreadable:** 0  
- **Groups:** 3  
- Every readable page appears in **exactly one** group.  
- Each group label equals `normalizeNextActKind(row.next)` for every page in that group (address stripped via `\d{2}\.\d{2}\.\d{2}\.\d{4}`; pass stripped via `wf (check|close|pack|issue|return|signoff|claim|resume) <n>`).  
- Example: row `90.50.10.0424` has `next` = `a checker (not the builder) runs wf check 90.50.10.0424 3` → kind `a checker (not the builder) runs wf check`.

Payload `nextActs` JSON matches `nextActsFromRows(rows)` (`check-next-acts.mjs` assertion).

## UI and behavior criteria

| Criterion | Result |
| --- | --- |
| Next-act block in tally panel above book table | **PASS** — `index.html`: inside `#step-tally`, before `#board-table`; heading **Pages by next act** |
| Group label source | **PASS** — `g.kind` from payload; book **Next** column still shows full `row.next` including address/pass |
| Book columns: Page, Step, Claimed by, Lock held by, Next, Log | **PASS** — `index.html` thead; no merged Held/lock column |
| Claimed by vs Lock held by separate in rows | **PASS** — `board.js` `renderBoard` |
| Step tally (pass counts + pages by step) | **PASS** — unchanged wiring; `check-step-tally` 9 ok |
| Claims section **Passes with a claim (from log)** | **PASS** — `index.html` h2 unchanged |
| Sign-in local, not secured | **PASS** — banner copy; `localStorage` only in `board.js`; no `POST` in `board.js` (`check-signin-log-names`) |
| Names from wf logs list | **PASS** — `#log-actors` / `logActors` from payload |
| Log column: entries, last time, last kind, actor when present | **PASS** — `logCell()` in `board.js`; `check-last-event` 24 ok |
| No wf source change in trial diff | **PASS** — diff `0ae4cb31..f9f77d60` touches only `docs/journal/.../live-board-next-acts/NOTE.md` and `scratch/wm-live-board/*` (9 files) |

## Trial diff summary

- `board-core.mjs`: `normalizeNextActKind`, `nextActsFromRows`
- `load-board.mjs`: adds `nextActs` to payload
- `board.js`: `renderNextActs`; called from `applyData` after tally, before board table
- `index.html`, `styles.css`: read-only next-acts UI inside tally
- `check-next-acts.mjs`, `run-checks.mjs`, regenerated `board-data.js`

## Open questions

None. All brief criteria were decidable on the fixture without blocking judgment.

## Verdict

**PASS** — With 16 fixture page logs, all automated checks pass; independent grouping matches the brief’s three groups and coverage rules; prior tally, sign-in, claims, book columns, and log column behavior remain intact; wf sources were not modified.