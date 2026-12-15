# Race 3 SeqAddr paper — review notes (P1)

**Draft:** `git show 60b5688b711c23fc8863e0469a890c673055ff03:docs/race/race3-seqaddr/paper/draft-01.md`  
**Sources:** eight files in `SOURCE-LIST.md` @ `8faf08e99527556b9b386e08c16762686170fc1c` only.

---

### P1-01 · fact-fix · §1 Why a page grammar

- **Anchor:** `This draft is **descriptive**. It follows eight` — **§1 Why a page grammar**
- **Ask:** Remove or replace the pointer to `docs/race/race3-seqaddr/SOURCE-LIST.md`; that path is not one of the eight pinned source files readers may use. State instead that claims are limited to the eight paths listed in your §Sources table (or name them inline once).
- **Source:** `docs/race/race3-seqaddr/SOURCE-LIST.md` (meta-list only; not a spec source)

---

### P1-02 · fact-fix · §2.1 The five axes

- **Anchor:** `Desk \`00\` is the kernel; desks \`10–98\`` — **§2.1 The five axes**
- **Ask:** Add desks `01–09` as kernel branches downloaded into the repository as needed, between kernel `00` and user desks `10–98`, matching the spec’s desk table.
- **Source:** `docs/spec/seqAddr.md` @ `97c6309af4b7995376455df3591ea1a86e78a019` §1.3

---

### P1-03 · add · §2.3 Reading and finding

- **Anchor:** `Examples in the spec show how \`4442.01\`` — **§2.3 Reading and finding**
- **Ask:** Add one row from the spec’s inference table for `BB.PPPP…` form (e.g. `12.2523.04` → `10.11.12.2523.04` in active book `10.11.21`) so readers see book-axis parsing, not only `PPPP…` short forms.
- **Source:** `docs/spec/seqAddr.md` @ `97c6309a` §2.1 table

---

### P1-04 · change · §2.2 Owners and identity

- **Anchor:** `axiom on face identity in \`face00.md\`` — **§2.2 Owners and identity**
- **Ask:** Rephrase: face 00 holds the stamp (not “axiom on face identity”); cite `face00.md` §0 on registry/stamp, and `seqAddr.md` §1.5 that other faces do not carry stamps.
- **Source:** `docs/spec/face00.md` @ `97c6309a` §0; `docs/spec/seqAddr.md` §1.5

---

### P1-05 · question · §7 The `.seq` page file

- **Anchor:** `The **book** (stored form) is the authoritative` — **§7 The `.seq` page file**
- **Ask:** Resolve wording with `seqpage.md` §1 (“the book is the real copy”) versus R26/small-files material in the lab pass: state clearly that this paper follows `seqpage.md` for import/export, and label R26/storage-shape updates as superseding text flagged in `LAB-0702-SEQ-GRAMMAR.md` §1—not a second authoritative definition without a qualifier.
- **Source:** `docs/spec/seqpage.md` §1; `labs/0702/LAB-0702-SEQ-GRAMMAR.md` @ `2475176` §1 (R26)

---

### P1-06 · change · §7 The `.seq` page file

- **Anchor:** `Title mismatch with face 00 is elevated` — **§7 The `.seq` page file**
- **Ask:** Cite `seqAddr.md` §3 / A2.8 and `seqpage.md` §2 for title truth and elevation; drop bare `A2.8` unless you define it as a seqAddr decision tag.
- **Source:** `docs/spec/seqpage.md` §2; `docs/spec/seqAddr.md` §3 (A2.8)

---

### P1-07 · add · §4.1 Standard faces

- **Anchor:** `| \`02\` | schema | templates, formats` — **§4.1 Standard faces**
- **Ask:** Align face `02` primary audience with the spec (“model or compute”) and face `03` blurb with the spec’s “operations for executing a card; the card menu; where authority comes from.”
- **Source:** `docs/spec/seqAddr.md` §5.1 table

---

### P1-08 · cut · §7 The `.seq` page file

- **Anchor:** `The reader's guide walks a forty-eight-line example` — **§7 The `.seq` page file**
- **Ask:** Shorten the SEQ-GUIDE walkthrough to one sentence plus what the example demonstrates (registry first, `faces :=`, bar-prefixed bodies, blocks); the step-by-step duplicates `SEQ-GUIDE.md` without adding synthesis.
- **Source:** `docs/spec/SEQ-GUIDE.md` §4–§11 (reference only)

---

### P1-09 · add · §5 Book layout, bands, and inheritance

- **Anchor:** `The kernel defines the template for pages` — **§5 Book layout, bands, and inheritance**
- **Ask:** Name page `0012` as dictionary (face `03`, counted, fixed layout) per kernel book template, since brands/ dictionary are part of SeqAddr geometry.
- **Source:** `docs/spec/seqAddr.md` @ `97c6309a` §6 (dictionary / `0012`)

---

### P1-10 · change · §4.3 Counted faces, passes, and seats

- **Anchor:** `Face \`06\` is always counted and never seated` — **§4.3 Counted faces, passes, and seats**
- **Ask:** Add that plain `06` means `06.00`, the notes board, per spec §5.7.
- **Source:** `docs/spec/seqAddr.md` §5.7

---

### P1-11 · question · §10 Stored files versus export

- **Anchor:** `is an explicit **draft plan** (\`state: draft plan, 7\`)` — **§10 Stored files versus export (design plan)**
- **Ask:** Tell the reader which sentences are PLAN summary (plain summary at top of `SEQ-FILE-PLAN.md`) versus open numbered steps still marked `7`—so “signposts rebuildable” is not read as seated law.
- **Source:** `docs/design/SEQ-FILE-PLAN.md` @ `97c6309a` (header + plain summary)

---

### P1-12 · change · Abstract

- **Anchor:** `Week-one Workshop practice—retrospective` — **Abstract** (opening paragraph)
- **Ask:** The abstract correctly lists faces and scope; add one sentence that the paper is **spec geometry only** (no implementation proof), matching the status line, so readers do not expect enforcement or wf behavior here.
- **Source:** `docs/spec/seqAddr.md` opening (shape vs geometry); draft status in P1 front matter

---

### P1-13 · add · §6 Pointers, continuations, and links

- **Anchor:** `Missing continuation is valid: no board means` — **§6 Pointers, continuations, and links**
- **Ask:** Note explicitly that face `99` is reserved at the face-number level (`seqAddr.md` §5.1) while axis `99`/`9999` are pointer values—two different “99” roles readers confuse.
- **Source:** `docs/spec/seqAddr.md` §1.2, §5.1, §7

---

### P1-14 · change · §13 Closing

- **Anchor:** `For implementers, the lab grammar pass` — **§13 Closing**
- **Ask:** State the lab page address `90.50.10.0702` and that the lab **does not change** spec text—it records passes and superseded wording (e.g. R26 vs R3).
- **Source:** `labs/0702/LAB-0702-SEQ-GRAMMAR.md` @ `2475176` header + §1

---

**Note count:** 14 · fact-fix: **2** (P1-01, P1-02)