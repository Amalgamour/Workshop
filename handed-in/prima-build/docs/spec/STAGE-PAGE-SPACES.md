# Stage page spaces (Stage 2 and Stage 3)

version: v2, Nov 29 2026. Built from v1 + Director replies (`cloud/stage-page-spaces` a9c351a) + `docs/spec/STAGE-PAGE-SPACES-NOTES.md`.
state: design with Director answers. Not live. No wf page touched. Nothing here is seated as SeqAddr law until the amendment in the notes (Follow-up C) is written and accepted.
made: v1 on 2026-11-28, by Cursor-C (Grok 4.5) under Prima frame `docs/plan/STAGE-PAGE-SPACES-FRAME.md`. v2 on 2026-11-29, by Prima, after Matthew's review (t634u).
base: v1 was written from `origin/prima/build` at `ba70654`. v2 is written on `prima/build` after `14629106787e2c8a9d38b7c77ea32b6160aed8f9` (the v1 files, with his Reply lines).
book: proposals below are page numbers on the Stage 1 work book `90.50.10` unless a later ruling moves them. Cite: `docs/design/STAGE-PLAN-90.50.10.md` (address line); frame; NOTES.

This doc proposes page-space layout only. It does not start Stage 2 work. Stage 2 remains parked until the build is done (t432; `STAGE-PLAN-90.50.10.md` §13.8; `ROADMAP-2026-11-18.md` note v3).

Director words that govern this pass (frame, Sat Nov 28 2026), quoted:

> setup for stage two start stage two at 1000. We'll do stage 3 at 2000 and so on, Giving lots of room for each stage

> It should be page 0401, that is where the master plan page should be. If it's not then use 0400, but we want that design templated so when a workflow band is setup. It should be NN00 should be the reg of the work, NN01 should be the master authority, lead, frame of the work

His later answers, used in this v2, are recorded in `docs/spec/STAGE-PAGE-SPACES-NOTES.md` (Notes 1 to 6, plus Prima's notes). This doc points to those note numbers instead of repeating the Reply lines.

M5 note only (not this job): the 05 board is `05.00`. That conflicts with R9 (counted faces have no sentinels; counters run 01-98). Not resolved here.

Every fact below cites a file or a note. Every guess that is still open is labelled **UNKNOWN**.

---

## 1. Band template

### 1.1 NN00 — register

When a workflow band is set up, **NN00** is the **register of the work**.

It is also the entry sentinel: the door into the location (Note 2).

The register is controlled by the compute. A Prime can create a band for work. Every band of this kind is created from templates (Note 1). Those templates are not built yet (NOTES, Follow-up A).

Proposed contents (proposal, not seated law):

- Band definition and contents list (what the band holds, by address and short title).
- Pointers to the band's master page (NN01) and to live job pages.
- State of the band suitable for a reader who needs to find work (open / held / closed summary), without drafting job packs on NN00 itself.
- Registry field types, each with properties that control it (Note 2). The starting field types are not chosen yet (NOTES, Follow-up B).

A band's 00 registry is a sub of the 00 registry of the book, the shelf, and the desk (Note 2).

Cite for today's nearest practice: Stage 1 door `0400` holds the band list by hand on face 01 and drafts no job passes (`STAGE-PLAN-90.50.10.md` §3; frame "How Stage 1 is laid out today"). SeqAddr today: every page at or above `0100` ending in `00` is a band head holding the band's definition and contents (`docs/spec/seqAddr.md` §6.1). The SeqAddr wording still needs an amendment to match Notes 1 and 2 (NOTES, Follow-up C).

### 1.2 NN01 — master authority, lead, frame

When a workflow band is set up, **NN01** is the **master authority, lead, and frame of the work**.

Proposed contents (proposal):

- The stage or band master plan: goal, done-when, order, and the frame the lead works inside.
- Lead and authority notes for that band (who leads; what is granted), linked, not implied by number.
- Not a routine job page: it holds the plan and frame, not one implementation job.

Cite: Director Q2 words in the frame (master plan on `0401`, else `0400`; template NN01 = master authority, lead, frame). Workflow-loop draft places "the design: what the work is, its MVP, goals…" in the N4/dev band (`docs/spec/workflow-loop.003.md` §2, `0400-0499`).

### 1.3 Where job pages sit

SeqAddr today says job pages sit on `NN01-NN98` (the head is the door; `PP99` is continuation). Cite: `docs/spec/seqAddr.md` §10.1 rule 4.

The Q2 template puts the master authority, lead, and frame on NN01, so NN01 is not a routine job page in a new templated band.

v1 proposed that, for new workflow bands, jobs go on `NN02-NN98`. Prima's later call that jobs go on NN02-NN98 (read as 1002-1098, inside the 1000 band) is **DROPPED** (NOTES, Prima's note 1). Reply 3 moved the workflow off 1000-1099. Note 6 then placed the starting dev space at N4 (1400-1499 for Stage 2).

