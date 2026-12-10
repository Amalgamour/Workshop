# Catalog of page kinds — what a book needs and how compute uses templates

**Status:** proposal for Matthew (Director). Fire-sale design survey, 2026-12-10. Not seated. No core pages edited.  
**Branch:** `firesale/page-kinds-2026-12-10`  
**Sources read:** `cursor/wm-research-2026-12-09` (`docs/design/wm-research/RESEARCH.md`, `RESEARCH-TEMPLATES.md`); `firesale/book-setup-2026-12-10` (`docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md`); `firesale/wm-research-review-2026-12-10` (`docs/journal/firesale-2026-12-10/wm-research-review/REVIEW.md`); Stage 2 map on `cursor/stage2-cores-2026-12-09` (`docs/spec/STAGE-PAGE-SPACES.md`).

---

## Rulings this catalog keeps (not re-litigated)

| Topic | Ruling |
| --- | --- |
| Two books | **Work book** `90.50.10` records building Workshop. **Template book** `00.00.02` "templates" on the kernel desk is separate (**t743u**, **D2**). |
| Valid container | Missing page **`0000`** sentinel → container is **not valid**. |
| Face jobs (**D24**) | **01** law · **02** schema/templates · **03** operate · **04** user why · **05** tasks · **06** notes · **07** reserved · **08** map |
| Checks | Guardian checks sit on **face 02**, **beside each field** (**t746u**). This pass only says *where* a check would sit; no enforcement built here. |
| Seated face address | Legal form is full **`DD.SS.BB.PPPP.FF`** with **no tail**. |
| Pass cycle (display) | **draft → packed → ready → open → return → review → closed**. **Ready** = ready for building (issued, not claimed). **Return** = after work is completed. **Stored tail** in the log stays **`pack`** where seqAddr uses that word. |
| Stage 2 | Goals aim at **Workshop Manager** (board, sign-in, wf interconnect). **Lock the door** is a **later stage** (**S2-D12**, Matthew 2026-12-09). |
| Below `0100` | Four sections on a full book: **`0000`–`0019`** static (including door and required low pages) and **`0020`–`0099`** working pages (**R17**; exact static numbering still **Q30**). |
| Writer | Only **wf** writes the pass log on work pages; WM Stage 2 **reads**. Clock **never** writes wf. |

When sources disagree, both are recorded in § Conflicts and in per-kind notes. Nothing here overrides a seated decision.

---

## How to read each entry

For every **page kind**:

1. **Purpose** — plain words.  
2. **Faces** — which faces carry content (views from log; nobody hand-edits faces).  
3. **Template** — which recipe in `00.00.02` (or kernel draft path) would create or run it.  
4. **What compute does** — one run when wf applies that template.  
5. **Status** — **Ruling** (cited) vs **Proposal** (design only).

**Cite** points at the file that states the kind or template shape.

---

## A. Book shell (both work book and template book)

### A1. Book door — page `0000`

| | |
| --- | --- |
| **Purpose** | Container identity: title, type, how the book hangs off desk and shelf. Without it the book is invalid. |
| **Faces** | **00** only for law of the door (**R10**); stamp and registry fields. |
| **Template** | **Proposal:** kernel door stamp template (not seated); type may become `door` per `page-types.md` draft. |
| **Compute** | On book birth or import: write **`0000`**, stamp face **00**, inherit parent registry chain (**Note 2**, `STAGE-PAGE-SPACES.md`). |
| **Status** | **Ruling** (missing `0000` = invalid). Shape of extra fields = **Proposal** (`docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` § walk-through work book step 1). |
| **Cite** | `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md`; `docs/spec/STAGE-PAGE-SPACES.md` §1.4; `docs/design/page-types.md` §1 (`door`). |

### A2. Override pages — `0001`–`0009` (optional)

| | |
| --- | --- |
| **Purpose** | State what the book overrides elsewhere, why, and what it should achieve (**R7**). |
| **Faces** | Content faces allowed (unlike door); **Proposal** which face holds the four statements (**Q24** open). |
| **Template** | **Proposal:** `override` type template (`page-types.md`). |
| **Compute** | **Proposal:** none while app is built — **R21** “no overrides for now.” |
| **Status** | **Ruling** R21 empty band; **Proposal** for type and placement. |
| **Cite** | `docs/design/page-types.md` §1; `docs/design/PACK-TEMPLATE.md` change note (R21). |

