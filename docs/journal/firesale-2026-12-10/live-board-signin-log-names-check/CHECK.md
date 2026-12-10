# Live board sign-in log names — checker

**Verdict: pass**

## References

| Role | Branch | Commit |
|------|--------|--------|
| Trial (reviewed) | `firesale/live-board-signin-log-names-2026-12-10` | `48a7f8ff82dce47a84d5e0ef52825577a3ae3652` |
| Parent | `firesale/live-board-two-column-apply-2026-12-10` | `58d754883881a63550959ce9fa6a16823afde29a` |
| Check branch | `firesale/live-board-signin-log-names-check-2026-12-10` | (this commit) |

Diff scope: `scratch/wm-live-board/*` and trial `docs/journal/.../live-board-signin-log-names/NOTE.md` only. No shipped wf source paths changed between parent and trial.

## Stage 2 framing

Workshop Manager Stage 2 covers the four approved goals. Sign-in on the live board remains an unsecured local display name, not secured login. Secured sign-in and “lock the door” are explicitly out of scope for this trial and this check.

## Manual scope checks

| # | Criterion | Result |
|---|-----------|--------|
| 1 | Sign-in area shows a read-only list of distinct `actor` values from the same `pages/*/log.jsonl` data the board already reads (`load-board.mjs` → `logActors`; UI `#log-actors` / `renderLogActors`) | pass |
| 2 | Label states names come from wf page logs and are not the local display name (`Names in wf page logs (from log.jsonl actors — not the local name above)`) | pass |
| 3 | Local sign-in stays unsecured, localStorage-only, not written to any log (banner + `board.js` `STORAGE_KEY`; no POST) | pass |
| 4 | Local name is not a claim; viewer name does not feed `renderClaims`, `claimedBy`, or page fold logic | pass |
| 5 | Book columns remain **Claimed by** and **Lock held by** (separate); old combined column absent | pass |
| 6 | Claims section title remains **Passes with a claim (from log)**; `renderClaims` / `openClaims` fold in `board-core.mjs` unchanged vs parent aside from new `logActorsFromEvents` helper | pass |
| 7 | No wf source change between parent and trial | pass |
| 8 | No password, key, or secured login added | pass |
| 9 | `node scratch/wm-live-board/run-checks.mjs` with fixture pages present (not 0-page fallback) | pass (16 pages) |

**Manual: 9 pass, 0 fail**

## Observations (non-failing)

| Topic | Note |
|-------|------|
| Empty actor list | When there are no actors, `renderLogActors` leaves `<ul>` empty; `styles.css` `.log-actors:empty::before` shows a blank line (nbsp), not a short empty-state message. Acceptable per scope. |
| Non-person actors | Fixture aggregate list includes `wf` alongside human/tool names (e.g. Claude, matthew, prima). Expected for distinct log actors; label already says names come from logs. |

## Automated checks

Command (cwd `scratch/wm-live-board`):

```bash
node run-checks.mjs
```

| Step | Counts |
|------|--------|
| `gen-board-data.mjs` | passed (16 pages from `scratch/wm-board-spike/fixture/pages`) |
| `check-board.mjs` | 16 ok, 0 fail |
| `check-signin-log-names.mjs` | 9 ok, 0 fail |
| **run-checks summary** | **3 passed, 0 failed** |

## Open questions

None.

## Checker actions

- Did not modify trial code on the reviewed commit.
- Did not merge, open a PR, or force-push.
- Pushed only branch `firesale/live-board-signin-log-names-check-2026-12-10` with this `CHECK.md`.