When a workflow band is set up (the N4 band, when Stage 2 is unparked), the template still applies: NN00 is the register, NN01 is the master, NN99 is continuation. Where job pages sit inside that band is not closed in this doc. It belongs in the SeqAddr amendment (NOTES, Follow-up C). This doc does not invent a new seated job range, and it does not edit SeqAddr.

### 1.4 Door and the sentinel chain

"Door" is the name for the band's two sentinels, NN00 and NN99 (Note 2).

- **NN00** is the door into the location. It is the register (see §1.1).
- **NN99** points to the continuation.
- The chain runs NN00, then NN99, then the next NN00, and so on.

"Band head" remains the grammar name in SeqAddr §6.1 for a page ending in `00`. The richer role name for that page is **register**. "Door" is not retired, and it is not only a synonym of the band-head page: it names the sentinel pair.

---

## 2. Stage 2 map (1000-1999)

Roadmap name: Stage 2 **"Lock the door"** (`docs/design/ROADMAP-2026-11-18.md` §3). Work itself stays parked (t432; plan §13.8). This table is page space only.

His Nov 28 words place Stage 2 at **1000**, with lots of room, and Stage 3 at **2000**, and so on. Inside that thousand, the hundreds follow the N-digit rule (Note 6):

- **N0** is the place for the MVP, specs, design, and docs.
- **N4** is the dev space we start with.
- **N7** is the labs space.
- Everything else is TBD. There is no work for those hundreds yet.

The old Q12 default of one D=4 band per thousand as the whole stage (`0400`, `1400`, `2400`, …; `seqAddr.md` §11.1 rule 4) is not the map. The stage thousand still starts at 1000. N4 at 1400 is the starting dev space inside that thousand, not the whole of Stage 2 (Note 6).

User space: `1000-9998`; a band there takes its role by name in its band head (`seqAddr.md` §6; `workflow-loop.003.md` §2). `1000` is the first user band head (`workflow-loop.003.md` §2). The thousands digit carries no meaning of its own. Meaning lives at the hundreds, behind each NN00 entry sentinel (Note 4).

### 2.1 Reading of the template at Stage 2

- **1000** = register of the N0 (plan and docs) band, and the entry into Stage 2's thousand.
- **1001** = master authority / lead / frame for that plan-and-docs band (the Stage 2 master plan page, under the Q2 template).
- **1400** = register of the N4 dev / workflow band, when that band is set up.
- **1401** = master authority / lead / frame for that dev band, when that band is set up.
- **1700** = register / entry sentinel of the Stage 2 lab band.
- Each of those bands has an NN99 continuation sentinel (`1099`, `1499`, `1799`).

Cite: Q2 template (NN00 register, NN01 master); stage start at 1000 (frame); Notes 2, 5, and 6.

### 2.2 Hundred-page bands

