# How a book is set up — plain walk-through

**Status:** proposal for Matthew (Director). Design fire-sale, 2026-12-10. Not seated.  
**Branch:** `firesale/book-setup-2026-12-10`  
**Built from:** `docs/design/wm-research/RESEARCH.md`, `RESEARCH-TEMPLATES.md`, `SOURCES.md`; Stage 2 cores at `origin/cursor/stage2-cores-2026-12-09` (`06a75717`).

Labels in this doc:

- **Ruling** — kept as given; not re-litigated here.
- **Proposal** — suggestion only unless a cite names a seated rule.

---

## The big picture

Workshop keeps two books side by side.

| | Work book | Template book |
| --- | --- | --- |
| **Ruling role** | The record of building the Workshop itself. | How to act, what to pull, what to fill, and what gets checked. |
| **Ruling address** | The Stage 1 work book is **`90.50.10`** (spec kit; Stage page spaces). | Desk book **`00.00.02`**, title **"templates"**, on the kernel desk (**t743u**, **D2**). |
| **Who reads** | Everyone, including the Workshop Manager board. | The clerk (**wf**) and the guardian; workers get content **sent** to them, not a browse slot (**v17** item 9). |
| **Who writes** | **wf** records passes on work pages (only writer to the pass log). | Templates change only when a pack changes them (**D140**: temporary book now; vetted before all desks). |

**Compute** uses the template book to load recipes and hand work to models. **wf** stays the clerk: claim, return, check, close. The Workshop Manager in Stage 2 **reads** that truth first; it does not replace wf.

Stage 2 (**ruling**, Matthew **t832u**, Stage 2 Overview core **S2-D11**) works toward the **Workshop Manager**: the board, sign-in, and starting to connect wf into the Manager. **Lock the door** is a **later stage**, not named here (**S2-D12**).

---

## What “valid” means at the door

**Ruling:** A container without a **`0000`** sentinel is **not valid**. The book’s identity lives at page **`0000`** (face **00** registry): title, type, and how this book hangs off desk and shelf (**Note 2** in stage page spaces).

Everything below assumes **`0000` exists** and the compute has stamped the book.

---

## Walk-through: setting up the **work** book

Read this top to bottom. That is the usual **order of page kinds** as a book grows.

### 1. Door — page `0000`

**Kind:** book door (registry on face **00**).

**Ruling:** **`0000`** is required. Without it, the book is not a valid container.

**How it works:** Face **00** is the stamp and registry. The band list and type information inherit up from desk and shelf (**Note 2**). Nobody hand-edits faces; the log is truth, faces are views.

### 2. Static low pages — `0001`–`0019` (proposal shape)

**Kind:** overrides (if any), then required static pages.

**Proposal** (from book-layout draft; **Q30** still open on exact numbering): after the door, the book holds **contents**, **dictionary**, and **concordance** in the static band. Overrides stay empty while the app is built (**R21** in research cites).

**How they work:** The compute keeps derived lists (e.g. contents) aligned with what is in the log. These are not job pages.

### 3. Working static pages — `0020`–`0099` (proposal)

**Kind:** working pages allowed before user bands (**R17** in research).

**Proposal:** Use for early Workshop build pages that already live low in **`90.50.10`** (Stage 1 band). Stage 2 **adds forward** in **`1000`–`1999`** without replacing the book (**RESEARCH.md** §3.2).

### 4. Standard kernel bands — `0100`–`0999` (proposal)

**Kind:** kernel-defined bands on the desk book pattern.

**Proposal:** Present on a full desk book; the fire-sale focus for Stage 2 is the **stage thousand** below, not re-mapping Stage 1.

### 5. Stage thousand — user space `1000`–`1999` on the work book

**Ruling:** Stage 2 starts at **1000**; Stage 3 at **2000**, and so on — room per stage (Director frame; **STAGE-PAGE-SPACES.md** §2).

Inside **`1000`–`1999`**, hundreds are named by **N-digit** role (**Note 6**):

| Order you open bands (Stage 2 MVP slice) | Hundred role | Register (NN00) | Master (NN01) | Continuation (NN99) |
| --- | --- | --- | --- | --- |
| 1 — plan and docs | **N0** | **1000** | **1001** | **1099** |
| 2 — dev / workflow (where we start building) | **N4** | **1400** | **1401** | **1499** |
| 3 — labs (when needed) | **N7** | **1700** | **1701** | **1799** |