### A3. Contents — static low page (e.g. `0010`)

| | |
| --- | --- |
| **Purpose** | Human list of what is in the book; derived from the log. |
| **Faces** | **Proposal:** operate/listing face(s) per book-layout; not a job page. |
| **Template** | **Proposal:** kernel “required static” template (no seated NN address; **Q30**). |
| **Compute** | Rebuild listing when pages or titles change (`RESEARCH-TEMPLATES.md` §5.2). |
| **Status** | **Proposal** (exact page number **Q30**). |
| **Cite** | `docs/design/wm-research/RESEARCH-TEMPLATES.md` §5.2; `docs/design/book-layout.md` (draft, on stage2 branch). |

### A4. Dictionary — static low page (e.g. `0012`)

| | |
| --- | --- |
| **Purpose** | Workshop words used in this book; face **03** on dictionary may hold counted cards (**D365** working path). |
| **Faces** | Registry on **00**; counted content on **03** per fixed counter law, not per page type. |
| **Template** | **Proposal:** same static band template as contents. |
| **Compute** | Maintain derived dictionary from log and seated entries. |
| **Status** | **Proposal** numbering; **Ruling** that counters on **05** and **06** (and dictionary **03**) are not chosen by page type (**D365**). |
| **Cite** | `docs/design/page-types.md` §1 (dictionary); `docs/design/wm-research/RESEARCH-TEMPLATES.md` §5.2. |

### A5. Concordance — static low page

| | |
| --- | --- |
| **Purpose** | Cross-links and lookups for readers. |
| **Faces** | **Proposal:** listing / map faces. |
| **Template** | **Proposal:** static band template (**Q30**). |
| **Compute** | Derive from links recorded on face **08** across the book. |
| **Status** | **Proposal**. |
| **Cite** | `docs/design/wm-research/RESEARCH-TEMPLATES.md` §5.2; `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` §2. |

### A6. Working static pages — `0020`–`0099`

| | |
| --- | --- |
| **Purpose** | Early build and ops pages allowed before user bands (**R17**); e.g. existing low pages in `90.50.10`. |
| **Faces** | Per page type (`workflow`, `general`, …) on stamp **00**. |
| **Template** | **Proposal:** none global — each page seated with its own pass or manual open. |
| **Compute** | Treat like any work page once seated; no special band register. |
| **Status** | **Ruling** range (**R17**); membership = **Proposal** per book. |
| **Cite** | `docs/design/wm-research/RESEARCH-TEMPLATES.md` §5.2; `docs/design/wm-research/RESEARCH.md` §3.2. |

### A7. Kernel standard bands — `0100`–`0999`

| | |
| --- | --- |
| **Purpose** | Desk-pattern bands shipped with a full kernel book. |
| **Faces** | Each band: **NN00** register + **NN01** master pattern repeats. |
| **Template** | **Proposal:** kernel band-open (**T3** / Shape **A**) when Prime opens them. |
| **Compute** | Same as user-band open (see **B2**, **B3**). |
| **Status** | **Proposal** for Stage 2 fire-sale focus (work happens in stage thousand). |
| **Cite** | `docs/design/wm-research/RESEARCH-TEMPLATES.md` §5.2; `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` §4. |

### A8. Continuation sentinel — page `9999` (book level)

| | |
| --- | --- |
| **Purpose** | Points to the next book chunk or continuation when user space overflows. |
| **Faces** | **00** stamp; **08** link; type **`pointer`**, **`kind: continuation`** (**Proposal**). |
| **Template** | **Proposal:** pointer/continuation template. |
| **Compute** | Write target when continuation is allocated. |
| **Status** | **Proposal** (grammar in `seqAddr.md`; kind from `page-types.md`). |
| **Cite** | `docs/design/page-types.md` §1; `docs/design/wm-research/RESEARCH-TEMPLATES.md` §5.2. |

