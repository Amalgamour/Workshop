# Checker report — template compute framing note

**Status:** report only. No code, no seated law, no v17 or wf edits.  
**Checker branch:** `firesale/template-compute-check-2026-12-10`  
**Checked artifact:** `docs/journal/firesale-2026-12-10/template-compute/NOTE.md` on `firesale/template-compute-2026-12-10` at `e2548cf7c89aa398ff037e3cfe7803d88da0c08f`  
**Compared against:**

| Source | Branch / ref |
| --- | --- |
| Book setup walk-through | `firesale/book-setup-2026-12-10` → `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` |
| Page kinds catalog | `firesale/page-kinds-2026-12-10` → `docs/journal/firesale-2026-12-10/page-kinds/CATALOG.md` |
| WM research | `cursor/wm-research-2026-12-09` at `8827b915befd1e2031049654bb3082734df2d974` → `docs/design/wm-research/` |

**Settled frame for this check** (Director parameters; not re-litigated): two books; eight face jobs with guardian checks on face **02** beside each field; axioms at **`00.axioms`** on the desk; no override pages during Workshop app build; missing **`0000`** invalidates a container; full pass display cycle **draft → packed → ready → open → return → review → closed**; why-collector language undecided; Stage **2** = Workshop Manager, lock the door later; **Matthew is never a gear** (automation slot); parked **P1** (seven words vs five plus badges) does not reopen the pass cycle.

---

## Summary

The framing note **aligns** with the sibling fire-sale walk-through and catalog on books, faces, template run spine, wf-as-clerk, WM read path, and Stage 2 scope. It **correctly** labels Prima-only guesses and **correctly** records known research conflicts (**K1**, **K3**, **K4**, **K9**) without picking a new ruling. **No conflict** was found between the note and the **settled** pass-cycle list above when **RESEARCH.md** and **CATALOG.md** are treated as the display authority.

Minor **documentation drift** remains across sources (see § Conflicts and drift). Nothing in the note **overrides** a seated ruling checked here.

---

## What matches

### Two books and roles

| Topic | NOTE | book-setup | page-kinds | wm-research |
| --- | --- | --- | --- | --- |
| Work book for building Workshop | **`90.50.10`** | same | same (**t743u**, **D2**) | same |
| Template book on kernel desk | **`00.00.02`** "templates" | same | same | **RESEARCH-TEMPLATES** §5.1 |
| wf writes pass log on work pages only | yes | yes | yes | **RESEARCH.md** §1–2 |
| WM Stage 2 reads; does not replace wf | yes | yes | yes | **t832u**, WM-DEMO pattern |
| Templates not edited in place on hand-in | **CD-D34** | same flow §template book | **C2** compute row | **RESEARCH.md** §2.1 step 7 |

### Face jobs and checks

NOTE step 2 and the template-book table match **D24** everywhere: **01** law, **02** schema/templates, **03** operate, **04** user why, **05** tasks, **06** notes, **07** reserved, **08** map. Guardian checks on face **02** **beside each field** match **t746u**, **CATALOG** § rulings, **RESEARCH-TEMPLATES** §4.2, and **C2** generic template page.

### One template run (spine)

The eight ordered steps in NOTE map to **RESEARCH.md** §2.1 (resolve → load → pull pinned content → hand-out → hand-back → checks → write work page only → views not authority) and to **book-setup** template book § "One run" (same seven-step story). **page-kinds** **C2** and **B5** compute columns say the same. Pull pinned to a log entry (**v17** item 9, **N12**) is stated in NOTE and research.

### Validity, overrides, axioms, stages

| Settled item | NOTE |
| --- | --- |
| Missing **`0000`** → invalid | § Books and validity |
| **`00.axioms`** outside books (**R6**) | § Books and validity; not inside **`00.00.02`** |
| No override pages while building app (**R21**) | § Books and validity |
| Stage 2 = Workshop Manager (**t832u**); lock the door later (**S2-D12**) | § Books and validity; matches book-setup opening and **RESEARCH.md** build order |
| Clock never writes wf (**Q7** A) | § wf's slice |
| **log.jsonl** truth; board derived (**G5**) | § Views are not authority |

### Pass cycle (settled full chain)

NOTE § pass cycle lists **draft → packed → ready → open → return → review → closed** with meanings for **packed**, **ready**, **open**, **return**. Same chain in **page-kinds** rulings table and **RESEARCH.md** Shape B / §1.1. NOTE explicitly keeps this over the shorter list in **RESEARCH-TEMPLATES.md** conflict **K3** — consistent with **CATALOG** §G **K3** (“full display cycle incl. **packed**, **open**”).

### Field owners and Matthew / gear

NOTE uses **axiom 3** (compute, person, model), compute-owned fields not typed by model, and **Matthew is never a gear** for automation slots. Research (**RESEARCH-TEMPLATES** field rules, **T4** / punch) uses slot names for **models** (**t718u**), not the Director. The settled “never a gear” line does not contradict research; it tightens who may be treated as a worker slot.

