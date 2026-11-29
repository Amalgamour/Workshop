# Stage page spaces (Stage 2 and Stage 3)

state: design proposal for Prima. Not live. No wf page touched.
made: 2026-11-28, by Cursor-C (Grok 4.5) under Prima frame `docs/plan/STAGE-PAGE-SPACES-FRAME.md`.
base: `origin/prima/build` at write start (fetch first; pin the tip used for this pass).
book: proposals below are page numbers on the Stage 1 work book `90.50.10` unless a later ruling moves them. Cite: `docs/design/STAGE-PLAN-90.50.10.md` (address line); frame.

This doc proposes page-space layout only. It does not start Stage 2 work. Stage 2 remains parked until the build is done (t432; `STAGE-PLAN-90.50.10.md` §13.8; `ROADMAP-2026-11-18.md` note v3).

Director words that govern this pass (frame, Sat Nov 28 2026), quoted:

> setup for stage two start stage two at 1000. We'll do stage 3 at 2000 and so on, Giving lots of room for each stage

> It should be page 0401, that is where the master plan page should be. If it's not then use 0400, but we want that design templated so when a workflow band is setup. It should be NN00 should be the reg of the work, NN01 should be the master authority, lead, frame of the work

M5 note only (not this job): the 05 board is `05.00`. That conflicts with R9 (counted faces have no sentinels; counters run 01-98). Not resolved here.

Every fact below cites a file. Every guess is labelled **UNKNOWN**.

---

## 1. Band template

### 1.1 NN00 — register

When a workflow band is set up, **NN00** is the **register of the work**.

Proposed contents (proposal, not seated law):

- Band definition and contents list (what the band holds, by address and short title).
- Pointers to the band's master page (NN01) and to live job pages.
- State of the band suitable for a reader who needs to find work (open / held / closed summary), without drafting job packs on NN00 itself.

Cite for today's nearest practice: Stage 1 door `0400` holds the band list by hand on face 01 and drafts no job passes (`STAGE-PLAN-90.50.10.md` §3; frame "How Stage 1 is laid out today"). SeqAddr: every page at or above `0100` ending in `00` is a band head holding the band's definition and contents (`docs/spec/seqAddr.md` §6.1).

**UNKNOWN:** whether the register is written only by hand, only by compute, or both, once face-00 registry work exists (`RELEASE-CHECK-90.50.10.md` 0400 table, registry rows).
Reply: The register should be controlled by the compute, the compute is the heart of the system.  A prime can create a band for work.  But it should all be templated.  So we need the templates done up. 

### 1.2 NN01 — master authority, lead, frame

When a workflow band is set up, **NN01** is the **master authority, lead, and frame of the work**.

Proposed contents (proposal):

- The stage or band master plan: goal, done-when, order, and the frame the lead works inside.
- Lead and authority notes for that band (who leads; what is granted), linked, not implied by number.
- Not a routine job page: it holds the plan and frame, not one implementation job.

Cite: Director Q2 words in the frame (master plan on `0401`, else `0400`; template NN01 = master authority, lead, frame). Workflow-loop draft places "the design: what the work is, its MVP, goals…" in the N4/dev band (`docs/spec/workflow-loop.003.md` §2, `0400-0499`).

### 1.3 Where job pages sit (tension with today's rule)

| Source | Job range today |
| --- | --- |
| SeqAddr §10 rule 4 | Job pages sit on `NN01-NN98` (head is the door; `PP99` is continuation). Cite: `docs/spec/seqAddr.md` §10.1 rule 4. |
| New template (Q2) | NN01 is the master authority / master plan. |

**Tension (named, not resolved as law):** today's grammar starts jobs at NN01; the new template puts the master plan on NN01.

**Proposal for new workflow bands (Stage 2+):**

| Address | Role |
| --- | --- |
| NN00 | Register |
| NN01 | Master authority, lead, frame |
| NN02–NN98 | Job pages |
| NN99 | Continuation only (not work). Cite: `seqAddr.md` §10.1 rule 6; §6.1. |

**UNKNOWN:** whether Matthew wants SeqAddr §10 rule 4 rewritten to `NN02-NN98`, or wants a different reading that keeps some job on NN01. This doc does not edit SeqAddr.

### 1.4 Old words: "door" and "band head"

