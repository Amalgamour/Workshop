# Board spike — two-column claims label apply (checker)

Checker pass only. Did not edit the trial branch tip; this document is the only addition on the check branch.

## Run metadata

| Item | Value |
|------|--------|
| Check branch | `firesale/board-spike-two-column-claims-check-2026-12-10` |
| Subject branch | `firesale/board-spike-two-column-claims-2026-12-10` @ `25f16377f3058fb94388a46e1e2aa5c9282935b7` |
| Parent (diff base) | `firesale/board-spike-two-column-apply-2026-12-10` @ `6b40eecc39901e1616ff2ddab99475e9d573fffd` |
| Claims copy reference | `docs/journal/firesale-2026-12-10/board-spike-claims-label-fix/NOTE.md` @ `7c286af546805e45b3ab54362e4aad75ef732474` (rows 1–3) |

## Verdict

**pass**

## Criteria (9 pass, 0 fail)

| # | Criterion | Result | Evidence |
|---|-----------|--------|----------|
| 1 | Book table keeps separate **Claimed by** and **Lock held by** headers; no **Held / lock** or one-column slash label | pass | `scratch/wm-board-spike/index.html` lines 32–33; repo grep finds no `Held / lock` under `scratch/`; `board.js` renders separate cells at lines 63–64 |
| 2 | Claims section heading is **Live passes with a claim in wf (from log)** | pass | `scratch/wm-board-spike/index.html` line 43 (NOTE row 1 proposed text) |
| 3 | Muted claims line records who wf logged per live pass with a claim, separate from local viewing name | pass | `scratch/wm-board-spike/index.html` line 44 (NOTE row 2 proposed text) |
| 4 | Claims empty state: **No live passes with a claim in the fixture.** | pass | `scratch/wm-board-spike/board.js` line 33 (NOTE row 3 proposed text) |
| 5 | Only those three visible claims labels changed in scratch, plus new trial `REPORT.md` | pass | `git diff 6b40eec..25f1637` — 3 files: `index.html` (+2/−2), `board.js` (+1/−1), new `docs/journal/firesale-2026-12-10/board-spike-two-column-claims/REPORT.md` |
| 6 | Claims data, fold logic, fixture logs, wf source, `scratch/wm-live-board` unchanged | pass | No diff on `board-data.js`, `board-core.mjs`, `gen-board-data.mjs`, `fixture/`, or `scratch/wm-live-board` between parent and subject |
| 7 | Internal ids (`open-claims`, `openClaims`, etc.) may remain | pass | `index.html` line 42 `class="open-claims"`; `board.js` lines 25–26; `board-data.js` / `board-core.mjs` unchanged vs parent |
| 8 | Sign-in banner remains local, unsecured display name (Stage 2 WM scope) | pass | `scratch/wm-board-spike/index.html` lines 17–21 |
| 9 | `node scratch/wm-board-spike/check-board.mjs` passes | pass | **16 ok, 0 fail**, 16 rows (checker run on subject tip) |

## Scope notes (informational, not failures)

- Claims table (`#claims-table`) still lists live passes with a claim via `openClaims` fold (`board.js` lines 22–28); includes return/review per settled scope.
- NOTE rows 4–7 (design doc, wm-board-spike `REPORT.md`, optional book slash header) were correctly **not** applied on the subject branch.

## Check counts

| Count | Value |
|-------|-------|
| Criteria evaluated | 9 |
| Pass | 9 |
| Fail | 0 |
| `check-board.mjs` ok / fail / rows | 16 / 0 / 16 |
| Subject vs parent files changed | 3 |
| Visible claims label strings changed in scratch | 3 |

Model: Cursor (checker)