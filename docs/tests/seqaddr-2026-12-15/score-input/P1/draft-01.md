# Sequence Addressing (SeqAddr)

## A page grammar for multi-face work in the Workshop

**Document class:** `theory.paper`  
**Status:** Draft 01 — descriptive; sourced from pinned Workshop specs, not implementation proof  
**Topic:** SeqAddr, the Workshop scheme for locating pages, faces, and workflow state  

---

## Abstract

Workshop stores knowledge as **pages** under hierarchical addresses, not as a flat pile of filenames. **Sequence Addressing** (`seqAddr`) defines how those addresses are spelled, how missing parts are inferred from context, and how each page exposes several **faces**—parallel views of the same work for agents, compute, and people. This paper explains that grammar from the current specification set: the five-axis address, owner and pointer rules, titles and tails, the standard face layout, book and band numbering, links and continuations, and how addresses appear in `.seq` page files and kernel source names. Where the sources mark material as draft, versioned, or an open design plan, this paper says so and does not treat it as seated law.

---

## 1. Why a page grammar

Distributed work needs three things at once: a stable place to put an artifact, a machine-readable statement of what kind of thing it is, and enough history that a later reader need not reconstruct intent from chat memory. The Workshop axioms treat **lineage** as steps added after the past, not silent rewrites, and **connection** as lawful only when written (`docs/spec/Axioms.md` at `97c6309af4b7995376455df3591ea1a86e78a019`). Sequence Addressing is the geometry that sits under those ideas: the axioms supply shape; `seqAddr` supplies coordinates (`docs/spec/seqAddr.md` at `97c6309af4b7995376455df3591ea1a86e78a019`, opening).

A SeqAddr page is not a single document. It is one addressed unit that may carry an **identity** face, a **law** face for models, **schema** and **operate** faces for structure and execution, a **user** face for long-form explanation, **task** counters for packs and passes, **notes** for session traces, and a **map** face for links (`seqAddr.md` §5.1). That separation lets the same page be read at the right level of detail without copying prose into every channel.

This draft is **descriptive**. It follows eight pinned sources only (see `docs/race/race3-seqaddr/SOURCE-LIST.md`). Claims below cite those paths and commit `97c6309af4b7995376455df3591ea1a86e78a019` on `prima/build` unless noted; the lab grammar file uses `24751760306928b9ca3c59aafe54c8a0fd0e266d` on `workstation`.

---

## 2. Axes, containers, and identity

### 2.1 The five axes

An address is built from five dot-separated axes, highest on the left. Widths are exact: a partial width such as `4442.1` is invalid (`seqAddr.md` §1.1).

| Axis | Width | Name | Role |
| --- | --- | --- | --- |
| `DD` | 2 | desk | highest controlling environment |
| `SS` | 2 | shelf | themed work space |
| `BB` | 2 | book | localized environment |
| `PPPP` | 4 | page | the work inside a book |
| `FF` | 2 | face | one view of a page |

A **counter** `NN` (two digits, 01–98) may follow a face. Counters are not a sixth axis; they attach only to faces (`seqAddr.md` §1.1).

Reserved values apply on every axis: `00` (or `0000` on the page axis) means the owner of the level above, itself; `01–09` are reserved; `99` (or `9999` on the page axis) is a **pointer** to look elsewhere (`seqAddr.md` §1.2). Desk `00` is the kernel; desks `10–98` are user environments; each repository is its own namespace with its own kernel (`seqAddr.md` §1.3).

### 2.2 Owners and identity pages

The **owner rule** makes short container notation precise (`seqAddr.md` §1.4). Examples from the spec:

- `DD.00.00` — the desk's own book  
- `DD.SS.00` — the shelf's own book  
- `DD.SS.BB.0000` — the book's own identity page  
- `PPPP.00` — the page's identity face  

Every container is identified by a page `0000` whose stamp holds its title (`seqAddr.md` §1.5). A **page** is identified by face `00`, which holds the page stamp (address, title, state). Individual content faces do not carry their own stamp (`seqAddr.md` §1.5; axiom on face identity in `face00.md` §0 at `97c6309a`).

### 2.3 Reading and finding

The four-digit page is the anchor when reading (`seqAddr.md` §2.1). To the right of the page appear face and optional counter; to the left, ancestors may be omitted and are taken from the **active book**. Examples in the spec show how `4442.01` inside book `10.11.21` expands to `10.11.21.4442.01`.

Without a page number, `21` names a desk, `10.11` a shelf, `10.11.21` a book (`seqAddr.md` §2.2). A **leading dot** addresses the active page: `.04` is face 04 of the page currently in focus (`seqAddr.md` §2.3). Users may write short form; **models** must write the full address and, when the user wrote short form, state it back including any inherited segments (`seqAddr.md` §2.4).

**Finding** is distinct from reading. Lookup walks:

