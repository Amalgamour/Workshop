# Research pass-state and pass-cycle lines

**Branch:** `firesale/research-pass-cycle-list-2026-12-10` (from `firesale/morning-report-combined-later-check-2026-12-10` @ `95760615baadd06298486fe593d464df855db8af`).

**Sources read (not edited):** `cursor/wm-research-2026-12-09` @ `8827b915befd1e2031049654bb3082734df2d974`

- `docs/design/wm-research/RESEARCH.html`
- `docs/design/wm-research/RESEARCH-TEMPLATES.html`

**Settled pass cycle (reporting reference):** draft → packed → ready → open → return → review → closed. Stored tail stays **pack** after pack and after issue; display is packed before issue, ready after issue until claimed, open after claim. Claims table lists every live pass that still has a claim (including return and review). **Claimed by** and **lock held by** are separate fields.

**Assessment key**

| Code | Meaning |
|------|---------|
| **Match** | Lists all seven settled pass states (packed and open included). |
| **Omit** | Names a pass-state list or cycle but leaves out **packed** and/or **open**, or uses only a subset. |
| **Separate** | Keeps **claimed by** and **lock held by** as two fields (matches settled). |
| **Release** | Releases claim and lock in one wf step on return; does **not** merge the two display fields. |

Nothing here is merged or seated. No pull request.

---

## `RESEARCH.html`

| Line | Quoted words | Assessment |
|------|----------------|------------|
| 82 | “Claim, **return**, check, **close** stay on the log.” | **Omit** — names return and close only; no packed or open. |
| 132 | “…collect hand-back at **return** step…” (`aria-label` on SVG) | **Omit** — names return step only. |
| 146 | “side: hand-back · when: **return** · lands-on: 05” | **Omit** — names return only. |
| 153 | “**draft → packed → ready** (issued, not claimed) **→ open → return → review → closed**. Packed is sealed, not issued; ready is issued, not claimed; return is after work is done.” | **Match** — full settled cycle. |
| 222 | “**return** filed on log.” | **Omit** — names return only. |

---

## `RESEARCH-TEMPLATES.html`

| Line | Quoted words | Assessment |
|------|----------------|------------|
| 32 | “…**pass cycle** (t823u, t828u)…” (Stage 2 cores table cell) | **Omit** — references pass cycle without listing packed or open. |
| 36 | “…one state at a time: **draft, ready, return, review, or closed** (t823u, t828u).” | **Omit** — no packed or open. |
| 38 | “…columns from D152: **Draft, Ready, Working, Waiting check, Checked, Closed**.” | **Omit** — board columns; no packed; open not named (Working is a board view). |
| 40 | “…the clock stops when the **return** is filed… filing a **return** drops the claim and lock in the same step.” | **Omit** for cycle; **Release** for claim+lock (two things, one step; not one field). |
| 42 | “…a pass in **Ready**… this matches **“claimed by”** and **“lock held by”** (D152).” | **Omit** for cycle (Ready only); **Separate** for claimed-by / lock-held. |
| 44 | “…drops the claim on **return**.” (Take for us post-function) | **Omit** — names return only. (Same line’s Jira “makes a **draft** first” is workflow-draft, not a pass state.) |
| 66 | “…when it records your **return**.” | **Omit** — names return only. |
| 88 | “(**Returned → Checked**).” | **Omit** — move labels only; no packed or open. |
| 121 | “A **return** filed stops ‘working’.” | **Omit** — names return only. |
| 132 | “…one pack from **Draft to Closed** using only templates…” | **Omit** — endpoints only; no packed, ready, open, return, or review in the chain. |
| 164 | “WF-BOARD (**tails draft/pack/open/return/review/closed**)” | **Omit** — tail list uses **pack** not **packed**; omits **ready**. |
| 164 | “**Pass cycle:** draft, ready, return, review, closed (t823u, t828u). ‘Assigned’ and ‘Working’ are board views…” | **Omit** — no packed or open in the kept pass cycle. **Separate** implied (board views vs pass states). |

---

## Summary counts

| Metric | Count |
|--------|------:|
| Lines listed | 17 |
| Lines that **match** the full settled cycle | 1 |
| Lines assessed **Omit** (leave out packed and/or open, or subset only) | 16 |
| Lines with **Separate** claimed-by / lock-held | 1 (line 42) |
| Lines with **Release** claim+lock on return (not field merge) | 1 (line 40) |

**Lines that leave out packed or open:** **16** (all listed lines except RESEARCH.html line 153).