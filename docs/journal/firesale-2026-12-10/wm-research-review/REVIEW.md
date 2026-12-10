# Workshop Manager research review (firesale)

**Reviewer:** Cursor (checker)  
**Date:** 2026-12-10  
**Branch reviewed:** `cursor/wm-research-2026-12-09` at `8827b915`  
**Compared against:** Stage 2 cores on `origin/cursor/stage2-cores-2026-12-09` at `06a75717`; `docs/spec/DIRECTOR-RULINGS.md`; `docs/design/DECISIONS-INDEX.md`; Matthew’s four Stage 2 goals and pass-cycle wording from 2026-12-09 (as recorded in the Overview core and the review brief).

This file is review only. It does not change research, cores, or rulings.

---

## Bottom line

The two research documents are useful design proposals and mostly line up with Matthew’s 2026-12-09 Stage 2 direction: Workshop Manager first, board from the log, sign-in, wf as the writer, lock the door later. `RESEARCH.md` tracks Stage 2 goals and the fuller pass-cycle words (including **packed** and **ready** as issued-not-claimed) better than `RESEARCH-TEMPLATES.md` in a few places. The companion templates doc is stronger on concrete template shapes and industry mapping, but it sometimes shortens the pass cycle and board columns in ways that **differs** from both `RESEARCH.md` and the issued cycle words. Neither research file is seated law; several items correctly flag open tensions (door sense, template numbering, NN01 range) without deciding them.

---

## What Matthew approved for Stage 2 (baseline)

From **Stage 2 Overview Core Design** (stage2 branch, v5):

1. Start the Workshop Manager, so you can see the work without running commands.  
2. Show the board: who holds each page, what step it is on, and what is next.  
3. Add sign-in, so the Workshop Manager knows who is working.  
4. Start connecting wf into the Workshop Manager, so the board and sign-in read what wf records.

Matthew (t832u, quoted in S2-D11): *"isn't stage two our working towards our workshop manager, with the board, the sign in and being able to start to see the wf being interconnected into the workshop manager? I don't see any goals on it yet."*

Matthew (S2-D13): *"Yes, use those four goals."*

Lock the door is **not** Stage 2. Matthew (S2-D12): *"Move lock the door to a later stage."* The later stage is not named.

Pass timing (t828u, quoted in Sign-in core and `DIRECTOR-WORDS-t828u.md`): *"Ready should be the state where it's ready for building. The return is after it's been completed."*

Review brief pass-cycle words (issued alongside t828u): **draft → packed → ready (issued, not claimed) → open → return → review → closed**. **Ready** means issued and ready for building; **packed** is before issue.

---

## Document pair

| Aspect | `RESEARCH.md` | `RESEARCH-TEMPLATES.md` |
| --- | --- | --- |
| Role | Shorter findings, four template shapes A–D, stack layers, open items for Prima | Longer industry notes, template shapes T1–T5, book setup, conflict table K1–K9 |
| Stage 2 core pin | Cites cores on the wm-research branch | Says stage2 branch at `a89b8474` (older tip; content largely matches `06a75717` for goals) |
| Pass cycle | Full seven-word chain incl. packed, open | Often `draft, ready, return, review, closed` only (K3, §3.1) |
| Status | Proposal, not seated | Proposal, not seated |

---

## Claims in `RESEARCH.md`

### Findings block (items 1–6)

| # | Claim | vs Stage 2 cores | vs rulings / decisions | Verdict |
| --- | --- | --- | --- | --- |
| 1 | Industry: board shows who, step, next; floor updates at point of work; display vs plan split | Goal 2; WM-DEMO read path | D152 (claimed by / lock held by, not bare holder) | **Fits** |
| 2 | wf + log.jsonl authority; WM derives; Stage 2 does not replace wf | Goal 4; Overview wf box; C1 templates | G5 log truth; R33 builders via compute | **Fits** |
| 3 | Two books: work `90.50.10`, template `00.00.02` on kernel desk; wf stays compute | Overview two-book story | DECISIONS D2, D140; theme 6 rulings | **Fits** |
| 4 | Templates: hand-out/hand-back; face 02 fields + checks (t746u); values on work faces | Overview work-order view; NN00 drafts | t746u / CD-D7 (checks beside fields) | **Fits** |
| 5 | Book shape: NN00 register + NN01 master; N0/N4/N7 bands; templated register | Overview thousand map; NN00/NN01 cores; Note 6 | R13 band wording; Prime opens bands | **Fits** |
| 6 | Build order: log → derive → read-only WM → sign-in → template pages → wf loads templates → WM actions → lock later | Goals 1–4 first; lock in “later” dashed box (S2-D12) | t813u framing first (S2-D10 quote in Overview) | **Fits** |

