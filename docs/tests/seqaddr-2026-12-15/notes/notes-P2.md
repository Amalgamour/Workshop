# Race 3 SeqAddr paper — review notes (P2)

**Draft:** `git show fa134960f2c0bc4072ada364d1ad4a61d9016697:docs/race/race3-seqaddr/paper/draft-01.md`  
**Sources:** eight files in `SOURCE-LIST.md` @ `8faf08e99527556b9b386e08c16762686170fc1c` only.

---

### P2-01 · fact-fix · §3.1 Inference from the page anchor

- **Anchor:** `\`12.2523.04\` becomes \`10.11.21.12.2523.04\`` — **§3.1 Inference from the page anchor**
- **Ask:** Correct the expansion for `BB.PPPP…` short form: in active book `10.11.21`, spec gives `12.2523.04` → `10.11.12.2523.04` (book `12` comes from the address, not `21` from the active book).
- **Source:** `docs/spec/seqAddr.md` @ `97c6309a` §2.1 table

---

### P2-02 · fact-fix · §1 Introduction

- **Anchor:** `several specs carry status **draft, \`9\`**, meaning` — **§1 Introduction**
- **Ask:** Do not describe `Axioms.md` itself as “draft, `9`.” Axiom **9 (Trial)** uses `9` as a warning mark; `seqpage.md` / lab carry **draft, `9`** status. Separate file status from axiom 9 cite discipline.
- **Source:** `docs/spec/Axioms.md` @ `97c6309a` (axiom 9); `docs/spec/seqpage.md` header; `labs/0702/LAB-0702-SEQ-GRAMMAR.md` header

---

### P2-03 · fact-fix · §4 Titles, tails, and cards

- **Anchor:** `Page \`0000\` has no title. Pages \`1000\`` — **§4 Titles, tails, and cards**
- **Ask:** Reconcile with `face00.md`: page `0000` stamps may carry a **container title** in the stamp; seqAddr A2.8 means page `0000` has no title **word in the address grammar** and special filename rules—not that identity stamps lack titles.
- **Source:** `docs/spec/seqAddr.md` §3 (A2.8); `docs/spec/face00.md` §1 `title` row

---

### P2-04 · fact-fix · §4 Titles, tails, and cards

- **Anchor:** `fixed layout per \`brands.md\` as referenced` — **§4 Titles, tails, and cards**
- **Ask:** Drop `brands.md` as a citation (not in the eight sources). Keep dictionary page `0012`, face `03`, counted, fixed layout—attributed only to `seqAddr.md` §6.
- **Source:** `docs/spec/seqAddr.md` @ `97c6309a` §6 (`0012` / brands sentence)

---

### P2-05 · fact-fix · §11 What remains open

- **Anchor:** `Specs and the lab report uniformly mark **draft / trial \`9\`**` — **§11 What remains open**
- **Ask:** Narrow the claim: `seqpage.md`, `face00.md` (DRAFT), and the lab are trial/draft; `Axioms.md` is not header-marked `9`; `KERNEL-FILE-TITLES.md` and `seqAddr.md` are living specs with open sections—do not lump all eight as “uniformly `9`.”
- **Source:** pinned copies of each file at SOURCE-LIST SHAs

---

### P2-06 · change · §8 The `.seq` page file

- **Anchor:** `Core properties:` then bullet **The book is the real copy** — **§8 The `.seq` page file**
- **Ask:** After R3 “book is the real copy,” add one sentence that the lab documents R26 (small stored files; whole-book `.seq` as export) as superseding wording on storage shape, matching `LAB-0702-SEQ-GRAMMAR.md` §1.
- **Source:** `docs/spec/seqpage.md` §1; `labs/0702/LAB-0702-SEQ-GRAMMAR.md` §1 (R26 vs R3)

---

### P2-07 · add · §5 The face model

- **Anchor:** `| \`07, 09, 10–98, 99\` | Reserved |` — **§5 The face model**
- **Ask:** Add that `seqAddr.md` still lists face `09` as “reserved, unassigned” while `SEQ-FILE-PLAN.md` proposes face 09 as page log—flag the tension and cite plan as draft (`7`), not seated.
- **Source:** `docs/spec/seqAddr.md` §5.1; `docs/design/SEQ-FILE-PLAN.md` plain summary + Step 8

---

### P2-08 · change · §9 Face 00, kernel file names

- **Anchor:** `with the title copied from the face-00 stamp` — **§9 Face 00, kernel file names**
- **Ask:** Match `KERNEL-FILE-TITLES.md` §4: note the `00.00.axioms` path exception (axioms page without repeating title in the path).
- **Source:** `docs/spec/KERNEL-FILE-TITLES.md` @ `97c6309a` §4

---

### P2-09 · cut · §8 The `.seq` page file

- **Anchor:** `R4’s ASCII rule is strict: tabs, Windows` — **§8 The `.seq` page file**
- **Ask:** Compress the refused-character table to a single illustrative row plus “see `seqpage.md` §3 table”; the long inline list reads like spec paste, not paper prose.
- **Source:** `docs/spec/seqpage.md` §3

---

### P2-10 · question · §9 Face 00, kernel file names

- **Anchor:** `monolithic \`.seq\` book as an export shaped like a pyramid` — **§9 Face 00, kernel file names, and the book plan**
- **Ask:** Either drop “pyramid” metaphor or tie it to a specific phrase in `SEQ-FILE-PLAN.md` plain summary; if it is interpretive, label it as summary language rather than spec term.
- **Source:** `docs/design/SEQ-FILE-PLAN.md` (plain summary / storage hierarchy)

---

### P2-11 · add · §2 Five axes and the owner rule

- **Anchor:** `Counters are *not* a sixth axis` — **§2 Five axes and the owner rule**
- **Ask:** Mention that counter tails include `draft` as well as pack lifecycle tails (`pack`, `open`, `return`, `review`) per §4 table—workflow state still counter-only.
- **Source:** `docs/spec/seqAddr.md` §4

---

### P2-12 · change · §3.2 Short form versus full form

- **Anchor:** `state it back when the user wrote short form` — **§3.2 Short form versus full form**
- **Ask:** Add spec wording: models state expansion “including **where it was found** if inherited” (`seqAddr.md` §2.4), not only inherited segments.
- **Source:** `docs/spec/seqAddr.md` §2.4

---

### P2-13 · change · §11 What remains open

- **Anchor:** `wf job \`90.50.10.0403\` as the place refusal` — **§11 What remains open**
- **Ask:** Attribute `90.50.10.0403` to `seqAddr.md` versioned note §10 code-mirror sentence (addr.rs / refusal), not to the lab file—the lab page is `0702`, not `0403`.
- **Source:** `docs/spec/seqAddr.md` @ `97c6309a` §10 (code mirror paragraph)

---

### P2-14 · add · Abstract

- **Anchor:** `This paper synthesizes the SeqAddr specification` — **Abstract**
- **Ask:** Add **document class / draft status** lines (descriptive, limited to the eight pinned sources) so the abstract’s scope matches the body’s “not post-trial law” close.
- **Source:** `docs/race/race3-seqaddr/SOURCE-LIST.md` length/topic line (meta); spec trial headers in `seqpage.md` / lab

---

**Note count:** 14 · fact-fix: **5** (P2-01, P2-02, P2-03, P2-04, P2-05)