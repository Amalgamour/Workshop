# Morning report plain scoped — checker pass

**Subject draft (unchanged by this check):** `docs/journal/firesale-2026-12-10/morning-report-plain-scoped/DRAFT.md` on `firesale/morning-report-plain-scoped-2026-12-10` @ `ca13914e80065882980cf49c94db08bd56029512`.

**Comparison baseline:** `docs/journal/firesale-2026-12-10/morning-report-plain-book-goals/DRAFT.md` on `firesale/morning-report-plain-book-goals-2026-12-10` @ `774baf8093473dc6647e98c819bbf702eaffead7`.

**Stale-line inventory (reader guide):** `docs/journal/firesale-2026-12-10/morning-draft-stale-lines/NOTE.md` on `firesale/morning-draft-stale-lines-2026-12-10` @ `615b5cb4d7cf1d47f5bbb24fa95669b6ec6334d6`. (That note’s reader pin targets `morning-report-plain-live-columns`; its stale table still names the same sentences the book-goals draft carried before scoping.)

**Checker branch:** `firesale/morning-report-plain-scoped-check-2026-12-10`.

---

## Verdict

**pass**

---

## Criteria

### 1. Stale sentences scoped to pins or later trials; coverage not dropped

Compared subject to baseline: same **405** lines; `git diff` shows only branch metadata, origin scale timestamps/count, book-header/live-board pin scoping, cross-links to apply trials, removal of the contradictory “does not claim” clause, and closing **What is still proposal** scoping. No sections removed.

| Stale-line note concern | Subject draft response | Lines (subject) |
|-------------------------|------------------------|-----------------|
| Origin count **140** / **02:16:01 EST** | **184** @ **02:52:19 EST**; **184** anchored “for this draft” | 90–91, 98 |
| Two-column “not applied” without apply trial | Proposal branches “not applied **there**”; fixture apply cross-link | 138, 140 |
| Live board one column without pin / apply | **Original** pin @ `d588d3ac`; header-proposal vs apply cross-link | 146, 148 |
| “Nothing is applied” / live unchanged (overbroad) | Colspan note **proposal only**; apply trial implements colspan on separate branch | 156 |
| Goal 2 one-column without pin | Pin @ `d588d3ac` + later apply pointer | 268 |
| Fixture closing over-broad | Scoped to **original** fixture @ `f1a70ad` and live @ `d588d3ac`; later apply paths cited | 390 |
| Meta for earlier “proposed only” sentences | **Earlier sections** paragraph scopes first pins vs later apply | 318–319, 336–337 |

Lines that stay accurate only for named pins retain explicit pins (`f1a70ad`, `d588d3ac`) or section titles (“**As shipped in the spike at `f1a70ad`**” at 134; fixture spike bullet at 250).

**Result:** pass.

### 2. “This draft does not claim the live board was split” removed; split reported on apply branch

Baseline book-goals draft @ `774baf8` still had: “This draft does **not** claim the live board was split.” (baseline ~line 326).

Subject draft: that sentence is **absent**. Same paragraph reports the split on `firesale/live-board-two-column-apply-2026-12-10` @ `58d754883881a63550959ce9fa6a16823afde29a` and repeats apply details at 338–339.

**Result:** pass (subject 326, 334–339).

### 3. Closing spike summary scoped to `f1a70ad` and `d588d3ac`

**What is still proposal** names **original** fixture @ `f1a70ad` (open-passes label, one-column book header) and **original** live board @ `d588d3ac` (one-column book header), then points to **Later trials on separate branches** for apply paths.

**Result:** pass (390).

### 4. Branch count updated from **140**; recount vs copy timestamp

Subject copy: **184** heads @ **2026-12-10 02:52:19 EST** (90–91, 98).

Checker recount on origin: `git ls-remote --heads origin 'firesale/*'` → **185** heads @ **2026-12-10 02:53:21 EST** (~1 minute later, +1 head). Count matches stated snapshot time closely; higher live count is not a fail.

**Result:** pass.

### 5. No new parked questions; no “waits to be unparked”; no “Matthew owes Stage 1 verification”

- No “parked question(s)”, “waits to be unparked”, or “Matthew owes” in subject draft (search).
- Line **36** “unpark summary row” is **NIGHT-INDEX** metadata at a pinned commit, not parked trial work.
- Stage 1 touchpoints (“your own Stage 1 verification”, “not done”, “still open”) match baseline book-goals wording; phrasing is **you still need / verify yourself**, not **Matthew owes**.
- Diff vs baseline does not add new Matthew-action sentences beyond scoping/count edits.

**Result:** pass.

### 6. Settled Stage 2 / goals / lock / sign-in / book layout

| Rule | Subject cites |
|------|----------------|
| Stage 2 = Workshop Manager | 16–17, 64, 264, 344, 370 |
| Four approved goals | 18–26, 66, 264, 344, 370 |
| Lock the door = later unnamed stage, not Stage 2 | 32, 68, 264, 288, 344, 370 |
| Secured sign-in = later work, not Stage 2 | 30, 70, 264, 288, 344, 370 |
| Settled book layout = two columns **Claimed by** / **Lock held by** | 328–329, 344 |

**Result:** pass.

---

## Recorded (non-fail)

**Original live pin “unchanged until later apply trial”** (156): “The **original** live board pin @ `d588d3ac` stayed **unchanged** until the **later apply trial** on `firesale/live-board-two-column-apply-2026-12-10`…” A reader could briefly read this as moving the `d588d3ac` pin itself; context (148, 336–337) makes clear apply work lives on a **separate branch**. Not scored as fail per instructions.

---

## Report

| Item | Value |
|------|--------|
| Checker branch | `firesale/morning-report-plain-scoped-check-2026-12-10` |
| Subject branch @ pin | `firesale/morning-report-plain-scoped-2026-12-10` @ `ca13914e80065882980cf49c94db08bd56029512` |
| Verdict | **pass** |
| Origin `firesale/*` heads (checker) | **185** @ **2026-12-10 02:53:21 EST** |
| Subject draft count (copy) | **184** @ **2026-12-10 02:52:19 EST** |

---

*Model: Cursor (checker)*