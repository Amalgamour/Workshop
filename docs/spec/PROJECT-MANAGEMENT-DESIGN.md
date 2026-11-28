# Project management design: streams, needs, remerge, and the jobs board

state: design proposal for Prima. Not live. Not a ruling. No wf page created; no wf command run.
made: Sat Nov 28 2026, by Claude under Prima, from frame `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md` (t631u).
branch: `claude/project-management-design`, cut from `origin/prima/build` `97195c88`.
pins read: `prima/build` `97195c88`; `returns` `3092d492`; `packs` `c697e035`; `cloud/stage-page-spaces` `9b120be9` (proposal only).

Every fact has a cite. Every guess says **UNKNOWN**. Anything not in wf today says **proposal**.

## Cite keys

| Key | File |
|---|---|
| FRAME | `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md` @97195c88 |
| PM | `docs/research/PM-DESIGN-2026-11-19.md` (the Nov 19 survey; built on, not redone) |
| PLAN | `docs/design/STAGE-PLAN-90.50.10.md` |
| STATUS | `docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md` |
| WEEK | `docs/plan/WORK-PAGE-2026-11-26-WEEK.md` |
| PYR | `docs/spec/WF-SUBLEAD-PYRAMID.md` |
| SUB | `docs/plan/SUB-LEADS.md` |
| ROSTER | `docs/plan/WORKER-ROSTER.md` |
| BOARD | `docs/design/WF-BOARD.md` |
| BSPEC | `docs/spec/WF-BOARD-AND-LOG-ORDER.md` |
| CATCH | `docs/quality/CATCH-LOG.md` (row number) |
| SEQ | `docs/spec/seqAddr.md` |
| SPACES | `docs/spec/STAGE-PAGE-SPACES.md` on `cloud/stage-page-spaces` @9b120be9 (proposal, not law) |
| Pnnnn eN | `pages/90.50.10.nnnn/log.jsonl` entry N on `packs` @c697e035 |
| F08(nnnn) | `pages/90.50.10.nnnn/08.md` on `packs` @c697e035 |

## Director words this answers (t631u, verbatim from FRAME:20-22)

> How we separate and merge portions of the project so they can divide and remerge as dependent or co-dependent of each other.
>
> So when we are working on a stage of work, what is the big pieces of it. So we can see what pieces should work by themselves or when they need to wait. So you can see the jobs board, what can run co-currently what is waiting.

## In one paragraph

A stage is split into a few **work streams**. A stream is a named list of pages with one lead and one goal. It is written on the stage's master page (Stage 1: 0400). Every relation between two pieces is written as a line on both pages' face 08: **needs**, **needed by**, or **with** (co-dependent, naming where the two join). No line written means UNKNOWN, not independent. Pieces split into pages and passes the way wf and the pyramid already do. They come back together at one of four join points the repo already has: a lead return, a golden-then-move page, the pin move, or the stage integration page (0498). Someone who built neither side checks every join. The **jobs board** is a view of the logs plus those face 08 lines. Nothing new is stored. It sorts every piece into running, ready, waiting (on what), done, or UNKNOWN, and lists which ready pieces can run at the same time.

---

## 1. Work streams

### 1.1 What a stream is, next to the pieces we already have