`book → shelf (shelf.00) → desk (desk.00.00) → kernel (00.00.00)`

The first match wins. Books inherit live from the kernel unless locally overridden. If nothing matches, the address is **elevated** to the user—never guessed (`seqAddr.md` §2.5).

---

## 3. Titles, card keys, and tails

A word after `DD`, `SS`, `BB`, or `PPPP` is a **title**—a label, not identity. The same page may be reachable as `4442` and `4442.timer`; several pages may share a title (`seqAddr.md` §3). Faces do not take titles in the address. After a face, a word is a **card key** (for example `10.10.11.1014.01.ham`), and a three-digit group after a card may be a brand number (`seqAddr.md` §3).

Title words use lowercase letters, digits, and hyphens, starting with a letter. The stamp's `title:` field is authoritative; a title in an address is checked against it, and mismatch is elevated (`seqAddr.md` §3; `face00.md` §1). Pages `1000` and up must have a title; pages `0001–0999` may; page `0000` follows special identity rules (`seqAddr.md` §3; `face00.md` §1 on container titles).

**Tails** express draft or workflow state (`seqAddr.md` §4). Page- and face-level tails include `draft` and `retired`. On **counters**, tails include `pack`, `open`, `return`, and `review`; bare counter addresses mean **closed**. Container retirement is expressed on the identity page (for example `10.11.21.0000.retired`). Workflow state on counters is how running work is distinguished from seated law.

---

## 4. Faces, cards, and the 03/04 split

### 4.1 Standard faces

| Face | Name | Primary audience |
| --- | --- | --- |
| `00` | identity | page stamp and registry |
| `01` | law | agents: meaning in model-efficient cards |
| `02` | schema | templates, formats, exact processes |
| `03` | operate | compute: operations and authority menus (mainly kernel and desk books) |
| `04` | user | people: long-form why and inspection |
| `05` | tasks | working agents: passes as counters |
| `06` | notes | models: one counter per session |
| `08` | map | links, dependencies, lineage helpers |

Faces `07`, `09`, and `10–98` are reserved (`seqAddr.md` §5.1).

A page requires face `00` and at least one of faces `01–06` or `08`; face `07` does not count toward that minimum (`seqAddr.md` §5.2). Draft faces count; a new page may begin entirely in draft (`seqAddr.md` §5.2).

### 4.2 Cards and citations

Content lives in **cards**: `##` headings with keys derived from the heading text, unique within a face (`seqAddr.md` §5.3). Field lines (`name: value`) and a body follow. Cards carry a **type** (`rule`, `schema`, `menu`, `why`, `task`, `note`, `link`, …) from a `type:` field or a face default (`seqAddr.md` §5.3). An `axioms:` field may cite axiom chains; citing attaches concept and **permits nothing** (`seqAddr.md` §5.3; `Axioms.md`).

**Face 04** pairs with faces `01` and `02`: every law or schema card has a user-face card with the same key, a `why:` line, and a full explanation (`seqAddr.md` §5.4). Hard checks require the 04 card, `why:`, and body to exist (`seqAddr.md` §5.4). Findings may flag when the 04 body merely copies the 01 text without carrying the 01 card's brand keywords (`seqAddr.md` §5.4).

**Page types** (`system`, `general`, `code`, `workflow`, `band`, `pointer`, …) live in the stamp as a `type:` field, defined in the kernel and inherited live (`seqAddr.md` §5.6). A type carries rules: which faces are required or forbidden, which page ranges may be used, who may write, and how drafting applies. Default resolution walks the stamp, then the band head, then `general` (`seqAddr.md` §5.6).

### 4.3 Counted faces, passes, and seats

A face is **counted** only if board `FF.00` exists (`seqAddr.md` §5.7). Face `05` holds **passes** as counters `05.01`–`05.98` with tails marking pack lifecycle. Face `05` also has a **seat** at the address without a counter: a reviewer-built pass that can be run again, without rewriting historical counters (`seqAddr.md` §5.7). Face `06` is always counted and never seated; plain `06` means `06.00`, the notes board (`seqAddr.md` §5.7).

---

## 5. Book layout, bands, and inheritance

The kernel defines the template for pages `0000–0999` in every book (`seqAddr.md` §6). Ranges include: `0000` book identity; `0001–0009` special reserved pages; `0010–0019` contents and dictionary-class pages; `0020–0049` localized behaviour; `0050–0099` structural pages; `0100–0999` standard bands modelled by the kernel; `1000–9998` user space; `9999` book continuation. A page in `0001–0999` that exists locally overrides inheritance (`seqAddr.md` §6).

**Bands** use the second digit of the four-digit page number: in `0423`, digit `4` marks the dev band and `23` the item (`seqAddr.md` §6.1). Each band spans exactly one hundred pages `PP00–PP99`; `PP00` is the band head; `PP99` continues the band. Sets share the same trailing `NN` across bands (for example `0423` and `0523`); titles should match (`seqAddr.md` §6.1).