| Word | Where it lives today | Proposal |
| --- | --- | --- |
| Band head | SeqAddr §6.1: page ending in `00` holds definition and contents. | Keep as the **grammar** name for any `PP00`. |
| Door | SeqAddr §10 rule 4 / t420: "the band head is the band's door"; Stage 1 spoken name for `0400`. Cite: `seqAddr.md` §10.1 rule 4; `STAGE-PLAN-90.50.10.md` §3. | Treat **door** as Stage 1's name for the band-head page. For new bands, prefer **register** (NN00) as the role name. |
| Register | New (Q2). | NN00's role under the template. Same page as the band head; richer role name. |

**UNKNOWN:** whether Matthew retires the spoken word "door" for Stage 2+, or keeps "door" as a synonym of register/band head.
Reply: Door is a symbol of the band's sentinels that is the NN00 and NN99 on a band.  The 00 is the registry with different field types.  Each field type has properties to control it. We might need research to solve what we should have for our starting properties for a 00 registry page.  This band registries are a sub of the 00 registry of the books/shelfs/desks.  If a sentinel exists in book on a page it's a NN00 or NN99 for the next piece.  NN00 is the door into the location. NN99 points to the continuation.  Which is a NN00<>NN99<>NN00... and so on. 

---

## 2. Stage 2 map (1000–1999)

Roadmap name: Stage 2 **"Lock the door"** (`docs/design/ROADMAP-2026-11-18.md` §3). Work itself stays parked (t432; plan §13.8). This table is page space only.

His new words place Stage 2 at **1000**, with lots of room. That **supersedes** the older Q12 default of one D=4 band per thousand at `1400` / `2400` (`STAGE-PLAN-90.50.10.md` §13.2 Q12; `seqAddr.md` §11.1 rule 4). Do not keep 1400/2400 as if they were still the plan (frame).

User space: `1000-9998`; a band there takes its role by name in its band head (`seqAddr.md` §6; `workflow-loop.003.md` §2). `1000` is the first user band head (`workflow-loop.003.md` §2).

### 2.1 Reading of the template at Stage 2

- **1000** = register of Stage 2's primary workflow band (and, by being the first page of the stage thousand, the stage's top register entry point).
- **1001** = master authority / lead / frame for Stage 2 (the Stage 2 master plan page).

Cite: Q2 template (NN00 register, NN01 master); stage start at 1000 (frame).

### 2.2 Hundred-page bands

Empty room is intentional. "Lots of room" means do not pack the thousand tight (frame).

| Band | Role | What work it holds |
| --- | --- | --- |
| 1000–1099 | Stage 2 primary workflow band | Register `1000`; master plan `1001`; job pages `1002–1098` when Stage 2 is unparked; continuation `1099`. Subject of jobs: UNKNOWN until Stage 2 is opened (roadmap §3 names the stage goal only). |
| 1100–1199 | UNKNOWN | Reserved room inside Stage 2's thousand. |
| 1200–1299 | UNKNOWN | Reserved room. |
| 1300–1399 | UNKNOWN | Reserved room. |
| 1400–1499 | UNKNOWN | Reserved room. **Not** the Stage 2 band under the new ruling (old Q12 default superseded). |
| 1500–1599 | UNKNOWN | Reserved room. |
| 1600–1699 | UNKNOWN | Reserved room. |
| 1700–1799 | UNKNOWN | Reserved room. Not proposed as a lab band in this doc (see §5). |
| 1800–1899 | UNKNOWN | Reserved room. |
| 1900–1999 | UNKNOWN | Reserved room. `1999` is that band's continuation if the band is ever named; not a Stage 2 job page by default (`seqAddr.md` §6.1, §10.1 rule 6). |

**UNKNOWN:** whether later Stage 2 work should open a second workflow band inside 1100–1900 (each with its own NN00/NN01) or stay inside 1000–1099 and overflow via `1099` to the next free hundred (`seqAddr.md` §7.1). Not chosen here.
Reply: Yes the 2nd stage workflow should start at 1100-1900 with 1000-1099 being the stage dev plan and any additional pages.  Stage 3 would start at 2000 stage 4 3000 and so on. 

---

## 3. Stage 3 map (2000–2999)

Roadmap name: Stage 3 **"First proof"** (`ROADMAP-2026-11-18.md` §3). Same shape as Stage 2 unless a cited reason differs. No cited reason to differ on page-space shape.