---

## B. Work book — stage band internals (`1000`–`1999` etc.)

### B1. Stage thousand map (context, not a page kind)

**Ruling:** Stage 2 user space starts **`1000`**; Stage 3 at **`2000`** (Matthew, frame). Inside the thousand, **N-digit** hundreds (**Note 6**):

| Band | Register **NN00** | Master **NN01** | Continuation **NN99** |
| --- | --- | --- | --- |
| N0 plan/docs | **1000** | **1001** | **1099** |
| N4 dev/workflow | **1400** | **1401** | **1499** |
| N7 labs | **1700** | **1701** | **1799** |

**Cite:** `docs/spec/STAGE-PAGE-SPACES.md` §2; `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` §5.

### B2. Band register — page `NN00`

| | |
| --- |
| **Purpose** | Door into the hundred: band registry, contents list, pointers to master and job pages. **Not** a job page. “Door” in Note 2 sense includes **NN00 + NN99** pair. |
| **Faces** | **00** stamp (`type: band`); **01** law/links; **08** map to **NN01** and members; **Proposal** summary on **01** or **06** for band state. |
| **Template** | **Shape A** / **T3** `band · open` — draft `docs/spec/templates/NN00-REGISTER-TEMPLATE.md`; seated page in **`00.00.02`** **Proposal** (**Q30**). |
| **Compute** | On band open: resolve template in template book → write address, type, **master**=**NN01**, **contents** list, **parent-registry** → link to book **`0000`** → apply guardian checks on face **02** rows (e.g. `address` ends in `00`, `master` ends in `01`) **beside** each field. Prime fills **title**, **role**, **lead** on same template run. |
| **Status** | **Ruling** NN00 = register (**Q2**, Note 1); template file = **Proposal** draft. |
| **Cite** | `docs/spec/STAGE-PAGE-SPACES.md` §1.1; `docs/spec/templates/NN00-REGISTER-TEMPLATE.md`; `docs/design/wm-research/RESEARCH.md` Shape A; `docs/design/wm-research/RESEARCH-TEMPLATES.md` §4.6. |

### B3. Band master — page `NN01`

| | |
| --- |
| **Purpose** | Authority, lead, and **frame** of the band: goal, why, minimum, done-when, order, out of frame. **Not** a routine implementation job. |
| **Faces** | **01** goals/law; **04** why; **06** notes; **08** link back to **NN00**. |
| **Template** | **T3** second half + `docs/spec/templates/NN01-MASTER-TEMPLATE.md` (draft). |
| **Compute** | After **NN00**: write master shell, **band-register** link (axiom 8 both ways), derived lineage; refuse if **NN00** link mismatch. Prime fills goal/why/minimum/done-when/order on face **02** or **01** per NN01 draft (**UNKNOWN** exact face — **Proposal**). |
| **Status** | **Ruling** NN01 = master (**Q2**); conflicts with SeqAddr “jobs **NN01–NN98**” — **K4**, amendment pending. |
| **Cite** | `docs/spec/STAGE-PAGE-SPACES.md` §1.2–1.3; `docs/spec/templates/NN01-MASTER-TEMPLATE.md`; `docs/journal/firesale-2026-12-10/wm-research-review/REVIEW.md` (K4). |

### B4. Band continuation — page `NN99`

| | |
| --- |
| **Purpose** | Sentinel when the hundred overflows; points to next **NN00**. Part of “door” pair (**Note 2**). |
| **Faces** | **00**, **08** (pointer). |
| **Template** | **Proposal:** pointer `kind: continuation` (no separate T-number). |
| **Compute** | When band allocation exceeds capacity: write **NN99**, set **continues** on register. |
| **Status** | **Ruling** role (**Note 2**); automation = **Proposal**. |
| **Cite** | `docs/spec/STAGE-PAGE-SPACES.md` §1.4; `docs/design/wm-research/RESEARCH-TEMPLATES.md` §6. |

### B5. Work page (job car) — `workflow` type, `NN02`–`NN98` **Proposal**

