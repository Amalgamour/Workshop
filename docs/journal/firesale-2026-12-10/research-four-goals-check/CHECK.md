# Checker report: `research-four-goals` review

**Checker:** Cursor (checker)  
**Subject:** [`docs/journal/firesale-2026-12-10/research-four-goals/REVIEW.md`](../research-four-goals/REVIEW.md)  
**Trial starting point:** `firesale/research-four-goals-2026-12-10` @ `6e11e1a16d89dfff146613839328a794ef66d4a2`  
**Sources verified at pinned commits (not edited by this check):**

| Source | Ref |
|--------|-----|
| `docs/design/wm-research/RESEARCH.html` | `cursor/wm-research-2026-12-09` @ `8827b915befd1e2031049654bb3082734df2d974` |
| `docs/design/wm-research/RESEARCH-TEMPLATES.html` | same |
| `docs/design/cores/stage2/Stage 2 Overview Core Design.html` | `cursor/stage2-cores-2026-12-09` @ `06a75717687a097686251e6c04cec28207bdae7b` |

**Settled baseline used:** Four Stage 2 goals (start WM, board, sign-in awareness not secured login, connect wf); lock the door deferred to an unnamed later stage; pass display cycle draft → packed → ready (issued, not claimed) → open → return → review → closed with stored tail staying pack after pack/issue; **claimed by** = current pass claim; **lock held by** = separate lockout.

---

## Quote and line-number audit

Method: `git show <commit>:<path>` with `nl -ba`; spot-check quoted substrings on every cited line in the review.

| Verdict | Detail |
|---------|--------|
| **Pass** | All substantive quotes match source text at the pinned commits. |
| **Pass** | Cited line numbers for `RESEARCH.html` (81, 82, 86, 113–114, 120, 153, 174, 182, 205–210, 239) match content described. |
| **Pass** | Cited line numbers for `RESEARCH-TEMPLATES.html` (33, 36, 38, 40, 42, 44, 159, 161, 162, 164 K3/K5/K8, 169) match content described. |
| **Pass** | Stage 2 Overview line 272 caption is `draft → ready → return → review → closed` (full line adds pack context and t823u/t828u qualifiers); review characterization is fair. |
| **Nit** | Goal 3 cites `RESEARCH-TEMPLATES.html` lines 152–153 for the layer-stack quote, but the quoted text lives entirely on **line 152**; line 153 is the Views layer, not sign-in. Wording is right; line span is one line wide. |
| **Nit** | Goals 1–4 all cite **line 161** because the entire numbered goal list is one HTML line in the source; not wrong, but repeated line numbers are expected. |

No wrong quote found. No line number points at a different topic than the review claims.

---

## Substance vs settled baseline

| Topic | Review alignment |
|-------|------------------|
| Four Stage 2 goals | Matches; Goal 3 explicitly not secured login. |
| Lock the door | Correctly deferred; stage unnamed in research; secured sign-in not assigned to that stage. |
| Pass cycle conflict | Correctly flags templates line 36 and K3 (line 164) vs `RESEARCH.html` line 153 and Matthew sequence. |
| Claim vs lock | Conflict #2 correctly flags templates line 40 vs separate display fields. |

---

## Prima line 40 (`claim and lock` on return)

**Prima read:** “filing a return drops the **claim and lock** in the same step” means both are **released** when the return is filed, not that **claimed by** and **lock held by** should be merged into one display field.

**Checker:** **Agree.** At line 40 the research paraphrases 11-30 design clock behavior (one operational step clears both). Line 42 still treats **claimed by** and **lock held by** as distinct D152 concepts. Conflict #2 is rightly about implementer *wording* blurring two columns, not a ruling to merge them.

---

## Later stage and Matthew

The review lists **“Which later stage owns lock the door”** under **Open questions for Prima** (and references `RESEARCH-TEMPLATES.html` line 169). It does **not** route that question to Matthew. Summary explicitly says conflicts are **for Prima, not Matthew**. Checker took no action toward Matthew.

---

## Parked for Prima (checker)

Items already in the review’s open list remain parked; checker adds no Matthew escalations.

1. **Pass cycle reconciliation** — propagate `RESEARCH.html` line 153 (packed / ready / open) into templates line 36 and K3 line 164.  
2. **Claims table UI** — live passes through return/review; **claimed by** vs **lock held by** columns (line 42 cites D152 only in passing).  
3. **Unnamed later stage** for lock the door (lines 162, 169; overview diagram also “moved to a later stage”).  
4. **Line 40 wording** — keep separate display fields when documenting return filing (agree with review conflict #2).  
5. **Citation hygiene** — Goal 3 layer quote: cite line 152 only (optional doc tidy when editing research, not required for this review).  
6. **Q30 / N2 / Goal 1→4 cutover / Stage 1 wf verification** — as in review open questions; verification gap not in research body.

---

## Overall verdict

| Item | Result |
|------|--------|
| **Review quote & line check** | **PASS** (one minor line-span nit on 152–153) |
| **Settled baseline reflected** | **PASS** |
| **Matthew / later-stage escalation** | **None** (correctly parked for Prima) |

---

*Report only. Review and research untouched. No PR. No v17 design edits.*