Empty room is intentional. "Lots of room" means do not pack the thousand tight (frame). Reply 3's wording that the workflow runs at 1100-1900 is **superseded** by Note 6 (NOTES, Note 3 and Note 6).

| Band | Role | What work it holds |
| --- | --- | --- |
| 1000-1099 | N0. Stage 2 plan and docs | MVP, specs, design, and docs (Note 6). Register `1000`; master plan `1001`; continuation `1099`. Extra pages in this band as needed for that plan work. Not the starting dev / workflow band. |
| 1100-1199 | TBD | No work for this hundred yet (Note 6). |
| 1200-1299 | TBD | No work for this hundred yet. |
| 1300-1399 | TBD | No work for this hundred yet. |
| 1400-1499 | N4. The dev or workflow space we start with | Register `1400`; master `1401`, when the band is set up; continuation `1499`. Subject of jobs: **UNKNOWN** until Stage 2 is opened (roadmap §3 names the stage goal only). |
| 1500-1599 | TBD | No work for this hundred yet. |
| 1600-1699 | TBD | No work for this hundred yet. |
| 1700-1799 | N7. Stage 2 labs | Labs for Stage 2 (Notes 5 and 6). Register / door into the band `1700`; continuation `1799`. Labs join work pages by written links, not by matching numbers (`seqAddr.md` §11.1 rule 3; plan §13.3). |
| 1800-1899 | TBD | No work for this hundred yet. |
| 1900-1999 | TBD | No work for this hundred yet. `1999` is that band's continuation if the band is ever named; not a Stage 2 job page by default (`seqAddr.md` §6.1, §10.1 rule 6). |

---

## 3. Stage 3 map (2000-2999)

Roadmap name: Stage 3 **"First proof"** (`ROADMAP-2026-11-18.md` §3). Same shape as Stage 2 (Note 6). No cited reason to differ on page-space shape.

| Band | Role | What work it holds |
| --- | --- | --- |
| 2000-2099 | N0. Stage 3 plan and docs | MVP, specs, design, and docs. Register `2000`; master plan `2001`; continuation `2099`. |
| 2100-2199 | TBD | No work for this hundred yet (Note 6). |
| 2200-2299 | TBD | No work for this hundred yet. |
| 2300-2399 | TBD | No work for this hundred yet. |
| 2400-2499 | N4. The dev or workflow space we start with | Register `2400`; master `2401`, when the band is set up; continuation `2499`. Subject of jobs: **UNKNOWN** until that stage's plan is written. |
| 2500-2599 | TBD | No work for this hundred yet. |
| 2600-2699 | TBD | No work for this hundred yet. |
| 2700-2799 | N7. Stage 3 labs | Labs for Stage 3. Register / door into the band `2700`; continuation `2799`. |
| 2800-2899 | TBD | No work for this hundred yet. |
| 2900-2999 | TBD | No work for this hundred yet. |

---

## 4. Later stages ("and so on")

His words: Stage 2 at 1000, Stage 3 at 2000, **and so on**. The same N-digit roles apply inside each stage thousand (Note 6).

| Roadmap stage | Name (cite ROADMAP §3) | Stage thousand | N0 (plan and docs) | N4 (dev we start with) | N7 (labs) |
| --- | --- | --- | --- | --- | --- |
| 2 | Lock the door | 1000-1999 | 1000-1099 | 1400-1499 | 1700-1799 |
| 3 | First proof | 2000-2999 | 2000-2099 | 2400-2499 | 2700-2799 |
| 4 | Safe storage | 3000-3999 | 3000-3099 | 3400-3499 | 3700-3799 |
| 5 | Talk through the compute | 4000-4999 | 4000-4099 | 4400-4499 | 4700-4799 |
| 6 | The tools | 5000-5999 | 5000-5099 | 5400-5499 | 5700-5799 |
| 7 | The apps | 6000-6999 | 6000-6099 | 6400-6499 | 6700-6799 |
| 8 | The whole Workshop | 7000-7999 | 7000-7099 | 7400-7499 | 7700-7799 |
| 9 | Celebration | 8000-8999 | 8000-8099 | 8400-8499 | 8700-8799 |

