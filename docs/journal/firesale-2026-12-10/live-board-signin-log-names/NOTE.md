# Live board — wf log actor names in sign-in (trial)

Trial only. **Not seated, not merged, no PR.** Branch `firesale/live-board-signin-log-names-2026-12-10` starts from `firesale/live-board-two-column-apply-2026-12-10` @ `58d754883881a63550959ce9fa6a16823afde29a`.

## What changed

### Sign-in section

- **`scratch/wm-live-board/index.html`** — read-only `<ul id="log-actors">` under the local **Who is looking** field, labeled **Names in wf page logs (from `log.jsonl` actors — not the local name above)**.
- **`scratch/wm-live-board/board.js`** — `renderLogActors(data.logActors)` on each board refresh; empty list leaves the `<ul>` blank (CSS shows a short empty line).
- **`scratch/wm-live-board/styles.css`** — compact list styling for `.log-actors`.

### Data (read path only)

- **`scratch/wm-live-board/board-core.mjs`** — `logActorsFromEvents()` collects distinct non-empty `actor` strings from one log.
- **`scratch/wm-live-board/load-board.mjs`** — `loadBoardPayload()` adds top-level `logActors` aggregated from the same `pages/*/log.jsonl` files the book already reads (skips unreadable lines).

### Unchanged (per scope)

- Unsecured sign-in banner and localStorage-only viewer name; no password, key, or secured login.
- Book table **Claimed by** / **Lock held by** columns and fold fields in `board-core.mjs`.
- **Passes with a claim (from log)** section wording and scope.
- Shipped wf source — not edited.

## Checks

Command: `node scratch/wm-live-board/run-checks.mjs` (from `scratch/wm-live-board/`).

| Step | Result |
|------|--------|
| `gen-board-data.mjs` | passed |
| `check-board.mjs` | 16 ok, 0 fail |
| `check-signin-log-names.mjs` | 9 ok, 0 fail |
| **run-checks summary** | **3 passed, 0 failed** |

`check-signin-log-names.mjs` asserts: `logActors` matches independent scan of page logs; sign-in still not secured; wf log label present; book columns and claims title unchanged; UI still localStorage + GET poll only (no POST).

## Open question (none blocking)

None recorded.

## Status

Trial branch pushed for review only.