| | |
| --- |
| **Purpose** | One piece of work in the band. **Face 05** passes **`05.NN`** are **work orders** (WM-DEMO). Holds grants, packs, returns, filled template values. |
| **Faces** | **00** stamp; **01** law/goals; **02** landed field values from templates; **03** operate; **04** why; **05** passes; **06** notes; **07** reserved; **08** map (template version, neighbours). |
| **Template** | No single template — pages are born from **pack** / **wf draft** flows using **T1** (work), pack shape **B**, and kit `templates/v5/` until seated (**G6** not started). |
| **Compute** | Pick work template by kind → hand-out **03** act/pull → model or Prime fills **02** on work page at `lands-on:` → guardian runs checks defined on **template** face **02** next to each field → wf writes log tails (**draft/pack/open/return/review/closed** display; stored tail **pack** where applicable). Page cites template address + entry (**CD-D34**). |
| **Status** | **Ruling** faces and log truth; job address range = **Proposal** until SeqAddr amendment (**K4**). |
| **Cite** | `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` §1; `docs/design/wm-research/RESEARCH-TEMPLATES.md` §6; `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` §7. |

### B6. Labs page — in **N7** band

| | |
| --- |
| **Purpose** | Trials and spikes; linked from work pages, not the main delivery car. |
| **Faces** | Same eight faces; **Proposal** `general` or `workflow` with `kind: lab`. |
| **Template** | **Proposal:** none seated; open like a work page when Prime needs a trial. |
| **Compute** | Standard page open; weaker board attention rules (**Proposal**). |
| **Status** | **Proposal** (DEV-WORK-LAB pages draft). |
| **Cite** | `docs/design/wm-research/RESEARCH-TEMPLATES.md` §6; `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` §5 table. |

### B7. Human book board page — e.g. `90.50.10.0424`

| | |
| --- |
| **Purpose** | Legacy/human board on face **01** / **05**; WM **prefers** reading every page log instead. |
| **Faces** | **01**, **05** per existing board work. |
| **Template** | **Proposal:** none — historical seated page. |
| **Compute** | Derive board from logs (**Shape C**) for WM; human page optional. |
| **Status** | **Ruling** WM read log (**G5**); keeping page **0424** = fact on book, not a template kind. |
| **Cite** | `docs/design/wm-research/RESEARCH.md` §4.1; `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` §2 (book board 0424). |

### B8. Sign-in **build** page — e.g. `90.50.10.0427` **Proposal**

| | |
| --- |
| **Purpose** | Track building the sign-in **service** (not runtime punch). |
| **Faces** | Standard work page. |
| **Template** | **Proposal:** ordinary work **T1** when pack exists. |
| **Compute** | Same as **B5**; runtime sign-in is WM + clock, not this page. |
| **Status** | **Proposal** (`RESEARCH.md` §4.5). |
| **Cite** | `docs/design/wm-research/RESEARCH.md` §4.5; `docs/journal/firesale-2026-12-10/wm-research-review/REVIEW.md`. |

---

## C. Template book (`00.00.02`) — page kinds

### C1. Template book door — `00.00.02.0000`

| | |
| --- |
| **Purpose** | Registry of template pages: kinds, versions, which work types each serves. |
| **Faces** | **00** registry (list of template addresses/titles). |
| **Template** | **Proposal:** meta **T5** or kernel registry template. |
| **Compute** | Maintain catalog on face **00** as templates are seated (**D140** temporary book). |
| **Status** | **Ruling** two-book split (**t743u**); catalog automation = **Proposal**. |
| **Cite** | `docs/design/wm-research/RESEARCH.md` §4.1; `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` (template book §1). |

### C2. Template page (generic) — `00.00.02.PPPP` **Proposal** numbers (**Q30**)

