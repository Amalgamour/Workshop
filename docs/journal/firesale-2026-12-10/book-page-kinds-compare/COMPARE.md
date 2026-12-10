# Book setup vs page kinds — overnight compare (fire-sale 2026-12-10)

**Checker:** Cursor (checker)  
**Director:** Matthew  
**Scope:** Report only. No edits to either proposal branch, prior checker reports, or any core page.

This document cross-compares the two designer proposals and notes how their disagreements relate to the two checker passes and to **recorded rulings** supplied for this fire-sale (listed below). It does not seat law.

---

## Sources compared

| Role | Branch | Path | Tip commit |
| --- | --- | --- | --- |
| Book-setup proposal | `firesale/book-setup-2026-12-10` | `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` | `8b673f9a` |
| Page-kinds proposal | `firesale/page-kinds-2026-12-10` | `docs/journal/firesale-2026-12-10/page-kinds/CATALOG.md` | `3ef645d3` |
| Book-setup check | `firesale/book-setup-check-2026-12-10` | `docs/journal/firesale-2026-12-10/book-setup-check/CHECK.md` | `70aa8972` |
| Page-kinds check | `firesale/page-kinds-check-2026-12-10` | `docs/journal/firesale-2026-12-10/page-kinds-check/CHECK.md` | `8dc55145` |
| This report | `firesale/book-page-kinds-compare-2026-12-10` | `docs/journal/firesale-2026-12-10/book-page-kinds-compare/COMPARE.md` | (this commit) |

The catalog explicitly builds on the walk-through; overlap is intentional. This pass asks where the two **still differ** after that lineage.

---

## Recorded rulings (Matthew brief — not re-litigated)

| Topic | Ruling |
| --- | --- |
| Two books | Work book records building Workshop; template book is **`00.00.02`** "templates", desk book on the kernel desk. |
| Valid container | Missing page **`0000`** sentinel → container is **not valid**. |
| Faces (**D24**) | **01** law · **02** schema/templates · **03** operate · **04** user why-face · **05** tasks · **06** notes · **07** reserved · **08** map of links. |
| Checks | Guardian checks on face **02**, **beside each field**. |
| Axioms | Live **outside books** as **`00.axioms`** on the desk (**R6**). **`00.axioms`** vs **`00.00.axioms`** is a **naming note**, not a new ruling. |
| Stage 2 | Toward **Workshop Manager**; **lock the door** is a **later unnamed stage** (2026-12-09). Do not assign that stage. |
| Workshop app build | **No override pages** while building the Workshop app itself. |

Checker passes also cited pass-cycle display, seated face address, and wf-only writer; those were in the overnight checker briefs but **not** in the recorded list above. They are noted where proposals agree or fight each other.

---

## Where the two proposals agree

Both documents align on the core book model and Stage 2 framing:

