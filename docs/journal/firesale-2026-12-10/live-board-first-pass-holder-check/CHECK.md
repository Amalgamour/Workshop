# Live board — pages by first pass holder (checker)

Read-only checker run · trial code not modified.

| Field | Value |
| --- | --- |
| **Trial branch** | `firesale/live-board-first-pass-holder-2026-12-10` |
| **Trial tip** | `65ff09df95573a9a70a2f497c959890fa7f412d9` |
| **Parent** | `firesale/live-board-entry-count-2026-12-10` @ `36766fe48f3f3f7eb43f4a1a79d543d31793ff46` |
| **Check branch** | `firesale/live-board-first-pass-holder-check-2026-12-10` |
| **Checker** | Cursor |

## Verdict

**PASS**

## Fixture

- Path: `scratch/wm-board-spike/fixture/pages`
- **16** fixture page logs present (required; without them the generator falls back to 0 pages).
- `gen-board-data.mjs` wrote **16 pages** from fixture fallback.

## Command

```text
node scratch/wm-live-board/run-checks.mjs
```

**run-checks: 18 passed, 0 failed**

| Step | ok | fail |
| --- | ---: | ---: |
| `gen-board-data.mjs` | 16 pages | — |
| `check-board.mjs` | 16 | 0 |
| `check-signin-log-names.mjs` | 9 | 0 |
| `check-last-event.mjs` | 24 | 0 |
| `check-step-tally.mjs` | 9 | 0 |
| `check-next-acts.mjs` | 10 | 0 |
| `check-claims-next.mjs` | 8 | 0 |
| `check-claimed-by.mjs` | 10 | 0 |
| `check-lock-held-by.mjs` | 9 | 0 |
| `check-last-event-kind.mjs` | 13 | 0 |
| `check-last-event-actor.mjs` | 13 | 0 |
| `check-prime.mjs` | 10 | 0 |
| `check-pass-count.mjs` | 12 | 0 |
| `check-latest-pass-holder.mjs` | 16 | 0 |
| `check-closed-count.mjs` | 13 | 0 |
| `check-last-log-date.mjs` | 12 | 0 |
| `check-entry-count.mjs` | 19 | 0 |
| `check-first-pass-holder.mjs` | 17 | 0 |

## Manual criteria

1. **Tally panel — Pages by first pass holder** — `index.html` places `first-pass-holder-groups` immediately after `log-entry-count-groups` (lines 85–94). Heading: **Pages by first pass holder**. `board.js` renders via `renderPagesByFirstPassHolder(data.pagesByFirstPassHolder)`.

2. **Grouping rule** — `board-core.mjs`: `firstPassInRow` picks lowest `nn` in `passes`; `firstPassHolderLabelFromRow` maps empty, missing, or em dash (`—`) holder to `none`. `pagesByFirstPassHolderFromRows` excludes unreadable rows and reports `unreadablePages` separately. Fixture: **0** unreadable.

3. **Not latest / claimed / lock** — Section copy states not latest pass holder, step, claimed by, or lock held by. `pagesByLatestPassHolder`, `pagesByClaimedBy`, and `pagesByLockHeldBy` remain separate payload keys and UI sections.

4. **Expected fixture groups** — `check-first-pass-holder.mjs` asserted 7 groups, unreadable 0:

   | Holder | Pages | Count |
   | --- | --- | ---: |
   | Claude | 90.50.10.0702, 90.50.10.0705 | 2 |
   | Codex | 90.50.10.0703, 90.50.10.0704 | 2 |
   | Cursor-1 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0404, 90.50.10.0415, 90.50.10.0701 | 5 |
   | Grok-1 | 90.50.10.0407, 90.50.10.0416 | 2 |
   | Grok-2 | 90.50.10.0408, 90.50.10.0423 | 2 |
   | Grok-3 | 90.50.10.0419 | 1 |
   | none | 90.50.10.0424, 90.50.10.0426 | 2 |

5. **Sanity rows** — Checks passed: `90.50.10.0701` first pass holder **Cursor-1** (latest pass holder Grok-1); `90.50.10.0424` first pass holder **none** (latest Grok-5).

6. **Book columns** — Book table headers unchanged: Page, Step, Claimed by, Lock held by, Next, Log. Claimed by and Lock held by remain separate columns.

7. **Earlier lists** — Pages by log entry count section and `check-entry-count.mjs` (19 ok). `pagesByLogEntryCountFromRows` in `board-core.mjs` still returns `{ groups, readablePages, unreadablePages }` (lines 763–789); new first-pass-holder helpers are appended after it, not a relocation of the log-entry-count return.

8. **wf source** — `git diff 36766fe48f3f3f7eb43f4a1a79d543d31793ff46..65ff09df95573a9a70a2f497c959890fa7f412d9` includes no wf paths.

## Trial diff (parent → tip)

9 files under `scratch/wm-live-board/` plus trial `NOTE.md`; no trial code edits on this check branch.