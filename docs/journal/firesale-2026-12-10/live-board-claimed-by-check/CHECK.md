# Live board claimed-by trial — checker report

**Verdict: PASS**

| Field | Value |
| --- | --- |
| Trial branch | `firesale/live-board-claimed-by-2026-12-10` |
| Trial tip (reviewed) | `df0c996286fcbe4fc5c457c92977621ce6accab2` |
| Trial parent | `firesale/live-board-claims-next-2026-12-10` @ `e6574f58be043f86a8e04717aae5b739a0650624` |
| Checker branch | `firesale/live-board-claimed-by-check-2026-12-10` |
| Checker tip | Commit on `firesale/live-board-claimed-by-check-2026-12-10` that adds this file; **parent** is trial tip `df0c996286fcbe4fc5c457c92977621ce6accab2` |
| Seated / merged | No — trial only |

## 1. Diff scope (trial tip vs parent)

`git diff e6574f58..df0c9962 --stat`:

- `docs/journal/firesale-2026-12-10/live-board-claimed-by/NOTE.md` (new)
- `scratch/wm-live-board/board-core.mjs`
- `scratch/wm-live-board/board-data.js` (`pagesByClaimedBy` snapshot added)
- `scratch/wm-live-board/board.js`
- `scratch/wm-live-board/check-claimed-by.mjs` (new)
- `scratch/wm-live-board/index.html`
- `scratch/wm-live-board/load-board.mjs`
- `scratch/wm-live-board/run-checks.mjs`
- `scratch/wm-live-board/styles.css`

No paths outside `scratch/wm-live-board/` and the trial journal note. `git diff e6574f58..df0c9962 -- '**/wf/**'` produced no changes — **wf source did not change**.

## 2. Fixture

`scratch/wm-board-spike/fixture/pages/` present with **16** page directories (one `log.jsonl` each). `run-checks` reported: `16 pages from …/fixture/pages (fixture fallback — no repo pages/)`.

## 3. `node scratch/wm-live-board/run-checks.mjs` (repo root, at trial tip)

| Step | Result |
| --- | --- |
| `run-checks` | **8 passed, 0 failed** |
| `check-board` | 16 ok, 0 fail |
| `check-signin-log-names` | 9 ok, 0 fail |
| `check-last-event` | 24 ok, 0 fail |
| `check-step-tally` | 9 ok, 0 fail |
| `check-next-acts` | 10 ok, 0 fail |
| `check-claims-next` | 8 ok, 0 fail |
| `check-claimed-by` | 10 ok, 0 fail |

Matches expected counts from the trial note.

## 4. Independent `claimedBy` grouping

Grouped readable rows via `load-board.mjs` (not `check-claimed-by.mjs`):

| Claimed by | Pages |
| --- | --- |
| `Cursor-1` | `90.50.00.0001`, `90.50.10.0403` |
| `Grok-5` | `90.50.10.0424` |
| `none` | `90.50.10.0404`, `90.50.10.0407`, `90.50.10.0408`, `90.50.10.0415`, `90.50.10.0416`, `90.50.10.0419`, `90.50.10.0423`, `90.50.10.0426`, `90.50.10.0701`, `90.50.10.0702`, `90.50.10.0703`, `90.50.10.0704`, `90.50.10.0705` |

Unreadable pages: **0**.

`board-core.mjs` documents that `pagesByClaimedByFromRows` uses `claimedBy` only and does not use lock held by. Fixture row `90.50.10.0424` has `claimedBy: Grok-5` and `lockHeldBy: Grok-5`; grouping is by claim field, not lock.

## 5. UI / columns (trial tip `index.html` + checks)

- Book table headers: **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log** — separate Claimed by and Lock held by columns confirmed; `check-signin-log-names` and `check-claimed-by` assert book columns unchanged.
- Claims table: **Page**, **Pass**, **Step**, **Claimed by**, **Next** — Next column present (`check-claims-next`).
- Tally panel: pass counts, pages by current step, unreadable footer, **Pages by next act**, **Pages by claimed by** (after next act; muted text states lock held by is not used).
- Sign-in banner and wf log actors list remain in `index.html`.

## 6. Trial status

Trial scratch on branch `firesale/live-board-claimed-by-2026-12-10` only; not seated; not merged into main.

---

Model: Cursor (checker)