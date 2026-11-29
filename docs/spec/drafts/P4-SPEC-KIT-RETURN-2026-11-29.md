# DRAFT — P4 Spec Kit Return (2026-11-29)

**DRAFT.** Pack return. Not a seating.

## 1. Header

- Pack id: P4 Stage 2+ spec kit (drafts only)
- Branch: `cloud/stage2-spec-kit-2026-11-29`
- Start SHA (origin/prima/build): `24a8485b7dee15feb5b07c0fe7e5dfbd555a36bc`
- Commits pushed (by range; do not tip-chase in this file):
  - Content drafts: `c29c148b`..`ea835386` (research, NN00/NN01 templates, SeqAddr amendment, R9 exception, rulings)
  - First return: `f52e1489`
  - Return header sync noise: `98326969`..`3643bf69` (tip at independent check)
  - After check: one fix commit on this branch (see `git log -1 --oneline`)
- Branch tip: use `git rev-parse origin/cloud/stage2-spec-kit-2026-11-29` (not copied here)
- Finished: 2026-11-29 1:48 PM EST; check fixes ~2:00 PM EST
- Model: Cursor-C (grok-4.5)
- Check: `docs/spec/drafts/P4-CHECK-2026-11-29.md` on `cloud/check-p4-2026-11-29` (`48012345`)

Files on this branch:

1. https://github.com/Amalgamour/Workshop/blob/cloud/stage2-spec-kit-2026-11-29/docs/research/00-REGISTRY-FIELDS-2026-11-29.md
2. https://github.com/Amalgamour/Workshop/blob/cloud/stage2-spec-kit-2026-11-29/docs/spec/templates/NN00-REGISTER-TEMPLATE.md
3. https://github.com/Amalgamour/Workshop/blob/cloud/stage2-spec-kit-2026-11-29/docs/spec/templates/NN01-MASTER-TEMPLATE.md
4. https://github.com/Amalgamour/Workshop/blob/cloud/stage2-spec-kit-2026-11-29/docs/spec/drafts/SEQADDR-AMENDMENT-2026-11-29-DRAFT.md
5. https://github.com/Amalgamour/Workshop/blob/cloud/stage2-spec-kit-2026-11-29/docs/spec/drafts/R9-EXCEPTION-05-00-DRAFT.md
6. https://github.com/Amalgamour/Workshop/blob/cloud/stage2-spec-kit-2026-11-29/docs/spec/drafts/RULINGS-TO-RECORD-2026-11-29-DRAFT.md
7. https://github.com/Amalgamour/Workshop/blob/cloud/stage2-spec-kit-2026-11-29/docs/spec/drafts/P4-SPEC-KIT-RETURN-2026-11-29.md

---

## 2. MVP result

**met** (drafts only; nothing seated).

| Done when | Proof |
| --- | --- |
| All seven files exist on the branch, each marked DRAFT at the top | `git ls-tree -r HEAD --name-only \| rg '00-REGISTRY\|NN00\|NN01\|SEQADDR-AMENDMENT\|R9-EXCEPTION\|RULINGS-TO-RECORD\|P4-SPEC-KIT-RETURN'`; each file starts with `# DRAFT` / `**DRAFT.**` |
| Every fact cites a file and line or section, or a URL; guesses marked UNKNOWN | Research inventory table; amendment old/new/cite blocks; rulings quotes with cites; UNKNOWN used for M5 verbatim, M1 t-number, job range seating |
| SeqAddr amendment gives old text and new text for every Follow-up C line | `docs/spec/drafts/SEQADDR-AMENDMENT-2026-11-29-DRAFT.md` sections A–H (lines 238-247, 328, 338-339, 356-357, 359, 363) |
| This return is pushed | Branch `cloud/stage2-spec-kit-2026-11-29`; link in header |

---

## 3. Tasks

### 1. Set up

**(1) Why:**
This task exists so the work has a clean, named branch off the live base, and so nothing is written onto prima/build.
It serves axiom 1 (authority: drafts stay off the seated branch) and axiom 6 (lineage: a known start SHA).
It also serves axiom 5 (frame: stop if the branch already exists).

**(2) Did:** done.
`git fetch origin`. Clean tree. `git ls-remote` for the branch printed nothing.
`git switch -c cloud/stage2-spec-kit-2026-11-29 origin/prima/build`.
Base SHA recorded: `24a8485b7dee15feb5b07c0fe7e5dfbd555a36bc`.
Done when met.

**(3) Issues:** none.

### 2. Read predecessors

**(1) Why:**
This task exists so the drafts rest on what is already written, not on memory.
It serves axiom 9 (trial / open the predecessor read-only) and axiom 6 (lineage).
It also serves axiom 4 (why) by grounding later claims in the seated text.

**(2) Did:** done.
Lines read:

| File | Lines / sections read |
| --- | --- |
| `docs/spec/seqAddr.md` | §6.1 lines 237-249; §10.1 lines 323-330; §10.2 lines 332-342; §11.1 lines 354-359; §11.2 lines 361-365 |
| `docs/spec/STAGE-PAGE-SPACES.md` | whole file v2 (lines 1-276) |
| `docs/spec/STAGE-PAGE-SPACES-NOTES.md` | whole file Notes 1-6, Follow-ups A-C (lines 1-185) |
| `docs/spec/DIRECTOR-RULINGS.md` | R9 lines 37-38; R24 lines 94-97; R25 lines 99-101; R36 lines 188-190 (also R10/R19 context nearby) |

Done when met.

**(3) Issues:** none.

### 3. Inventory face 00 and registries

**(1) Why:**
This task exists so the field proposal sits on what the repo already says, not on a fresh invention.
It serves axiom 6 (lineage) and axiom 2 (fractal: inherit what is agreed).
It also serves axiom 7 (missing: mark what is not yet written).

**(2) Did:** done.
Inventory table in `docs/research/00-REGISTRY-FIELDS-2026-11-29.md` §1 (commit `c29c148b…`).
Sources include R9/R10/R19/R25/R36, face00.md, examples/face00/, D396-D400, NOTES, STAGE-PAGE-SPACES.
Done when met.

**(3) Issues:** none.

### 4. Outside practice

**(1) Why:**
This task exists so the starting field types are checked against known registry practice before we invent them.
It serves axiom 9 (trial from another view) and axiom 4 (why behind the choice).
It also serves axiom 8 (connection to practice outside this book).

**(2) Did:** done.
Six outside examples with URLs in research file §2 (Dublin Core, MARC, ISO 11179, Confluent Schema Registry, Windows Registry, schema.org).
Done when met.

**(3) Issues:** none.

### 5. Propose starting field types

**(1) Why:**
This task exists so Follow-up B has a draft field table Matthew can seat or refuse.
It serves axiom 5 (frame the register) and axiom 2 (fractal nesting under book/shelf/desk).
It also serves axiom 3 (leads: who writes each field — compute, Prime, person).

**(2) Did:** done.
Field tables §3 and nesting §4 in the research file. Marked DRAFT. UNKNOWN where unsure.
Commit `c29c148b…`. Done when met.

**(3) Issues:** none.

### 6. NN00 register template

**(1) Why:**
This task exists so a Prime can open a band from a written template, not from memory (Note 1 / Follow-up A).
It serves axiom 2 (fractal template) and axiom 3 (compute fills; Prime opens).
It also serves axiom 1 (authority: drafts only until Matthew seats them).

**(2) Did:** done.
`docs/spec/templates/NN00-REGISTER-TEMPLATE.md` (commit `93a9ec00…`).
Marked DRAFT. Points to the research file. Compute vs Prime fills named.
Done when met.

**(3) Issues:** none.

### 7. NN01 master template

**(1) Why:**
This task exists so the band's authority, lead and frame have a home next to the register (Q2).
It serves axiom 5 (frame) and axiom 3 (lead named).
It also serves axiom 8 (both-way links to NN00).

**(2) Did:** done.
`docs/spec/templates/NN01-MASTER-TEMPLATE.md` (commit `93a9ec00…`).
Marked DRAFT. Goals, authority, lead, frame. Both-way links to NN00.
Done when met.

**(3) Issues:** none.

### 8. SeqAddr amendment draft

**(1) Why:**
This task exists so Follow-up C has old text and new text, line by line, ready for Matthew to seat later.
It serves axiom 6 (lineage: new step, old lines stay until seated) and axiom 7 (do not invent the job range as seated law).
It also serves axiom 1 (draft only; do not edit seqAddr.md).

**(2) Did:** done.
`docs/spec/drafts/SEQADDR-AMENDMENT-2026-11-29-DRAFT.md` (commit `ea835386…`).
Every Follow-up C line has old text, new text, and Note cite.
Uses N0/N4/N7, sentinel pair, 9999, jobs on NN02-NN98 as proposed default for Matthew.
Line numbers re-checked against `seqAddr.md` on the base SHA.
Did not edit `seqAddr.md`. Done when met.

**(3) Issues:** none.

### 9. R9 exception 05.00 draft

**(1) Why:**
This task exists so M5's choice of 05.00 as the pass board can be written as a named exception, with code cites, before any seating.
It serves axiom 1 (authority grants the exception) and axiom 2 (named override of the parent rule R9).
It also serves axiom 9 (tests a later pass must run).

**(2) Did:** done.
`docs/spec/drafts/R9-EXCEPTION-05-00-DRAFT.md` (commit `ea835386…`).
Four parts: exception text; allows; does not allow (06.00 stays refused); code cites (`addr.rs` 835-837, `cmd.rs` 128-134, `page.rs` 421-423, resolve/state board comments); tests T1-T8.
Done when met.

