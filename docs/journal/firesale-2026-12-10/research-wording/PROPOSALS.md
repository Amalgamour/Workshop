# WM research wording proposals (firesale checker)

**Checker:** Cursor (checker)  
**Date:** 2026-12-10  
**Starting ref:** `cursor/wm-research-2026-12-09` at `8827b915`  
**Sources read (not edited):** `docs/design/wm-research/RESEARCH.md`, `docs/design/wm-research/RESEARCH-TEMPLATES.md`, `origin/firesale/wm-research-review-2026-12-10:docs/journal/firesale-2026-12-10/wm-research-review/REVIEW.md`

This file is **report only**. Every replacement below is marked **Proposal (not applied)**. Research files were not changed.

---

## Recorded pass-cycle authority (brief)

| Layer | Words |
| --- | --- |
| **Recorded pass cycle** | draft → packed → ready → open → return → review → closed |
| **Stored tail** | Stays **pack** after pack and after issue |
| **Display** | **packed** before issue; **ready** after issue until claimed; **open** after claim |
| **Matthew (2026-12-09, t828u)** | Ready is ready for building. Return is after the pass has been completed. |
| **Lock the door (S2-D12)** | Not Stage 2; moved to a **later stage** (unnamed — do not assign here) |

---

## Wording places found

**Count: 6** places in the two research `.md` files where prose shortens the cycle or drops **packed** / **ready** (or replaces **open** with a non-tail label). HTML mirrors the same text; proposals target `.md` only.

---

### W1 — `RESEARCH.md` reuse table (board target words)

**File:** `docs/design/wm-research/RESEARCH.md` (reuse table, Board columns and fields row)

**Current:**
> Target pass words (t828u): draft → packed → ready (issued) → working → …; claimed by; lock held by; step; next. WM-DEMO/wf labels may lag until aligned.

**Issue:** Truncates the chain with `…`, swaps pass tail **open** for **working** (clock/board label, not a recorded tail), and does not state display rules for packed / ready / open.

**Proposal (not applied):**
> Target pass words (t828u): **draft → packed → ready (issued, not claimed) → open → return → review → closed**. Stored tail stays **pack** after pack and after issue. Board display: **packed** before issue; **ready** after issue until claimed; **open** after claim. Columns may also show clock/session labels (e.g. working) as views, not as pass tails. Fields: claimed by; lock held by; step; next. WM-DEMO/wf labels may lag until aligned.

---

### W2 — `RESEARCH-TEMPLATES.md` §3.1 (one status at a time)

**File:** `docs/design/wm-research/RESEARCH-TEMPLATES.md` §3.1

**Current:**
> **Take for us:** one work order = one `05.NN` pass. It is in one state at a time: draft, ready, return, review, or closed (t823u, t828u).

**Issue:** Omits **packed** and **open**; cites t828u but keeps the shorter t823u-style list. **ready** appears without **packed** preceding it in the lifecycle.

**Proposal (not applied):**
> **Take for us:** one work order = one `05.NN` pass. At a time its **recorded** step is one of: **draft, packed, ready, open, return, review, closed** (t828u). **Packed** is sealed, not yet issued; **ready** is issued and ready for building (not claimed); **open** is after claim; **return** is after work is completed. Shorter captions (e.g. t823u) may label board columns but must not erase packed/ready/open from log derivation.

---

### W3 — `RESEARCH-TEMPLATES.md` §3.2 (board columns)

**File:** `docs/design/wm-research/RESEARCH-TEMPLATES.md` §3.2

**Current:**
> - columns from D152: Draft, Ready, Working, Waiting check, Checked, Closed.

**Issue:** No **Packed** (or pre-issue) column/badge; **Working** reads like a pass state instead of the **open** tail (or clock view). **Ready** is present but not tied to “issued, not claimed.”

**Proposal (not applied):**
> - columns from D152, aligned to t828u tails where they map: **Draft**, **Packed** (or pre-issue badge while tail is pack), **Ready** (issued, not claimed), **Open** / **Working** (claimed — pass tail **open**; “Working” only as display/clock overlay), **Waiting check**, **Checked**, **Closed**.

---

### W4 — `RESEARCH-TEMPLATES.md` §3.4 (assignment at Ready)

**File:** `docs/design/wm-research/RESEARCH-TEMPLATES.md` §3.4

**Current:**
> - a pass in Ready has "candidates" (who may claim). Once claimed, it has one holder.

**Issue:** Correct about **ready**, but silent on **packed** before issue and **open** after claim; easy to read as draft → ready with no packed/issue step.

**Proposal (not applied):**
> - after issue, while the pass tail is **ready** (not claimed), it has "candidates" (who may claim). After claim the tail is **open** and it has one holder. While still **packed** (pre-issue), it is not claimable.

---

### W5 — `RESEARCH-TEMPLATES.md` §4.8 (N9 test sentence)

**File:** `docs/design/wm-research/RESEARCH-TEMPLATES.md` §4.8

**Current:**
> With T1 to T5, plus small ones for pack, assignment, and close, the N9 test can run: one pack from Draft to Closed using only templates, checked by someone who did not write them.

**Issue:** **Draft to Closed** collapses the full cycle (drops packed, ready, open, return, review as named steps).

**Proposal (not applied):**
> With T1 to T5, plus small ones for pack, assignment, and close, the N9 test can run: one pack through the full pass cycle (**draft → packed → ready → open → return → review → closed**) using only templates, checked by someone who did not write them.

---

### W6 — `RESEARCH-TEMPLATES.md` §8 conflict K3 (“what we keep”)

**File:** `docs/design/wm-research/RESEARCH-TEMPLATES.md` §8, row K3

