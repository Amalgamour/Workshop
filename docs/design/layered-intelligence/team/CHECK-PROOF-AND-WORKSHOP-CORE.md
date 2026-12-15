# Checker report — Draft 02 proof plan + Workshop core v17 map

**Session:** Prima checker (t864u–t866u)  
**Date:** 2026-12-10  
**Checker branch:** `cursor/layered-labs-check-2026-12-10` (from researcher tip `b45a79e6`)

| Return | Branch | Tip SHA |
| --- | --- | --- |
| Researcher proof | `cursor/clay-experience-research-2026-12-10` | `b45a79e6e0f9cd19d1724dec1629ec55114d04a3` |
| Workshop core | `cursor/workshop-core-layered-2026-12-10` | `a52b9b422e0150240344b4d3812bae0ad5106d62` |

**Draft 02 source (read-only):** `research/reference` @ `44310f4f4e3f7e35d595f85ee53d13cbd61a180f` — `research/Workshop/Clay-of-Experience-and-Layered-Intelligence-02-2026-12-10.theory.paper.md`  
**Workshop v16 source (read-only):** same SHA — `research/Workshop/Workshop Core Design.html`

---

## 1. Researcher proof return

**Verdict: pass-with-nits**

### Pass evidence

| Check | Result | Proof |
| --- | --- | --- |
| Clay center | **pass** | `CLAY-DRAFT-02-PROOF-PLAN.md` L7–8, D02-1-1 L42; `RESEARCHER-PROOF-RETURN.md` L25–26 — recognition = **candidate address**; walk + evidence, not fluency |
| Honest “proved” ceiling | **pass** | Plan §0 L12–20, §4 L150–160, return L43–51 — plan/demo ≠ D02-H1 / D02-C1; K1/K2 scoped by OP-PR-2 |
| Claim register vs Draft 02 | **pass** | §1 tables cover Abstract–§6, Conclusion (D02-C1), companion framing; kinds match paper tone (hypothesis vs design vs observed) |
| Nothing proved that was only planned | **pass** | §4 “Result” labels K1/K2/W1/R1/R2 as runs; return “Proved (narrow)” vs “Not proved” table; no claim that §7 matrix ran |
| OP-PR-1…6 | **pass** | Plan §6 L176–185 — assumptions labeled; do not seat law |
| C-PR1…5 | **pass** | Plan §7 L189–197 — wf vs ws proxy, PUSH-STUB, no wf runs; does not override rulings |
| K1/K2 reproduced | **pass** | Checker re-ran `node kernel/build.mjs --check` → `seats 26`, `48 findings, 0 errors`; `node kernel/build.test.mjs` → `all passed` (matches plan §4 L154–155) |

### Nits (sub-prime; do not block researcher tip)

| # | Path | Line | Finding |
| --- | --- | --- | --- |
| R-N1 | `docs/design/layered-intelligence/CLAY-DRAFT-02-PROOF-PLAN.md` | §1 | §2 guardian/search twin table rows (“candidate gives no grant of authority”, omitted-source follow-up) are folded into D02-2-8/6 but not separate IDs—optional register rows if Matthew wants line-by-line audit. |
| R-N2 | same | §2 L145–147 | §7 **failure signals** table from Draft 02 is criterion-only, not claim IDs—acceptable; note in return if Matthew expects a full §7 signal register. |
| R-N3 | `docs/design/layered-intelligence/team/RESEARCHER-PROOF-RETURN.md` | L35–36 | W1 log paths under `/opt/cursor/artifacts/` — evidence lives off-repo; fine for tonight if sub-prime retains logs. |

**Builder B:** not in scope.

---

## 2. Workshop core return

**Verdict: pass with fixes**

### Pass evidence

| Check | Result | Proof |
| --- | --- | --- |
| v16 body / D1–D50 | **pass** | All **50** decided rows from v16 present on designer HTML (D1…D50); D51–D53 added after D50 — `Workshop Core Design.html` ~L724–L777; automated compare vs `44310f4f` research HTML |
| v16 system drawing kept | **pass** | Punch-clock label retained per WC-O3; WC-O3 L829; conflicts C-WC1 |
| ws + layered intelligence (t865u / t858u) | **pass** | Lead note L157–159; § Clay L616+; § Workstation L638+; five-level table L661+; D51–D53 L775–777 |
| Stage cores untouched | **pass** | `git diff --name-only b45a79e6..a52b9b42` — only `docs/design/cores/workshop/`, new `docs/design/cores/layered-intelligence/`, `docs/design/layered-intelligence/team/WORKSHOP-CORE-RETURN.md`; no `stage2/`…`stage9/`, no `wf`, no `research/reference` |
| v17 overview files untouched | **pass** | `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html` / `.md` — **0** diff on designer tip |
| Child OPINION not settled | **pass** | HTML L652, L672, WC-O4 L830; `Layered Intelligence Core Design.html` LI-O1…LI-O7 `q now` (~L324–330); Workshop WC-O1…WC-O4 `OPINION NEEDED` (~L823+) |
| Does not claim Draft 02 proved | **pass** | L157, L699, D53 L777, proof-hooks caption L691 |

### Fixes required (Prima + checker confirm)

| # | Path | Line | Finding |
| --- | --- | --- | --- |
| W-F1 | `docs/design/cores/workshop/Workshop Core Design.html` | L154, L160, L886, changelog | **Version label `v17` collides** with Matthew’s adopted design overview `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html` (Dec 1, never edited). Rename this core page (e.g. **v17-layered-map** / **v18 proposal**) in eyebrow, titleblock, changelog, and `README.md` L6. |
| W-F2 | same | L619 | **FOLD (researcher)** placeholder remains though `CLAY-DRAFT-02-PROOF-PLAN.md` landed on researcher tip — replace with link to proof plan / LI-O7 clay language (no new law). |
| W-F3 | same | L699 | Text says proof plan is “**being written in parallel**” — stale vs researcher branch; point to `docs/design/layered-intelligence/CLAY-DRAFT-02-PROOF-PLAN.md` after merge. |

### Additional nit

| # | Path | Line | Finding |
| --- | --- | --- | --- |
| W-N1 | `docs/design/cores/workshop/README.md` | L6–8 | Repeats **v17 (proposal)** label — same collision as W-F1. |
| W-N2 | Branch tip `a52b9b42` | — | Designer tip **does not contain** researcher files `CLAY-DRAFT-02-PROOF-PLAN.md` / `RESEARCHER-PROOF-RETURN.md` (fork before proof land); merge order is sub-prime’s problem, not a redo of designer HTML alone. |

---

## 3. Cross-return alignment (tonight)

| Topic | Researcher @ `b45a79e6` | Workshop @ `a52b9b42` | Aligned? |
| --- | --- | --- | --- |
| Clay = candidate address, not proof | Plan + return | HTML L157, D51, LI-O7 on child | **yes** |
| Proof plan exists | `CLAY-DRAFT-02-PROOF-PLAN.md` | Hooks table; stale L699 + FOLD | **after W-F2/F3 + merge** |
| ws demo scope | W1 in plan; not wf | Links child workstation; D4/C-WC2 | **yes** |
| OPINION marks | OP-PR / C-PR | WC-O / LI-O / WS-O by reference | **yes** |

---

## 4. Summary

| Return | Verdict |
| --- | --- |
| Researcher proof (`RESEARCHER-PROOF-RETURN.md` + plan) | **pass-with-nits** |
| Workshop core (`WORKSHOP-CORE-RETURN.md` + HTML/README) | **pass with fixes** (W-F1–F3) |

**Builder B:** not required.

Model: Cursor (checker)