Recorded note on R13 vs Note 2: matches Overview §3 “R13 and Note 2 both stay on the record.” **Fits.**

### Reuse table and gaps

| Claim | Verdict | Notes |
| --- | --- | --- |
| Stage 2 four goals as WM boundary | **Fits** | Same wording as Overview goal cards |
| Board fields: t828u pass words; D152 labels; WM-DEMO may lag | **Fits** | Cores use shorter t823u caption in diagram; research correctly notes lag |
| Pass tails / packed ≠ ready | **Fits** issued cycle words | Overview diagram omits **packed** and **open**; see parked question P1 |
| NN00/NN01 addresses 1000/1001, 1400/1401, 1700/1701 | **Fits** | STAGE-PAGE-SPACES + Overview |
| Sign-in: local, unsecured first; clock never writes wf | **Fits** | Sign-in core; D139, D146; DECISIONS |
| Gaps: no seated `00.00.02`, kit templates only, no real punch, no WM write | **Fits** | Stage 1 G6 not started; honest scope |

### §1 Industry / shop software

| Claim | Verdict |
| --- | --- |
| One row per page/pass; columns = stages; pass cycle with packed and ready | **Fits** issued cycle; **differs** from Overview one-line cycle (packed/open not drawn) |
| Separate return filed vs checked | **Fits** WM-DEMO / MES practice |
| Board display, log truth (Carbon pattern) | **Fits** G5 and Stage 2 read-first WM |
| Sign-in vs assignment; wf claim is hard | **Fits** sign-in core direction |
| WM does not drag-reschedule | **Fits** CD-D4 / G5 |
| Only wf writes pass kinds; clock separate store | **Fits** WO-PUNCH-CLOCK-01, Q7 ruling A (via decisions) |

### §2 Compute runs template (shapes A–D)

| Claim | Verdict |
| --- | --- |
| Eight-step conceptual run (resolve template → write work page) | **Not covered** in Stage 2 cores in this detail; **fits** WORKSHOP-CORE-DESIGN / t744u story |
| Shape A band-open NN00 | **Fits** Band Open + NN00 register template |
| Shape B pack hand-out with full pass steps | **Fits** Pack design + issued pass words |
| Shape C board derive (read-only, golden vs `wf board`) | **Fits** Goal 2 and WM-DEMO AT-03 |
| Shape D sign-in bridge; clock vs wf split | **Fits** Sign-in core |
| Template book vs work book table | **Fits** two-book rulings |

### §3 Book setup

| Claim | Verdict |
| --- | --- |
| Face 00 registry at `0000`; bands NN00–NN99 | **Fits** book-layout draft + stage map |
| Prime opens N0, N4, N7 band heads | **Fits** Overview MVP order (plan → N4 → labs) |
| `90.50.10` gains bands without replacing book | **Fits** forward-only Stage 2 framing |
| NN00 compute vs Prime split | **Fits** NN00 core + register template |
| `00.00.02` holds one template per work kind | **Fits** D2, N14 story |

### §4 Page kinds

| Claim | Verdict |
| --- | --- |
| WM screens read log; Stage 2 no writes except local review notes | **Fits** four goals (read path) |
| Sign-in build page `90.50.10.0427` (WO-SIGNIN) | **Proposal** — **not covered** by seated Stage 2 cores; reasonable build-track pointer |
| Book board `0424` exists; WM prefers log | **Fits** WM-DEMO |

### §5 Stack layers and build-first table

| Claim | Verdict |
| --- | --- |
| Five layers UI → derive → wf → templates → SeqAddr | **Fits** fractal / compute-writer model |
| Build order table (derive → WM → sign-in → templates → wf load → actions → lock later) | **Fits** goals 1–4 then extras; template seating before wf kit migration is **proposal** sequencing (cores do not forbid) |
| Lock the door step 7 later stage | **Fits** S2-D12 |

### §6 Conflicts K1–K5

| ID | Verdict |
| --- | --- |
| K1 R13 vs Note 2 | **Fits** Overview §3; correctly not settled |
| K2 WM read-only vs industry dispatch | **Fits** Stage 2 scope |
| K3 checks placement | **Fits** t746u |
| K4 NN01 master vs job range NN01–NN98 | **Not covered** by ruling; flagged amendment — **fits** handling |
| K5 GUI WM “later” vs demo now | **Differs** from older Stage 1 doc only; **fits** t832u / t785u direction |

