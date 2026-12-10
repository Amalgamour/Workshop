# Workshop Manager live board spike — report (10 Dec 2026)

Trial only. Not seated. Not merged. wf source unchanged. Prior fixture spike (`scratch/wm-board-spike/`) untouched.

## Branch and refs

| Item | Value |
|------|--------|
| Spike branch | `firesale/wm-live-board-2026-12-10` |
| Parent branch | `firesale/wm-board-spike-2026-12-10` @ `f1a70ad9` |
| wf pin (comparison) | `cursor/wf-work-session-2026-12-09` @ `180d292a` |
| Log layout | `pages/<addr>/log.jsonl` (wf `board` reads `./pages`) |

## Files (spike)

| Path | Role |
|------|------|
| `scratch/wm-live-board/board-core.mjs` | Copy of fixture spike fold + book row logic |
| `scratch/wm-live-board/pages-root.mjs` | Resolves `PAGES_DIR`, repo `pages/`, or fixture fallback |
| `scratch/wm-live-board/load-board.mjs` | Reads all `log.jsonl` files from resolved root |
| `scratch/wm-live-board/gen-board-data.mjs` | Snapshot `board-data.js` for `file://` |
| `scratch/wm-live-board/serve.mjs` | HTTP static + `/api/board` re-read per request |
| `scratch/wm-live-board/check-board.mjs` | Parity vs `wf board` book lines |
| `scratch/wm-live-board/run-checks.mjs` | Runs gen + check |
| `scratch/wm-live-board/index.html` | WM view (live poll or snapshot) |
| `scratch/wm-live-board/board.js` | Renders board + unsecured local name |
| `scratch/wm-live-board/fixture/wf-board-reference.txt` | `wf board` capture at pin (pages → logs symlink) |

## Live logs in this checkout

**There is no `pages/` directory at the Workshop repo root in this checkout.** wf page logs are not vendored into the kit repo for seating yet.

For local trials:

- Set `PAGES_DIR` to a run folder’s `pages/` (or, on the wf pin worktree only, `.workshop/logs/` has the same `<addr>/log.jsonl` shape).
- Without `PAGES_DIR`, `pages-root.mjs` falls back to `scratch/wm-board-spike/fixture/pages` and labels the UI accordingly.

## What works

- **Disk read path:** Node loads every `log.jsonl` under the resolved pages root; no copied-in bundle required when using `serve.mjs` or `PAGES_DIR`.
- **Book board lines:** Same fields as the fixture spike and wf book row: address, title, displayed step (`packed` / `ready` / `open` / …), `claimed by`, optional `lock held by`, `next`.
- **Stored tail unchanged:** Display maps `pack` + no issue → packed; `pack` + issue → ready; after `claim` → open.
- **Claims table (sign-in adjunct):** Lists **every live pass** (not `closed` / `withdrawn`) that still has a `claim` in the log — including `return` and `review`, not only tail `open`. Matches the fixture spike’s `openClaims` logic; UI copy now says so explicitly.
- **Sign-in (not secured):** Local viewer name in `localStorage` only; not written to logs.
- **wf parity:** `check-board.mjs` matches all 16 pages to `fixture/wf-board-reference.txt` (captured from `wf board` at `180d292a` with `pages` → `.workshop/logs`).

## What is still a copy

- `board-core.mjs` duplicated from the fixture spike (intentional; no edits to old spike).
- `fixture/wf-board-reference.txt` is a captured `wf board` text file, not a live subprocess in CI.
- Fallback fixture path when `repo/pages/` is absent (this checkout).
- Stylesheet copied from fixture spike.
- No attention / stale / card columns from full `wf board`.

## What a seated Workshop Manager would still need

- A real run folder with `pages/<addr>/log.jsonl` on disk (or sync from git remotes), not scratch fallback.
- Stable URL + process supervision for the WM host (not ad-hoc `node serve.mjs`).
- Secured sign-in, writer roster, and presence — explicitly out of scope for this framing spike.
- “Lock the door” / compute gate — later stage; not built here.
- Write paths (claims, returns) remain wf-only; WM stays read-only until a later design.
- Optional: poll interval / file watcher / SSE instead of 8s poll; error surfaces when a log is mid-write.

## Checks run

| Check | Result |
|-------|--------|
| `node run-checks.mjs` (fallback fixture) | 2 passed (gen + check) |
| `check-board.mjs` | 16 ok, 0 fail (fixture fallback) |
| `PAGES_DIR=/tmp/wf-pin-180d292/.workshop/logs node check-board.mjs` | 16 ok, 0 fail |
| `wf board` at `180d292a` (local build, pages → logs) | 16 pages; reference saved to fixture |
| Claim rows from live fold | 3 (Cursor-1×2 return, Grok-5 return+lock) |
| `serve.mjs` + `/api/board` | Returns 16 rows from `PAGES_DIR` |
| Manual browser on `http://127.0.0.1:8765/` | See artifacts under `/opt/cursor/artifacts/` |

## Parked questions

- Should WM read only `pages/` or also support legacy `.workshop/logs` with a single config knob?
- When logs arrive via git sync, does WM poll, watch inotify, or subscribe to a future event bus?
- Should the unsecured local name ever be mirrored into wf (probably not without Stage 2 sign-in design)?
- Where does the WM process run relative to the run folder (same machine as Prima vs browser-only)?

Model: Cursor (builder)