---

## 6. Pointers, continuations, and links

Value `99` at any level is a pointer listing valid onward paths (`seqAddr.md` §7). Face `08` records targets and link kinds; **every target links back**, and one-way links are invalid (`seqAddr.md` §7). Ancestor inventories of everything below are derived by walking links, not hand-edited (`seqAddr.md` §7). Missing continuation is valid: no board means not counted; no `99` means no continuation (`seqAddr.md` §7).

When counters exhaust `98`, `99` on the face points to the same face on the next free page in the band, restarting at counter `01` (`seqAddr.md` §7.1). Full bands continue through `PP99` into the next free hundred (`seqAddr.md` §7.1).

---

## 7. The `.seq` page file as a human view

The **book** (stored form) is the authoritative copy; a `.seq` file holds **one page** with all its faces as plain top-to-bottom text (`docs/spec/seqpage.md` §1 at `97c6309a`; `docs/spec/SEQ-GUIDE.md` §1–2). Export produces the file; **import never writes the book directly**—it enqueues a proposal (`seqpage.md` §1). Round trip is **lossless** for fields, bodies, and entry numbers (`seqpage.md` §1).

The file name is `DD.SS.BB.PPPP.title.seq`, or without title for page `0000` (`seqpage.md` §2). Title mismatch with face 00 is elevated, not fixed silently (`seqpage.md` §2; `A2.8`).

Line 1 is the magic `seqpage 1`. Face **00 registry** must appear first (`seqpage.md` §4; ruling R10). The registry section names the page address and holds derived lines such as `faces :=`, `lineage :=`, and `source := book … @entry` (`SEQ-GUIDE.md` §6–8). Lines with `:=` are computed on export, checked on read, and **never imported** (`SEQ-GUIDE.md` §8). Body text uses lines beginning with `| ` so structure cannot be confused with content (`seqpage.md` §3; `SEQ-GUIDE.md` §11). Files are plain ASCII (`seqpage.md` §3, R4).

The reader's guide walks a forty-eight-line example page `10.11.40.1001.cats.seq` (`SEQ-GUIDE.md` §4). Face 00 lists `faces := 01 draft` while the stamp between `---` lines records `title: cats`, `type: general`, and `state: draft` (`SEQ-GUIDE.md` §6–7). A following face `01` section holds a brand card whose body lines are all bar-prefixed (`SEQ-GUIDE.md` §4, §11). **Blocks** begin with `--- @entry put address` for booked history or `--- new put address` for proposals (`SEQ-GUIDE.md` §9; `seqpage.md` §6). Booked blocks require `at:` and `by:` fields; `new` blocks forbid them because booking stamps time and actor (`SEQ-GUIDE.md` §10). A `~ history` section replays entry numbers; `new` blocks must appear after past entries (axiom 6; `SEQ-GUIDE.md` §9). This structure is why SeqAddr addresses appear both in section headers (`= 01 law 10.11.40.1001.01`) and inside each block's target address including optional `.draft` tails.

The lab grammar document (`labs/0702/LAB-0702-SEQ-GRAMMAR.md` at `24751760306928b9ca3c59aafe54c8a0fd0e266d`) restates these rules and notes that later ruling R26 (quoted there from design history) treats **small stored files** as today's copy while a whole-book `.seq` is an export shape—a distinction readers must hold when `seqpage.md` §1 still uses earlier “book file” wording.

---

## 8. Face 00: stamp, type, and registry

`face00.md` (DRAFT at `97c6309a`) fills registry layout asked for by ruling R19. Face 00 is the **registry location**: it holds (1) the **stamp**—who and what the page is, (2) the **type**—`system`, `general`, `workflow`, and other page kinds from `seqAddr.md` §5.6, and (3) the **registry**—type-dependent fields (`face00.md` §0).

The stamp is commonly framed between `---` lines; registry fields sit under a `## Registry` card (`face00.md` §0). Sourced stamp fields include `address`, `title`, `type`, `state`, and `axioms`; `why-draft` and the exact `lineage` form are marked PROPOSED or open (`face00.md` §1). Checkers treat face 00 problems as findings (`face00.md` header; `seqpage.md` §4).

---

## 9. Kernel sources and filenames

Kernel maintenance stores **one Markdown file per face of one page**. Names follow:

`DD.SS.BB.PPPP.title.FF[.NN][.tail].md`

Page `0000` omits the title segment in the filename even when the stamp names the container (`docs/spec/KERNEL-FILE-TITLES.md` at `97c6309a`). The stamp's `title:` is truth; the filename copies it (`KERNEL-FILE-TITLES.md` §1). The build **elevates** mismatches and never silently renames (`KERNEL-FILE-TITLES.md` §3). The axioms page at `00.00.axioms` is a documented exception to repeating the title in the path (`KERNEL-FILE-TITLES.md` §4).