| Area | Walk-through | Catalog | Checker support |
| --- | --- | --- | --- |
| **Two books** | Work book **`90.50.10`**; template **`00.00.02`** on kernel desk (**t743u**, **D2**); workers get content sent, not a browse slot | Same in §9 and §C | Book-setup **Match**; page-kinds **Match** |
| **`0000` validity** | Required door; invalid without it | **A1** ruling | Both checks **Match** |
| **Face jobs** | D24 table (work + template) | §9 + **B5** / **C2** | Both **Match** (face **04** wording cosmetic) |
| **Checks on templates** | Face **02**, beside each field; guardian runs on hand-back; values land on work page | **B2**, **B5**, **C2**, **D7** | Both **Match** |
| **Stage 2 / lock door** | WM goals; lock door later, unnamed (**S2-D12**) | §9 | Both **Match** |
| **Low bands** | **`0001`–`0019`** static (proposal detail, **Q30**); **`0020`–`0099`** working (**R17**) | **A2**–**A6** | Both **Match** in spirit |
| **No overrides now** | Empty while app built (**R21**) | **A2** **Ruling** R21 | Book-setup **Match**; catalog consistent |
| **Stage thousand** | N0 **1000**, N4 **1400**, N7 **1700**; other hundreds TBD | **B1** same table | Agreement |
| **Band door pattern** | **NN00** register, **NN01** master, **NN99** continuation; **NN01** not a job (**K4**) | **B2**–**B4** | Both keep **K4** amendment pending |
| **Job pages** | **`NN02`–`NN98`** proposal until amendment; passes on face **05** | **B5** | Agreement |
| **Template book flow** | Pick → load → hand-out → hand-back → checks → write work only; **CD-D34** | **C2**, **D1**–**D5** | Agreement |
| **WM Stage 2** | Read-only views on logs (**G5**, WM-DEMO) | §E | Agreement |
| **Conflicts table** | **K1**, **K2**, **K3**, **K4**, **K9** kept | **G** adds **K5**, internal A–D vs T1–T5 | Same kernel conflicts |
| **Parked numbering / band open / derive / jobs after 1401 / face 03 prose** | **Q-A**–**Q-E** | **H1**–**H4**, **H6** (same substance) | Defaults mostly aligned (see disagreements) |
| **Build stack order** | Derivation → read-only WM → sign-in → templates → wf loads → actions via wf later → lock later | Implied in compute sections | No contradiction |

The catalog **extends** the walk-through with per-kind tables (static pages, **T1**–**T5**, **0424** board page, sign-in build page, book-level **9999**, desk **F1**/**F2**, **H5**/**H7**). Those additions are **proposal survey**, not contradictions with the walk-through unless noted below.

---

## Where the two proposals disagree

| ID | Topic | Walk-through | Catalog | Already in a checker or ruling? |
| --- | --- | --- | --- | --- |
| **D1** | **Pass cycle wording** | **Ruling kept** for **K3**: display **draft → ready → return → review → closed**; "Working" from claim + clock | §9 **Ruling** row: **draft → packed → ready → open → return → review → closed**; log tail **`pack`**; **G K3** keeps full chain | **Split checker verdicts:** book-setup check accepts walk-through **K3**; page-kinds check accepts catalog §9. **Not** in Matthew’s recorded ruling list for this compare. Catalog **H5** parks board display (five states + badges vs seven words). |
| **D2** | **Axioms desk (R6)** | Does not state desk **`00.axioms`**; template face **01** says "Law: **axioms**, who may use it" | **F1** desk axioms tagged **Proposal**; **QD09 address open**; omitted from §9 rulings table | **Covered:** book-setup check **Gap** + soft risk + **Q-F**; page-kinds check **C-A1** (material mislabel) + **Q-CHK1** / **Q-CHK2**. **Ruling:** axioms off-book (**R6**); spelling note only for **`00.00.axioms`**. |
| **D3** | **"Who is working" default** | **Q-C** suggested default **(1)** merged column with source labels for Stage 2 demo | **H3** suggested default **(3)** claim only until punch live, then merge when both exist | **Proposal-only** disagreement on **suggested default**, not on ruling (clock never writes wf). **wm-research-review** **P2** cited in catalog. Not a seated ruling. |
| **D4** | **Read order for Matthew** | Walk-through → Stage 2 cores → Band Open → RESEARCH | Catalog → walk-through → RESEARCH → RESEARCH-TEMPLATES → REVIEW | Presentation only; no ruling. |
| **D5** | **Pass cycle in walk-through body vs catalog §9** | §7 cites **t823u** / **t828u** with five-step chain | **D1** ties **t828u** to seven-step compute in **D1** | Same as **D1**; directors use **H5** for board; doc text alignment still open. |

No other **material** conflict between walk-through and catalog on the **recorded ruling** set. **K1** / **NN00+NN99** door vs all-zero, **K4** job range, and **K9** templates-only desk are **agreed** in both proposals.

---

## Disagreements vs rulings and checker outcomes

### Covered by recorded ruling (proposals should converge; checks already flagged)

