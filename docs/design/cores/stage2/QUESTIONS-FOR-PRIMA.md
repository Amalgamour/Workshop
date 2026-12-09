# Questions for Prima — Stage 2 cores (batch 1)

Status: proposal, not seated.  
Branch: `cursor/stage2-cores-2026-12-09`.  
Date: 2026-12-09.  
At most **5 questions per batch**; this is batch 1.

---

## Open questions (with proposed answers)

### S2-Q1 · Unpark vs design-only

**Question:** May we treat Stage 2 as **unparked for design and page framing** while **still parked for builder passes**?

**Proposed:** Yes. Core HTML and draft pages are allowed; no Stage 2 `05.NN` passes until Matthew unparks execution.

**Why:** Matthew asked for Stage 2 core designs tonight (assumption A1). `ROADMAP-2026-11-18.md` note v3 and `DIRECTOR-WORDS-t432.md` still say execution waits on the build.

---

### S2-Q2 · Example desk address

**Question:** Should drawings keep **`90.50.10`** as the example desk until a live Stage 2 desk is named?

**Proposed:** Yes.

**Why:** P4 spec kit worked examples use that desk (`00-REGISTRY-FIELDS-2026-11-29.md`).

---

### S2-Q3 · Machine account naming

**Question:** Where should the **compute machine account** name be decided for diagrams?

**Proposed:** In kernel seating / K8 passes, not in these cores.

**Why:** t813u: framing first; roadmap already names the idea (K8, D3) without a seated account string.

---

### S2-Q4 · Writer list location

**Question:** Where does the **writer list** live after it leaves `books/`?

**Proposed:** Pinned kernel config outside `books/` (exact path seated with K8).

**Why:** Roadmap Stage 2 bullet: writer list moves out of `books/`.

---

### S2-Q5 · Band default state on open

**Question:** When wf opens NN00 from template, is **`state`** `draft` or `live`?

**Proposed:** `draft` until Matthew seats the band.

**Why:** Stage 2 execution is still parked; safer default in `NN00-REGISTER-TEMPLATE.md` (UNKNOWN today).

---

## Held for batch 2 (not counted in batch 1 limit)

- **S2-Q6:** NN01 page type name (`workflow` vs dedicated `master` type).
- **S2-Q7:** wf surface for band open (extend `wf build` vs new command).
- **S2-Q8:** Sub-lead sign-in scope in Stage 2.
- **S2-Q9:** Which K8 / security labs get first pages in `1700–1799`.

---

## Assumptions made in this work

| Id | Assumption | Marked in cores |
|----|------------|-----------------|
| A1 | Stage 2 **core designs** may proceed while Stage 1 finishes; **execution** stays parked until Matthew unparks. | Overview §2; STAGE2-CORE-LIST |
| A2 | Example desk **`90.50.10`** and registers **1000 / 1400 / 1700** for drawings. | All pages |
| A3 | Core design is **pre-work** before page setup (t824u). | STAGE2-CORE-LIST |
| A4 | **Framing first**; fsync, refuse paths, trial detail are **later** (t813u). | Lock the Door; Overview |
| A5 | wf holds templates (**C1**); pass cycle **draft → ready → return → review → closed**; **ready** = ready for building; **return** after work (t828u brief). | Sign-in page; Overview |
| A6 | **Only the Prime closes**; Cursor stays **design-only** (t724u). | Sign-in page |
| A7 | Decision cards on these pages use prefix **S2-Dn** (not seated in `DECISIONS-INDEX` yet). | All pages |
| A8 | P4 **draft** templates (`NN00` / `NN01` kit) are the best available source until wf templates are seated in repo. | NN00, NN01, Band Open |

---

## Conflicts with existing decisions (nothing overridden)

### C1 · Parked Stage 2 vs design tonight

- **Recorded:** `STAGE-PAGE-SPACES.md` §0; `ROADMAP-2026-11-18.md` note v3; `DIRECTOR-WORDS-t432.md` — Stage 2 **work** parked until build done.
- **Tonight's ask:** Start Stage 2 **core designs** (user message; A1).
- **How we show it:** Designs are proposal, not seated; S2-Q1 asks Matthew to confirm design-vs-execution split. **We do not claim unpark.**

### C2 · "Door" at band head vs older Ruling reading

- **Recorded:** Older reading: "Door" mainly for all-zero sentinel (`STAGE-PAGE-SPACES-NOTES.md` cites `DIRECTOR-RULINGS.md:57`).
- **Stage 2+ notes:** Door = **NN00 + NN99** pair (Note 2); amendment draft says older reading stays until seated amendment.
- **How we show it:** NN00 core uses Note 2; **does not delete** old card (axiom 6).

### C3 · Shared labs `0700` for all stages

- **Recorded:** `seqAddr.md` §11.1 rule 1 (shared `0700–0799` labs).
- **Stage 2+:** **Dropped for Stage 2+**; per-stage N7 (Notes 5–6). Stage 1 unchanged.
- **How we show it:** Labs core; **Stage 1 not retrofitted** (STAGE-PAGE-SPACES.md §2.4).

### C4 · t828u paraphrase on pass cycle

- **Recorded:** Matthew's exact words in **t823u** (quoted on wf / Pack cores): pass cycle and 06 vs return.
- **Brief:** t828u adds **ready** and **return** timing nuance.
- **How we show it:** Sign-in core cites t828u as brief paraphrase; **t823u** remains authoritative for exact pass cycle wording.

---

## No conflict found (explicit checks)

- **C1 wf computes + templates:** Stage 2 cores extend wf / Pack approved designs; no change to seated v4 approvals in parent folder.
- **Claude design-only (t724u):** No code committed; HTML design only.