Every other hundred in each thousand is TBD until there is work for it.

Stage 0 and Stage 1 stay where they already are (Stage 1 = `0400-0499` on this book, labs at `0700-0799`). Cite: `STAGE-PLAN-90.50.10.md`; frame; §6 below.

**End of the book (Note 4):** page space on a book ends at `9998` for user pages. `9999` is book continuation (`seqAddr.md` §6). If we reach 9998, **9999 points to the next book**. That next book starts its work at **0100**, and goes in 1000-page stage spaces, the same way this book does.

The thousands digit carries no meaning of its own. Meaning lives at the hundreds, behind each NN00 entry sentinel (Note 4). So Stage 8 at 7000 does not clash with Stage 1 labs at 0700: 7000 is Stage 8's N0 band, and Stage 8 labs would sit at 7700.

Old "and so on" under t434 meant `0400, 1400, 2400…9400` (`seqAddr.md` §11.1 rule 4). That reading is superseded for Stage 2+ by the Sat Nov 28 words plus Notes 4 and 6.

---

## 5. Labs

Labs go in the **N7** space of the stage's thousand (Notes 5 and 6).

| Stage | Lab band |
| --- | --- |
| Stage 1 | `0700-0799` (unchanged; t434; `seqAddr.md` §11.1 rule 1) |
| Stage 2 | `1700-1799` |
| Stage 3 | `2700-2799` |
| Later stages | The N7 hundred in that stage's thousand (3700, 4700, and so on) |

