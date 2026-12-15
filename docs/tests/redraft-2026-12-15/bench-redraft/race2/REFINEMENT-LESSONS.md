# What the FAP drafts teach about refinement

**Sources studied**

- Draft 01: `bench/redraft/race2/source/FAP-draft-01.md` (~4,898 words)
- Draft 02: `docs/design/layered-intelligence/sources/Sequence-Addressing-Fractal-Autonomy-and-Protected-Promotion-02-2026-09-23.theory.paper.md` (~6,563 words)
- Draft 03: `docs/design/layered-intelligence/sources/Sequence-Addressing-Fractal-Autonomy-and-Protected-Promotion-03-2026-09-23.theory.paper.md` (~7,682 words)

**Redraft core design (for overlap):** `docs/design/cores/redraft/Redraft Core Design.html` on branch `cursor/redraft-core-2026-12-15`.

**Honest frame:** These drafts are a strong example, not a perfect one. They show real refinement. They also show overclaim, renumbering strain, and one round of theory that had to be corrected in the next.

---

## 1. How big each round was (size shrinks over time)

| Step | Word count | Net change | Character |
| --- | ---: | ---: | --- |
| 01 → 02 | 4,898 → 6,563 | **+1,665** (~34%) | Large: new subsections, new §15, renumber tail, big §9 Clerk rewrite |
| 02 → 03 | 6,563 → 7,682 | **+1,119** (~17%) | Medium: §15 becomes a full practice record; §5.1 replaced; claims tightened |

**Git-style line churn (rough):** 01→02 about **+144 / −26** lines; 02→03 about **+174 / −44** lines. The second round edits more existing text, not only addition.

**Lesson:** Round one grows the skeleton. Round two grows evidence and fixes earlier shortcuts. Round three (if continued) should be mostly smaller edits—not another +1,000 words.

**Worked:** The Director got a complete theory on the page in round one, then used round two for discipline the paper itself advocates.

**Did not work as well:** Round two still added more than a “polish” pass. Real life needed that room; a strict “smallest third pass” was not what happened between 02 and 03.

---

## 2. What changed first vs later

**First (01 → 02) — structure and new material**

- New blocks: **§4.1** `03/04` working pair, **§5.1** literal-first fractal detection, **§10.1** sync-map outcomes, **§15 Practice Evidence** (new major section).
- Role rewrite: **§9 Clerk** (bounded compute, “intelligence, cheap, under signature”).
- Tail **renumbered**: Theory Propositions, Failure Modes, Tests, Falsification, Conclusion (§15–§19 → §16–§20).
- Abstract **extended** with retrospective practice paragraph.

**Later (02 → 03) — detail, evidence, correction**

- **§5.1** replaced: single “literal first” method → **three-tier** (identity, contract, transition) with named incidents.
- **§15** replaced: short practice table → **Practice Record and Evidence Status** (grammar table, **15.2–15.9** incidents, SHA example, **§15.8** source-consumption miss).
- **P11** and **Test J** softened: flat-token cost claim withdrawn (see §6 below).
- Smaller patches: **§4.1** (02 visibility vs mutation), **§14** (Claude testimony), **§17.11**, **Test K**.

**Kinds of change by round (reviewer vocabulary)**

| Kind | Round 1 | Round 2 |
| --- | --- | --- |
| `add` (new section) | Heavy | Mostly inside §15 |
| `change` (rewrite) | Clerk, type table, conclusion inventory | §5.1, abstract closing, P11 |
| `remove` | Light | Replaces whole §15 body (not delete topic) |
| `question` | Implicit in colab | Becomes explicit evidence-status labels |

Redraft note kinds are `change` · `add` · `remove` · `question` (no separate `move` in the core design).

---

## 3. What stayed untouched (and why that matters)

**Nine entire sections** are **byte-identical** across 01, 02, and 03 (same heading body text):

- **§1** Origin of the Theory: The Construction Problem  
- **§2** The Core Claim  
- **§3** `` `DD.SS.BB`: Layered Localization ``  
- **§6** Localized Divergence Is Not Failure  
- **§8** The Director as a High-Skill Knowledge Role  
- **§11** Meetings Become Exception Instruments  
- **§12** The Promotion Boundary  
- plus smaller stable blocks (e.g. **Rights Notice**).

**Stable quote example (unchanged all three drafts):**

> The cost of an error is therefore not limited to its original size. It is multiplied by **depth, dependency, concealment, and authority**.

**Why it matters:** The argument spine did not get rewritten each pass. Colab energy went to **architecture gaps** (Clerk, sync, practice) and **proof**, not to rephrasing construction metaphors.

**Tie to Redraft:** This is exactly what the Director feared losing in memory rewrite: good passages **never mentioned in review** must survive. The FAP drafts show **intentional stability** in early sections while later sections churn.

