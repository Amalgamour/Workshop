# How compute runs a template — framing note

**Status:** framing for Matthew (Director). Design fire-sale, 2026-12-10. Not seated. No Workshop code, no template engine, no wf changes in this pass.  
**Branch:** `firesale/template-compute-2026-12-10`  
**Parent:** `cursor/wm-research-2026-12-09` at `8827b915befd1e2031049654bb3082734df2d974`  
**Read:** `docs/design/wm-research/`; sibling fire-sale notes `book-setup/WALKTHROUGH.md`, `page-kinds/CATALOG.md` on their branches.

Labels:

- **Ruling** — kept as given; not overridden here.
- **Assumption (Prima)** — designer framing only; needs Matthew or a seated pass to become law.

Matthew asked (2026-12-09) how compute would **run** a template: what the clerk does, what the template book holds, and how that relates to books and page kinds. **wf** is one piece of the stack, not the whole story. This note is **framing first** — plain words, one conceptual run — not an implementation plan.

---

## What “run a template” means here

A **template** is a seated **page** in the template book **`00.00.02`** ("templates" on the kernel desk). It is a **recipe** for one kind of hand-in: what to send out, what to ask back, and what the guardian must verify beside each field.

A **run** is one application of that recipe during a **wf** step on a **work** page (for example one move on a pass **`05.NN`**). The template page is **read**; values land on the **work** page at the faces the recipe names. The template is **not** edited in place when a worker fills a return (**CD-D34**: packs keep the template version they were made with).

**Ruling:** Two books (**t743u**, **D2**). The work book (building Workshop is **`90.50.10`**) holds grants, passes, and what came back. The template book holds definitions and checks. **wf** remains the **only writer** to the pass log on work pages; the Workshop Manager and the clock **read** that log in Stage 2 and do not replace wf.

---

## The run, in plain steps

The research files describe the same spine; this orders it for **compute’s** job without naming an engine.

### 1. Resolve which recipe applies

**Ruling:** For this hand-in, **wf** (the clerk) picks the template by **address and title** in **`00.00.02`**. The work page should **cite** which template version applies when seated (**CD-D34**).

**Assumption (Prima):** Until the template book is seated end-to-end, kit files under `templates/vN/` are today’s stand-in; migrating those into seated pages is direction (**C1**), not done in this framing pass.

### 2. Load the live template content

**Ruling:** Template pages use the same **face jobs** as every page (**D24**): **01** law, **02** schema/templates (every **field** with its guardian check **beside** that field — **t746u**), **03** operate (act and pull), **04** user why, **05** tasks (the template’s own lineage passes), **06** notes, **07** reserved, **08** map.

**Assumption (Prima):** “Live version” means the seated view on face **05** for that template page once packs seat content — exact counter rules follow existing pass law; this note does not seat a template.

### 3. Gather pull material

**Ruling:** Send **content pinned to an exact log entry**, not a browse slot (**v17** item 9, **N12**). Typical pulls: the pack on the work page, the grant, the claim, earlier fix lists (**RESEARCH-TEMPLATES.md** §4.1).

**Compute** (in the ruling sense: machinery that is not the person or the model — **axiom 3**) fills **compute-owned** fields before hand-out and may derive paths, SHAs, and links.

### 4. Hand out

**Ruling:** The worker (person or model slot — **axiom 3**; **Matthew is never a gear** / slot name in the automation sense) receives:

- **Act** — how to do the step (face **03**).
- **Pull** — what to read first (face **03**).
- **Fill** — the field list from face **02**, with compute-owned fields already set.

Workers do not wander the template book; the clerk sends the bundle.

### 5. Hand back

**Ruling:** The worker returns **hand-back** fields at the step named in the template (`when:` in research shapes). **Person-owned** and **model-owned** fields are typed by the right owner; if a model types a **compute-owned** field, the hand-in is refused (**TEMPLATE-FIELDS** pattern; face **02** rows).

**Assumption (Prima):** A separate “why collector” for user why exists in the long-term picture; **Matthew did not want Python** for it and wanted a language he could build himself. **This note does not choose a language.**

### 6. Check beside each field

**Ruling:** The **guardian** runs each check recorded on face **02** next to the field (**t746u**, **CD-D7** shape). Shape checks are guardian territory; **meaning** checks may need a checker pass on a later template (for example **T2** check note).

**wf** records pass or refusal in the log; a failed check keeps the claim until a fix list is addressed (return path in wf design).

### 7. Write on the work page only

**Ruling:** Accepted values are recorded on the **work** page at the faces named in the template (`lands-on:` in research). Faces are **views** of the log; nobody hand-edits a face. The template page’s face **02** stays the definition; face **02** on the work page holds **this job’s** filled values where the recipe says.

### 8. Views are not authority

