# Board spike — claims / who-is-working wording audit

Checker report only. No spike edits. Branch scanned at tip `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` (`firesale/wm-board-spike-2026-12-10`).

## Settled scope (reference)

The claims table lists **every live pass that still has a claim in the log**, including return and review. It is not limited to stored tail `open`. **Claimed by** is the current pass claim. **Lock held by** is a separate lockout. Stage 2 is the Workshop Manager. Lock the door is a later unnamed stage. Secured sign-in is later work, not Stage 2.

## Sources searched

| Area | Paths |
|------|--------|
| Spike UI / logic | `scratch/wm-board-spike/index.html`, `board.js`, `board-core.mjs`, `gen-board-data.mjs`, `check-board.mjs`, `styles.css`, `board-data.js` |
| Spike report | `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` |
| Spike fixture reference | `scratch/wm-board-spike/fixture/wf-board-reference.txt` |
| Live board branch | `origin/firesale/wm-live-board-2026-12-10` — **found**; spike tree matches this tip (no diff on `index.html`, `board.js`, `board-core.mjs`, spike `REPORT.md`). Also checked `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` on that branch. |

Fixture `log.jsonl` files were not quoted here (log prose mentions “open pass” in pack text; not board UI).

---

## Lines / labels that limit the claims table to “open pass” or “open claim”

Wording or identifiers that describe the **who-is-working / claims table** (`#claims-table`) as open-pass-only or open-claim-only. The table **data path** does not filter `tail === "open"` (see settled-scope section below); mismatch is mostly labels and names.

| # | File | Line | Quote |
|---|------|------|--------|
| 1 | `scratch/wm-board-spike/index.html` | 41 | `<section class="open-claims">` |
| 2 | `scratch/wm-board-spike/index.html` | 42 | `Open passes in wf (from log)` |
| 3 | `scratch/wm-board-spike/index.html` | 43 | `Who is working on an open pass according to claim entries — separate from the local name above.` |
| 4 | `scratch/wm-board-spike/board.js` | 33 | `No open passes with a claim in the fixture.` |
| 5 | `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` | 35 | `separate table lists **open claims from the log** (who wf recorded on `claim`).` |
| 6 | `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` | 61 | `3 open claims` |
| 7 | `scratch/wm-board-spike/styles.css` | 114 | `.open-claims {` (styles the claims section titled “Open passes…”) |
| 8 | `scratch/wm-board-spike/board-core.mjs` | 244 | `const openClaims = passes.filter((x) => live(x) && x.claim)` (property name `openClaims`; filter is live+claim, not tail `open`) |
| 9 | `scratch/wm-board-spike/board-core.mjs` | 272 | `openClaims,` (serialized field name consumed by `board.js`) |
| 10 | `scratch/wm-board-spike/board.js` | 25 | `if (row.unreadable || !row.openClaims) continue;` |
| 11 | `scratch/wm-board-spike/board.js` | 26 | `for (const c of row.openClaims) {` |

**Live-board branch only (same spike files as above; one extra design doc line):**

| # | File | Line | Quote |
|---|------|------|--------|
| 12 | `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` | 117 | `Real: who holds an open pass in wf, from the log.` |

**Spike-only limiting lines (table rows 1–11): 11.**  
**Additional on `firesale/wm-live-board-2026-12-10`: 1** (row 12; WM-DEMO design, not implemented in spike HTML).

No spike HTML/JS line was found that filters claims with `tail === "open"` or `step === "open"` only.

---

## Lines that already match settled live-claim scope (implementation or aligned labels)

| File | Line | Quote / behavior |
|------|------|------------------|
| `scratch/wm-board-spike/board-core.mjs` | 56–58 | `function live(pass) { return pass.tail !== "closed" && pass.tail !== "withdrawn"; }` |
| `scratch/wm-board-spike/board-core.mjs` | 244–249 | `passes.filter((x) => live(x) && x.claim)` — includes return/review/etc. while claim remains |
| `scratch/wm-board-spike/board-data.js` | 30–36 | `"openClaims"` entry with `"step": "return"` for `90.50.00.0001` (generated; shows return passes in claims list) |
| `scratch/wm-board-spike/board-data.js` | 365–370 | Same pattern for `90.50.10.0424` (`step` `return`, holder `Grok-5`) |
| `scratch/wm-board-spike/index.html` | 50 | Column header `Claimed by` (claims table) |
| `scratch/wm-board-spike/index.html` | 26 | Step words include `return`, `review` (book board; same log fold) |
| `scratch/wm-board-spike/board-core.mjs` | 240, 258–259 | `claim = cur.claim \|\| "none"`; separate `claimedBy` and `lockHeldBy` on book row |
| `scratch/wm-board-spike/check-board.mjs` | 15 | Regex expects separate `claimed by` and optional `lock held by` in reference lines |
| `scratch/wm-board-spike/fixture/wf-board-reference.txt` | 11 | `claimed by Grok-5 \| lock held by Grok-5 \| step return` |
| `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` | 33 | `who holds the current pass (claimed by)`, optional lock when `lockout` |
| `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` | 178–179 | (live-board branch) **claimed by** / **lock held by** definitions |

---

## Claimed by vs lock held by in the spike UI

| Surface | Separate fields? | Notes |
|---------|------------------|--------|
| Book board (`#board-table`) | **Partially** | Header is `Held / lock` (single column). Cell shows `claimedBy` text plus optional second line `lock: …` from `lockHeldBy` (`board.js` 57–63). Not the D152 pair of column labels “claimed by” / “lock held by”. |
| Claims / who-is-working table (`#claims-table`) | **No** | Columns: Page, Pass, Step, **Claimed by** only. No lock column. |
| Data model (`board-core.mjs`) | **Yes** | `claimedBy` and `lockHeldBy` are distinct properties on each book row. |

**Summary:** The spike keeps claim and lockout separate in data and in the wf reference check, but the book UI merges them under “Held / lock”, and the claims table omits lock entirely.

---

## Branch for this report

| Item | Value |
|------|--------|
| Report branch | `firesale/board-spike-claims-wording-2026-12-10` |
| Parent tip recorded | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` |
| `firesale/wm-live-board-2026-12-10` | **Found** on remote |

Model: Cursor (checker)