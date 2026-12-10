# REVIEW-21 — Verbatim quote audit (`8b008ef0`)

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `8b008ef02243dfc5bda8f481000b8d365cdb0737`.  
Audit artifact: `docs/design/cores/QUOTE-AUDIT-2026-12-09.md`.  
Prior checker: `REVIEW-20.md` @ `253ad109` (changelog repair @ `9033079f`).  
Date: 2026-12-10.

---

## Summary

| Topic | Verdict |
|-------|---------|
| **Audit scope** | **65** quotes checked; **2** corrected; **S2-Q1** citation fix (not counted as quote rewrite) |
| **Corrections (t432, S2-D4)** | **Verbatim** vs on-branch sources — **pass** |
| **S2-Q1** | **t829u/t830u** removed from Answered body — **pass** |
| **Sampled “already verbatim” (stages 2–9)** | **8/8** on-branch sources match card text — **pass** |
| **Retained t828u** | Card text **matches** Matthew sentence Prima cited — **pass** |
| **Retained t813u** | Source not on branch — **not re-verified**; card unchanged except audit metadata |
| **Decided / Answered placement** | **0** `(file, section, qid)` moves vs `9033079f` — **pass** |
| **`wf` / `Pack`** | **Byte-identical** to `9033079f` — **pass** |
| **Changelog / HTML structure** | **0** empty version rows; **0** `<main>` div/section imbalances — **pass** |
| **Morning report (stages 2–9)** | **Ready** at `9033079f` + quote hygiene @ `8b008ef0` |

---

## Part A — Audit file (`QUOTE-AUDIT-2026-12-09.md`)

| Field | Value |
|-------|-------|
| Quotes checked | **65** |
| Corrected this pass | **2** (`t432`, `S2-D4`) |
| Already verbatim | **45** (per audit) |
| Retained (source not on branch) | **17** (per audit) |
| Citation fix | **S2-Q1** Answered — night-plan ids removed |

Design diff vs `9033079f`: **3** HTML edits + audit file + night-index footer line (**5** paths).

---

## Part B — Two corrections (independent)

### B1 · `stage2/Stage 2 Labs Core Design.html` · **t432**

| Check | Result |
|-------|--------|
| Card quote | `"The labs should be a separate page in it's own band.  we might have 10 stage bands but only need 30 labs for all of it.  We want those labs to be reusable.  So a seperate band for storing them makes sense to me."` |
| Source | `docs/review/DIRECTOR-WORDS-t432.md` — t432u block after `V4 plans questions.` |
| Byte match | **Yes** — preserves **it's** and **seperate** |

### B2 · `stage2/Lock the Door Core Design.html` · **S2-D4**

| Check | Result |
|-------|--------|
| Card quote | `"a separate machine account owns books/; writer list moves out of books/; refuse, not cut; fsync"` |
| Source | `docs/design/ROADMAP-2026-11-18.md` §3 Stage 2 **Built:** bullet (line without `Built:` prefix) |
| Byte match | **Yes** |

---

## Part C — Citation fix · `stage2/Stage 2 Overview Core Design.html` · **S2-Q1**

| | `9033079f` | `8b008ef0` |
|---|------------|------------|
| Answered body | `…allowed (t829u, t830u).` | `…allowed.` |
| **pa** | `Prima answer, 2026-12-09.` | unchanged |

Aligns with night-index rule: do not cite t829u/t830u as seating rulings.

---

## Part D — Sampled “already verbatim” (stages 2–9)

Independent spot-check: card quoted string ⊆ on-branch source (or exact for roadmap plan lines).

| Stage | Page · qid | Source | Verdict |
|-------|------------|--------|---------|
| 2 | Overview · **S2-D2** | `docs/spec/STAGE-PAGE-SPACES-NOTES.md` | **pass** |
| 2 | Overview · **S2-D1** | same (Note 5) | **pass** |
| 3 | Guardianship · **S3-D3** | `docs/spec/drafts/GUARDIAN-LAYER.md` | **pass** |
| 5 | Overview · **S5-D2** | `ROADMAP-2026-11-18.md` §3 Stage 5 built | **pass** |
| 6 | Copy Check · **R35 · 1** | `docs/spec/DIRECTOR-RULINGS.md` | **pass** |
| 7 | Workshop · **t212u** (request) | `docs/review/DIRECTOR-WORDS-t212u.md` | **pass** |
| 8 | Several Models · **t262u** | `docs/review/DIRECTOR-WORDS-t262u.md` | **pass** |
| 9 | Overview · **t288u** (celebration card) | `ROADMAP-2026-11-18.md` (`Let the team know when we succeed…`) | **pass** |

No sampled “already verbatim” mismatch found. Full **45** not re-checked line-by-line (audit + spot sample).

---

## Part E — Retained quotes (source not on branch)

### E1 · **t828u** · `stage2/Sign-in and Writer Core Design.html`

**Matthew (Prima cite):** `Ready should be the state where it's ready for building. The return is after it's been completed.`

**Card `<p>`:** identical string — **pass**.

**pa:** `Matthew to Prima, 2026-12-09` — appropriately **not** styled as seated ruling.

### E2 · **t813u** · Overview **S2-D10**

**Card:** `"framing first, do not overwork"` · **pa** notes `user brief t813u (not in repo)`.

Audit status **retained (source not on branch)** — checker **cannot** independently verify; no HTML change in quote text vs `9033079f`.

### E3 · Other retained (17)

Includes wf-lead paraphrases, Note 2 ellipsis card, D156 summary, etc. — listed in audit; **not** spot-rechecked (by design).

---

## Part F — Card placement & excluded pages

| Check | Result |
|-------|--------|
| Decided / Answered `(file, section, qid)` vs `9033079f` | **0** differences |
| `wf Core Design.html` | **Unchanged** |
| `Pack Design.html` | **Unchanged** |
| `REVIEW-*.md` under `docs/design/cores/` | **0** |

Corrections edited **quote `<p>`** or **S2-Q1 prose** only; **no** cards moved between Decided / Answered.

---

## Part G — Structure carryover (`9033079f`)

| Check | @ `8b008ef0` |
|-------|----------------|
| Empty **Changes by version** rows | **0** |
| `<div>` / `<section>` balance in `<main>` | **0** failures |
| Decided set vs REVIEW-19 | Unchanged from `9033079f` |

---

## Part H — Morning report

**Ready:** Stages **2–9** framing at `9033079f` remains valid; `8b008ef0` adds documented quote hygiene and fixes two Matthew-source drifts without altering Decided discipline or wf/Pack specs.

---

## Questions for Prima

| # | Topic |
|---|--------|
| 1 | File `t828u` / `t813u` (and similar chat/brief quotes) to `docs/review/` for future byte audits? |

---

Model: Cursor (checker)