**(3) Issues:** Verbatim Matthew M5 quote not found in repo (marked UNKNOWN). Frame conflict: PROJECT-MANAGEMENT says M5 not resolved; STAGE frame says board is 05.00.

### 10. Rulings to record draft

**(1) Why:**
This task exists so Q2, M1, M2, M5 and the Stage 2+ answers can be filed in DIRECTOR-RULINGS style without inventing words.
It serves axiom 4 (why and quote kept) and axiom 6 (lineage of rulings).
It also serves axiom 7 (UNKNOWN where the t-number or verbatim quote is missing).

**(2) Did:** done.
`docs/spec/drafts/RULINGS-TO-RECORD-2026-11-29-DRAFT.md` (commit `ea835386…`).
Proposed R38-R47: Q2, stage start, Notes 1/2/4/5/6, M1, M2, M5.
Each has quote and cite, or UNKNOWN where the repo has no blockquote.
No invented Matthew words. Did not edit DIRECTOR-RULINGS.md.
Done when met.

**(3) Issues:** M1 and M5 lack verbatim blockquotes in repo; recorded as UNKNOWN with Prima's summary cites.

### 11. Axiom check table

**(1) Why:**
This task exists so each draft is checked against the nine axioms before return, and conflicts are named.
It serves axiom 9 (trial of the drafts) and axiom 4 (why of each touch).
It also serves axiom 7 (name what is still missing or in conflict).

**(2) Did:** done.
Table below. Done when met.

**(3) Issues:** none.

#### Axiom check (six drafts)

| Draft | Axiom touches (one line each) | Conflict seen |
| --- | --- | --- |
| `00-REGISTRY-FIELDS-…` | 1 authority of fields; 2 fractal nesting; 3 who writes; 4 why of types; 5 frame of register; 6 lineage to R25/R36; 7 UNKNOWNs named; 8 parent/child links; 9 draft not seated | None new. Held 7s from R25/D322 carried forward. |
| `NN00-REGISTER-TEMPLATE` | 1 draft only; 2 template inherit; 3 compute vs Prime; 5 band entry frame; 8 links to NN01/parent; 9 DRAFT | Job range left for Matthew (7). |
| `NN01-MASTER-TEMPLATE` | 1 authority named; 3 lead; 4 why/goal; 5 frame body; 8 both-way to NN00; 9 DRAFT | Page `type` name UNKNOWN. |
| `SEQADDR-AMENDMENT-…` | 1 do not edit live seqAddr; 2 N0/N4/N7 refine stage map; 6 new step after old lines; 7 job range not invented as law; 8 door chain; 9 DRAFT | Clash: old §10.1 jobs NN01-NN98 vs Q2 NN01 master — named, proposed NN02-NN98 for Matthew. |
| `R9-EXCEPTION-05-00-…` | 1 exception needs Matthew seat; 2 named override of R9; 6 lineage of R9; 7 M5 quote UNKNOWN; 9 tests listed | R9 vs `05.00`; also PROJECT-MANAGEMENT "Not resolved" vs STAGE frame "board is 05.00". |
| `RULINGS-TO-RECORD-…` | 1 rulings for Director file; 4 quotes kept; 6 R38+ after R37; 7 UNKNOWN t-numbers/quotes; 9 DRAFT | Must not invent words — M1/M5 verbatim missing. |

### 12. Write and push the return

**(1) Why:**
This task exists so Prima can check the pack against the work page, with every why, status and cite in one place.
It serves axiom 8 (connection back to the pack) and axiom 1 (return under the granted branch).
It also serves axiom 9 (the return is the trial surface for the checker).

**(2) Did:** done (this file).
Committed by path with trailer. Pushed to `cloud/stage2-spec-kit-2026-11-29` only.
Return never declined.

**(3) Issues:** none.

---

## 4. Not done

None partly done or declined.

---

## 5. Issues found

5. Branch tip at push: `63cb8002385d0a10371fe2f2902b8d0cb68c27a7`.
5. Branch tip after this header rewrite will advance by the fix commit; see `git rev-parse` on the branch.
1. M5 recording conflict: `docs/plan/STAGE-PAGE-SPACES-FRAME.md` line 24 and `docs/spec/STAGE-PAGE-SPACES.md` line 19 say the 05 board is `05.00`; `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md` line 51 still says M5 "Not resolved".
2. No DIRECTOR-WORDS file on `prima/build` holds a verbatim Matthew quote for M5 option D or for M1 "Yes".
3. Follow-up C / Q2 job-range clash still open until Matthew answers NN02-NN98 (`seqAddr.md` line 328 vs Q2).
4. `docs/plan/WORK-PAGE-2026-11-29.md` was missing on the local snapshot until `git fetch` moved `origin/prima/build` to `24a8485b…` (one commit ahead of the boot checkout).

