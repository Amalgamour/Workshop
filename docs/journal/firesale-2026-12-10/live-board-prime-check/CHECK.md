# Live board prime trial — independent check

Read-only review. Trial branch not edited.

| Field | Value |
| --- | --- |
| **Trial branch** | `firesale/live-board-prime-2026-12-10` |
| **Trial tip** | `a09cd626bac05292ecd20e7c6d37e46410c51aee` |
| **Parent** | `firesale/live-board-last-event-actor-2026-12-10` @ `80309fd6c00383fa88b55c9556763b7f4888832e` |
| **Check branch** | `firesale/live-board-prime-check-2026-12-10` |

## Verdict: **PASS**

All pass criteria satisfied.

---

### 1. Diff scope (parent → trial tip)

`git diff --name-only 80309fd6..a09cd626` (9 files):

- `docs/journal/firesale-2026-12-10/live-board-prime/NOTE.md` (journal note)
- `scratch/wm-live-board/board-core.mjs`
- `scratch/wm-live-board/board-data.js` (generated snapshot)
- `scratch/wm-live-board/board.js`
- `scratch/wm-live-board/check-prime.mjs`
- `scratch/wm-live-board/index.html`
- `scratch/wm-live-board/load-board.mjs`
- `scratch/wm-live-board/run-checks.mjs`
- `scratch/wm-live-board/styles.css`

No paths under `wf/`. No other product source outside live-board scratch and journal.

---

### 2. Fixture pages (16 directories)

`scratch/wm-board-spike/fixture/pages` contains **16** page directories (each with `log.jsonl`):

`90.50.00.0001`, `90.50.10.0403`, `90.50.10.0404`, `90.50.10.0407`, `90.50.10.0408`, `90.50.10.0415`, `90.50.10.0416`, `90.50.10.0419`, `90.50.10.0423`, `90.50.10.0424`, `90.50.10.0426`, `90.50.10.0701`, `90.50.10.0702`, `90.50.10.0703`, `90.50.10.0704`, `90.50.10.0705`.

---

### 3. `run-checks.mjs`

From `scratch/wm-live-board/`:

```
node run-checks.mjs
```

Exit code **0**. Summary: `run-checks: 12 passed, 0 failed`.

Suites included (all passed): `check-board`, `check-signin-log-names`, `check-last-event`, `check-step-tally`, `check-next-acts`, `check-claims-next`, `check-claimed-by`, `check-lock-held-by`, `check-last-event-kind`, `check-last-event-actor`, **`check-prime`** (10 ok, 0 fail).

Payload built from fixture: 16 pages (`fixture fallback — no repo pages/`).

---

### 4. Independent prime grouping (not claimedBy / lockHeldBy / lastEventActor)

Recomputed with `pagesByPrimeFromRows(loadBoardPayload().rows)`:

| Prime | Count | Pages |
| --- | ---: | --- |
| `Claude` | 1 | `90.50.10.0426` |
| `prima` | 15 | all other fixture pages (see NOTE.md table) |

Unreadable pages: **0**. Missing prime would group as `none` (per `board-core.mjs`); none on fixture.

`check-prime.mjs` fixture expectations match the above; payload `pagesByPrime` matches `pagesByPrimeFromRows(rows)`.

Contrast: `pagesByLastEventActorFromRows` yields **5** groups (prima, wf, Claude, Grok-5, matthew) — different axis from prime.

---

### 5. UI order and book columns

`index.html`:

- Earlier tally lists preserved (pass counts, pages by step, next act, claimed by, lock held by, last event kind, **last event actor**).
- **Pages by prime** block (`id="prime-groups"`, `id="prime-list"`) immediately **after** **Pages by last event actor** and before the book table.

Book table headers unchanged: **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log** (no `Held / lock` merge).

`board.js` `applyData` renders `pagesByLastEventActor` then `pagesByPrime`.

---

### 6. `pagesByLastEventActorFromRows` still works

`check-last-event-actor`: 13 ok, 0 fail — payload `pagesByLastEventActor` matches `pagesByLastEventActorFromRows(rows)`; 5 actor groups on fixture; UI wiring present.