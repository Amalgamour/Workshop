# Live board — last log event in Log column (trial)

Trial only. **Not seated, not merged, no PR.** Branch `firesale/live-board-last-event-2026-12-10` starts from `firesale/live-board-signin-log-names-2026-12-10` @ `48a7f8ff82dce47a84d5e0ef52825577a3ae3652`.

## What changed

### Log column (read-only)

- **`scratch/wm-live-board/board-core.mjs`** — each readable book row adds `lastEventKind` and `lastEventActor` (null when the last entry has no non-empty `actor`) from the final log event.
- **`scratch/wm-live-board/board.js`** — Log column still shows entry count and last time; adds a third line with the kind, and `kind · actor` when an actor is present.
- **`scratch/wm-live-board/board-data.js`** — regenerated snapshot includes the new fields.

### Checks

- **`scratch/wm-live-board/check-last-event.mjs`** — for each fixture page log, asserts payload last-event kind/actor match the log tail; fails on 0 pages; asserts sign-in list, book columns, and claims section copy are unchanged.
- **`scratch/wm-live-board/run-checks.mjs`** — runs the new check as a fourth step.

### Unchanged (per scope)

- Step, Claimed by, Lock held by, Next columns and fold logic.
- **Passes with a claim (from log)** section.
- Sign-in: unsecured banner, localStorage-only viewer name, **Names in wf page logs** list.
- Unreadable page rows: still one colspan cell; no last-event line.
- Shipped wf source — not edited.

## Checks

Command: `node scratch/wm-live-board/run-checks.mjs` (from `scratch/wm-live-board/`, fixture pages at `scratch/wm-board-spike/fixture/pages`).

| Step | Result |
|------|--------|
| `gen-board-data.mjs` | passed |
| `check-board.mjs` | 16 ok, 0 fail |
| `check-signin-log-names.mjs` | 9 ok, 0 fail |
| `check-last-event.mjs` | 24 ok, 0 fail |
| **run-checks summary** | **4 passed, 0 failed** |

## Open question (none blocking)

None recorded.

## Status

Trial branch pushed for review only.