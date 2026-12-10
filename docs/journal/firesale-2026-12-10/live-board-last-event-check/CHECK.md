# Live board last-event trial — checker report

**Verdict: pass**

Checker branch `firesale/live-board-last-event-check-2026-12-10` reviews trial `firesale/live-board-last-event-2026-12-10` @ `daae2630484579fe8b1eb6c66f772fa93d727d41` against parent `firesale/live-board-signin-log-names-2026-12-10` @ `48a7f8ff82dce47a84d5e0ef52825577a3ae3652`.

Trial code was not edited on this branch.

## Scope diff (parent → trial)

| Area | Result |
|------|--------|
| Shipped wf source | No changes (only `scratch/wm-live-board/*` and trial `NOTE.md`) |
| Fold / book columns (Step, Claimed by, Lock held by, Next) | Logic unchanged; per-fixture comparison of those fields + entries + lastTime + unreadable matches parent on all 16 fixture pages |
| Claims section title | Still **Passes with a claim (from log)** |
| Sign-in | Still warns **Sign-in is not secured.**; **Names in wf page logs** list (`log-actors`) unchanged |
| Unreadable rows | Still single colspan cell; no last-event line in `board.js` |
| Log column | Adds `lastEventKind` / `lastEventActor` in payload; `logCell` shows entries, last time, then kind (+ ` · actor` when present) |
| Writes | No log writes from UI; checks are read-only |

## Automated checks

Command (from `scratch/wm-live-board/`, fixture pages at `scratch/wm-board-spike/fixture/pages`, 16 page logs — not 0-page fallback):

```bash
node run-checks.mjs
```

| Step | Counts |
|------|--------|
| `run-checks` summary | **4 passed, 0 failed** |
| `check-board.mjs` | **16 ok**, 0 fail |
| `check-signin-log-names.mjs` | **9 ok**, 0 fail |
| `check-last-event.mjs` | **24 ok**, 0 fail |

**Prima rerun:** Confirmed — same numbers (4 passed, 0 failed; 16 / 9 / 24 ok).

## Manual / recorded notes

### Page `90.50.10.0423` — grant tail vs step

Fixture log has **23** JSONL events; the final entry is `kind: grant`, `actor: matthew`, `seq: 23` (after pass-2 `close` at seq 22). Showing **grant · matthew** in the Log column is **accurate** as the last log line.

The fold still ignores `face` and `grant` for step (they fall through `default` in `applyEvent`). This page’s book row correctly shows **step: none** (both passes closed) and **next** pointing at a new 06/draft, while the Log column may show **grant** as the last event.

### Empty logs and unreadable rows

`foldPage` treats an empty event list as unreadable (`the log is empty (no init entry)`). Readable rows require a successful parse and fold; payload rows then include `lastEventKind` from the final event. Unreadable rows keep `unreadable` set and do not render a last-event line.

## Open questions

None.