| Piece | What it is | Cite |
|---|---|---|
| Stage | One roadmap stage. One band per stage. Stage 1 is band 0400-0499 | PLAN:7-9; STATUS:18-19 |
| Band | 100 pages, `PP00-PP99`. The head (`PP00`) is the door | SEQ:245-248; SEQ:328 (§10.1 rule 4) |
| Page | The unit of work: one lead, one done-when | PM:31, :63 |
| Pass | One `05.NN` counter: draft, pack, open, return, review, closed | PM:35 |
| Sub-lead track | Who leads a set of pages (for example, Codex's MVP track) | SUB:40-48 |
| **Work stream** (new word, proposal) | A named group of pages, and where needed single passes, inside one stage. They share one goal and one lead, and move as a unit toward one join point | this doc |

- A stream is **bigger than a page and smaller than a stage**. The Nov 19 survey's tree is stage, band, page, pass (PM:62). A stream is the missing level between stage and page that t631u asks for ("the big pieces", FRAME:22).
- A stream is **not a new address**. It has a name and a list of page addresses. No new number scheme (FRAME:75).
- A stream **is not the same as a track**. A track is about who leads. A stream is about what moves together. One track may hold several streams. Codex's track holds the 0701 lab and the MVP path (SUB:44-48; STATUS:128-134).
- When a stream is run by a sub-lead, **the stream is the pyramid's lead page and its listed children** (PYR §3 "Naming (Q1)"; PYR:13). This is the same list, not a second one. See §5.

### 1.2 Who names the streams (proposal)

- Prima proposes the streams as part of the stage plan. That matches the existing flow: the designer plans the pages, Prima reviews them with Matthew (PM:17-18).
- Matthew approves the list. Authority is granted by a person (axiom 1; PM:127).
- A sub-lead may split its own stream into child pages, but only into the pages listed on its assign (PYR:13, Q2). It does not name new streams.

### 1.3 Where the list lives (proposal)

- On the band's **NN01 master page**, as part of the stage plan. The **NN00 register** points to it (FRAME:71; SPACES §1.1-1.2).
- **Stage 1:** both roles fall back to **0400**. 0401 and 0402 are used and are never reused (FRAME:38; SPACES §6.2). The stage plan already belongs on the door (PLAN:35, t422).
- Which face of 0400 holds the stream list: **UNKNOWN**. Proposal: face 01, beside the hand-written registry it already carries (`pages/90.50.10.0400/01.md` lines 4-5, 9 on packs). That card says it is temporary until 0407 lets wf print the door's contents (same file, line 5).

One stream line, proposal:

```
stream S2  held packs and the board   lead: Prima   pages: 0424, 0418, 0416, 0426   joins at: pin move, then 0498
```

---

## 2. Dependencies: independent, depends-on, co-dependent

### 2.1 What exists already

- Matthew's t422 answers: needs are written as links on **both** pages. The independence test is "neither needs the other and they change no shared files". Shared reads are checked later (PLAN:35-37; FRAME:28-30).
- Face 08 already carries `needs:` and `needed by:` lines, printed by wf from the log. Example: 0423 `needs: 90.50.10.0408.05.01 close ...` and `needed by: 90.50.10.0426 ...; 90.50.10.0425` (F08(0423) lines 5, 7).
- Those lines may name things that are not pages: a design doc or a ruling (F08(0424) line 6; F08(0418) line 6).
- wf checks file overlap only between passes on the **same** page. Across pages, Prime checks it by hand at pack time (PLAN:166-167).
- Face 08 is free text today. There is no machine schema (PYR:181). Two-way links in wf are page 0406's job (PLAN:84-95), not yet built (STATUS:43).

### 2.2 The three relations (proposal)

| Relation | Meaning | Written as (face 08, both pages) |
|---|---|---|
| **independent** | The t422 test passes. Neither needs the other, and their grants share no file. Both pages say so | No line between them, **plus** both pages' needs lines are complete (see 2.3) |
| **depends-on** | B cannot start (or cannot pack) until A gives one named thing | on B: `needs: <A> (<what>)`; on A: `needed by: <B>` |
| **co-dependent** (new) | Each can be built alone, but they are not done for the stage until one join step checks them together | on both: `with: <other> (joins at <join point>; checked by <role>)` |

- `<what>` in a need is exact. It is one of: `close passed`, `return commit accepted`, `grant entry`, `ruling <t-number>`, `pin`. The 0423 line already does this ("05.01 close on returns 21be13b", F08(0423) line 5).
- **Co-dependence is the new part.** The Nov 19 survey names data dependency, shared resource and interface contract (PM:131-133). It has no word for two pieces that must be judged together. The repo already has a real case. 0426's golden test records the book-board output, and 0424 changes that output. "Whichever lands second breaks the other" (WEEK:54, DW4; `labs/review-stage1-route/C2-REVIEW.md:26, :52` on returns).
- **A shared read found later turns "independent" into "co-dependent".** That is how t422's "check shared reads later" gets a home (PLAN:37). DW4 is a read coupling of exactly this kind.
- A co-dependent pair may also have an order. DW4 runs 0424 first (WEEK:54). Then the pair carries both lines: `needs` for the order, and `with` for the join check.

### 2.3 An unwritten need is UNKNOWN

- A page whose face 08 has no needs line, or only a one-way line, is **UNKNOWN** on the board. It is never shown as independent, and it is not planned to run in parallel (FRAME:72; PM:195; axiom 7).
- Note: "not run in parallel" was in the survey default (PM:195). It was **not** in the question Matthew answered (PLAN:41-43). The frame now asks for it (FRAME:72). It is a frame rule, not his t422 words.
- A one-way link is invalid (SEQ:256). Until 0406 lands, Prime writes both sides by hand (PLAN:151). wf already allows face 08 writes (PLAN:88-89).
- Stage 1 example: STATUS:81 says 0426 waits for 0424 first (DW4). But F08(0424) has no `needed by: 0426` line (F08(0424) line 7), and F08(0426) has no 0424 line (F08(0426) lines 6-7). So that relation is **unwritten**. Under this design it shows as UNKNOWN until both lines are written.

---

## 3. Split and remerge

### 3.1 Split (all of this exists)

- **Stage into streams:** Prima proposes, Matthew approves (§1.2).
- **Stream into pages:** the person runs `init-page` (PYR:54, :65). Under the pyramid, a parent creates only the child pages on its assign list (PYR:13, Q2).
- **Page into passes:** one `05.NN` at a time. `wf draft` refuses while another pass is not closed (PM:51; CATCH 19).
- **Every piece gets its own grant.** Each grant is disjoint from every other open page (SUB:17). Every worker has a free lane (ROSTER:28; CATCH 3).

### 3.2 Where pieces join again (four join points the repo already has)

| Join point | What joins | Where it lives | Who checks it | Cite |
|---|---|---|---|---|
| **Lead return** | A sub-lead's child pages, up into its lead page | The lead page's return, naming each child's close proof, or a written reason why a child is still open | The lead page's checker (Grok-Check), never the sub-lead. Prima signs off and closes | PYR:14 (Q3), :103-109, :111-117 |
| **Golden then move** | Behaviour before and after a code move | One page, two passes. 05.01 records a golden, 05.02 moves code, and the golden must still match | The golden test, plus a checker who is not the builder | F08(0426) line 8 ("move only, no behaviour change"); WEEK:115 |
| **Pin move** | Accepted code from pass branches, onto the wf that workers run | Prima names the pin commit, the suite runs at it, Matthew approves, and every folder rebuilds | Grok-Check on Windows, plus Prima on Linux. The box run decides. Matthew approves | WEEK:96-101; CATCH 14, 16 |
| **Integration page** | Every page in the stage | 0498, the last job slot in the band | A hostile pass by someone who is not the builder. Then Matthew's go, hold or redo | PLAN:348-379, :202-209; STATUS:26-29 |

- The pin move counts as a join because **wf v0 close does not merge code**. 0416's accepted commit `c5bde1e2` is not on returns (CATCH 18; STATUS:53). 0423.05.03's `f1e2481a` is on its pass branch only (STATUS:60). So until the pin moves, "closed" is not "live" (CATCH 14).
- Every co-dependent `with:` line must name one of these four join points, or a new one that Matthew approves (proposal).

### 3.3 Who checks a join (proposal, from axiom 9)

- Never the worker who built either side. wf already refuses a check by the claim holder (PYR:50).
- For a co-dependent join, the checker must have built **neither** side (proposal; this extends axiom 9 from one pass to a pair).
- The parent closes the level below, never its own page (PYR:15, Q4).

### 3.4 When one side of a co-dependent pair is late (proposal)

1. The on-time side may close on its own done-when. Its `with:` line stays open, and the board shows the join as **waiting on <late side>**.
2. The join does not run on half the pair. Nothing is merged or pinned for that join until both sides are closed.
3. The on-time side's worker is released to another free lane. Nobody waits idle holding a lock (ROSTER:28; CATCH 3).
4. If the late side changes the shared behaviour, the on-time side's result is marked **STALE** with the reason. It is re-checked at the join and is never silently re-pointed (BOARD:55).
5. If the late side is dropped or held, its lead writes the reason. This is the same rule as a lead return with an open child (PYR:14, Q3). Matthew then decides go, hold or redo at the next gate (PLAN:207-209).

---

## 4. The jobs board

### 4.1 States

| Jobs-board state | Comes from (wf today) | Plus (written lines) |
|---|---|---|
| **running now** | pass tail `open` (Working), `return` (Waiting check), `review` (Checked) | the owner of the next move, from `pass_next` (BOARD:38) |
| **ready** | pass tail `pack` (Ready) **and** every `needs:` line is met; **or** a page or pass with every need met and no pack yet ("ready to pack") | face 08 needs, the log's grant and ruling entries |
| **waiting (on what)** | any piece with one or more unmet needs, **including a packed pass that a ruling holds** | names each unmet need: page, grant, ruling, pin, or join |
| **done** | tail `closed` with outcome `passed`. A pass closed `failed` with cards accepted is done **for that pass only**. The page stays open with its leftover named | close entry `outcome`, `cards` |
| **UNKNOWN** | any piece whose needs are unwritten or one-way (§2.3) | |

- The point of the extra column: wf's own board would put 0424.05.01, 0426.05.01 and 0418.05.01 in **Ready** ("any builder: wf claim", BOARD:32), because their tail is `pack` (P0424 e7, P0426 e8, P0418 e6). But M2 holds all three (FRAME:48). On the jobs board they are **waiting: M2, then the withdraw fix**. This difference is why the board joins the log with the face 08 lines.

### 4.2 What can run at the same time

The board prints one extra list: **can run together now**. These are the ready pieces where, for every pair:

- no `needs` or `with` line exists between them (§2.2),
- their grants share no file (PLAN:35-37, the t422 test),
- neither is UNKNOWN.

It also prints the **critical path**, the longest chain of `needs` lines. Those pieces go first (PM:81).

### 4.3 What the board is, and is not

- **It is a new view of existing logs. It is not a new store.** The log stays the truth. A board is only a view (FRAME:34; BOARD:14; PM:184).
- Proposal, in two steps:
  1. **Now, by hand:** Prima keeps the jobs board as a section of the NN00 register (Stage 1: 0400 face 01, next to its registry). It is marked "temporary, the logs win", the same way 0400/01.md line 5 already is.
  2. **Later, in wf:** an extension of the book board. For example, `wf board` grouped by stream, with the five states. It reads each page's log and its face 08 lines. This waits on parseable face 08 needs lines (0406) and on the pyramid's `assign` kind for streams with a sub-lead (PYR §4 change 1). It is **not in wf today**. Its exact command shape is UNKNOWN.
- The book board stays one line per page, with six column counts (BSPEC:126-132). The page board keeps its six columns (BSPEC:45-66). The jobs board adds only the difference: streams, needs, and joins (axiom 2).
- A field the log does not hold prints `unknown (not in the log)` (BOARD:70).
- Work that exists only on branches, with no pass in the log, shows as **UNKNOWN in the log**, never as running. See 6.2, the 0701 lab.

---

## 5. Fit: no new parallel system

| This design's word | Sits on | Cite |
|---|---|---|
| stage | one band. Stage 1 is 0400-0499. Stage 2 at 1000, Stage 3 at 2000 (proposal) | PLAN:7-9; FRAME:38; SPACES §2-3 |
| register (where the board lives) | NN00. Stage 1: 0400 | SPACES §1.1; FRAME:38 |
| master plan + stream list | NN01. Stage 1: 0400 (0401 and 0402 are never reused) | SPACES §1.2, §6.2; FRAME:38 |
| job pages | Stage 1: 0403-0426 and 0498. New bands: NN02-NN98 (proposal) | STATUS:33-34; SPACES §1.3 |
| stream with a sub-lead | a pyramid lead page, plus its `assign.children` | PYR §3 "Naming (Q1)"; PYR:13 |
| stream without a sub-lead | Prima as lead. The stream line on NN01 lists its pages | §1.3 |
| need, needed-by, with | face 08 lines, both ways | F08(0423); PLAN:151; SEQ:256 |
| join points | lead return, golden then move, pin move, integration page | §3.2 |
| labs | band 0700-0799, joined by written links, not by number | SEQ §11.1 rules 1, 3 |
| jobs board | a view: a section on NN00 now, a `wf board` extension later | §4.3 |

Tensions named, not settled here:

- **Job range.** SEQ §10.1 rule 4 starts jobs at NN01. The NN00/NN01 template puts the master on NN01, so new bands would start jobs at NN02. This is not law. SeqAddr is not rewritten (FRAME:40; SPACES §1.3).
- **Stage starts.** SEQ §11.1 rule 4 says stage bands are 0400, 1400, 2400. The Nov 28 words say Stage 2 starts at 1000 and Stage 3 at 2000, and SPACES says those words supersede rule 4 (SPACES §2, §4). That is still a proposal on a cloud branch (FRAME:38). Which one governs: **UNKNOWN** until it is seated.
- **Integration slot.** 0498 is in use as Stage 1's integration page (STATUS:26). Whether `N?98` becomes the rule for every band was question Q6 (PLAN:380-389). Its answer: **UNKNOWN** (not found in the files read).
- **M5.** The 05 board as `05.00` conflicts with R9 (FRAME:51). Not touched here.

What this design does **not** add: no spreadsheet, no second address scheme, no store outside the logs and written pages (FRAME:75). `labs/stage1-route/PAGES.csv` is a lab map. Under this design it is a view that loses to the log, and it already misses 0426 (STATUS:34).

---

## 6. Worked Stage 1 board

As of the pins above. Page state is read only from the logs, face 08, the status doc, and the later rulings in FRAME:42-51. No state is invented. Where the cites do not settle it: UNKNOWN.

### 6.1 Streams (proposal)

| Stream | Pages / passes | Lead | Joins at |
|---|---|---|---|
| **S1 lockout and withdraw chain** | 0423.05.04, 0408.05.02 | Prima (packs). Builders per WEEK:80, :90 | pin move |
| **S2 held packs and the board** | 0424.05.02, 0418.05.02, 0416.05.02, 0426.05.02 | Prima | pin move (0416), golden then move (0426 with 0424), 0498 |
| **S3 book Prime and reports** | 0425, then 0422 | Codex (0425, SUB:47); Claude (0422, SUB:42) | lead return(s), 0498 |
| **S4 the rest of the band** | 0409, 0406, 0411-0414, 0417, 0420, 0421 | UNKNOWN per page | 0498 |
| **S5 labs** | 0701 lab trial for 0408 (now); 0701.05.05 trial of 0408.05.02 (later) | Codex (SUB:56-63) | lead return to Prima |
| **S6 integration and gate** | 0498, then the stage review and Matthew's go, hold or redo | UNKNOWN | the gate |

The wf sub-lead pyramid build (`docs/plan/WF-SUBLEAD-BUILD-FRAME.md`) has page id UNKNOWN (that file, line 6). Whether it is a Stage 1 stream: **UNKNOWN**.

### 6.2 The board

**Running now**

| Piece | Stream | Where it stands | Cite |
|---|---|---|---|
| 0701 lab trial for 0408 (`tests/lab_0408.rs`) | S5 | Running on branches only. Grok-1 built the test (`42304af3`, branch `codex/0701-lab-0408/grok-1`). Codex lead pinned the Grok-Check brief (`bb974486`). Grok-2's first try was a manual return: the grok-1 ref did not exist yet (`6c8de695`). **In the log: UNKNOWN.** 0701's log ends at e42, a close, so no open pass shows this work. Grok-Check result: **UNKNOWN** (no branch or report found) | `git log` on those branches; P0701 e42 |

**Ready**

- **None in the log today.** Every packed pass is held (M2). The one piece with its ruling given still lacks its log entry (0423.05.04, below).

**Waiting (on what)**

| Piece | Stream | Waits on | Cite |
|---|---|---|---|
| 0423.05.04 | S1 | **The `wf grant` entry for `tests/page_0407.rs`.** Matthew said yes (t628u), but the 0423 log still ends at e33, a close, with no grant entry. Then Prima packs. N1 and N2 have defaults. With the grant entry it becomes **ready to pack** | FRAME:46; P0423 e33; WEEK:80, :236-237; STATUS:77 |
| 0408.05.02 (the withdraw fix: `wf draft` treats "withdrawn" as final) | S1 | 0423.05.04 closed. Its start is 0423.05.04's accepted return (N2 default). M2 = hold, ruled | WEEK:90, :93-94; FRAME:48; CATCH 19 |
| pin move past 0423 | S1 join | 0408.05.02's return accepted, because the pin is the last accepted commit in the chain. Then the suite runs (Windows and Linux) and Matthew approves. Matthew called the move "good" (t628u). **Where the pin is recorded: UNKNOWN** (Q2 default A is face 08 of 0400, and F08(0400) is empty today) | WEEK:96-101; FRAME:47; STATUS:88; F08(0400) |
| 0424.05.01 withdraw, then 0424.05.02 | S2 | The pin move (workers on a823 have no withdraw, CATCH 14). Then withdraw 05.01 with its reason, then pack 05.02. Codex X5 text | FRAME:48; WEEK:107; P0424 e7 |
| 0418.05.01 withdraw, then 0418.05.02 | S2 | The pin move; M2; **M5 (open, not fixed here)**; Codex X6. Its named worker Grok-4 is not on Matthew's t626u list, so **worker: UNKNOWN** | WEEK:108; FRAME:51; ROSTER:18; P0418 e6 |
| 0416.05.02 | S2 | The pin move; N2 (`c5bde1e2` is not on returns). Named worker Grok-5 is not on t626u, so **worker: UNKNOWN** | WEEK:109; CATCH 18; ROSTER:18 |
| 0426.05.01 withdraw, then 0426.05.02 | S2 | M1 set-prime to Prima (ruled yes, but P0426 ends at e8 with no prime entry); M2 withdraw after the fix; 0424 closed (DW4); Codex X4. **Co-dependent with 0424** (golden of the board view). Its written relation is UNKNOWN (§2.3) | FRAME:49; P0426 e8; WEEK:54, :115 |
| 0701.05.05 trial of 0408.05.02 | S5 | 0408.05.02 closed; Codex X13 pack text | WEEK:91 |
| 0425 | S3 | 0426; not drafted | WEEK:117; STATUS:62 |
| 0422 | S3 | 0426, 0425 and a Prime move (WEEK); face 08 also names 0408 closed and 0423 closed with its trial | WEEK:117; F08(0422) line 6 |
| 0409 | S4 | **Q1, open. Not decided here.** Also needs 0408 (door registry) | FRAME:50; `pages/90.50.10.0400/01.md` line 18 on packs |
| 0406, 0411-0414, 0417, 0420, 0421 | S4 | Earlier closes; Codex Q2-Q4 for 0420, 0421 and 0414. None has a log, so their face 08 needs are **UNKNOWN** | STATUS:43-58, :82, :93 |
| 0498 | S6 | Every page in the stage. The section 4 evidence. No log yet | PLAN:358-360; STATUS:64, :83 |
| stage gate | S6 | 0498, then the review step, then Matthew | PLAN:202-209 |

**Done**

| Piece | Note | Cite |
|---|---|---|
| 0403 | closed passed (packs). Returns stops at elevate | STATUS:40, :70 |
| 0415 | closed passed | STATUS:52, :68 |
| 0419.05.02 | closed passed | STATUS:56, :69 |
| 0423.05.02 | closed passed, but **not live** (pin a823) | STATUS:71; CATCH 14 |
| 0404, 0407, 0408 (05.01), 0416 (05.01), 0423.05.03 | closed failed with cards accepted. **Done for the pass, not the page.** Each has its leftover named | STATUS:41, :44-45, :53, :60 |

Whether 0404 and 0407 need another pass before 0498: **UNKNOWN** (STATUS gives no next pass for them).

### 6.3 What can run together, and the critical path

- **Together now:** the 0701 lab (`tests/lab_0408.rs`) and 0423.05.04 (`tests/common/mod.rs`, `tests/wf.rs`, `tests/page_0407.rs`), once 0423.05.04's grant entry exists. There is no written need between them and the files differ (WEEK:80, :83; STATUS:131). Shared reads: **UNKNOWN**. Whether `tests/lab_0408.rs` uses the helpers that 0423.05.04 changes was not checked.
- **Not together:** 0424 and 0426 (co-dependent, DW4). Every page on `src/cmd.rs` queues one at a time (PLAN:1014-1015).
- **Critical path (proposal, from the needs above):** grant entry, then 0423.05.04, then 0408.05.02, then the pin move, then 0424.05.02, then 0426.05.02, then 0425, then on to 0498, then the gate.
- Whether 0422 is on that path: **UNKNOWN**. The stage plan's done-when needs every page closed passed (PLAN:24-25). The MVP says 0422 is not an MVP blocker (SUB:48; t541u G8) and that Stage 1 closes when section 4 passes (STATUS:26-28).

```mermaid
graph LR
  G[grant entry tests/page_0407.rs] --> A[0423.05.04]
  A --> B[0408.05.02 withdraw fix]
  B --> PIN[pin move - join]
  B --> T[0701.05.05 trial]
  PIN --> C[0424.05.02]
  PIN --> D[0418.05.02 - also M5]
  PIN --> E[0416.05.02]
  C --> F[0426.05.02]
  C -. with: golden .- F
  F --> H[0425] --> I[0422]
  L[0701 lab 0408 now] -.-> LR[lead return to Prima]
  F --> Z[0498 integration]
  D --> Z
  E --> Z
  Q1[Q1 open] --> J[0409] --> Z
  Z --> GATE[review + Matthew go / hold / redo]
```

---

## 7. UNKNOWN list

1. Which face of 0400 holds the stream list and the hand-kept jobs board (§1.3).
2. Where the live pin is recorded (Q2). No later ruling was found. F08(0400) is empty (§6.2).
3. The 0424 and 0426 relation is not written on face 08, so it is UNKNOWN on the board (§2.3).
4. The 0701 lab trial is not in the log as a pass. The Grok-Check result was not found (§6.2).
5. Workers for 0418.05.02 and 0416.05.02 (Grok-4 and Grok-5 are not on t626u).
6. Needs of the pages with no log: 0406, 0409's full needs, 0411-0414, 0417, 0420, 0421.
7. Shared reads between the 0701 lab and 0423.05.04.
8. Whether 0404 and 0407 need another pass, and whether 0422 is on the critical path.
9. Whether the pyramid build is a Stage 1 stream, and its page id.
10. Lead of S4 and S6.
11. Stage-start rule (0400/1400/2400 vs 1000/2000), the job range in new bands (NN01 vs NN02), and `N?98` as a rule. All are proposals, not law.
12. The `wf board` extension's command shape. Not in wf today.

Not decided here on purpose: 0409 (Q1), M5/R9, any rewrite of SeqAddr.