**Current:**
> | K3 | 11-30 design (seven states); WF-BOARD (tails draft/pack/open/return/review/closed) | different state lists | **Pass cycle:** draft, ready, return, review, closed (t823u, t828u). "Assigned" and "Working" are board views from the claim and clock, not pass states. |

**Issue:** “What we keep” shortens to five words while the WF-BOARD column already lists **pack** and **open** tails; drops **packed** and **open** from the kept cycle and misaligns with `RESEARCH.md` and t828u.

**Proposal (not applied):**
> | K3 | 11-30 design (seven states); WF-BOARD (tails draft/pack/open/return/review/closed) | different state lists | **Pass cycle (t828u):** draft, packed, ready, open, return, review, closed. **Ready** = issued, ready for building; **return** = after work completed. Stored tail stays pack after pack/issue. "Assigned" and "Working" are board/clock views, not substitutes for **open**. See `RESEARCH.md` §1.1 for the full chain. |

---

## Pass-cycle alignment note (`RESEARCH.md` is mostly correct)

These locations already carry the full chain or the right gloss; **no replacement proposed** unless Matthew wants the same display/tail sentence repeated everywhere:

- `RESEARCH.md` §1.1 — full seven-word cycle with packed / ready / return meanings.
- `RESEARCH.md` Shape B steps — full chain.
- `RESEARCH.md` pass-tails row — packed ≠ ready.

---

## Lock the door vs Stage 2

| Location | What it says | Stage 2? |
| --- | --- | --- |
| `RESEARCH.md` findings §6 | Lock the door not Stage 2; **later stage** (S2-D12) | **No** — correct |
| `RESEARCH.md` §5.1 build order row 7 | Lock the door, writer list, fsync — **Later stage** | **No** — correct |
| `RESEARCH.md` §6 K1 | Lock the door is a later stage | **No** — correct |
| `RESEARCH-TEMPLATES.md` §7.3 | **Later:** … lock the door, hosting | **No** — correct |
| `RESEARCH-TEMPLATES.md` K5 | t832u: lock the door moved to a later stage | **No** — correct |
| `RESEARCH-TEMPLATES.md` K8 | Quotes stale Stage 2 core list “after the door locks”; says sign-in is Stage 2, locking later | **No** — research **does not** seat lock in Stage 2; it flags **external** stale wording |

**Checker note:** Neither research `.md` file schedules **lock the door** as a Stage 2 deliverable. No proposal needed to move lock within research; optional cross-doc fix for `STAGE2-CORE-LIST.md` is out of scope for this pass (see overnight `REVIEW.md` proposal 2).

---

## Parked Director questions

(Parked for Matthew; not decided here.)

### Q1 — Single vocabulary: cores vs log vs board

**Question:** Should every Stage 2-facing doc use the full seven-word recorded cycle, or may cores keep a short caption while the log and derivation use draft / packed / ready / open / return / review / closed?

**Why it matters:** `RESEARCH-TEMPLATES.md` K3 and §3.1 already shorten; `RESEARCH.md` is fuller. WM-DEMO and `wf board` need one derivation spec.

**Options:**
- A. Full seven words everywhere (cores, research, board).
- B. Short core captions; packed/open as tails plus board badges (overnight review suggested default).
- C. Freeze words only in derivation spec (WM-DEMO §6); prose may lag until wf aligns.

**Suggested default:** B.

---

### Q2 — D152 columns vs t828u tails

**Question:** Should the attention board add an explicit **Packed** (pre-issue) column or only a row badge while the stored tail remains pack?

**Why it matters:** `RESEARCH-TEMPLATES.md` §3.2 follows D152 without packed; display rule says packed before issue.

**Options:**
- A. New **Packed** column.
- B. Badge on Draft/Ready rows when tail is pack.
- C. Defer column names until derivation golden tests pass.

**Suggested default:** B for Stage 2 read-only WM; revisit when columns ship.

---

### Q3 — “Working” label on the board

**Question:** Should the board column stay **Working** (D152 habit) or read **Open** to match the pass tail after claim?

**Why it matters:** W1 and W3 conflate clock “working” with pass state; t828u tail after claim is **open**.

**Options:**
- A. Rename column to **Open**.
- B. Keep **Working** with a subtitle “pass tail: open”.
- C. Two rows: pass step vs clock state.

**Suggested default:** B until punch clock and claim are both on the board.

---

### Q4 — Which later stage owns lock the door

**Question:** Which stage (name/number) owns **lock the door**, writer list, and fsync after S2-D12?

**Why it matters:** Research correctly defers lock but cannot schedule dependencies until the stage is named.

**Options:**
- A. Next stage after Stage 2 framing (Matthew names it).
- B. Same stage as secured sign-in / writer hardening.
- C. Hold until Stage 2 WM read path is accepted.

**Suggested default:** C for scheduling; A/B when Matthew names the stage (do not invent the name here).

---

### Q5 — Primary alignment doc between the pair

**Question:** Should `RESEARCH.md` be the normative pass-cycle wording for the pair, with `RESEARCH-TEMPLATES.md` required to cross-reference it in K3 and §3.1?

**Why it matters:** Overnight review noted internal drift; this firesale pass found six concrete spots in the templates doc plus one ellipsis/working line in `RESEARCH.md`.

**Options:**
- A. `RESEARCH.md` primary; templates doc cites it wherever cycle words appear.
- B. Merge into one file later; until then duplicate full chain in both.
- C. Leave as proposals only until Matthew seats WM wording.

**Suggested default:** A for editor guidance; seating still Matthew’s call.

---

## Cross-reference

Overnight review: `origin/firesale/wm-research-review-2026-12-10` → `docs/journal/firesale-2026-12-10/wm-research-review/REVIEW.md` (read, not edited). Its parked P1–P4 overlap Q1–Q3 above; Q4–Q5 are additive from this wording pass.

---

Model: Cursor (checker)