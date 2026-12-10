# Stage 3 framing check (firesale overnight)

**Role:** Cursor checker for Prima (report only; no edits to framing or core pages on this pass).  
**Framing reviewed:** `docs/journal/firesale-2026-12-10/stage3-framing/FRAMING.md`  
**Starting ref:** branch `firesale/stage3-framing-2026-12-10`  
**Checked:** 2026-12-10  

**Recorded decisions used as yardstick** (Matthew / seated notes cited elsewhere in repo):

- Stage 2 works toward the **Workshop Manager**, with the board, sign-in, and wf starting to connect; Matthew approved **four goals** on 2026-12-09 (t832u; `Stage 2 Overview Core Design.html`, `STAGE2-CORE-LIST.md`).
- **“Move lock the door to a later stage.”** (Matthew, 2026-12-09, S2-D12). The later stage is **unnamed** — do not assign it.
- **Framing first;** hardening, guards, and refusal tests come later (t813u; Stage 2 assumptions / dashed “later” framing).
- **A sub-lead never closes; only the Prime closes** (D141, D156; Sign-in core, wf core pass diagram).
- **Standard faces:** 01 law, 02 schema/templates (field + check), 03 operate, 04 user why-face, 05 tasks, 06 notes, 07 reserved, 08 map of links (workshop template convention; e.g. `WORKSHOP-CORE-DESIGN` review packs, t746u / CD-D7).
- **Guardian checks** belong on **face 02 next to each field** (same convention).

---

## Summary

`FRAMING.md` is a solid index of Stage 3 core pages, Prima assumptions (S3-A1–A12), relayed-vs-Matthew labeling, and open `GUARDIAN-LAYER` Q1–Q10. It correctly treats Stage 3 HTML as **proposal, not seated** and **passes parked** (S3-A3), aligned with “framing first.”

One **stale** line in the framing note itself contradicts Matthew’s 2026-12-09 lock-the-door move. Several **Stage 3 core pages** the note summarizes still describe **Stage 2** as supplying “locked door” — the framing note does not flag that drift. The note does **not** surface Workshop Manager / four-goals context, sub-lead close rules, or the standard 01–08 face map for readers who only read the journal.

---

## What matches

| Topic | Finding |
|-------|---------|
| Stage 3 scope | “First proof,” page space 2000–2999, N0 / N4 / N7 band shape — consistent with `STAGE-PAGE-SPACES.md` §3 and Stage 3 overview core. |
| Framing vs execution | States all `docs/design/cores/stage3/` cores are **proposal, not seated**; **S3-A3** parks execution passes — matches “framing first; hardening/refusal later.” |
| Stage 2 dependency (partial) | Core list row 1 mentions **dependency on Stage 2**; surveyed **Stage 3 Overview** diagram says **Stage 2 · Workshop Manager** → Stage 3 first proof (aligns with t832u intent). |
| Checker vs builder | Framing cites **T6** (`DIRECTOR-WORDS-t263-T6.md`); proof story says checker reviews bound return, not builder — matches. |
| Relayed guardianship | Correctly separates Matthew quotes from **relayed** `GUARDIAN-LAYER.md` §1–2 until **Q1**; **S3-A10 / S3-Q7** — matches process in `QUESTIONS-FOR-PRIMA.md`. |
| wf templates | **C1** “Yes that is correct” for wf holding templates — cited in framing table. |
| Instruction guard | **S3-Q6** keeps instruction guard separate; cross-link only on Guardianship core — matches seated Director words (t310u/t311u) as framed. |
| Open questions | Defers to **GUARDIAN-LAYER Q1–Q10** and workflow T5/T7/T8; does not invent new rulings — appropriate for a framing note. |
| Guardian / face 02 (in cores, summarized) | Framing points readers to **Guardianship Rule List** core: **face 02** holds rule cards, face 04 explains, guard separate piece wf calls — directionally aligned with “checks on face 02,” though wording differs from template “beside each field” rows. |
| AI watcher | **S3-A5** dashed “later,” never blocks — consistent with draft guardianship layering. |

---

## What is stale

| Location | Issue |
|----------|--------|
| **`FRAMING.md` line 18** | Proof story bullet 3 says: **Stage 2 “lock the door” first**. Matthew moved lock the door to a **later unnamed stage** (2026-12-09). Stage 2 is Workshop Manager + four goals; lock-the-door core is explicitly **later stage, not Stage 2** (`STAGE2-CORE-LIST.md` row 2; S2-D12). **This line is stale and should not be read as current policy.** |
| **Downstream cores (not edited on this pass)** | The framing note’s proof story matches stale text still present in surveyed cores: **First Proof** lead (“locked door”), diagram **Stage 2 door** / aria-label “Needs Stage 2 locked door”; **Review Tool** footnote “Needs Stage 2 locked door.” **Stage 3 Overview** ring diagram is **not** stale on this point (Workshop Manager, not lock the door). A reader using only `FRAMING.md` bullet 3 will miss that the overview core already diverges. |

---

## What is only a proposal (framing labels this correctly or cites sources)

- Entire Stage 3 core set: **proposal, not seated**; band opens and guard/wf implementation **parked** (S3-A3).
- **Guardianship** §1–2 (“Rules block; AI flags”; guard separate from kernel): **relayed**, proposal until **GUARDIAN-LAYER Q1**.
- **Part F unlock line** and roadmap **built** list (face 09, T5, K11, B11, Part F ×10): **roadmap plan text**, not Matthew quotes (S3-A11).
- **G01–G12** seating, Option A/B placement, rule page address: **draft** §3–4; no seated page number (S3-Q1).
- **T5 face pairing** on Review Tool: **Designer proposed** (`WORKFLOW-TOOLS.md`).
- **N4 job range** inside 2400–2499: **UNKNOWN** (S3-A12).
- **STAGE-PAGE-SPACES** as design with Director answers, **not live SeqAddr law** until amendment — framing states this.
- Card-tier presentation conflict (Overview “Answered” vs Guardianship “warn” for same relayed principles) — framing records without resolving (S3-D2 vs S3-D3/D4).

