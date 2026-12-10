# Morning draft — stale lines inventory

**Trial only.** This note does not edit `morning-report-plain-live-columns/DRAFT.md`.

**Reader pin:** `firesale/morning-report-plain-live-columns-2026-12-10` @ `b5f68da61f33c7aa934a26552df48270d3ebab60` (draft file as committed on that branch).

**This note branch:** `firesale/morning-draft-stale-lines-2026-12-10`.

**Settled framing (unchanged):** Stage 2 is the Workshop Manager and the four approved goals. Lock the door is a later unnamed stage. Secured sign-in is later work, not Stage 2. Settled book layout is two columns: **Claimed by** and **Lock held by**.

**Current `firesale/*` scale on origin:** As of **2026-12-10 02:47:55 EST**, **`git ls-remote --heads origin 'firesale/*'`** returns **179** branch heads (draft § Scale on origin still says **140** at **02:16:01 EST**).

---

## Stale sentences (read whole draft top to bottom)

For each row: draft line number, quoted sentence (or tight clause), what is true now for a reader who also read the later sections (and current origin where noted), and whether the draft already marks the line as describing only an earlier pin.

| Line | Quote | True now | Draft already says earlier pin? |
|------|-------|----------|--------------------------------|
| 90–91 | As of **2026-12-10 02:16:01 EST**, origin has **140** remote `firesale/*` branch heads. The count keeps rising while the fire sale continues. | Origin has **179** heads as of **2026-12-10 02:47:55 EST**; the sale is still adding branches. | **Partially** — timestamps the snapshot; line 98 anchors **140** to “this draft” but no later section updates the count. |
| 98 | **140** is the count for this draft. | Same as above; **179** is current on origin unless the draft is re-pinned. | **Yes** — “for this draft,” not “current on origin at read time.” |
| 122 | A **seventh** proposal would change only the **book** table header from **Held / lock** to **Claimed by / lock held by**. That is **still one column** with a slash between two phrases. It is **not** two columns. | **Settled** book layout is **two** columns (**Claimed by** / **Lock held by**), per § Later results — fixture board two-column apply and closing settled wording (lines 328–329). The seventh one-column slash item is **not** the settled layout. A **later trial** applied two columns on `firesale/board-spike-two-column-apply-2026-12-10`. | **Yes** for spike @ `f1a70ad` (“Spike source unchanged. Proposed copy not applied.”); **no** for settled layout or the apply trial story. |
| 134 | **As shipped in the spike at `f1a70ad`:** the book table still has **one** header, **Held / lock**. | Still true on the **named** spike pin; **not** true on `firesale/board-spike-two-column-apply-2026-12-10`, which splits the header (draft lines 320–321). | **Yes** — explicitly “as shipped in the spike at `f1a70ad`.” |
| 136 | **Label-fix seventh item (not applied):** one `<th>` titled **Claimed by / lock held by**. Still **one column**. | One-column slash is **not** the settled layout; two-column apply trials supersede for implementer direction (lines 328–329, 320–321). | **Yes** — “not applied” and label-fix context. |
| 138 | **Two-column proposal (not applied):** replace **Held / lock** with **two** headers — **Claimed by** and **Lock held by**. | **Applied** on fixture path: `firesale/board-spike-two-column-apply-2026-12-10` (lines 318–321). Wording “not applied” is wrong for the **later trial**; still true only on branches that never took the apply commit. | **No** — section title says “proposed only”; later § Later results — fixture board two-column apply contradicts without cross-link at line 138. |
| 140 | Spike HTML, JS, CSS, spike `REPORT.md`, and design docs remain **unchanged** on these trial branches. | The **apply** branches (`board-spike-two-column-apply`, `live-board-two-column-apply`, claims follow-ons) **did** change spike HTML/JS on **separate** branches; original pins @ `f1a70ad` / live pin @ `d588d3ac` remain unchanged. | **Partially** — “these trial branches” means proposal branches, not the later apply branches the draft adds later. |
| 146 | On the **live** board (`firesale/wm-live-board-2026-12-10`), the book table header is still **one column**: **Held / lock**. | True on pin @ `d588d3ac`; **false** on `firesale/live-board-two-column-apply-2026-12-10`, which splits the header (lines 338–339). | **Partially** — names the live board branch but not commit pin; lines 336–337 later say one-column sentences refer to @ `d588d3ac`. |
| 148 | That layout is **proposed only**. The **live board is unchanged**. | Two-column layout is **applied** on `firesale/live-board-two-column-apply-2026-12-10` (§ Later results — live board two-column apply). “Unchanged” is true only for the **original** live pin, not for the whole live-board trial line. | **No** — “proposed only” / “unchanged” is superseded by lines 334–348 without a forward note at line 148. |
| 156 | **Nothing is applied.** The **live board is unchanged**. | Colspan/book layout **were applied** on the live apply branch; empty-colspan note is **proposal/checker** only on its branch, while apply branch implements colspan (lines 338–339). | **No** at line 156 (same as 148). |
| 250 | Claims section still labeled **open passes** while data lists **live** passes with a **claim**. | True for spike @ `f1a70ad`; on `firesale/board-spike-two-column-claims-2026-12-10` the claims heading is retargeted (lines 324–325). Closing line 366 generalizes “Spike UI” without that pin split. | **Yes** — cites `f1a70ad` in the same bullet. |
| 268 | The book header is still **one column**, **Held / lock**. | True for live board @ `d588d3ac`; **two columns** on `firesale/live-board-two-column-apply-2026-12-10`. Settled layout is two columns (lines 344, 328–329). | **No** in this § Live board vs four goals note — no pin on this sentence; remedied only retroactively at lines 336–337. |
| 326 | The **live** board book header is still **one column**, **Held / lock**, unless a **later** trial on the live path says otherwise. | **Later trial exists** (lines 334–338); reader must not stop at “still one column” without reading § Later results — live board two-column apply. | **Yes** — “unless a later trial … says otherwise,” then the draft says otherwise. |
| 326 | This draft does **not** claim the live board was split. | The draft **does** report the split on `firesale/live-board-two-column-apply-2026-12-10` (lines 334–339). | **No** — contradicted by a later section in the same draft. |
| 366 | Spike UI still says **open passes**. Spike book header is still **one column** (**Held / lock**). | **Over-broad** after fixture/live **apply** trials: apply branches use two-column book headers; fixture claims labels were updated on `board-spike-two-column-claims-2026-12-10`. Original spikes @ `f1a70ad` and live @ `d588d3ac` still match the one-column / open-passes picture. | **No** — closing summary does not scope to original pins or “unless apply branch.” |

