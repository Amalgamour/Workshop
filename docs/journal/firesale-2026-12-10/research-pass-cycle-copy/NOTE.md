# Research pass-cycle list — proposed copy (cycle lists only)

**Branch:** `firesale/research-pass-cycle-copy-2026-12-10` (from `firesale/research-pass-cycle-list-check-2026-12-10` @ `fab67c6558f7ad40e1e12a702ffa773c5ad842a5`).

**Read for this note (not edited):**

| Source | Pin |
|--------|-----|
| `docs/journal/firesale-2026-12-10/research-pass-cycle-list/LIST.md` | `firesale/research-pass-cycle-list-2026-12-10` @ `2053502994adc55546989e6dbce3653d7458ab9b` |
| `docs/journal/firesale-2026-12-10/research-pass-cycle-list-check/CHECK.md` | same commit as list tip (`fab67c65…` check branch adds only `CHECK.md`) |
| `docs/design/wm-research/RESEARCH.html`, `RESEARCH-TEMPLATES.html` | `cursor/wm-research-2026-12-09` @ `8827b915befd1e2031049654bb3082734df2d974` |

**Settled pass cycle (reporting reference):** draft → packed → ready → open → return → review → closed. **Packed** is sealed, not issued. **Ready** is issued, not claimed. **Open** is claimed. **Return** is after the work is done.

The canonical full-cycle wording in research is `RESEARCH.html` line 153 (unchanged on this branch).

**Cycle-list mismatches:** two lines in `RESEARCH-TEMPLATES.html` enumerate pass states but leave out **packed** and **open**. All other **Omit** rows in `LIST.md` are single-state mentions, board columns, tail lists, or references—not pass-cycle lists. The checker on the parent branch confirms that treating **16** as “cycle mismatch count” overcounts; only the two lines below are pass-cycle list gaps.

`RESEARCH.html` and `RESEARCH-TEMPLATES.html` are **unchanged**. This file is **proposed copy only**. Nothing is merged, seated, or opened as a pull request.

---

## 1. `RESEARCH-TEMPLATES.html` line 36 (Take for us · work orders)

**Current words (pass-state list only):**

> It is in one state at a time: **draft, ready, return, review, or closed** (t823u, t828u).

**Proposed words (pass-state list only):**

> It is in one state at a time: **draft, packed, ready, open, return, review, or closed** (t823u, t828u). Packed is sealed, not issued; ready is issued, not claimed; open is claimed.

---

## 2. `RESEARCH-TEMPLATES.html` line 164 (K3 · what we keep — **Pass cycle** only)

On the same table row, the **What differs** cell still quotes WF-BOARD **tails** `draft/pack/open/return/review/closed`. That tail list uses stored tail **`pack`** (not display **packed**) and leaves out **ready**. This note does **not** propose rewrites for that tail list or for **Assigned** / **Working** board-view wording.

**Current words (kept Pass cycle only):**

> **Pass cycle:** draft, ready, return, review, closed (t823u, t828u).

**Proposed words (kept Pass cycle only):**

> **Pass cycle:** draft, packed, ready, open, return, review, closed (t823u, t828u). Packed is sealed, not issued; ready is issued, not claimed; open is claimed.

---

*Model: Cursor (builder)*