**Proposal but easy to misread without Director confirmation:** Overview **S3-D2** under “Answered” for “Rules block; AI flags” — framing gap #2 correctly warns this is **not** “Director confirmed.”

---

## Gaps in `FRAMING.md` (not stale, but thin vs yardstick)

- Does **not** summarize Matthew’s **four Stage 2 goals** or “Workshop Manager” phrasing — only generic “dependency on Stage 2” in the core table.
- Does **not** mention **sub-lead never closes / Prime closes** — relevant to proof story roles but seated in D141/D156 elsewhere.
- Does **not** document the **01–08 face map** for readers; Stage 3 narrative centers **face 09** (log/view) and guardianship **face 02/04** without tying to 01 law / 08 map / 07 reserved.
- Does **not** call out **lock-the-door drift** in sibling HTML cores summarized in the same document — overnight risk for Director reading journal only.

---

## Parked Director questions (new on this check)

Existing `GUARDIAN-LAYER.md` Q1–Q10 and workflow T5/T7/T8 remain primary. Additional gaps from comparing framing to recorded decisions:

### Q-A · Proof prerequisite: lock the door vs Workshop Manager

**Question:** For Stage 3 “First proof,” is a **seated locked door** a hard prerequisite before Part F / review-bind demos, or is the prerequisite **Stage 2 Workshop Manager framing** plus **guard-on-path** design (with lock the door seated only when its **unnamed** later stage is chosen)?

**Why it matters:** `FRAMING.md` bullet 3 and First Proof / Review Tool cores still imply **Stage 2** supplies the door; Matthew moved lock the door **out of Stage 2**. Wrong ordering confuses pass sequencing and what “proof” means before compute-only writes are seated.

**Options:**

- A) First proof may proceed in **design/labs** with guard called and replay log, **without** seated lock-the-door; door is a **later-stage** gate for canonical writes.
- B) No Part F execution until **locked door** is seated, regardless of which roadmap stage owns it.
- C) Split: **framing** proof in Stage 3 N7 labs without door; **canonical** proof only after door seats.

**Suggested default:** **A** for design branch framing (consistent with S3-A3, S2-D12, and Stage 3 Overview “Workshop Manager → first proof”); label any door-dependent test explicitly as **blocked on unnamed later stage** until Matthew names it.

---

### Q-B · Face 02 shape on the guardianship rule page

**Question:** On the guardianship **rule list** page, should face 02 follow the **template row** model (each rule / field with its **guardian check beside it** on face 02), or **rule cards** on face 02 with explanations on face 04 as drawn in Guardianship Rule List core?

**Why it matters:** Workshop convention puts **guardian checks on face 02 next to each field** (01 stays meaning card). Stage 3 guardianship core says “face 02 holds rule cards” — may be the same thing with different labels, or a different page shape. Affects G01–G12 seating and clerk/guardian read path (CD-D7 / CD-D10).

**Options:**

- A) **Row model:** each G-rule is a row on face 02 with check column aligned to template convention.
- B) **Card model:** face 02 cards + face 04 prose (current core drawing).
- C) **Hybrid:** cards on 02, but each card includes an inline check reference matching row ids.

**Suggested default:** **A** unless Matthew prefers B for readability of twelve rules — then update drawings in a **design pass** (not this checker pass) and cross-link 01 law on the rule page.

---

### Q-C · Standard face map in Stage 3 journal framing

**Question:** Should the Stage 3 **journal framing note** (not necessarily every HTML core) include a one-paragraph reminder of faces **01–08** when introducing face 09 and guardianship face 02/04?

**Why it matters:** Directors and designers reading only `FRAMING.md` see face 09 and rule-page faces without the shared 01 law / 08 map vocabulary used across workshop template design.

**Options:**

- A) Yes — add to journal framing on a future designer edit.
- B) No — journal points to workshop core / template docs only.
- C) Yes, but only in Stage 3 Overview core, not journal.

**Suggested default:** **B** for minimal journal scope, with an explicit **source map** link to template face convention doc — *if* framing is edited later; checker does not edit on this pass.

---

### Q-D · Close authority in the Stage 3 proof story

**Question:** Should Stage 3 proof-story docs explicitly restate **only the Prime closes; sub-lead never closes** when describing checker → lead handoff (T7/T8 open elsewhere)?

**Why it matters:** Proof narrative emphasizes checker ≠ builder (T6) but not **close** authority; conflating sub-lead check with close is a recurring review theme (D141, wf pass diagram).

**Options:**

- A) Restate D141/D156 in Stage 3 Review Tool / First Proof framing on a future design edit.
- B) Leave as wf-global rule only; Stage 3 cites wf core.
- C) Add to journal `FRAMING.md` roles subsection only.

**Suggested default:** **B** — wf core and Sign-in core already seat it; avoid duplicating unless Matthew wants proof story to stress close for Stage 3 demos.

---

## Artifacts

| Item | Value |
|------|--------|
| Check branch | `firesale/stage3-framing-check-2026-12-10` |
| Framing branch checked | `firesale/stage3-framing-2026-12-10` |
| This file | `docs/journal/firesale-2026-12-10/stage3-framing-check/CHECK.md` |

---

Model: Cursor (checker)