| | |
| --- |
| **Purpose** | One recipe for one kind of work: hand-out, hand-back, checks, lineage. |
| **Faces** | **00** kind and allowed targets; **01** law; **02** fields + guardian check **beside each**; **03** act and pull; **04** why; **05** template’s own passes (version lineage); **06** notes; **07** reserved; **08** pulls and used-by. |
| **Template** | **T5** when authoring new templates; otherwise seated by Prime pack. |
| **Compute** | **Pick** template by address/title → load seated **05** version → **pull** pinned content → **hand-out** **03** + fill prompts from **02** → **take back** → run **02** checks → **write work page only** at `lands-on:`; never edit template in place; new version = new pass on template **05** (**CD-D34**). |
| **Status** | **Ruling** face jobs and t746u checks; seated pages = **Proposal** (nothing in `00.00.02` yet, **G6**). |
| **Cite** | `docs/design/wm-research/RESEARCH.md` §2.1; `docs/design/wm-research/RESEARCH-TEMPLATES.md` §4.2–4.3; `docs/spec/drafts/TEMPLATE-FIELDS.md` (draft). |

---

## D. Template kinds (pages that would live in `00.00.02`)

These are **kinds of template page**, each one page per shape.

### D1. Work · pack + return (**T1** / Shape **B**)

| | |
| --- |
| **Purpose** | Prime packs work; builder returns proof against pack. |
| **Faces** | Full template face set (**C2**); hand-out on **03**, fields on **02**. |
| **Template** | **T1**; reuses wf `templates/v5/prompt.txt` + `return.txt` until seated. |
| **Compute** | Drive pass cycle **draft → packed → ready → open → return → review → closed**; validate **job.why**, commits, **may-touch** paths; on **return**, drop claim per punch-clock design. |
| **Status** | **Proposal** seating; **Ruling** pass meanings (**t828u**). |
| **Cite** | `docs/design/wm-research/RESEARCH-TEMPLATES.md` §4.4; `docs/design/wm-research/RESEARCH.md` Shape B. |

### D2. Work · check note (**T2**)

| | |
| --- |
| **Purpose** | Checker judges return: pass/fail, findings, fix list. |
| **Faces** | **02** verdict/findings; **03** act/pull. |
| **Template** | **T2** (proposal page title `work · check note`). |
| **Compute** | After return filed: pull return + diff + tests; run checks; record review step; separate “return filed” vs “checked” (WM-DEMO). |
| **Status** | **Proposal**. |
| **Cite** | `docs/design/wm-research/RESEARCH-TEMPLATES.md` §4.5; `docs/design/wm-research/RESEARCH.md` (industry §1.1). |

### D3. Band · open (**T3** / Shape **A**)

| | |
| --- |
| **Purpose** | Open **NN00** + frame **NN01** in one wf session. |
| **Faces** | **02** rows for register and master fields; **03** act “open a band”. |
| **Template** | **T3** + NN00/NN01 draft files. |
| **Compute** | See **B2** + **B3**; band framing state **drafted** ≠ pass **ready** (**S2-Q5**). |
| **Status** | **Ruling** band pattern; **T3** text = **Proposal**. |
| **Cite** | `docs/design/wm-research/RESEARCH-TEMPLATES.md` §4.6; `docs/spec/templates/NN00-REGISTER-TEMPLATE.md`; `docs/design/wm-research/RESEARCH.md` Shape A. |

### D4. Session · punch (**T4** / Shape **D**)

| | |
| --- |
| **Purpose** | Describe clock UI and fields; clock store separate from wf. |
| **Faces** | **02** who/state/time; **01** rule “never writes wf”. |
| **Template** | **T4**; **WO-PUNCH-CLOCK-01**. |
| **Compute** | Display and record punch events locally; correlate with `page-pass` claim for WM “who is working”; stop **working** on return filed. |
| **Status** | **Ruling** clock ≠ wf writer; **T4** page = **Proposal**. |
| **Cite** | `docs/design/wm-research/RESEARCH-TEMPLATES.md` §4.7; `docs/design/wm-research/RESEARCH.md` Shape D. |

### D5. Template · write (**T5**)

| | |
| --- |
| **Purpose** | Author new template pages; **tried-by** someone who did not write it (**axiom 9**, **N9** test). |
| **Faces** | **02** field list; **03** act/pull; **04** why. |
| **Template** | **T5** (meta). |
| **Compute** | Validate field rows have checks; seat new template page in `00.00.02` via pack-only write path. |
| **Status** | **Proposal**. |
| **Cite** | `docs/design/wm-research/RESEARCH-TEMPLATES.md` §4.8. |