Other hundreds (**1100`–`1300`, `1500`–`1600`, `1800`–`1900`) are **TBD**: no work yet (**Note 6**). Do not treat them as implicit job ranges.

**Stage 2 core read order** (Band Open): Prime may open **N0** first, then **N4**, then **N7** when labs matter — same session style as **wf build** (**S2-Q7**).

### 6. Opening one band (register + master)

**Kinds:** **register** (`NN00`) then **master** (`NN01`). Together they are the **door into the hundred** (**Note 2**: door = **NN00 + NN99** pair; **NN00** is the register).

**Flow** (Stage 2 Band Open core; **proposal** detail until templates are seated):

1. Prime runs a **wf build**-style session and picks the band hundred (e.g. **1400** for N4).
2. **wf** applies the **NN00** template → compute **writes** the register page.
3. Prime fills **title**, **role**, **lead** on the register (person-owned fields).
4. **wf** applies the **NN01** template → compute **writes** the master and **links both ways** (**axiom 8**).
5. Prime frames the master: **goal**, **why**, **minimum**, **done-when**, **order**, **out of frame** (NN01 draft template).
6. Band is in a **drafted** framing state — not “ready for random job pages” until follow-on passes say so (**S2-Q5** in research: band state wording).

| Page kind | Job | Who writes (ruling pattern) |
| --- | --- | --- |
| **NN00 register** | Door into the band; contents list; pointers to master and job pages; band registry under book registry | **Compute** fills stamp and derived fields; **Prime** fills title, role, lead (**Note 1**: bands come from templates) |
| **NN01 master** | Authority, lead, and **frame** of the band — the plan, not a single implementation job | **Prime** / band lead; compute checks links |
| **NN99 continuation** | Sentinel when the hundred overflows | **Compute** when needed |

**Not a job page:** **NN01** is master authority (**Q2** template). SeqAddr today still says jobs may sit **`NN01`–`NN98`**; the Q2 template conflicts (**K4** in research). **Ruling kept:** **NN01** is master; job range inside N4 after **1401** stays **open** until SeqAddr amendment (**STAGE-PAGE-SPACES.md** §1.3).

### 7. Work pages — the “cars”

**Kind:** workflow **job page** (default page type).

**Proposal:** Job pages sit **`NN02`–`NN98`** inside the band once the amendment closes the range (**RESEARCH-TEMPLATES.md** §6). Until then, treat “job pages after **NN01**” as **placement TBD**, not seated.

**How each work page works:**

- **Address + title** are paired for life once seated (**R31**).
- **Faces 00–08** print from the **page log**. No hand-edited faces.
- **Face 05** holds **passes** **`05.NN`** — each pass is one **work order** (WM-DEMO: Page screen = the car; Work order screen = one pass).
- **Face 08** maps links and dependencies both ways (**axiom 8**).
- The page **cites** which template version it used (**CD-D34**).

**Face jobs (ruling D24):**

| Face | Job on every page |
| --- | --- |
| **00** | Stamp and registry |
| **01** | Law |
| **02** | Schema / templates (on work pages: filled values that landed from templates) |
| **03** | Operate |
| **04** | User why |
| **05** | Tasks (passes / work orders) |
| **06** | Notes |
| **07** | Reserved |
| **08** | Map of links and dependencies |

Pass cycle on **`05.NN`** (**ruling** **t823u**, **t828u**): **draft → ready → return → review → closed**. Board columns like “Working” come from **claim + clock**, not extra pass states (**RESEARCH-TEMPLATES** conflict **K3**, ruling kept).

### 8. What the Workshop Manager sees (Stage 2)

**Not new page kinds** — **views** on existing logs (**proposal** WM-DEMO-01):

| WM screen | Reads | Writes in Stage 2 |
| --- | --- | --- |
| Board | Every job page’s log in the book | **None** |
| Page | Faces + passes | **None** |
| Work order | One pass + pack view | **None** |
| Who is working | Claims + sign-in / clock | **None** (clock never writes wf — **Q7** ruling A) |
| Review notes | WM-local notes file | WM notes only |

**Ruling:** The **log is truth**; the board displays it (**G5**). Industry “drag the card” is **not** our Stage 2 move (**K2**).

---

## Walk-through: the **template** book (`00.00.02`)

Separate book. **Not** a renamed work book (**t743u**).

### Order of page kinds inside the template book

1. **Door `00.00.02.0000`** — template book registry (**ruling** pattern: valid container needs **`0000`**).
2. **Template pages** — **one page per piece of work** (pack, return, band-open, check note, sign-in display recipe, etc.) (**N14** shape; checks on face **02** per **t746u**).
3. **Proposal:** Static band layout inside **`00.00.02`** (which hundreds hold which template families) waits on **Q30** — research does not seat template page numbers yet.

### How one template page works

Same face jobs (**D24**). On a **template** page specifically:

| Face | Holds |
| --- | --- |
| **00** | Address, title, template kind, where it may be used |
| **01** | Law: axioms, who may use it |
| **02** | **Every field** with guardian check **beside** the field (**t746u**) |
| **03** | **Act** (how) and **pull** (what to read) |
| **04** | Why this template exists |
| **05** | Passes on the template itself (lineage; new version = new pass, **CD-D34**) |
| **06** | Notes from past runs |
| **07** | Reserved |
| **08** | Map: pulls and “used by” |

**One run** when wf hands work (**RESEARCH.md** §2.1, **RESEARCH-TEMPLATES.md** §4.1):

1. Resolve template in **`00.00.02`**.
2. Load seated content (live version on face **05** when seated).
3. Hand **out** act, pull, and fill prompts.
4. Take **back** filled fields.
5. Guardian runs checks from face **02**; writer records on the **work** page at **`lands-on:`** faces — **never** edit the template in place.

**Proposal — five shapes to seat first** (**RESEARCH-TEMPLATES.md** §4.4–4.8): work (pack + return), check note, band open (**NN00** + **NN01**), sign-in session, template-for-templates. Kit files under **`templates/v5/`** remain today’s live hand-out until wf loads seated pages (**C1** direction).

---

## Stack in one glance (bottom = truth)

```text
Sign-in / clock (local, not secured first in Stage 2)
Workshop Manager views (read-only Stage 2)
Template book 00.00.02 (recipes)
Guardian (checks; no write handle)
wf clerk / writer (only writer to pass log)
Page logs + SeqAddr record
```

Build order aligned with Stage 2 (**proposal** **RESEARCH.md** §5.1): stable **derivation** (board matches wf) → read-only WM → sign-in display → template pages seated → wf loads template faces → WM actions through wf later → **lock the door** in a **later stage**.

---

## Where research disagreed — ruling kept

| ID | Difference | Kept ruling |
| --- | --- | --- |
| **K1** | All-zero door (**R13**) vs door = **NN00 + NN99** (**Note 2**) | Both stay on the record; not a Stage 2 goal; amendment follow-up |
| **K4** | SeqAddr jobs **`NN01`–`NN98`** vs **NN01** = master | **NN01** is master; amendment pending |
| **K2** | Industry board dispatches work | WM read-only Stage 2; wf is clerk |
| **K3** | Extra pass state names in older drafts | **t823u / t828u** cycle; “Working” is a board view |
| **K9** | Templates band on work desk | Templates only in **`00.00.02`** (**D2**, **t743u**) |

---

## Parked for the Director (not decided here)

### Q-A — Template page numbering inside `00.00.02`

**Question:** Where do template pages live — static low pages, a dedicated hundred, or one band per template family?

**Why it matters:** Compute must resolve **address + title** before every hand-out; builders need a stable catalog on face **00** of the template book.

**Options:** (1) **`0010`–`0099`** static catalog like a work book; (2) **`0100`–`0999`** “kernel templates” band; (3) first user band at **`1000`** with one page per shape T1–T5.

**Suggested default:** Start with **proposal** shape (1) for the first three templates (band open, pack, return) and revisit when **N9** “finished template book” test runs — **do not seat** without Matthew.

### Q-B — WM “board derive” as a template page vs code-only spec

**Question:** Should the rules that turn **`log.jsonl`** into board columns be a seated template page in **`00.00.02`** (Shape C in **RESEARCH.md**) or stay a code spec until the kernel template book milestone (**t744u**)?

**Why it matters:** A seated page makes derivation auditable; code-only is faster for WM-DEMO-01.

**Options:** (1) Code spec + golden tests only; (2) Seated read-only template page describing inputs/outputs/checks; (3) Hybrid: spec now, page when template book is “finished.”

**Suggested default:** **(3)** hybrid — **proposal** only.

### Q-C — Board column for “on clock” vs “claimed”

**Question:** Does the Workshop Manager show sign-in/clock and wf **claim** as one combined “who is working” column or two permanent columns?

**Why it matters:** Stage 2 goal 3 is sign-in; wf claim is separate authority (**clock never writes wf**).

**Options:** (1) One merged column with source labels; (2) Two columns; (3) Merged for demo, split after punch clock hardens.

**Suggested default:** **(1)** for Stage 2 demo readability — **proposal**.

### Q-D — First job page address inside N4 after `1401`

**Question:** After master **`1401`**, do implementation jobs start at **`1402`**, share numbering with another convention, or wait for SeqAddr amendment text?

**Why it matters:** Band Open and WM board need stable rows per page; **UNKNOWN** in **STAGE-PAGE-SPACES.md** §2.1 table footnote.

**Options:** (1) **`1402+`** sequential; (2) **`NN02`** relative within band only (display as full SeqAddr); (3) No job pages until amendment seats the range.

**Suggested default:** **(3)** for seating discipline; **(2)** for design sketches — **proposal**.

### Q-E — Face 03 on templates: prose vs structured cards

**Question:** Should **act** and **pull** on template face **03** stay long prose (like today’s kit files) or structured cards for models?

**Why it matters:** Affects wf migration off **`templates/v5/`** and guardian/check tooling.

**Options:** (1) Prose blocks; (2) Structured card list; (3) Prose now, structured when template writer (T5) exists.

**Suggested default:** **(3)** — **proposal**.

---

## Suggested read order for Matthew

1. This walk-through (order of page kinds + two books).
2. Stage 2 Overview core — four WM goals and **`1000` / `1400` / `1700`** map.
3. Band Open + NN00 + NN01 cores — one band open flow.
4. **`docs/design/wm-research/RESEARCH.md`** — findings first, then template shapes.

---

Model: Cursor (designer)