1. **Axioms (**D2**)** — R6: outside books on desk at **`00.axioms`**. Walk-through **omits**; catalog **downgrades** to proposal. Both checker reports flag this; neither contradicts R6 explicitly, but together they risk implying axioms **live on template face 01**. **Not settled** in either proposal text; **Q-F**, **Q-CHK1**, **Q-CHK2** already parked.

2. **Two books, `0000`, faces, checks, Stage 2, no overrides** — Proposals **agree**; both checks **match**. No compare action.

### Covered by checker passes but not in Matthew’s short recorded list

3. **Pass cycle (**D1**, **D5**)** — Walk-through and catalog **disagree** on display chain length. Book-setup check treats walk-through **K3** as matching kept rulings; page-kinds check treats catalog seven-word display as matching **its** brief. **H5** (catalog) asks how the **board** shows states; it does not require walk-through §7 to adopt seven words. **Director decision still open**; compare does **not** treat either proposal as seated over the other.

### Proposal-only (no recorded ruling)

4. **Q-C vs H3 (**D3**)** — Different **suggested defaults** for the same question. Director may pick one when seating WM demo spec.

5. **Catalog-only survey (**T1**–**T5**, **0424**, **9999**, **H7**)** — Additive; walk-through does not deny them.

---

## Checker cross-summary

| Check | Proposal verdict | Notes for compare |
| --- | --- | --- |
| Book-setup | **8 matches**, **0 hard conflicts**, gaps on **axioms** | Aligns with walk-through pass-cycle **K3** wording |
| Page-kinds | **Matches** on brief rulings except **C-A1** axioms | Aligns with catalog **§9** pass cycle and **K3** full chain |

Overnight **compare** conclusion: the proposals are **aligned on every recorded ruling in Matthew’s list** except **both under-specify R6 axioms** (gap / mislabel, not a fought contradiction between walk-through and catalog). The **largest walk-through ↔ catalog delta** is **pass-cycle vocabulary (**D1**)**, where checker passes **each backed their subject doc** rather than each other.

---

## Parked Director questions (new on this compare only)

Questions already in walk-through **Q-A**–**Q-E**, catalog **H1**–**H7**, book-setup **Q-F**, page-kinds **Q-CHK1** / **Q-CHK2** are **not** repeated here.

### Q-G — Single pass-cycle sentence in both fire-sale journals

**Question:** Should `WALKTHROUGH.md` §7 and `CATALOG.md` §9 use **identical** pass-cycle wording pending **H5**, or is it acceptable for the walk-through to keep a shorter “**K3** ruling kept” chain while the catalog states the full seven display words?

**Why it matters:** Readers of this compare see **D1** without opening **H5**; wf derivation and WM board depend on one vocabulary.

**Options:** (1) Both adopt catalog §9 line verbatim; (2) Both adopt walk-through five-word line plus footnote “board may show packed/open per **H5**”; (3) Both replace with one cite to seated **t828u** / Director text when Matthew seats it.

**Suggested default:** **(3)** — **proposal** until **H5** and **t828u** are reconciled in one seated line.

### Q-H — Align suggested default for clock vs claim columns

**Question:** Should **Q-C (1)** merged demo column or **H3 (3)** staged merge become the single fire-sale default in both docs?

**Why it matters:** **D3** is the only mismatch among paired parked items (**H1**–**H4** / **Q-A**–**Q-D** otherwise match).

**Options:** (1) **Q-C (1)** everywhere; (2) **H3 (3)** everywhere; (3) Keep both as “designer choice” with a compare footnote.

**Suggested default:** **(2)** if sign-in is Stage 2 goal 3 and punch is not live on day one — **proposal**.

---

## Suggested read order (this compare pass)

1. This **COMPARE.md** (agreement, **D1**–**D5**, ruling coverage).  
2. `book-setup-check/CHECK.md` and `page-kinds-check/CHECK.md` (per-proposal verdicts).  
3. Walk-through “big picture” + catalog §9 + **F1** + **G K3**.  
4. Catalog **H5** if **D1** is on the agenda.

---

Model: Cursor (checker)