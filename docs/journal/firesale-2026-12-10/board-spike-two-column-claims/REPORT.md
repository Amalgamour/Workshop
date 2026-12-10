# Board spike — two-column apply + claims labels (trial)

Trial implementation only. **Not seated, not merged, no pull request.**

## Run metadata

| Item | Value |
|------|--------|
| Branch | `firesale/board-spike-two-column-claims-2026-12-10` |
| Started from | `firesale/board-spike-two-column-apply-2026-12-10` @ `6b40eecc39901e1616ff2ddab99475e9d573fffd` |
| Two-column book header | Already on parent apply branch; passed `node scratch/wm-board-spike/check-board.mjs` at `f3e3ce247c775c86a09e02a46729d3d6e4eb4a3f` |
| Claims copy source | `docs/journal/firesale-2026-12-10/board-spike-claims-label-fix/NOTE.md` on `firesale/board-spike-claims-label-fix-2026-12-10` @ `7c286af546805e45b3ab54362e4aad75ef732474` (rows 1–3 only; fetched for read; not merged) |

## What changed

Applied **three** user-facing claims-section label replacements from the claims-label-fix note. Did **not** apply note rows 4–6 (parent spike `REPORT.md`, design doc). Did **not** revert the two-column book header: **Claimed by** and **Lock held by** remain separate columns on `#board-table` (`index.html` lines 32–33).

### Replacements

| # | File | Lines | Before | After |
|---|------|-------|--------|-------|
| 1 | `scratch/wm-board-spike/index.html` | 43 | Open passes in wf (from log) | **Live passes with a claim in wf (from log)** |
| 2 | `scratch/wm-board-spike/index.html` | 44 | Who is working on an open pass according to claim entries — separate from the local name above. | **Who wf recorded on each live pass that still has a claim — separate from the local viewing name above.** |
| 3 | `scratch/wm-board-spike/board.js` | 33 | No open passes with a claim in the fixture. | **No live passes with a claim in the fixture.** |

### Unchanged (by instruction)

- `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` — not edited.
- Parent `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` — not edited.
- Claims data, fold logic, fixture logs, wf source, `scratch/wm-live-board`, `board-core.mjs`, `gen-board-data.mjs`, `board-data.js` — not modified.
- Internal ids such as `open-claims` / `openClaims` — not renamed.
- `#claims-table` column headers and `renderClaims` row shape — unchanged (still Page, Pass, Step, Claimed by).
- Sign-in banner — local, unsecured display name only. Stage 2 is the Workshop Manager; lock the door is a later unnamed stage; secured sign-in is later work.

### Scope reminder (claims table)

The who-is-working table lists every **live** pass that still has a **claim** in the log (includes **return** and **review**, not only stored tail `open`).

## Checks

| Command | Result |
|---------|--------|
| `node scratch/wm-board-spike/check-board.mjs` | **16 ok, 0 fail**, 16 rows |

## Status

Trial only — not seated, not merged into main or the parent apply branch, no pull request from this run.