### D6. Board derive rules (**Shape C**)

| | |
| --- |
| **Purpose** | Spec turning each `log.jsonl` into WM columns: step, claimed-by, lock-held-by, next, bucket. |
| **Faces** | If seated: **02** inputs/outputs as fields with checks; else lives in code + golden tests. |
| **Template** | **Shape C** — **not** a model template; read-only recipe. |
| **Compute** | Pure derive layer; must match `wf board` / WM-DEMO AT-03. |
| **Status** | **Proposal** whether to seat in `00.00.02` (Director **Q-B** / **P3**). |
| **Cite** | `docs/design/wm-research/RESEARCH.md` Shape C; `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` Q-B. |

### D7. Pack hand-out only (kit / `PACK-TEMPLATE.md`)

| | |
| --- |
| **Purpose** | Fixed pack shape compute fills at **pack** step before **ready**. |
| **Faces** | On **work** page **05** pack view; template defines allowed cards. |
| **Template** | Kit `templates/v4/pack.txt` today; Shape **B** when seated. |
| **Compute** | Fill goal, jobs, may-touch, start-sha, pack-hash; guardian checks on template **02**. |
| **Status** | **Proposal** (`docs/design/PACK-TEMPLATE.md`); **Ruling** pack vs ready timing. |
| **Cite** | `docs/design/PACK-TEMPLATE.md`; `docs/design/wm-research/RESEARCH.md` Shape B. |

---

## E. Not page kinds (WM views on existing logs)

| View | Reads | Writes (Stage 2) | Status |
| --- | --- | --- | --- |
| Board | All job page logs in book | None | **Ruling** G5 |
| Page (car) | Faces + passes | None | **Ruling** WM-DEMO |
| Work order | One `05.NN` + pack view | None | **Ruling** |
| Who is working | Claims + clock | None (clock ≠ wf) | **Ruling** |
| Review notes | WM-local file | WM notes only | **Proposal** C3 WM-DEMO |

**Cite:** `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md`; `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` §8.

---

## F. Desk-level (outside book pages)

### F1. Axioms — desk level, not a book page **Proposal**

| | |
| --- |
| **Purpose** | Axiom cards outside any single book (**R6**). |
| **Faces** | N/A (not `DD.SS.BB.PPPP`). |
| **Template** | **Proposal:** type `axioms` (`page-types.md`). |
| **Compute** | Attach axiom cite grammar to checks site-wide. |
| **Status** | **Proposal** (QD09 address open). |
| **Cite** | `docs/design/page-types.md` §1 (`axioms`). |

### F2. Model register book **Proposal** (**N1**)

| | |
| --- |
| **Purpose** | Slot names beside template book; keys later. |
| **Faces** | If seated: small registry book pattern like **A1**. |
| **Template** | **Proposal** none seated. |
| **Compute** | **Proposal** list slots for sign-in (**t718u**). |
| **Status** | **Proposal** only. |
| **Cite** | `docs/design/wm-research/RESEARCH-TEMPLATES.md` §6 table. |

---

## G. Conflicts (both kept on record)

| ID | Tension | Kept ruling |
| --- | --- | --- |
| **K1** | **R13** all-zero door vs **Note 2** door = **NN00 + NN99** | Both on record; not Stage 2 goal (`RESEARCH.md` §6). |
| **K2** | Industry board dispatches work | WM read-only; wf clerk Stage 2. |
| **K3** | Shorter pass lists in older drafts | Full display cycle incl. **packed**, **open**; **ready** = issued for building; log tail **pack** (`RESEARCH.md` vs `RESEARCH-TEMPLATES.md` K3 — **REVIEW** prefers full chain for alignment). |
| **K4** | Jobs **NN01–NN98** in SeqAddr vs **NN01** master | **NN01** is master; amendment pending. |
| **K5** | GUI WM “later” vs **t785u** demo | Newest demo direction; not Stage 1 gate. |
| **K9** | Templates band on work desk | Templates only **`00.00.02`**. |
| Internal | Four shapes **A–D** vs five **T1–T5** | Both proposals; **T5** is extra meta-template. |