This naming makes directory listings readable while keeping **address** as the stable identity (`KERNEL-FILE-TITLES.md` §2).

---

## 10. Stored files versus export (design plan)

`docs/design/SEQ-FILE-PLAN.md` at `97c6309a` is an explicit **draft plan** (`state: draft plan, 7`)—not seated law. Its plain-words summary nonetheless clarifies how SeqAddr interacts with storage design: the working copy is envisioned as **small files** (one folder per page, one file per face), face 00 holds type and the face list like a registry, and a **whole-book `.seq`** is an export (`SEQ-FILE-PLAN.md` plain summary). Signposts (the plan's term for fast indexes) are rebuildable; links name **pages by address and title**, not frozen versions (`SEQ-FILE-PLAN.md` plain summary). Readers should treat those sentences as direction under review, not as replacements for `seqpage.md` until rulings merge them.

---

## 11. Versioned notes on where work may start

`seqAddr.md` ends with **versioned notes** that add Director steps without erasing earlier lines (axiom 6, cited in-note). Section 10 (note v1) states that desk, shelf, and book values `00–09` are system-only; **work starts at 10** on each axis; pages `0000–0099` are reserved and `0020–0099` are system-only rather than job pages; current work uses band **0400** with the band head as door; job packs live on the job page's face `05` counters; `99` axes are not work pages (`seqAddr.md` §10).

Section 11 (note v2) adds band **0700–0799** for reusable **labs**, stage bands at `0400`, `1400`, `2400`, …, and requires lab attachment via **face 08 links**, not matching page numbers across bands (`seqAddr.md` §11). The lab file `LAB-0702-SEQ-GRAMMAR.md` lives in that band by example (`24751760306928b9ca3c59aafe54c8a0fd0e266d`).

These notes describe placement policy for the current build; they do not close every open item listed in `seqAddr.md` §9 (drafting mechanics, some authority precedence questions, partial face-08 tooling).

---

## 12. What remains open

Several sources carry explicit unfinished status:

- `seqAddr.md` §9 lists design areas not yet settled (continuation typing, face-08 tracing, drafting, selected brand rules).  
- `seqpage.md` header marks the page-file spec as draft awaiting hostile trial (`9`).  
- `face00.md` is DRAFT with fields and layouts marked `7` or PROPOSED.  
- `SEQ-FILE-PLAN.md` is a design plan with many folded rulings but still open choices in its own text.

SeqAddr therefore should be read as **grammar and geometry**: it tells you how to spell a location, which face you are on, and how links and tails must behave. It does not, by itself, prove that every enforcement rule is already implemented in compute—that is left to builds, trials, and later papers.

---

## 13. Closing

Sequence Addressing makes Workshop pages **legible to machines and people at once**. The same `DD.SS.BB.PPPP` anchor carries law tuned for models, explanations for directors, operational menus for compute, task counters for running work, and maps that forbid silent one-way dependencies. Titles ease human conversation; stamps and addresses carry identity; finding walks a known chain to the kernel instead of guessing. The `.seq` format and kernel filenames are **views** of that geometry—exportable, checkable, and strict about plain text and elevation when names disagree with stamps.

Taken together, the pinned specs describe not merely a naming convention but a **containment grammar**: divergence and draft work can live at explicit addresses with explicit faces, while promotion and authority remain separate questions governed by axioms and by workflow tails on counters—not by renaming alone.

For implementers, the lab grammar pass (`LAB-0702-SEQ-GRAMMAR.md`) is a worked example of how SeqAddr and `.seq` rules are cross-checked against `seqpage` and `seqaddr-core` sources; it does not change the spec, but it shows how ambiguous lines (for example stale “book is the copy” wording versus R26 small-file storage) are flagged as superseded text rather than silent corrections (`24751760306928b9ca3c59aafe54c8a0fd0e266d`, §1). That discipline matches the addressing scheme itself: when meaning shifts, add a visible step—versioned note, new block, or struck pass—instead of pretending the coordinate never moved.

---

## Sources (pinned for this draft)

| Path | Branch | Commit |
| --- | --- | --- |
| `docs/spec/seqAddr.md` | `prima/build` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `docs/spec/SEQ-GUIDE.md` | `prima/build` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `docs/spec/seqpage.md` | `prima/build` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `docs/spec/face00.md` | `prima/build` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `docs/spec/KERNEL-FILE-TITLES.md` | `prima/build` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `docs/spec/Axioms.md` | `prima/build` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `docs/design/SEQ-FILE-PLAN.md` | `prima/build` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `labs/0702/LAB-0702-SEQ-GRAMMAR.md` | `workstation` | `24751760306928b9ca3c59aafe54c8a0fd0e266d` |