---

## 6. Noticed beyond the tasks

1. Note 6 naming: speech "N0/N4/N7" vs seqAddr `N`/`D` formula — amendment calls this out; worth a dictionary card later.
2. Stage 1 combined register+master on `0400` remains three open questions (`STAGE-PAGE-SPACES.md` §6.2).
3. R16 / dictionary `03.00` tension stays held (`DIRECTOR-RULINGS.md` line 66); this pack's exception does not touch it.
4. Did not read work-page section 6 (checker key), per pack order.

---

## 7. Authority needed next

| What | File / command | Who | Why |
| --- | --- | --- | --- |
| Seat or refuse NN02-NN98 job default | amendment §B/D; SeqAddr §10.1 | Matthew | Q2 vs old job range |
| Confirm M5 as R9 exception for `05.00` only | `R9-EXCEPTION-05-00-DRAFT.md`; file into DIRECTOR-RULINGS | Matthew | 0418 / H3 blocked until seated |
| File M1/M2/M5/Q2/Notes as R38+ | `RULINGS-TO-RECORD-…`; `DIRECTOR-RULINGS.md` | Prima then Matthew | Live rulings file not edited here |
| Supply M1 and M5 t-numbers / verbatim quotes | chat record → DIRECTOR-WORDS | Prima / Matthew | Repo summaries only |
| Resolve PROJECT-MANAGEMENT vs STAGE frame on M5 | those two frames | Prima | Conflicting "resolved" state |
| Seat NN00/NN01 templates after review | templates + research | Matthew | Note 1 / Follow-up A |
| Later pass: code + tests for `05.00` | seqaddr-core `addr.rs`; wf on returns | Prima grants a pass | Exception draft lists T1-T8 |

---

## 8. Look-back on the whys

- Task 1 why held: branch was free; base SHA recorded; nothing on prima/build.
- Task 2 why held: drafts cite the read lines.
- Task 3-5 whys held: research file is inventory → outside → proposal.
- Task 6-7 whys held: templates exist; both-way links written.
- Task 8 why held: amendment is draft-only; job range marked for Matthew (7), matching the why's "do not invent as seated law".
- Task 9 why was slightly narrow: it assumed M5's choice was already clear in-repo; the work showed the verbatim quote is missing and one frame still says unresolved. The exception draft was still the right deliverable.
- Task 10 why held: UNKNOWN used where quotes/t-numbers are missing; no invented words.
- Task 11 why held: table names axiom touches and conflicts.
- Task 12 why held: this return.
- Doubt: whether pack task 10's "M1, M2, M5" meant Monday-list questions or the older DIRECTOR-WORDS-DRAFT M-numbers. This return used Monday-list / Stage frames (0426 Prime, held packs, 05.00), which match the pack Context.

---

## 9. Checker line

Checker: compare each task's Why against the pack's own reason in section 6 of docs/plan/WORK-PAGE-2026-11-29.md. Mark match, partial or miss, with one line on what differs.

---

## 10. Fixes after check

Independent check: **PASS WITH FIXES**.
Cite: `docs/spec/drafts/P4-CHECK-2026-11-29.md` on `cloud/check-p4-2026-11-29` (commit `48012345`).
Checked tip: `3643bf69`.

### Findings and changes

| # | Finding | Change in this commit |
| --- | --- | --- |
| 1 | Return header tip/list lagged the branch | Header now names commits by **range** (`c29c148b`..`ea835386`, `f52e1489`, `98326969`..`3643bf69`). Tip is not copied into the file. |
| 2 | T5 cited `tests/tails.rs` | Path fixed to `crates/seqaddr-core/tests/tails.rs` lines 215, 247 (`R9-EXCEPTION-05-00-DRAFT.md`). |
| 3 | Inventory cited `face00.md` 190-204 for band lead/contents/continues | Cite widened to lines **190-207** (`00-REGISTRY-FIELDS-2026-11-29.md`). |

Earlier return sections are left as written (lineage).

### Five partial whys — what I would say differently

Checker marked tasks 3, 5, 9, 10, 12 as **partial** vs pack §6. The task text above stays. If rewritten before the task:

1. **Task 3:** I would lead with axiom **7** and **8** (use what is written; connect to it), not 6/2 first.
2. **Task 5:** I would say Note 2 field types and properties (axioms **4** and **8**), not only frame/fractal/leads.
3. **Task 9:** I would name axiom **7** and the 0418 block: M5 needs the exception written before that pass can move.
4. **Task 10:** I would lead with axiom **1**: rulings must be written where they govern (DIRECTOR-RULINGS), then lineage.
5. **Task 12:** I would cite t635u and axioms **4** and **6**: always return, with why and lineage, not only the checker surface.

End of return.