**Ruling:** PACK lines, board columns, and Workshop Manager screens are **derived**. **`log.jsonl`** on each page is truth (**G5**, event-sourcing alignment in research). Board derive (**Shape C**) may stay code plus golden tests until the template book milestone — **Assumption (Prima):** hybrid **(3)** from sibling parked **Q-B** / **H2**.

---

## How this sits in the pass cycle

**Ruling (display cycle):** **draft → packed → ready → open → return → review → closed**.  
**Packed** is sealed, not yet issued; **ready** is issued and available to claim; **open** is claimed work in progress; **return** is after work is completed; **review** and **closed** finish the loop (**t828u**, **RESEARCH.md** §1.1).

Different templates attach to different steps (pack hand-out at pack, return hand-back at return, check note at review). One template run is **one gated step**, not the whole pass — same pattern as Jira validators in research, but **wf** is the clerk and the log is the record.

**Conflict on record (not settled here):** Older drafts shortened the state list (**RESEARCH-TEMPLATES.md** K3). The **full chain** above is kept for alignment with Overview and WM derivation work (**page-kinds/CATALOG.md** §G **K3**).

---

## Books and validity (context only)

**Ruling:** Any book (work or template) without page **`0000`** is **not a valid container**. Axioms live **outside** books as **`00.axioms`** on the desk (**R6** / kernel build log direction), not inside **`00.00.02`**.

**Ruling:** **No override pages** while building the Workshop app itself (**R21** pattern in book-setup walk-through).

**Ruling:** **Stage 2** is the **Workshop Manager** (board, sign-in, connect wf read path — **t832u**). **Lock the door** is a **later**, unnamed stage (**S2-D12**).

These are not steps inside one template run, but compute refuses to treat a book as open for templated work if the door is missing.

---

## wf’s slice of the run

**Framing:** **wf** is the **clerk and writer**: sessions, picking the template, proposing log entries, and recording outcomes. **Compute** (broader than wf alone) also covers band-open writes, derived board fields, static contents, and filling compute-owned template fields before the model sees the prompt.

**Ruling:** Only **wf** writes the pass log on work pages. The guardian **reads** templates and checks; it does not hold the write handle. The clock **never** writes wf (**Q7** ruling A).

**Assumption (Prima):** Loading face **02** / **03** from seated template pages instead of only kit files is a **later** build step (**RESEARCH.md** §5.1 item 5); Stage 2 can ship read-only WM before that migration.

---

## Template shapes (names only)

Research proposes concrete shapes; all are **proposal** until seated in **`00.00.02`** (**Q30** open):

| Shape | Role in a run |
| --- | --- |
| **T1 / pack + return** | Main builder loop: hand-out at pack, hand-back at return |
| **T2 / check note** | Checker after return filed |
| **T3 / band open** | Compute writes **NN00**, Prime frames **NN01** |
| **T4 / punch** | Clock display recipe; separate store |
| **T5 / write template** | Meta; **axiom 9** tried-by |
| **Shape C** | Board derive rules — read path, not a model hand-out |

Detail stays in **`RESEARCH-TEMPLATES.md`** and **`page-kinds/CATALOG.md`** §D; this note does not duplicate field tables.

---

## Conflicts with research (ruling kept)

| ID | Tension | Kept |
| --- | --- | --- |
| **K1** | **R13** all-zero door vs **Note 2** **NN00 + NN99** | Both on record; not Stage 2 goal |
| **K3** | Shorter pass word lists in older drafts | Full display cycle above |
| **K4** | SeqAddr **NN01–NN98** jobs vs **NN01** master | **NN01** is master; amendment pending |
| **K9** | Templates band on work desk | Templates only **`00.00.02`** |

---

## Parked questions (Director)

Siblings already park these; they block **seating** templates, not this framing story:

| ID | Question | Default (Prima, not law) |
| --- | --- | --- |
| **P1 / H5** | Board shows all seven pass words or five plus badges for packed/open? | Five plus badges |
| **P2 / H3** | One “who is working” column or clock vs claim split? | Start claim-only; merge when punch is live |
| **P3 / H2** | Seat **Shape C** in **`00.00.02`**? | Hybrid: spec + tests now, page later |
| **P4 / H1** | Template page numbers inside **`00.00.02`** (**Q30**) | Low static catalog for first three templates |
| **P5 / H4** | First job page after **1401** | No seating until SeqAddr amendment |
| **P6 / H6** | Face **03** prose vs structured cards | Prose now; structure when **T5** exists |
| **P7 / H7** | Goal 4 “interconnected” acceptance | WM reads same book path wf writes |

---

## Suggested read order

1. This note — one compute run in plain words.  
2. `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` — two books and growth order.  
3. `docs/journal/firesale-2026-12-10/page-kinds/CATALOG.md` — per-kind template map.  
4. `docs/design/wm-research/RESEARCH.md` §2 and `RESEARCH-TEMPLATES.md` §4 — field-level detail.

---

Model: Cursor (designer)