---

## 4. Where text grew — help vs bloat

| Area | Growth | Verdict |
| --- | --- | --- |
| **§15 practice** | 0 → ~329 → ~1,033 words | **Helped** in 03: paper practices its own provenance rule. **Risk:** long for readers who only want theory. |
| **§9 Clerk** | ~266 → ~445 → ~495 | **Helped:** moves Clerk from vague coordinator to testable bounded compute. |
| **§5** | ~259 → ~460 → ~580 | **Helped** after 03 replacement; **02 §5.1** was thinner than needed. |
| **§4** + **§4.1** | ~256 → ~462 → ~487 | **Helped:** type firewall is operable. |
| **Abstract** | +78 words (01→02), +1 word net (02→03) | **Helped** if reader needs practice stance; **repeated** themes vs §15. |

**Bloat signals**

- Abstract closing and **§15** both narrate “week of practice” (different detail level).
- **Conclusion** in 02 lists many mechanisms; 03 adds another paragraph on evidence typing—some overlap with **§15.1**.

**Anti-bloat move that worked (03):** Shorter, sharper abstract closing **replaces** vague “literal parent/candidate” with **exact comparison**, **cross-page contracts**, **state-transition tracing**—aligned with new §5.1.

---

## 5. Drift, repetition, lost pieces

**Drift (claim changed across drafts — good catch in round 2)**

- Draft 02 abstract and **P11**: “isolated colabs held context costs comparatively **flat**” and “token budget comparatively **flat**.”
- Draft 03 **P11**: “did **not** establish a flat-token result or a general cost benchmark. P11 remains an **inference**…”

Evidence: honesty improved. Drift here was **overclaim → correction**, not silent contradiction.

**Repetition**

- Fractal + sync + literal comparison appear in **abstract**, **§5.1**, **§10.1**, **conclusion**, and **§15** table. Useful for skimmers; heavy for linear readers.

**Lost pieces (risk if a model rewrote from memory)**

- We did **not** see full-section loss between published 01–03. The **§15 title changed** (`Practice Evidence` → `Practice Record and Evidence Status`); content was **replaced**, not dropped silently.
- **§15.8** documents the real loss risk: draft written “without reopening the complete daily source chain”—**access to a source is not consumption of that source**.

**Numbering / headings / cross-refs**

- **Worked:** Inserting §15 forced **renumbering §15–§19 → §16–§20** in 02; headings stay sequential.
- **Strain:** Section **number 15** means **different things** in 01 (Theory Propositions), 02 (Practice Evidence), 03 (Practice Record). External refs by number alone would break.
- **Internal cross-refs:** Propositions (**P1–P11**) and failure **17.x** / tests **18.x** stay coherent **within** each draft after renumber.
- **03 fix narrative:** “proposed changes were recorded separately, Draft 02 was copied exactly, the parent was preserved, and only Draft 03 was edited”—describes **protected successor** editing (aligns with Redraft copy lineage idea).

---

## 6. What reviewer notes each round would need (to reproduce this)

Notes must attach to **what the writer actually has** after each pass (Director ruling). Shape by round:

### Round 1 notes (to go from 01 → 02)

- **`add`** at end of **Abstract**: “Add retrospective practice paragraph; name week-one incidents; not universal proof.”
- **`add`** new **§4.1**, **§5.1**, **§10.1** with outline bullets (not one vague “improve fractal”).
- **`change`** anchor on **§9 Clerk** paragraph: full role rebuild (bounded compute, signature, non-persuadable).
- **`add`** new **§15** + **`change`** renumber **§15 Theory Propositions → §16** through conclusion (structural note per moved heading).
- **`change`** **TT00–TT09** table rows for 02–05 meanings.
- **`add`** failure modes **17.9–17.10**, tests **I–J**.
- **LOOSE (colab style):** “Clerk section still reads like a person; make it compute-first.”

### Round 2 notes (to go from 02 → 03)

- **`change`** on **§5.1**: replace literal-only method with **three tiers**; cite house-on, clerk/app, law sequence.
- **`change`** on whole **§15**: replace summary table with evidence grammar + incident subsections; require **STATUS** labels.
- **`question`** on **P11** and **Test J**: “Where is flat-token evidence? Soften or cite.”
- **`add`** **§15.8**: document source-chain miss and correction (meta).
- **`change`** abstract closing to match audited facts.
- **`add`** **§17.11**, **Test K**, **`change`** **Test D**.
- Anchors on **§4.1**, **§14** end—paragraph-level, not whole-doc rewrite.

### Round 3 notes (hypothetical 03 → 04)

- **`change`** only: Sync capitalization, evidence label consistency, trim duplicate abstract/conclusion sentences.
- **`question`**: “Does conclusion paragraph 2 repeat §15.1?”
- No new § numbers; no new incident unless new source file.