| Band | Role | What work it holds |
| --- | --- | --- |
| 2000–2099 | Stage 3 primary workflow band | Register `2000`; master plan `2001`; job pages `2002–2098` when Stage 3 runs; continuation `2099`. Subject of jobs: UNKNOWN until that stage's plan is written. |
| 2100–2199 | UNKNOWN | Reserved room inside Stage 3's thousand. |
| 2200–2299 | UNKNOWN | Reserved room. |
| 2300–2399 | UNKNOWN | Reserved room. |
| 2400–2499 | UNKNOWN | Reserved room. **Not** the Stage 3 band under the new ruling (old Q12 default superseded). |
| 2500–2599 | UNKNOWN | Reserved room. |
| 2600–2699 | UNKNOWN | Reserved room. |
| 2700–2799 | UNKNOWN | Reserved room. Not proposed as a lab band in this doc (see §5). |
| 2800–2899 | UNKNOWN | Reserved room. |
| 2900–2999 | UNKNOWN | Reserved room. |

---

## 4. Later stages ("and so on")

His words: Stage 2 at 1000, Stage 3 at 2000, **and so on**.

**Proposal:**

| Roadmap stage | Name (cite ROADMAP §3) | Proposed thousand |
| --- | --- | --- |
| 2 | Lock the door | 1000–1999 |
| 3 | First proof | 2000–2999 |
| 4 | Safe storage | 3000–3999 |
| 5 | Talk through the compute | 4000–4999 |
| 6 | The tools | 5000–5999 |
| 7 | The apps | 6000–6999 |
| 8 | The whole Workshop | 7000–7999 |
| 9 | Celebration | 8000–8999 |

Each stage thousand follows the same shape: primary workflow band at `S000–S099` with register `S000` and master `S001`; other hundreds UNKNOWN room until named.

Stage 0 and Stage 1 stay where they already are (Stage 1 = `0400–0499` on this book). Cite: `STAGE-PLAN-90.50.10.md`; frame.

**When numbers run out:** page space on a book ends at `9998` for user pages; `9999` is book continuation (`seqAddr.md` §6). Under the table above, Stage 9 uses `8000–8999`, leaving `9000–9998` free.

**UNKNOWN:**

- Whether Stage 9 (or any stage) needs more than one thousand.
- What `9000–9998` is for (spare stages, overflow, user projects, or nothing yet).
- Whether a tenth roadmap stage would take `9000–9998`, continue through `9999` into another book, or something else.
- Whether Stage 8 at `7000–7999` creates naming confusion with the lab band `0700–0799` (different thousands; same second digit). Propose they stay distinct by full page number; flag for Matthew if he wants stages to avoid D=7.

Old "and so on" under t434 meant `0400, 1400, 2400…9400` (`seqAddr.md` §11.1 rule 4). **Superseded** by the Sat Nov 28 words for stage starts at 1000 / 2000 / ….
Reply: If we reach the end of the book at 9998, then 9999 would point to the next point in the series which would start it's work at 0100 and go in 1000 stage spaces.  We don't use thousands as a location to take meaning that is held at the hundreds with a NN00 entry sentinel. 
---

## 5. Labs

### 5.1 Proposal

**Stage 2+ labs stay in the shared band `0700–0799`.**

Reasons with cites:

- t432u: labs in their own band; about 30 labs for all stages; reusable (`STAGE-PLAN-90.50.10.md` §13.1; `seqAddr.md` §11).
- t434: lab band is `0700–0799` (`seqAddr.md` §11.1 rule 1).
- Labs join work pages by written links, not by matching numbers (`seqAddr.md` §11.1 rule 3; plan §13.3).
- New stage thousands at 1000 / 2000 / … do not land on `0700`, so the old Q12 collision worry (stage 4 on 0700 if stages were consecutive hundreds) does not apply under the new stage starts (frame; plan §13.2).

Door `0700` lists labs; labs sit on `0701–0798`; `0799` is continuation (`seqAddr.md` §11.1; plan §13.4).

### 5.2 Alternative (not chosen)

Each stage gets a lab band inside its thousand (for example Stage 2 labs at `1700–1799`, Stage 3 at `2700–2799`).

Cost: splits reusable labs; fights t432u's "only need 30 labs for all of it" and t434's seated `0700–0799`.

### 5.3 What needs Matthew

**UNKNOWN / ask only if he wants to change the seated lab ruling:** confirm labs remain `0700–0799` for Stage 2+, or name a per-stage lab band pattern. Default under existing words: keep `0700–0799`.
Reply:  Labs should normally go in the N7 space so where should a lab for stage 2 start?  Answer for before reading my reply and ask with the why.  
Answer: It should live at 1700-1799.  1000-1999 is stage 2 N7 is the normal place for labs.  So labs band would be 1700-1799