The v1 default that Stage 2+ labs stay in the shared band `0700-0799` is **DROPPED** for Stage 2+ (NOTES, Prima's note 2). Stage 1 labs stay at `0700-0799`.

Labs still join work pages by written links, not by matching numbers (`seqAddr.md` §11.1 rule 3; plan §13.3). A lab can still be reused by more than one work page; the "one shared lab band for every stage" part does not hold for Stage 2+.

On each lab band, NN00 is the register / door into the band, and NN99 is the continuation sentinel (Note 2).

Prima's own answer on Stage 2 labs was 1700-1799, by the N7 rule. She saw his written answer before she answered. That is recorded in Note 5.

---

## 6. Stage 1 fit

### 6.1 Facts that stay honest

| Fact | Cite |
| --- | --- |
| Stage 1 is roadmap stage 1, "WF for daily use", band `0400-0499` on book `90.50.10`. | `STAGE-PLAN-90.50.10.md` (goal/door); `docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md` §1 |
| `0400` is band head and door; stage plan belongs on the door (t422). Face 01 lists the band by hand. Door drafts no job passes. | Plan §2–§3; frame |
| `0401` is dropped. It repeated a job already closed at `90.50.00.0001`. Packed, never published. Folder kept as history. **Address never reused** (title pairing fixed). | `RELEASE-CHECK-90.50.10.md` (0401 section); `docs/journal/2026-11-19-release-check-fixes-90.50.10.md`; DIRECTOR-RULINGS via those cites / R31 in frame |
| `0402` is dropped. Address-guard job moved to `0403`. Same never-reuse rule. | Same journal; frame |
| Job pages today include `0403-0426` and integration `0498`; `0499` is continuation. Labs live in `0700-0799`. | Frame; Stage 1 status table; PAGES.csv on `returns` (`labs/stage1-route/PAGES.csv`, 24 rows 0403-0425 and 0498; 0426 live but omitted from that CSV) |

Q2 wanted the master plan at **0401**, "If it's not then use **0400**". **0401 is already used and must not be reused.** So the fallback is the live path.

Stage 1 stays in `0400-0499`, with labs at `0700-0799`. The new N0 / N4 / N7 map is for Stage 2 and later. It is not a silent retrofit of Stage 1.

### 6.2 Proposal (not a retrofit already done)

Under the new template, for Stage 1:

- **Register:** `0400` (already the band head / door / contents list).
- **Master authority / lead / frame:** also **`0400`**, as Q2's explicit fallback, with the stage plan remaining on that page (t422: plan lives on the band door).

Do **not** invent a new Stage 1 master page. Do **not** retitle or reopen `0401` or `0402`.

**UNKNOWN / question for Matthew (still open):**

1. Is Stage 1 allowed to keep a combined register+master on `0400` without a separate NN01 page, because `0401` is burned?
2. Should any Stage 1 retrofit wait until after `0498` / stage close, so history stays as written until then?
3. Does face 01 / face 04 split on `0400` already satisfy "register" vs "master plan" well enough without a second address?

This doc does **not** treat a retrofit of `0400-0499` as already done (frame).

---

## 7. Open questions

Answered in this v2, and removed from the open list:

1. Job range as "jobs on 1002-1098 / Prima's NN02-NN98 call" — dropped (NOTES, Prima's note 1). The remaining SeqAddr clash with Q2's NN01 master is Follow-up C, not an open layout question.
2. Word "door" — answered by Note 2.
3. Second bands / how the stage thousand is split — answered by Note 6 (N0, N4, N7; the rest TBD).
4. Labs for Stage 2+ — answered by Notes 5 and 6 (N7 per stage).
5. `9000-9998`, a tenth stage, and 9999 — answered by Note 4.
6. Stage 8 at `7000` vs labs at `0700` — answered by Notes 4 and 6.

Still open:

1. **Stage 1 master page:** the three questions in §6.2. Accept `0400` as combined register+master (Q2 fallback), wait until after stage close, or treat the face 01 / face 04 split as enough?
2. **Subject of Stage 2 and Stage 3 job pages:** UNKNOWN until those stages are opened. Stage 2 remains parked (t432).
3. **Job pages inside a new N4 band:** the Q2 template takes NN00 and NN01 and leaves NN99 as continuation. SeqAddr §10.1 rule 4 still says jobs sit on `NN01-NN98`. The amendment (NOTES, Follow-up C) must resolve that. This doc does not close it.

M5 / R9 (`05.00` vs counted-face rule) stays out of this job.

---

## 8. What this pass does not do

- Does not create or edit wf pages, packs, prompts, logs, or tests.
- Does not run `wf`.
- Does not start Stage 2 work or lift the Stage 2 park (t432).
- Does not reuse or retitle `0401` or `0402`.
- Does not resolve M5 / R9 (`05.00` vs counted-face rule).
- Does not fill TBD bands with guessed jobs.
- Does not edit `docs/spec/seqAddr.md`. The lines that would need to change are listed in NOTES, Follow-up C.
- Does not build the NN00 / NN01 templates, and does not run the 00-registry research job (NOTES, Follow-ups A and B).
- Does not claim that these answers are already seated SeqAddr law.

---

## 9. Sources read

1. `docs/plan/STAGE-PAGE-SPACES-FRAME.md` (`origin/prima/build`)
2. `docs/MASTER-DIRECTORY.md`
3. `docs/design/STAGE-PLAN-90.50.10.md` (start; §13 lab band and old Q12)
4. `docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md`
5. `git show origin/returns:labs/stage1-route/PAGES.csv`
6. `docs/spec/seqAddr.md` §6, §6.1, §10, §11 (line numbers as on `prima/build` at this write)
7. `docs/spec/workflow-loop.003.md` §2
8. `docs/design/ROADMAP-2026-11-18.md` §3 and parked-Stage-2 notes
9. `docs/review/RELEASE-CHECK-90.50.10.md`; `docs/journal/2026-11-19-release-check-fixes-90.50.10.md`
10. v1 of this doc at `cloud/stage-page-spaces` `a9c351a`, including Matthew's five Reply lines
11. `docs/spec/STAGE-PAGE-SPACES-NOTES.md` (this pass)

End of design, v2.
