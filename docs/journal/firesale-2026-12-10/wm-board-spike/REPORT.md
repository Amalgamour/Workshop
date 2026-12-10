# Workshop Manager board spike — report (10 Dec 2026)

Trial only. Not seated. Not merged to main. wf source unchanged.

## Branch and refs

| Item | Value |
|------|--------|
| Spike branch | `firesale/wm-board-spike-2026-12-10` |
| Starting ref | `cursor/stage2-cores-2026-12-09` @ `06a75717` |
| wf logs source | `cursor/wf-work-session-2026-12-09` @ `180d292a` (read-only copy into fixture) |
| Stage 2 plan read | `firesale/stage2-plan-2026-12-10` (PLAN.md) |
| Spike commit | `66c86d43` (board + fixture) |
| Branch tip | `ddbcd91c` (includes report) |

## Files (spike)

| Path | Role |
|------|------|
| `scratch/wm-board-spike/index.html` | Static Workshop Manager view |
| `scratch/wm-board-spike/board.js` | Renders board + local name (no log writes) |
| `scratch/wm-board-spike/board-core.mjs` | Log fold + book row logic (mirrors wf board fields) |
| `scratch/wm-board-spike/board-data.js` | Generated bundle for `file://` (no server) |
| `scratch/wm-board-spike/gen-board-data.mjs` | Builds `board-data.js` from fixture logs |
| `scratch/wm-board-spike/export-fixture.sh` | Re-export logs from pinned wf commit |
| `scratch/wm-board-spike/check-board.mjs` | Compares rows to `wf board` reference |
| `scratch/wm-board-spike/fixture/pages/*/log.jsonl` | 16 page logs from wf `.workshop/logs` |
| `scratch/wm-board-spike/fixture/wf-board-reference.txt` | `wf board` output at export time |

## What works

- **Open without commands:** `index.html` in a browser shows the book board (16 pages) from embedded fixture data. No wf CLI, no server (uses `board-data.js`).
- **Board columns:** Each page row shows address/title, displayed step (`packed` / `ready` / `open` / `return` / `review` / `closed` / `none`), who holds the current pass (`claimed by`), optional lock holder when `lockout` is in the log, and **next** text aligned with wf `pass_next`.
- **Display words vs stored tail:** Passes with tail `pack` and no `issue` show **packed**; with `issue`, **ready**; after `claim`, **open**. Stored logs were not modified.
- **Sign-in (not secured):** Local name in `localStorage`, labeled as not secured; separate table lists **open claims from the log** (who wf recorded on `claim`).
- **wf connection (read-only):** Data is folded from copied `log.jsonl` entries the same way wf’s board book line uses pass state. `node check-board.mjs` matched all 16 pages to `fixture/wf-board-reference.txt` (claimed by, lock, step, next).

## What it does not do

- No live read of `pages/` or `.workshop/logs` on disk (regenerate via `export-fixture.sh` / `gen-board-data.mjs`).
- No `wf board` parity for attention, stale, columns, or full cards — book lines only.
- No secured sign-in, writer list, locks, guards, or compute gate (Stage 2 explicitly defers “lock the door”).
- No write path to logs, faces, or git.
- Not seated on any page address (scratch only).

## Matthew’s four Stage 2 goals (2026-12-09)

| Goal | Shown in this spike? | How |
|------|----------------------|-----|
| 1. Start Workshop Manager — see work without commands | **Partial / yes for demo** | Browser page replaces terminal; fixture is static until re-export. |
| 2. Show board — holder, step, next | **Yes** | Main table + per-pass claims table. |
| 3. Sign-in so WM knows who is working | **Partial** | Local display name (not secured) + log-derived claim list. No presence for idle workers. |
| 4. Connect wf — board and sign-in read what wf records | **Partial** | Reads copied logs only; claim list is from log; name is not in wf. |

## Checks run

| Check | Result |
|-------|--------|
| `node gen-board-data.mjs` | 16 pages written to `board-data.js` |
| `node check-board.mjs` | 16 ok, 0 fail vs `wf board` reference |
| Manual Chrome on `file://…/index.html` | Board 16 rows; name "Matthew"; 3 open claims; screenshot + video in `/opt/cursor/artifacts/` |

## How to refresh fixture

```bash
cd scratch/wm-board-spike
./export-fixture.sh   # needs git fetch of wf branch
```

Then open `index.html` again (already runs `gen-board-data.mjs` at end of export).

Model: Cursor (builder)