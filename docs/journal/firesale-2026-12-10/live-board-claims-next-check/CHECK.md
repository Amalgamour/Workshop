# Independent check — live board claims Next column

| Field | Value |
| --- | --- |
| **Verdict** | **PASS** |
| **Checker branch** | `firesale/live-board-claims-next-check-2026-12-10` |
| **Checker tip** | `8a87750a6533e4b95fd1e0579631598238b7b3e4` |
| **Trial branch** | `firesale/live-board-claims-next-2026-12-10` |
| **Trial tip** | `e6574f58be043f86a8e04717aae5b739a0650624` |
| **Parent trial** | `firesale/live-board-next-acts-2026-12-10` @ `f9f77d60ae89145414f0b4f09605571bb1f22e6a` |
| **Checked at** | 2026-12-10 (UTC) |
| **Model** | Cursor (checker) |

## Scope

Read-only verification of the trial that adds a read-only **Next** column to the **Passes with a claim (from log)** table. Claims columns become Page, Pass, Step, Claimed by, Next; empty claims row uses `colspan="5"`. Each claim row’s next sentence comes from existing `openClaim.next` (computed in `board-core.mjs` via `passNext`, unchanged in this trial). The trial was not edited during this check.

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
| `check-claims-next.mjs` | 8 ok, 0 fail |
| **run-checks** | **7 passed, 0 failed** |

Matches Prima rerun expectations from the check brief.

## Independent claimed passes (checker, not builder scripts alone)

Listed from `loadBoardPayload().rows` by flattening each readable row’s `openClaims` (same shape as `check-claims-next.mjs` / `board.js` `renderClaims`):

| Page | Pass | Step | Claimed by | Next |
| --- | --- | --- | --- | --- |
| 90.50.00.0001 | 05.01 | return | Cursor-1 | a checker (not the builder) runs wf check 90.50.00.0001 1 |
| 90.50.10.0403 | 05.01 | return | Cursor-1 | a checker (not the builder) runs wf check 90.50.10.0403 1 |
| 90.50.10.0424 | 05.03 | return | Grok-5 | a checker (not the builder) runs wf check 90.50.10.0424 3 |

- **Claim count:** 3 (matches brief and `EXPECTED_CLAIMS` in `check-claims-next.mjs`).
- Every `openClaim` has a non-empty `next` string.
- `board-core.mjs` maps `next: passNext(p, x)` on each live claimed pass (`openClaims`); trial only surfaces that field in the claims table UI.

## UI and behavior criteria

| Criterion | Result |
| --- | --- |
| Claims heading **Passes with a claim (from log)** | **PASS** — `index.html` h2 unchanged |
| Claims columns: Page, Pass, Step, Claimed by, Next | **PASS** — `index.html` `#claims-table` thead |
| Empty claims row `colspan="5"` | **PASS** — `board.js` `renderClaims` |
| Claim row shows `c.next` from payload | **PASS** — `board.js` fifth column `esc(c.next \|\| "")` |
| Book columns: Page, Step, Claimed by, Lock held by, Next, Log | **PASS** — `index.html` `#board-table` thead; no merged Held/lock column |
| Claimed by vs Lock held by separate in book rows | **PASS** — `board.js` `renderBoard` |
| Step tally (pass counts + pages by step) | **PASS** — unchanged; `check-step-tally` 9 ok |
| Pages by next act | **PASS** — unchanged; `check-next-acts` 10 ok |
| Sign-in local, not secured | **PASS** — banner copy; viewer name in `localStorage` only; `board.js` has no `POST` (`check-signin-log-names`); live poll uses `GET /api/board` only |
| Names from wf logs list | **PASS** — `#log-actors` / `logActors` from payload |
| Log column: entries, last time, last kind, actor when present | **PASS** — `logCell()` in `board.js`; `check-last-event` 24 ok |
| No wf source change in trial diff | **PASS** — diff `f9f77d60..e6574f58` touches only `docs/journal/.../live-board-claims-next/NOTE.md` and `scratch/wm-live-board/*` (6 files); zero paths under `wf/` |

## Trial diff summary

- `index.html`: **Next** header on claims table (5 columns).
- `board.js`: `renderClaims` adds next cell; empty state `colspan="5"`.
- `check-claims-next.mjs`, `run-checks.mjs`: new automated checks for fixture claims and markup.
- `board-data.js`: regenerated snapshot (trial commit).
- `board-core.mjs`, sign-in markup, book table, tally, next-acts: **not** in trial diff.

## Open questions

None. All brief criteria were decidable on the fixture without blocking judgment.

## Verdict

**PASS** — With 16 fixture page logs, all automated checks pass; independent listing matches the three expected claimed passes and checker next sentences; book board, tally, next-act grouping, sign-in, claims section title, and log column behavior remain intact; wf sources were not modified.