---

## 6. Stage 1 fit

### 6.1 Facts that stay honest

| Fact | Cite |
| --- | --- |
| Stage 1 is roadmap stage 1, "WF for daily use", band `0400–0499` on book `90.50.10`. | `STAGE-PLAN-90.50.10.md` (goal/door); `docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md` §1 |
| `0400` is band head and door; stage plan belongs on the door (t422). Face 01 lists the band by hand. Door drafts no job passes. | Plan §2–§3; frame |
| `0401` is dropped. It repeated a job already closed at `90.50.00.0001`. Packed, never published. Folder kept as history. **Address never reused** (title pairing fixed). | `RELEASE-CHECK-90.50.10.md` (0401 section); `docs/journal/2026-11-19-release-check-fixes-90.50.10.md`; DIRECTOR-RULINGS via those cites / R31 in frame |
| `0402` is dropped. Address-guard job moved to `0403`. Same never-reuse rule. | Same journal; frame |
| Job pages today include `0403–0426` and integration `0498`; `0499` is continuation. Labs live in `0700–0799`. | Frame; Stage 1 status table; PAGES.csv on `returns` (`labs/stage1-route/PAGES.csv`, 24 rows 0403–0425 and 0498; 0426 live but omitted from that CSV) |

Q2 wanted the master plan at **0401**, "If it's not then use **0400**". **0401 is already used and must not be reused.** So the fallback is the live path.

### 6.2 Proposal (not a retrofit already done)

Under the new template, for Stage 1:

- **Register:** `0400` (already the band head / door / contents list).
- **Master authority / lead / frame:** also **`0400`**, as Q2's explicit fallback, with the stage plan remaining on that page (t422: plan lives on the band door).

Do **not** invent a new Stage 1 master page. Do **not** retitle or reopen `0401` or `0402`.

**UNKNOWN / question for Matthew:**

1. Is Stage 1 allowed to keep a combined register+master on `0400` without a separate NN01 page, because `0401` is burned?
2. Should any Stage 1 retrofit wait until after `0498` / stage close, so history stays as written until then?
3. Does face 01 / face 04 split on `0400` already satisfy "register" vs "master plan" well enough without a second address?

This doc does **not** treat a retrofit of `0400–0499` as already done (frame).

---

## 7. Open questions (for Prima and Matthew)

No invented rulings. Short list:

1. **Job range:** For new bands, confirm jobs at `NN02–NN98` (this proposal) vs another reading of Q2 vs SeqAddr §10 rule 4.
2. **Word "door":** Keep as synonym of register/band head, or retire for Stage 2+?
3. **Second bands inside a stage thousand:** Stay in `S000–S099` until overflow, or pre-name more hundreds?
4. **Labs:** Confirm shared `0700–0799` for Stage 2+ (default), or per-stage lab bands?
5. **Stage 1 master page:** Accept `0400` as combined register+master (Q2 fallback), and leave `0401`/`0402` forever historical?
6. **`9000–9998`:** Spare, overflow, or UNKNOWN until needed?
7. **Stage 8 at `7000` vs labs at `0700`:** Accept distinct full addresses, or avoid D=7 for stage thousands?

---

## 8. What this pass does not do

- Does not create or edit wf pages, packs, prompts, logs, or tests.
- Does not run `wf`.
- Does not start Stage 2 work or lift the Stage 2 park (t432).
- Does not reuse or retitle `0401` or `0402`.
- Does not resolve M5 / R9 (`05.00` vs counted-face rule).
- Does not fill UNKNOWN bands with guessed jobs.

---

## 9. Sources read (frame order)

1. `docs/plan/STAGE-PAGE-SPACES-FRAME.md` (`origin/prima/build`)
2. `docs/MASTER-DIRECTORY.md`
3. `docs/design/STAGE-PLAN-90.50.10.md` (start; §13 lab band and old Q12)
4. `docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md`
5. `git show origin/returns:labs/stage1-route/PAGES.csv`
6. `docs/spec/seqAddr.md` §6, §6.1, §10, §11
7. `docs/spec/workflow-loop.003.md` §2
8. `docs/design/ROADMAP-2026-11-18.md` §3 and parked-Stage-2 notes
9. `docs/review/RELEASE-CHECK-90.50.10.md`; `docs/journal/2026-11-19-release-check-fixes-90.50.10.md`

End of design proposal.