### Conflicts table in NOTE

**K1**, **K3**, **K4**, **K9** in NOTE match **RESEARCH.md** §6, **RESEARCH-TEMPLATES** conflicts, **CATALOG** §G, and book-setup ( **NN01** master, templates only in **`00.00.02`** ). NOTE does not resolve **K4** or **K1** — correct for framing-only.

### Parked questions

NOTE **P1–P7** mirror **CATALOG** §H (**H1–H7**) and book-setup cross-refs (**Q30**, **Q-B**, board display). **P1** default “five plus badges” is Prima default only; settled check says this parked row does **not** reopen the pass cycle — NOTE treats it that way (display wording only).

---

## Marked as assumption (Prima) in NOTE — checker read

These are labelled **Assumption (Prima)** in the note and are **not** seated law. Cross-check:

| NOTE assumption | Aligns with sources? |
| --- | --- |
| Kit under `templates/vN/` until seated pages (**C1**) | Yes — research and catalog cite **`templates/v5/`** (and v4 pack); version path is operational detail, not a ruling split |
| “Live version” on template face **05** when packs seat | Yes — **RESEARCH.md** §2.1 step 2; **C2** |
| Why collector language not chosen; no Python preference for Matthew-buildable path | Yes — not decided in research; NOTE does not pick a language (matches settled “language not decided”) |
| Hybrid **(3)** for **Shape C** (code + tests now, template page later) | Yes — **RESEARCH.md** §6 open question; **CATALOG** **P3** / **D6**; **CATALOG** default matches NOTE **P3** |
| Seated template load vs kit files is later; Stage 2 can ship read-only WM first | Yes — **RESEARCH.md** §5.1 item 5 direction; **G6** not started |

No assumption in the note was found to **contradict** a ruling in the compared sources.

---

## Conflicts with a ruling (or authority tension)

### None between NOTE and settled Director frame

The note’s **Ruling** paragraphs match the settled list in the header of this report.

### Tensions the note records correctly (not NOTE vs ruling failures)

| ID | What diverges | NOTE handling | Checker verdict |
| --- | --- | --- | --- |
| **K3** | **RESEARCH-TEMPLATES.md** §1 takeaway and §6 conflict table “kept” column lists **draft, ready, return, review, closed** (no **packed** / **open**) | NOTE keeps **full chain**; cites **CATALOG** §G | NOTE matches **RESEARCH.md**, **CATALOG**, and **settled** cycle — not a ruling violation in the note |
| **K3** (sibling drift) | **book-setup/WALKTHROUGH.md** §7 (work page passes) lists **draft → ready → return → review → closed** only | NOTE and **CATALOG** use full chain | **book-setup** section is **stale** relative to catalog + research overview; NOTE is **not** wrong to follow catalog/research |
| **K4** | SeqAddr jobs **NN01–NN98** vs **NN01** master | NOTE + siblings keep **NN01** master; jobs after **1401** open | Recorded tension only |
| **K1** | **R13** all-zero door vs **Note 2** **NN00+NN99** | On record; not Stage 2 | Matches research |
| **K9** | Templates band on work desk vs **`00.00.02`** only | NOTE keeps **D2** / **t743u** | Matches |

### Axioms desk level

NOTE states **Ruling** for **`00.axioms`**. **CATALOG** §F1 labels desk axioms **Proposal** while citing **R6**. Kernel **BUILD-LOG** and **`books/00.00.axioms.jsonl`** support desk-level axioms. Treat as **aligned**; catalog is cautious on seating form (**QD09**), not on “outside normal book pages.”

### “Matthew is never a gear”

Phrase appears only in NOTE in this repo; research does not use it. Accepted here as **settled parameter** for the check; consistent with axiom **3** and model **slot** sign-in design.

---

## Parked questions (new from checker)

No **new** Director questions beyond NOTE **P1–P7** and research **Q30** / **N2** / later lock stage.

**Park for editors (not Matthew):**

| ID | Question | Why park |
| --- | --- | --- |
| **E1** | Should **book-setup/WALKTHROUGH.md** §7 pass-cycle bullet be edited to the full seven-word display chain (with **packed** / **open**) for parity with **CATALOG** and NOTE? | Drift only; does not change law |

---

## Read order and parent cite

NOTE parent **`cursor/wm-research-2026-12-09`** at **`8827b915`** matches the research branch tip read for this check. Sibling paths in NOTE suggested read order exist on the named fire-sale branches.

---

## Checker outcome

**PASS (framing).** The note is fit to hand to Matthew as design framing: it tracks book-setup and page-kinds on structure and compute run, tracks **RESEARCH.md** on the full pass display cycle and template spine, separates **Ruling** from **Assumption (Prima)**, and does not reopen settled cycle or **P1** board wording as law.

Model: Cursor (checker)