### Open for Prima (research §)

Items 1–5 (template numbering, Shape C seating, sign-in column merge, N4 job range, face 03 format): **not covered** by Matthew rulings; appropriately left open.

---

## Claims in `RESEARCH-TEMPLATES.md` (and where it diverges from `RESEARCH.md`)

### §1 Findings (1–10)

| # | Claim | Verdict |
| --- | --- | --- |
| 1 | Pages = cars, `05.NN` = work orders | **Fits** cores + WF-BOARD |
| 2 | Log truth, screens from log | **Fits** G5, R37 |
| 3 | Checks beside fields (t746u) | **Fits** |
| 4 | Gated moves, wf clerk, board reads | **Fits** |
| 5 | Hand-out / hand-back pair | **Fits** t744u |
| 6 | Five shapes T1–T5 cover first loop | **Proposal**; **differs** from `RESEARCH.md` four shapes A–D (extra T5 meta-template) — both OK as proposals |
| 7 | Book starts at door; NN00 + NN01 | **Fits** |
| 8 | Layer stack bottom-up | **Fits**; layer count **differs** from `RESEARCH.md` (6 vs 5) — cosmetic |
| 9 | Walking skeleton = four Stage 2 goals | **Fits** Overview exactly |
| 10 | Nine conflicts listed; ruling wins | **Fits** method |

### §3 Best practices

| Claim | Verdict |
| --- | --- |
| One status: draft, ready, return, review, closed (t823u, t828u) | **Differs** from issued **packed / open** chain in `RESEARCH.md` and review brief; **differs** from WM-BOARD tails draft/pack/open language |
| Board columns: Draft, Ready, Working, Waiting check, Checked, Closed | **Partially fits** D152 attention board; **differs** from explicit packed column and from `RESEARCH.md` t828u column story |
| Clock stops on return; never writes wf | **Fits** punch clock + rulings |
| Camunda-style assignee / candidates | **Fits** claimed-by model |
| Jira conditions = sign-in + grant; validator = guardian | **Fits** compute/guardian split |

### §4–§7 Templates, books, stack

| Claim | Verdict |
| --- | --- |
| Five-step wf run (pick → record) | **Fits** wf / v17 compute story |
| Face jobs D24 table on template pages | **Fits** DECISIONS D24 |
| T1–T5 worked examples | **Proposal** — strong reuse of v5 prompts; page numbers wait on Q30 (**not covered**) |
| Two books table (t743u, D140) | **Fits** |
| Book range table | **Fits** R17 / book-layout draft |
| NN02–NN98 work pages “proposed, not seated” | **Fits** open SEQADDR band job range |
| Build-first list maps 1–4 to goals; templates alongside | **Fits** Stage 2 goals |
| “No new questions for Matthew” (§9) | **Differs** from `RESEARCH.md` “Open for Prima” — internal doc tension only |

### Conflict table K1–K9

| # | Verdict |
| --- | --- |
| K1–K2 face / checks | **Fits** t746u, D24 |
| K3 pass cycle shortening | **Differs** from issued packed/open words and from `RESEARCH.md` |
| K4 drag board | **Fits** |
| K5 lockdown sign-in vs Stage 2 sign-in | **Fits** S2-D12, D139 |
| K6 clock never writes wf | **Fits** |
| K7 face 09 vs WM “page log” tab | **Fits** R28 + WM-DEMO compromise |
| K8 STAGE2-CORE-LIST stale “after door locks” sign-in | **Fits** — research correctly calls stale line; **not covered** as fix (cores list still has it at `06a75717`) |
| K9 templates band in work desk | **Fits** D2 / t743u |

---

## Cross-check: four goals vs research build plans

| Goal | `RESEARCH.md` | `RESEARCH-TEMPLATES.md` |
| --- | --- | --- |
| 1 Start WM | Step 2 read-only WM wired to snapshot | Step 1 WM-DEMO local read-only |
| 2 Board | Derive spec + board columns | Step 2 `wf board` parity tests |
| 3 Sign-in | Step 3 display + claims block | Step 3 name picker + punch (D139) |
| 4 Connect wf | Step 4 implied after read path; table step 6 actions later | Step 4 live log reads |

Both documents **fit** the four goals. Neither claims Stage 2 ships wf **writes** from WM or full template book automation — **fits** framing-first (t813u).