**Cite:** `docs/journal/firesale-2026-12-10/wm-research-review/REVIEW.md`; `docs/design/wm-research/RESEARCH.md` §6; `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` § conflicts.

---

## H. Parked Director questions

### H1. Template page numbering inside `00.00.02` (**Q30** / **P4**)

**Question:** Where do template pages live — static low band, kernel `0100` band, or first user thousand?

**Why it matters:** Compute must resolve **address + title** before every hand-out.

**Options:** (1) `0010`–`0099` catalog; (2) `0100`–`0999` kernel templates band; (3) `1000+` one page per family.

**Suggested default:** (1) for first three templates (band open, pack, return); revisit at **N9** “finished template book” — do not seat without Matthew.

**Cite:** `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` Q-A; `docs/journal/firesale-2026-12-10/wm-research-review/REVIEW.md` P4.

### H2. Seat board-derive (**Shape C**) as template page?

**Question:** Code spec + golden tests only, or seated read-template page in `00.00.02`?

**Why it matters:** Recipe audibility vs WM-DEMO speed.

**Options:** (1) Code only Stage 2; (2) Seated derive template; (3) Hybrid now, seat later.

**Suggested default:** (3) hybrid.

**Cite:** `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` Q-B; `REVIEW.md` P3.

### H3. Clock column vs claim column on board

**Question:** One merged “who is working” or two permanent columns?

**Why it matters:** Separate stores until secured sign-in.

**Options:** (1) Merged with source labels; (2) Always two columns; (3) Claim only until punch is live, then merge when both exist.

**Suggested default:** (3) for Stage 2 goal 3.

**Cite:** `REVIEW.md` P2; `docs/design/wm-research/RESEARCH.md` open item 3; walk-through Q-C.

### H4. First job page address after N4 master `1401`

**Question:** Do jobs start at `1402`, use band-relative **NN02** display, or wait for amendment?

**Why it matters:** Board rows need stable addresses.

**Options:** (1) Sequential full addresses; (2) Band-relative **NN02+**; (3) No job pages until amendment.

**Suggested default:** (3) for seating discipline; (2) for sketches.

**Cite:** walk-through Q-D; `STAGE-PAGE-SPACES.md` §1.3.

### H5. Pass cycle on board vs log sub-steps (**P1**)

**Question:** Show all seven words on columns, or five states plus badges for **packed** / **open**?

**Why it matters:** `RESEARCH-TEMPLATES.md` shortens cycle; Overview diagram omits **packed**/**open**.

**Options:** (A) Full chain on board; (B) Five states + badges; (C) Defer until `wf board` derivation frozen.

**Suggested default:** (B).

**Cite:** `docs/journal/firesale-2026-12-10/wm-research-review/REVIEW.md` P1.

### H6. Face **03** on templates: prose vs structured cards

**Question:** Keep kit-style prose blocks or structured act/pull cards?

**Why it matters:** wf migration off `templates/v5/`.

**Options:** (1) Prose; (2) Structured cards; (3) Prose now, structure when **T5** exists.

**Suggested default:** (3).

**Cite:** walk-through Q-E.

### H7. Connect wf acceptance test for Goal 4

**Question:** What proves “interconnected” — live log path parity, latency, or single-book scope?

**Why it matters:** Research implies live reads; neither research file states one acceptance line.

**Options:** (A) WM reads same book path wf writes; (B) plus snapshot fallback; (C) plus write-back later stage.

**Suggested default:** (A) for Stage 2 done.

**Cite:** `REVIEW.md` proposals §3.

---

## I. Suggested read order (Matthew)

1. This catalog (kinds + compute + template map).  
2. `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` (growth order).  
3. `docs/design/wm-research/RESEARCH.md` (findings + shapes A–D).  
4. `docs/design/wm-research/RESEARCH-TEMPLATES.md` (T1–T5 detail).  
5. `docs/journal/firesale-2026-12-10/wm-research-review/REVIEW.md` (checker alignment).

---

Model: Cursor (designer)