**Stale line count (table rows):** **15** (lines 90–91 counted as one logical stale unit with 98).

### Lines that call out staleness inside the draft (not counted above)

- **286–287** — The sign-in framing **open work** / **open passes** wording is explicitly labeled **stale** in the same paragraph; the settled rule follows immediately.

### Lines that stay accurate for named pins only (reader needs later meta-sections)

Sections **318–319** and **336–337** tell the reader that earlier “proposed only / not applied / one column” sentences describe **first pins** and that **later trials on separate branches** applied two-column book layout. Without reading those sections, lines **138**, **148**, **156**, **268**, and **366** read as stale.

---

## Matthew — parked work, verification, waiting (not stale inventory; separate list)

Sentences that hand Matthew work, say something waits, or say he owes Stage 1 verification:

| Line | Quote |
|------|-------|
| 46 | Your touchpoints are **new rulings**, **your own Stage 1 verification**, and **Stage 1 go / hold / redo** after that. |
| 56–57 | You still need your own **Stage 1 verification** by **running wf**. That verification is **not done**. |
| 58 | After that, your touch on Stage 1 is **go, hold, or redo**. |
| 60 | New rulings are your other required touchpoints. |
| 78 | **You still verify Stage 1 yourself** on Windows PowerShell. |
| 80–82 | This draft does **not** report that verification as done. Your **go**, **hold**, or **redo** on Stage 1 is **still open**. |
| 181 | Sets 7–8 wait on `wf build`, which is not on the pin. |
| 374–377 | Run **Stage 1 verification** on Windows when you choose. Then **go**, **hold**, or **redo** on Stage 1. |
| 378 | New rulings from you still gate what seats next. |

---

## Report

| Item | Value |
|------|--------|
| Branch | `firesale/morning-draft-stale-lines-2026-12-10` |
| Tip (after commit) | `4c926898d18357f26cc0cf2ef373c3b23c443ed6` |
| Stale entries (table) | **15** |
| `firesale/*` heads on origin | **179** @ **2026-12-10 02:47:55 EST** |

---

*Model: Cursor (builder)*