---

## Rulings spot-check (not every R1–R37)

| Topic | Research handling | Verdict |
| --- | --- | --- |
| Door = all-zero (R1, R9, R13 read) vs Note 2 pair | Named, not merged | **Fits** Overview |
| wf / compute only writer (R33, gate) | WM read-only; lock later | **Fits** S2-D12 |
| Face 04 human-readable (R27) | Not challenged | **Not covered** |
| Face 09 log (R28) | TEMPLATES K7 UI tab proposal | **Fits** as proposal |
| Links page address + title (R30–R32) | Template 08 map, axiom 8 | **Fits** |
| D152 board labels | `RESEARCH.md` yes; TEMPLATES uses “Working” column | **Mostly fits** |
| D140 temporary template book | Both cite | **Fits** |
| Band “drafted” not “ready” (S2-Q5) | Shape A says band state **drafted**; pass “ready” separate | **Fits** PRIMA-ANSWERS |

---

## Parked Director questions

Do not decide these here; for Matthew when he wants them.

### P1 — Pass cycle on the board vs in the log

**Question:** Should Stage 2 cores and WM copy the full seven-word cycle (**draft, packed, ready, open, return, review, closed**) everywhere, or keep the shorter t823u caption (**draft, ready, return, review, closed**) and treat packed/open as log tails only?

**Why it matters:** `RESEARCH.md` and WM-DEMO alignment depend on one vocabulary; the Overview diagram and `RESEARCH-TEMPLATES.md` K3 already shorten it. Builders may ship the wrong columns.

**Options:**  
A. Adopt full chain on board columns and core captions.  
B. Keep five pass **states** on cores; show packed/open as substeps or badges on the board.  
C. Defer board column names until `wf board` and derivation spec agree (WM-DEMO §6).

**Suggested default:** B — keeps Matthew’s t828u **ready** meaning clear without redrawing every Stage 2 core until wf derivation is frozen.

---

### P2 — Merge clock name and wf claim on the board

**Question:** Should “Who is working” show one combined holder column or permanent separate columns for clock session vs wf claim?

**Why it matters:** `RESEARCH.md` open item 3; punch clock and wf are separate stores until secured sign-in exists.

**Options:**  
A. One merged column when both agree; show both when they differ.  
B. Always two columns (clock | claim).  
C. Claim only until clock is real; then revisit.

**Suggested default:** C for Stage 2 goal 3, then A once punch is live.

---

### P3 — Seat board-derive rules (Shape C) in `00.00.02`

**Question:** Is the WM board derivation spec a seated template page in the kernel template book, or code-only until the template book milestone?

**Why it matters:** `RESEARCH.md` open item 2; compute-run-templates story wants recipes in `00.00.02`, but nothing is seated there yet.

**Options:**  
A. Code spec + golden tests only for Stage 2.  
B. Seat a read-template page describing derive inputs/outputs.  
C. Wait for Q30 numbering plan before any seat.

**Suggested default:** A for goals 1–2; B when G6/template book work starts.

---

### P4 — Template page numbering inside `00.00.02`

**Question:** How are template page addresses allocated (static band vs first template band)?

**Why it matters:** Blocks T1–T5 examples; already Q30 in decisions.

**Options:**  
A. Kernel static pages band then templates band.  
B. All templates in first user thousand of `00.00.02`.  
C. Mirror work-desk band pattern.

**Suggested default:** Hold until Q30 is answered — research already points here.

---

## Proposals (checker only, not rulings)

1. **Proposal:** Treat `RESEARCH.md` as the primary Stage 2 alignment doc for pass-cycle words; add a one-line cross-reference in `RESEARCH-TEMPLATES.md` K3 to the packed/ready/open chain to remove internal drift.  
2. **Proposal:** When updating Stage 2 cores (separate pass), fix `STAGE2-CORE-LIST.md` row 6 wording (“after the door locks”) — research K8 is right that it contradicts t832u; I did not edit the list per review scope.  
3. **Proposal:** Goal 4 “connect wf” should name an explicit acceptance test: WM reads the same book path wf writes, not only a packs snapshot — both research files imply this; neither states it as a single line.

---

## Scope respected

- Did not edit `docs/design/wm-research/*`, Stage 2 core HTML, or `WORKSHOP-CORE-DESIGN-v17*`.  
- Matthew quoted only from sources that contain his words (Overview S2-D*, Sign-in t828u card, `DIRECTOR-WORDS-t828u.md`).

Model: Cursor (checker)