---

## 7. Candidate rules for refinement

Each rule: **rule** · **evidence** · **confidence** · **Redraft core?**

| # | Rule | Evidence | Conf. | In Redraft core? |
| --- | --- | --- | --- | --- |
| R1 | **Copy draft N to N+1 before any edit; never call the result v2 from memory.** | FAP 03 **§15.8** describes copying Draft 02 exactly before editing 03; Redraft Director quote in core design HTML. | High | **Yes** — “Copy first; integrate notes; never from memory” |
| R2 | **Put every review comment on a passage as an inline note; strike when integrated.** | Core design: note kinds, STRUCK state, `redraft check` LOST/UNASKED. FAP edits are not inline-marked in repo but process matches. | High | **Yes** |
| R3 | **Round 1: structure first** (new sections, role definitions, renumber plan). **Round 2: evidence and claim strength.** **Round 3: wording and consistency.** | Word growth 34% then 17%; 01→02 new §4.1/5.1/10.1/15; 02→03 §15 expansion + P11 soften. | High | **No** — core design has reread loops, not sized “round goals” |
| R4 | **Leave the theory spine stable unless a note targets it.** | §§1–3, 6, 8, 11–12 identical 01–03; construction cost quote unchanged. | High | **Partial** — passage audit LOST/UNASKED; not “spine” policy |
| R5 | **When inserting a section, renumber downstream and fix every numbered cross-ref in one pass.** | §15 slot reused; tail §16–§20 in 02/03; failure modes 16.x→17.x. | Medium | **No** — no renumbering move kind |
| R6 | **Practice claims get their own section; tie claims to incidents in a table before long prose.** | 02 §15 table then 03 §15.1–15.9; claim map in 02 before narrative depth in 03. | Medium | **No** |
| R7 | **Label evidence strength on material claims** (`SOURCE-CONFIRMED`, testimony, inference, etc.). | 03 §15.1 table; abstract “typed as source-confirmed… inference, or proposal.” | High | **No** |
| R8 | **If round 1 states a metric, round 2 must verify or soften it.** | Flat token language in 02 abstract/P11/Test J → removed in 03 P11/Test J. | High | **No** |
| R9 | **Replace an earlier subsection wholesale when the model was wrong—not patch on top forever.** | 02 §5.1 literal-first → 03 three-tier §5.1; 02 §15 → 03 practice record. | Medium | **Partial** — `change` notes yes; “replace subsection” not named |
| R10 | **Reread the full draft after integration; add notes for repetition and overclaim.** | Implied by 02→03 abstract + P11 fixes; Redraft `redraft reread`. | Medium | **Yes** — reread step |
| R11 | **Do not write theory from session memory when durable sources exist.** | 03 §15.8: “access to a source is not consumption of that source.” | High | **No** (provenance/content rule) |
| R12 | **Colab notes can be LOOSE for tone; integration still needs passage anchors before check PASS.** | 02 `Revision basis: … colab review from Claude and ChatGPT`; Redraft allows orphan prevention via passage ids. | Medium | **Partial** — LOOSE not in core HTML table |

---

## 8. Top eight lessons (one line each)

1. **Round 1 grew ~34%; round 2 ~17%—big shape first, then proof and fixes.** (R3 · **new**)
2. **Nine sections never moved—protect the spine; edit where the theory was thin.** (R4 · **partial** in Redraft)
3. **Copy-then-edit beats memory; Draft 03’s own §15.8 says so.** (R1 · **in Redraft**)
4. **New §15 forced renumbering—budget one structural pass for heading churn.** (R5 · **new**)
5. **Practice belongs in its own block, then typed incidents—not only abstract hints.** (R6 · **new**)
6. **Flat-token claims in 02 were honest mistakes fixed in 03—reread for overclaim.** (R8 · **new**)
7. **§5.1 and §15 were replaced, not endlessly patched—sometimes swap the subsection.** (R9 · **partial**)
8. **Evidence classes in 03 are the paper eating its own cooking.** (R7 · **new**)

---

## 9. What worked (summary)

- Clear **theory spine** with **surgical** expansion at Clerk, types, fractal, sync, practice.
- **Retrospective** turn: theory explains behavior already seen in Workshop week.
- **Self-correction** in 03: source audit, softer P11, richer fractal detection.
- **Renumbering** mostly kept proposition and test IDs stable (**P1–P11**, Test letters).

## 10. What did not work as well (summary)

- **Overclaim** in 02 (tokens, flat budgets) required a second pass.
- **Section 15** label reused for different content across versions—confusing for outsiders.
- **Repetition** across abstract, body, conclusion for the same week-one story.
- **02 §5.1** too narrow (literal only); real failures needed **contract** and **transition** tiers—caught in round 2, not round 1.

---

Model: Cursor (researcher)