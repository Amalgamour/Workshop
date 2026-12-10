# Board spike claims wording — independent checker

Checker only. No spike edits. No PR.

## Run metadata

| Item | Value |
|------|--------|
| Checker branch | `firesale/board-spike-claims-wording-check-2026-12-10` |
| Parent branch | `firesale/board-spike-claims-wording-2026-12-10` |
| Parent tip (observed) | `cb6f5c87939ea4c7388288aa02146c7b18d18180` |
| LIST.md audited | `docs/journal/firesale-2026-12-10/board-spike-claims-wording/LIST.md` on parent tip |
| Spike scan ref | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` (`firesale/wm-board-spike-2026-12-10`) |
| Live board tip (observed) | `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` (`origin/firesale/wm-live-board-2026-12-10`) |

Settled scope (same as LIST): claims table = every **live** pass with a **claim** in the log (includes return and review, not only stored tail `open`). **Claimed by** and **lock held by** are separate in data.

Verification method: `git show <commit>:path` with `nl -ba` for line numbers; `git grep` on `f1a70ad` over spike UI paths (fixture logs excluded).

---

## LIMITING lines — file / line / quote match

Scanned at `f1a70ad` unless noted. **Kind:** visible label (user-facing copy), report sentence (journal only), internal (class name, identifier, or non-UI code).

| LIST # | Match? | Kind | Notes |
|--------|--------|------|--------|
| 1 | **Yes** | internal | `index.html:41` exactly `<section class="open-claims">` |
| 2 | **Yes** | visible label | `index.html:42` h2 `Open passes in wf (from log)` |
| 3 | **Yes** | visible label | `index.html:43` muted paragraph; quote matches full line |
| 4 | **Yes** | visible label | `board.js:33` empty-state `<td>` text |
| 5 | **Yes** | report sentence | `REPORT.md:35` bullet; quote matches substring with bold markers |
| 6 | **Yes** | report sentence | `REPORT.md:61` manual check row; `3 open claims` substring exact |
| 7 | **Yes** | internal | `styles.css:114` `.open-claims {` |
| 8 | **Yes** | internal | `board-core.mjs:244` `openClaims` + `live(x) && x.claim` filter |
| 9 | **Yes** | internal | `board-core.mjs:272` serialized field `openClaims,` |
| 10 | **Yes** | internal | `board.js:25` property `row.openClaims` |
| 11 | **Yes** | internal | `board.js:26` `row.openClaims` iteration |
| 12 | **Yes** | report sentence | On `d588d3a`, `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md:117` contains `Real: who holds an open pass in wf, from the log.` (design doc, not spike HTML) |

**Live-board spike tree:** `git diff f1a70ad d588d3a` — no diff on `index.html`, `board.js`, `board-core.mjs`, or spike `REPORT.md`. Rows 1–11 identical on both refs.

No limiting line cited in LIST had a wrong file, line number, or quote at the recorded commits.

---

## Claims data path (`board-core.mjs`)

At `f1a70ad`:

```56:58:scratch/wm-board-spike/board-core.mjs
function live(pass) {
  return pass.tail !== "closed" && pass.tail !== "withdrawn";
}
```

```244:249:scratch/wm-board-spike/board-core.mjs
  const openClaims = passes.filter((x) => live(x) && x.claim).map((x) => ({
    pass: `05.${String(x.nn).padStart(2, "0")}`,
    holder: x.claim,
    step: displayTail(x),
    next: passNext(p, x),
  }));
```

**Confirmed:** The claims list is filtered with `live(x) && x.claim`, not `tail === "open"`. Any non-closed, non-withdrawn pass that still has `claim` is included — **return** and **review** (and other live tails) when a claim remains.

**Fixture evidence:** `board-data.js` at `f1a70ad` includes `openClaims` entries with `"step": "return"` (e.g. pages `90.50.00.0001` lines 30–36, `90.50.10.0424` lines 365–370).

No spike HTML/JS filter on `tail === "open"` for `#claims-table` rendering (`board.js` only flattens `row.openClaims`).

---

## Book board header — claimed by vs lock held by

At `f1a70ad` `index.html`:

- Book table header column: **`Held / lock`** (single column, line 32).
- Claims table header: **`Claimed by`** only (line 50); no lock column.

`board-core.mjs` sets separate fields `claimedBy` (line 258) and `lockHeldBy` (line 259).

`board.js` renders one book cell: `claimedBy` text plus optional `<div class="muted">lock: …</div>` from `lockHeldBy` (lines 57–63).

**Confirmed:** Data model keeps claim and lockout separate; book UI **combines** them under **Held / lock**; claims table shows **Claimed by** only and omits lock.

---

## Aligned-scope lines (LIST second table)

Spot-checked at `f1a70ad`; all cited quotes and line numbers match:

| Area | Result |
|------|--------|
| `live()` + filter | Lines 56–58, 244–249 as above |
| `board-data.js` return in `openClaims` | Lines 30–36, 365–370 |
| `Claimed by` / step words on book board | `index.html` 26, 50 |
| `claimedBy` / `lockHeldBy` in core | `board-core.mjs` 240, 258–259 |
| `check-board.mjs` regex | Line 15: separate `claimed by` and optional `lock held by` |
| `wf-board-reference.txt` | Line 11 sample with both fields |
| `REPORT.md` claimed-by wording | Line 33 matches |
| Design doc claimed/lock defs on live board | `d588d3a` lines 178–179 match LIST quotes |

---

## Visible open-pass / open-claim labels LIST missed

Search at `f1a70ad`:

```text
git grep -n -i 'open pass\|open claim' f1a70ad -- scratch/wm-board-spike ':(exclude)scratch/wm-board-spike/fixture/**' docs/journal/firesale-2026-12-10/wm-board-spike/
```

Hits are exactly LIST rows 2–6 (plus class name `open-claims` on line 41, covered as row 1). No additional **visible** claims-table copy limiting scope to open-pass-only was found.

**Not counted as missed:** Book-board helper text `index.html:26` explains the display step word **open (claimed)**; it describes the main board step column, not the `#claims-table` scope. Fixture `log.jsonl` prose is out of board UI scope (per LIST).

---

## Verdict

**pass**

LIST.md line citations, quotes, settled-scope characterization (live+claim includes return/review), book **Held / lock** vs separate data fields, and the live-board-only design-doc row are accurate at the recorded tips. No missed visible claims-table limiting labels beyond the listed set.

Model: Cursor (checker)