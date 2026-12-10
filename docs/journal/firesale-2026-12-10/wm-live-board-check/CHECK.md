# Workshop Manager live board spike — checker report (10 Dec 2026)

Independent Cursor checker pass on `firesale/wm-live-board-2026-12-10` @ `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3`. Report only; spike, wf source, core pages, and v17 files were not edited.

## Scope checked

- `docs/journal/firesale-2026-12-10/wm-live-board/REPORT.md`
- `scratch/wm-live-board/` (read-only review)
- `scratch/wm-board-spike/fixture/pages/` (required sibling for fallback checks)

## Checks rerun (this environment)

| Command | Result |
|---------|--------|
| `node scratch/wm-live-board/run-checks.mjs` (default, fixture fallback) | **2 passed, 0 failed** |
| `node scratch/wm-live-board/check-board.mjs` (default) | **16 ok, 0 fail, 16 rows** — source: `scratch/wm-board-spike/fixture/pages` (fixture fallback; no repo-root `pages/`) |
| `PAGES_DIR=/tmp/wf-pin-180d292/.workshop/logs node scratch/wm-live-board/check-board.mjs` | **16 ok, 0 fail, 16 rows** |

wf pin worktree for the second run: detached `180d292ad50fed8731697539d3bbaed93e930c5f` from `cursor/wf-work-session-2026-12-09` at `/tmp/wf-pin-180d292`. Byte-identical to the fixture tree (`diff -rq` reported no differences).

Claim rows from live fold via `load-board.mjs` on wf pin logs: **3** — `90.50.00.0001` 05.01 return Cursor-1; `90.50.10.0403` 05.01 return Cursor-1; `90.50.10.0424` 05.03 return Grok-5 (matches builder REPORT).

## Does the spike truly read `log.jsonl` from disk?

**Yes on the live path; snapshot is separate.**

- `load-board.mjs` resolves a pages root (`PAGES_DIR`, repo `pages/`, or fixture fallback), lists `*/log.jsonl`, and uses `fs.readFileSync` per file before folding in `board-core.mjs`.
- `check-board.mjs` and `gen-board-data.mjs` call that loader directly (disk each run).
- `serve.mjs` re-reads all logs on every `/api/board` request (no in-memory cache of log bodies).
- Opening `index.html` over `file://` uses the generated `board-data.js` snapshot until `serve.mjs` is used; the footer documents both modes.

No bundled log text is required when `PAGES_DIR` or seated `pages/` is set.

## What is still a copy (confirmed)

- `board-core.mjs` duplicated from `scratch/wm-board-spike/` (fixture spike untouched).
- `styles.css` copied from the fixture spike.
- `fixture/wf-board-reference.txt` — captured `wf board` text, not a live subprocess in checks.
- Fallback to `scratch/wm-board-spike/fixture/pages` when repo-root `pages/` is absent (this checkout).
- `board-data.js` is a generated offline artifact, not a live read.

## Claims table vs live passes with a claim

**Confirmed.** In `board-core.mjs`, `openClaims` is every pass where `tail` is not `closed`/`withdrawn` and `claim` is set (includes `return` and `review`, not only tail `open`). `board.js` `renderClaims` flattens `row.openClaims` with no extra filter. `index.html` copy states that explicitly.

On the 16-page fixture / wf-pin dataset there are exactly **three** claim rows; manual enumeration of folded output matches the UI table. No live pass with a retained `claim` was missing from that list in this dataset.

## Framing (settled — checker echoes builder journal)

| Topic | Settled |
|-------|---------|
| Stage 2 | Workshop Manager |
| Goal 4 | Start connecting wf so the board and sign-in read what wf records |
| Lock the door | Later unnamed stage; not built here |
| Sign-in in spike | Local `localStorage` only; not secured |
| Matthew | Never a gear |
| Posture | Framing first; trial only, not seated |

## Agreement with builder REPORT

Builder counts and parity claims match this rerun. Disk-read architecture, copy list, read-only WM, wf pin comparison, and three claim rows are accurate for the checked refs. Repo-root `pages/` is still absent in this checkout.

## Parked questions

Left parked per firesale instructions (unchanged from builder REPORT).

Model: Cursor (checker)