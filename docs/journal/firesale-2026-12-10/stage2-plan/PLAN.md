# Stage 2 queued plan (10 Dec 2026)

## Summary

This is the queued plan for Stage 2, the Workshop Manager. It is not a pack. No pass was opened. No lock was built.

What I did. I read the Stage 2 cores on `cursor/stage2-cores-2026-12-09` (`06a75717`), the morning inventory on `cursor/stage2-cores-review-2026-12-09`, the decisions index (same through D161 on `prima/build`), the stage plan, and wf on `cursor/wf-work-session-2026-12-09` (`e801b06f`) against pin `f8ae3863`.

The queue has 6 doors and masters, 16 job and lab pages, and 3 pointer addresses left empty. Eight sub-lead sets cover 29 passes. Each set is 3 to 8 passes and sits on one door. Sets 1 through 6 (22 passes) are the four goals. Sets 7 and 8 wait on a yes. They need `wf build`, which is not on the pin.

Commits on `firesale/stage2-plan-2026-12-10`:

| Commit | What |
|---|---|
| `f8ff914c` | Phase 1. Page list and proposed face 01 lines. |
| `37934317` | Phase 2. Eight sets, links, risks, done-when. |
| `997f6d3c` | Phase 3. Eight draft work orders. |
| `cd2140ea` | Phase 4. Assumptions and wf gaps. |
| `1d8c24b2` | Phase 5. Eleven questions, four parts each. |
| `ada6e1ab` | Phase 6. Same-day sheet, page-count fix, blank-paths note. |
| closing commit | This summary. |

Checks. A read of the files, not a wf run. 8 work orders, 8 sets, 29 passes, each set inside 3–8. 11 questions, each with why, options, and a default. Every work order names `--blank-paths`. No secret marker in the folder. Result: pass. Log: the check was local. wf was not asked to init a page.

Findings. The four goals can start on the pin with `init-page`, `face-write`, `assign-set`, the pass loop, and `wf board`. The cores' band-open screen and sign-in screen are ahead of that pin. `assign-set` still wants a non-empty `--blank-paths` when there are no blanks. One sub-lead name on two doors is ambiguous. The book-board line already says "claimed by" and "lock held by". Lock the door stays later. Hardening ideas are in `SAME-DAY.md`. They are not passes.

Questions for Matthew. Q1 may passes open the day Stage 1 is a go. Q2 desk `90.50.10`. Q3 these page numbers. Q4 create NN99 or not. Q5 where the view code lives. Q6 what the first labs try. Q7 band open, and which wf tree. Q8 leave 0700 where it is. Q9 a local browser page. Q10 what "who is working" means. Q11 seat `role: master` or not. Defaults are in phase 5. They are not rulings.

---


Status: draft plan. Not a pack. Not seated.
Branch: `firesale/stage2-plan-2026-12-10`.
Base: `cursor/stage2-cores-2026-12-09` at `06a75717`.
Author: Prima (Prime).

This file queues the work. It does not open a pass. Packs are issued only by wf.

Stage 2 works toward the Workshop Manager. Matthew, 9 Dec 2026 (t832u), approved four goals. He moved lock the door to a later stage. The later stage is not named.

The four goals:

1. Start the Workshop Manager, so you can see the work without running commands.
2. Show the board: who holds each page, what step it is on, and what is next.
3. Add sign-in, so the Workshop Manager knows who is working.
4. Start connecting wf, so the board and sign-in read what wf records.

Framing first (Matthew, t813u). This plan names hardening ideas. It does not build locks or guards.

Desk `90.50.10` is a proposal (S2-Q2). Every address below uses it until Matthew says otherwise.

**Proposal** on a face 01 line means Prima's suggested MVP. It is not a ruling.

---

## Phase 1 — Pages to build

Two kinds of page:

- **Named.** The 9 Dec cores already point at this address.
- **Added.** The cores left the job range open (RQ8). This plan adds a page so a goal has a home. Matthew has not confirmed the numbers.

Prime inits a door and a master. Those pages take no builder pass. Job pages take passes. The sets are in phase 2.

### 1.1 Plan band N0 (`1000–1099`)

Matthew (Note 6): N0 is the place for the MVP, specs, design, and docs.

| Address | Kind | Goal | Face 01 MVP (proposal) |
|---|---|---|---|
| `90.50.10.1000` | Named door. No builder pass. | Be the door into the plan hundred. | This is the Stage 2 plan register for 1000–1099. It lists master 1001 and doc pages 1002–1006. It names dev band 1400 and lab band 1700. The state word is drafted. Other hundreds in 1000–1999 stay unopened. |
| `90.50.10.1001` | Named master. No builder pass. | Hold the frame for the plan band: goal, why, done-when, lead. | Goal: keep the four goals, the page map, and the open questions on this band. Done when a reader of 1001 can see the four goals, and each goal names its dev page. Lead: Prima. This page is not a job page. |
| `90.50.10.1002` | Added job. | Write the four goals where a builder can read them. | The four goals are the list at the top of this plan. Done when each goal names its page in 1402–1406. |
| `90.50.10.1003` | Added job. | One map of every Stage 2 address in this plan. | List every page in section 1. For each page, name who it needs and who needs it. A link is written both ways. Done when every job page appears once, and each need has a matching needed-by. |
| `90.50.10.1004` | Added job. | Park every question Matthew has not answered. | Hold the four-part questions from this plan. Done when each question has Question, Why it matters, Options, and a suggested default, and none of them is treated as a ruling. |
| `90.50.10.1005` | Added job. | Hold the register template text. | Field list for an NN00 register: band role, band title, lead letters, state drafted, link to that band's NN01. Done when page 1408 can copy these fields and add none of its own. |
| `90.50.10.1006` | Added job. | Hold the master template text. | Field list for an NN01 master: one-line goal, done-when, lead, and the proposal mark `role: master`. Done when page 1408 can copy these fields. This page does not seat a page type. |
| `90.50.10.1099` | Named by the door pair (Note 2). Not in the first build. | Be the continuation pointer for this hundred, if Matthew seats the pair. | Leave this address empty in the first queue. If he seats the pair, face 01 says the page is a pointer, and face 08 lists the next hundred. |

### 1.2 Dev band N4 (`1400–1499`)

Matthew (Note 6): N4 is the dev space we start with. t434 already placed a stage band at 1400. The job numbers inside the band are still open.

| Address | Kind | Goal | Face 01 MVP (proposal) |
|---|---|---|---|
| `90.50.10.1400` | Named door. No builder pass. | Be the door into Stage 2 dev work. | This is the Stage 2 dev register for 1400–1499. It lists master 1401 and job pages 1402–1408. The state word is drafted. Pages past 1408 stay empty. |
| `90.50.10.1401` | Named master. No builder pass. | Frame the four build goals on this band. | Goal: build the first Workshop Manager slice. Done when Matthew can open the local view, see the board, see who is signed in, and see that both match wf. He does not type a command for that look-up. Lead: Prima. |
| `90.50.10.1402` | Added job. Serves goal 1. | A local view Matthew can open. | Start the Workshop Manager. Done when a local page opens on this machine and shows at least one page title from the wf log. No command is required for that look-up. The view does not write the log. |
| `90.50.10.1403` | Added job. Serves goal 2. | The board inside that view. | Show the board. Done when each row shows the page, the step, who claimed it, who holds the lock, and what is next. An empty log and an unreadable log each show a plain line. |
| `90.50.10.1404` | Added job. Serves goal 3. | Sign-in, so the view knows who is working. | Add sign-in. Done when the view shows a local name, marked not secured, and a separate list of who holds an open pass in wf. The name is not a key. The punch clock stays on page 0427's own track. |
| `90.50.10.1405` | Added job. Serves goal 4. | The view reads what wf records. | Connect wf. Done when one board field on the view matches `wf board` for the same page. A mismatch is shown. |
| `90.50.10.1406` | Added job. | One walk through the four goals. | Tie the four goals into one walk. Done when a written walk lets Matthew open the view, see the board, see the name, and see the wf match. The walk records pass or fail for each goal. |
| `90.50.10.1407` | Added job. Waits on a yes. | Band-open prompts inside the Prime session. | Ask the band questions in the Prime session. Done when the prompts cover the band address and the template, and the result line says drafted. No new command name. Do not start until Matthew says band open is in this queue. |
| `90.50.10.1408` | Added job. Waits on the same yes. | Apply the register template and the master template. | Copy 1005 onto the new register and 1006 onto the new master. Done when both pages exist, they link both ways, and the job list is only what 1005 already says. |
| `90.50.10.1499` | Named by the door pair. Not in the first build. | Continuation pointer for the dev hundred, if he seats the pair. | Same rule as 1099. |

### 1.3 Lab band N7 (`1700–1799`)

Matthew (Note 5): Stage 2 labs live at 1700–1799. Labs join work by a written link. They do not pair by matching numbers (t432u; axiom 8).

The cores' first lab themes were a refused `books/` write and a writer list (S2-Q9). Those themes belong with lock the door. This plan does not build them. The lab pages below try the four goals. That swap is a proposal. See the questions.

| Address | Kind | Goal | Face 01 MVP (proposal) |
|---|---|---|---|
| `90.50.10.1700` | Named door. No builder pass. | Be the door into Stage 2 labs. | This is the Stage 2 lab register for 1700–1799. It lists master 1701 and labs 1702–1705. Each lab names the dev page it tries, by a written link. |
| `90.50.10.1701` | Named master. No builder pass. | Frame the trials. | Goal: try to break the Workshop Manager slice. Done when 1403, 1404, 1406, and the band-open pair each have a lab result from a view that did not build that page. |
| `90.50.10.1702` | Added lab. | Try the board. | Trial 1403. Done when a lab note shows one row equal to `wf board` for a fixture page, or names the field that differs. |
| `90.50.10.1703` | Added lab. | Try sign-in. | Trial 1404. Done when a lab note shows the local name, shows the words "not secured", and shows the view did not append to the page log. |
| `90.50.10.1704` | Added lab. | Try the walk. | Trial 1406. Done when another view follows the walk and files pass or fail for each of the four goals. |
| `90.50.10.1705` | Added lab. Waits on the same yes as 1407. | Try band open. | Trial 1407 and 1408. Done when a lab note shows the result line says drafted, both links exist, and no job page was created past the register list. |
| `90.50.10.1799` | Named by the door pair. Not in the first build. | Continuation pointer for the lab hundred, if he seats the pair. | Same rule as 1099. |

### 1.4 Pages this plan does not build

| Item | Why it is not a Stage 2 build page |
|---|---|
| Lock the door | Matthew moved it to a later stage (S2-D12). The core stays a drawing. No kernel page, no machine account, no writer list, no fsync pass. |
| Hundreds 1100, 1200, 1300, 1500, 1600, 1800, 1900 | Note 6: everything else is TBD. The register at 1000 names them as unopened. No pointer page is created. |
| Stage 7 apps (strip, inbox, portal, full workshop) | Those cores sit on 6000–6999. Stage 2 starts the manager. It does not pull Stage 7 forward. |
| Punch-clock server on 0427 | D146 puts the local clock in Stage 1. D150 says Codex-2 owns that design. Stage 2 may point at it. Stage 2 does not build it. |
| Keys, cloud sign-in, per-builder key | D139, D142, D143, D145. Local and unsecured first. Cloud waits. |
| Shared lab move off 0700 | t434 seated Stage 1 labs at 0700–0799. This plan adds 1700 for Stage 2. It does not move 0701. |

### 1.5 Count

| Group | Pages |
|---|---|
| Doors and masters to init (no builder pass) | 6 (1000, 1001, 1400, 1401, 1700, 1701) |
| Job and lab pages in the first queue | 16 (1002–1006, 1402–1408, 1702–1705) |
| Of those, waiting on a yes before they start | 3 (1407, 1408, 1705) |
| Named addresses left empty until he seats the pair | 3 (1099, 1499, 1799) |

Face 01 lines above are proposals. Prime writes the real face 01 with `wf face-write` after Matthew says the passes may open. A sub-lead does not write face 01. On the wf that was read for this plan, face 01 is a Prime write.

---

## Phase 2 — Page sets

Each set is one Cursor sub-lead run. Each run is 3 to 8 passes. A pass is one `05.NN` on one page.

wf today keeps one live page-set on a band door. The same sub-lead name on two doors is not safe: the tool returns the first door it finds. So each run sits on one door only. The next run on that door starts after Prime revokes the previous set.

Prime still inits the door, the master, and the blank job pages. Prime writes faces 01, 04, and the 06 note. Then the sub-lead drafts. Close and signoff stay with Prime (D141). A check is by someone other than the builder (axiom 9). The check is never skipped (D159).

Order:

1. Set 1 on door 1000.
2. Set 2 on door 1400.
3. Set 3 on door 1400, after set 2 is revoked.
4. Set 4 on door 1400, after set 3 is revoked.
5. Set 5 on door 1400, after set 4 is revoked.
6. Set 6 on door 1700. Another view. It can start once sets 3, 4, and 5 are closed. It does not share a sub-lead name with those runs.
7. Set 7 on door 1400, only after Matthew says yes, and after set 5 is closed.
8. Set 8 on door 1700, after set 7 is closed. Another view again.

Sets 2 through 6 are enough for the four goals. Sets 7 and 8 are the band-open frame. They wait.

### Set 1 — Plan band

| | |
|---|---|
| Door | `90.50.10.1000` |
| Passes | 5. One each: `1002.05.01`, `1003.05.01`, `1004.05.01`, `1005.05.01`, `1006.05.01`. |
| Also in the run, not a pass | Prime inits 1000 and 1001 before the sub-lead starts. |
| Depends on | Matthew's go that Stage 2 passes may open. No earlier set. |
| Risks | The park on the design pages may still stand. The desk may change. The template fields on 1005 and 1006 may change if he edits the cores. |
| Links | 1000 and 1001 link both ways. 1001 links both ways to 1002, 1003, and 1004. 1005 and 1006 link both ways. 1005 and 1006 each name 1408. 1000 names 1400 and 1700. |
| Done when | All five passes are closed by Prime after a check. Face 01 matches the proposal, or a written change he asked for. Every link above exists on both pages. |
| Work order | `work-orders/WO-S2-01-plan-band.md` |

### Set 2 — Shell and wf read

| | |
|---|---|
| Door | `90.50.10.1400` |
| Passes | 4. `1402.05.01`, `1402.05.02`, `1405.05.01`, `1405.05.02`. |
| Also in the run, not a pass | Prime inits 1400, 1401, 1402, and 1405 first. |
| Depends on | Set 1 closed, so the four goals have page numbers. |
| Risks | The code folder is not confirmed. The view and `wf board` must read the same log root. Two passes on 1402 must close in order. wf refuses a new draft while the earlier pass is open. |
| Links | 1401 links both ways to 1402 and to 1405. 1402 and 1405 link both ways. 1402 names 1403 for the next set. 1405 names 1702. |
| Done when | A local page opens and shows one page title from the log. One field on that page matches `wf board` for the same page. The view has not appended to the log. |
| Work order | `work-orders/WO-S2-02-shell.md` |

### Set 3 — Board

| | |
|---|---|
| Door | `90.50.10.1400` |
| Passes | 4. `1403.05.01` rows, `1403.05.02` words, `1403.05.03` next step, `1403.05.04` empty log and unreadable log. |
| Depends on | Set 2 closed and its page-set revoked. |
| Risks | Shell files and board files must have a split grant, or this run waits until set 2 has released every file. The book-board line on pin `f8ae3863` already prints "claimed by" and "lock held by". Some help and release lines still say "holder". The view follows the board line. It does not edit those help lines. |
| Links | 1403 links both ways to 1402, to 1405, and to 1702. |
| Done when | The four passes are closed. A reader sees rows, the D152 words, a next line, a plain empty line, and a plain unreadable line. |
| Work order | `work-orders/WO-S2-03-board.md` |

### Set 4 — Sign-in

| | |
|---|---|
| Door | `90.50.10.1400` |
| Passes | 3. `1404.05.01` local name, `1404.05.02` claim list, `1404.05.03` clock left as a pointer. |
| Depends on | Set 3 closed and its page-set revoked. |
| Risks | A sample clock line can be mistaken for a real claim. The punch-clock design belongs to Codex-2 (D150). A pass can drift into keys. This set stops at an unsecured local name (D139, D145). |
| Links | 1404 links both ways to 1402 and to 1703. 1404 names `90.50.10.0427` as a pointer. It does not take 0427 into the grant. |
| Done when | The view shows a local name marked not secured, and a separate list of open claims from the log. No clock server was added. No key was added. |
| Work order | `work-orders/WO-S2-04-sign-in.md` |

### Set 5 — Walk

| | |
|---|---|
| Door | `90.50.10.1400` |
| Passes | 3. `1406.05.01` write the walk, `1406.05.02` make it something a person can follow, `1406.05.03` record pass or fail for each goal. |
| Depends on | Sets 2, 3, and 4 closed. |
| Risks | The walk can hide a failed goal inside a happy path. Pass 3 records each goal on its own line. |
| Links | 1406 links both ways to 1402, 1403, 1404, 1405, and 1704. |
| Done when | A person who is not the builder can follow the walk. Each of the four goals has its own pass or fail line. |
| Work order | `work-orders/WO-S2-05-walk.md` |

### Set 6 — Goal labs

| | |
|---|---|
| Door | `90.50.10.1700` |
| Passes | 3. `1702.05.01`, `1703.05.01`, `1704.05.01`. |
| Also in the run, not a pass | Prime inits 1700 and 1701 before this run, if they are not already init'd. |
| Depends on | Sets 3, 4, and 5 closed. The sub-lead is a different name from the dev-band runs. |
| Risks | A lab that edits the shell is the builder again. The grant is the lab files and a read of the log. The grant does not include the shell source. |
| Links | 1702 links both ways to 1403. 1703 links both ways to 1404. 1704 links both ways to 1406. 1700 lists all three. |
| Done when | Three lab notes are filed. Each note is from a view that did not build the page it tries. |
| Work order | `work-orders/WO-S2-06-goal-labs.md` |

### Set 7 — Band open (waits on a yes)

| | |
|---|---|
| Door | `90.50.10.1400` |
| Passes | 4. `1407.05.01` prompt order, `1407.05.02` the word drafted, `1408.05.01` copy the register template, `1408.05.02` copy the master template. |
| Depends on | Set 1 closed (1005 and 1006 exist). Set 5 closed, so this run is alone on door 1400. Matthew's yes. A wf that has the Prime session `wf build`. The live pin D161 does not have that command. See phase 4. |
| Risks | A new command name would break S2-Q7, and S2-Q7 is only a Prima assumption. Editing `src/` while a shell pass is open would clash. This set stays after set 5. The practice root is not the live book. |
| Links | 1407 and 1408 link both ways. 1408 links both ways to 1005 and to 1006. 1407 names 1705. |
| Done when | On a practice root, the prompts ask for the band, the result line says drafted, and the two new pages match 1005 and 1006. No extra job page appears. |
| Work order | `work-orders/WO-S2-07-band-open.md` |

### Set 8 — Band-open lab (waits on the same yes)

| | |
|---|---|
| Door | `90.50.10.1700` |
| Passes | 3. `1705.05.01` the word drafted, `1705.05.02` both links, `1705.05.03` no extra job page. |
| Depends on | Set 7 closed. A different sub-lead name from set 7. Set 6 revoked if it is still live. |
| Risks | The trial can "help" by creating the missing page. The done-when is a report of what is there. |
| Links | 1705 links both ways to 1407 and to 1408. |
| Done when | The lab note records the three checks. Any miss is a fail line, not a quiet fix. |
| Work order | `work-orders/WO-S2-08-band-open-lab.md` |

### Pass count

| Set | Passes | In the 3–8 band |
|---|---|---|
| 1 Plan band | 5 | yes |
| 2 Shell and wf read | 4 | yes |
| 3 Board | 4 | yes |
| 4 Sign-in | 3 | yes |
| 5 Walk | 3 | yes |
| 6 Goal labs | 3 | yes |
| 7 Band open | 4 | yes |
| 8 Band-open lab | 3 | yes |
| All | 29 | |

Sets 1 through 6 are 22 passes. That is the slice that shows the four goals. Sets 7 and 8 add 7 passes after a yes.

---

## Phase 3 — Work orders

One draft work order per set. Each one says the goals, the MVP, what to do and how, the acceptance tests, and the decisions it uses.

| Set | File |
|---|---|
| 1 Plan band | `work-orders/WO-S2-01-plan-band.md` |
| 2 Shell and wf read | `work-orders/WO-S2-02-shell.md` |
| 3 Board | `work-orders/WO-S2-03-board.md` |
| 4 Sign-in | `work-orders/WO-S2-04-sign-in.md` |
| 5 Walk | `work-orders/WO-S2-05-walk.md` |
| 6 Goal labs | `work-orders/WO-S2-06-goal-labs.md` |
| 7 Band open | `work-orders/WO-S2-07-band-open.md` |
| 8 Band-open lab | `work-orders/WO-S2-08-band-open-lab.md` |

These are not packs. A sub-lead does not issue them. After Matthew says go, Prime writes face 01 and wf issues the passes.

---

## Phase 4 — Assumptions and wf gaps

Two lists. The first is what this plan leans on that Matthew has not confirmed. The second is where the Stage 2 drawings ask for something wf does not do.

wf was read on `cursor/wf-work-session-2026-12-09` at `e801b06f` (10 Dec 2026). The seated pin in D161 is `f8ae3863`. That pin is an ancestor of the work-session tip. The tip adds `wf work` and `wf build`. The pin does not have those two commands.

Newer rows in `docs/design/DECISIONS-INDEX.md` on `prima/build` match this base through D161. Nothing later than D161 was in that index on 10 Dec 2026.

### 4.1 Already ruled — the plan follows these

| Ruling | What it means for this queue |
|---|---|
| S2-D13, t832u | Four goals. Matthew said yes to them. |
| S2-D12 | Lock the door is a later stage. This queue does not build it. |
| S2-D11 | Stage 2 works toward the Workshop Manager. |
| Note 6, S2-D2 | N0 plan, N4 dev, N7 labs. Other hundreds wait. |
| Note 5, S2-D1, S2-D9 | The thousand is 1000–1999. Stage 2 labs are 1700–1799. |
| t434 | Stage 1 labs stay at 0700. A stage dev band sits at 1400. |
| D141 | Prime closes. A sub-lead never closes. |
| D153, D156 | A sub-lead works inside an assigned page set, then comes back once. |
| D139, D143, D145 | Sign-in is local and not secured. Cloud waits. |
| D142 | Keys stay later. |
| D146, D150 | The punch clock is Stage 1, and Codex-2 owns that design. |
| D152 | Board words are "claimed by" and "lock held by". |
| D157, D159, D160 | Non-blocking typos are noted. A check is never skipped. Unclaim is Prime-only. |
| t813u, S2-D10 | Frame first. Locks later. |
| t828u | "Ready" is a pack that is ready for building. |
| D161 | The seated wf pin is `f8ae3863`. |
| D111 | Code lives in the repo. |
| D55 | Links both ways. |

### 4.2 Assumptions Matthew has not confirmed

Each row is a lean. None of these is a ruling. The four-part questions in phase 5 cover the ones that would change the queue.

| Id | Assumption this plan uses | Where it came from |
|---|---|---|
| A-desk | The pages live on desk `90.50.10`. | S2-Q2. Prima assumption, 9 Dec 2026. |
| A-go | The day he gives Stage 1 a go, Stage 2 passes may open. | The design pages still say passes are parked. The night index says that park is framing status. It says not to cite t829u or t830u as a seating ruling. |
| A-numbers | Job pages are 1002–1006, 1402–1408, and 1702–1705. | RQ8 left the N4 range TBD. N0 and N7 job numbers are this plan's add. |
| A-empty99 | 1099, 1499, and 1799 are not created in the first queue. | Note 2 names the pair. No ruling says the first open must create NN99. |
| A-other | Hundreds other than 1000, 1400, and 1700 are not opened. | Note 6 says they are TBD. This plan treats TBD as "do not open". |
| A-draft | A new band's state word is drafted, and the stamp value is draft. | S2-Q5. Prima assumption. |
| A-role | NN01 is page type `workflow` with `role: master`. | S2-Q6. Prima assumption. Copied as a mark, not seated. |
| A-build | Band open is a path inside `wf build`, with no new command name. | S2-Q7. Prima assumption. |
| A-labs | The first Stage 2 labs try the four goals. They do not try a `books/` refuse or a writer list. | S2-Q9 assumed the opposite. Matthew has not picked. This plan swaps them because S2-D12 moved the lock. |
| A-order | The build order is plan band, then shell, then board, then sign-in, then walk, then labs. | S2-A13. The overview order is a design reading order, not a kernel order. |
| A-r13 | R13 stays on the record beside Note 2. This queue does not seat an amendment. | RQ7. Prima assumption. |
| A-kit | The field lists on 1005 and 1006 stand in for the P4 draft templates until a template file is seated. | S2-A8. Prima assumption. |
| A-folder | View code lives in `apps/wm/`. Notes live in `docs/stage2/plan-notes/`. Lab files live in `tests/stage2/`. | This plan. Not in the cores. |
| A-one-door | One sub-lead name is on one door at a time. | This plan, because of a wf gap below. |
| A-local-view | The first view is a local page in a browser. It only reads a log root. | Goals 1 and 4, plus D145. The browser shape is this plan. |
| A-name | Sign-in is a browser name plus the claim list. It is not the `wf work` session prompt. | D139. The split into two blocks is this plan. |
| A-0700 | 0700 stays the Stage 1 lab band. 1700 is added. 0701 is not moved. | t434 plus Note 5. The "added, not moved" reading is this plan. |
| A-demo | The 8 Dec WM demo is a picture of a small view. This queue does not extend branch `gbtest/wm-demo-01`. | The demo is a proposal. t785u asked for a slice. It is not a Stage 2 ruling. |
| A-pin | Sets 1–6 can be built with the commands on pin `f8ae3863`. Sets 7–8 need a tree that has `wf build`. | D161, plus the work-session tip. He has not said Stage 2 may change that tip. |
| A-practice | Band open and the labs run on a practice root. They do not init the live desk. | This plan. |
| A-face | Prime writes the phase 1 face 01 lines unless he changes them first. | The lines are marked proposal. |
| A-seq | Sets 2–5 and set 7 run one after another on door 1400, because one live page-set is revoked before the next. | D153 as built. He has not said the sets must be serial. |

### 4.3 Gaps — Stage 2 drawings vs wf today

"Drawing" means the Stage 2 cores on the base branch. "Tip" means work-session `e801b06f`. "Pin" means `f8ae3863`.

| What the drawing asks | What wf does today |
|---|---|
| Prime opens a band inside `wf build`. The tool drafts NN00 and NN01 from a template. | On the tip, `wf build` packs one page that already exists. It does not ask for a band. It does not apply an NN00 template. On the pin, `wf build` is absent. |
| The sign-in screen says the gate will refuse a `books/` write. | `wf work` on the tip asks for a name and a role for that session only. It does not store a sign-in record. It does not refuse `books/`. The pin has no `wf work`. |
| A band stays `state: draft` and the screen says drafted. | A page can be draft. A pass at pack is counted as "ready" on the board. There is no band-state field. |
| NN01 carries `role: master`. | No field and no check for that role. |
| The register is a template the compute applies. | `wf init-page` takes flags. Face 00 is printed by wf, which matches "the compute fills the stamp". There is no NN00 template under `templates/`. The files there are pack, return, prompt, and agents text. |
| The door is NN00 and NN99. | Nothing creates a continuation page. `assign-set` only checks that the door's page number ends in 00 and is at least 0100. 1000, 1400, and 1700 pass that check. |
| Labs live on face 07. | Face 07 cannot be written. The drawing's own labs are whole pages in 1700, which matches t432u. Face 07 stays unwired. |
| Addresses are real seqaddrs. | The check allows letters, digits, dots, hyphens, and underscores. It does not check axis widths. |
| A sub-lead has one grant and can work the pages in it. | `assign-set` on the door does this on the pin and on the tip. Draft, pack, issue, and publish-pack are allowed inside the set. Close and signoff stay with Prime. |
| The same sub-lead can hold the dev pages and the lab pages. | The lookup returns the first door whose sub-lead name matches. Two doors with one name are ambiguous. This plan refuses that shape. |
| A person sees the board without a command. | `wf board` is text in a terminal. There is no local page in wf. |
| The board shows who, step, and next. | The book-board line on the pin already prints claimed by, lock held by, step, and next. The view still has to be built. The data is already in the log. |
| Sign-in tells the Workshop Manager who is working. | Open claims are in the log. A name typed at `wf work` is not a log entry. There is no list of people who are present but not holding a pass. |
| Names are known, not merely typed. | `--as` is trusted. The wf readme says keys come later. That matches D139 and D142. |
| Only the compute writes `books/`. Writer list outside `books/`. fsync. | Not in wf. Left for the later stage. Named here so the gap is visible. Not scheduled. |
| Face 08 links. | `wf face-write` can write face 08. The writer must be Prime. A sub-lead cannot write the link. The work orders give that step to Prime. |
| Face 01 is the MVP. | `wf face-write` can write face 01. The writer must be Prime. Same split. |
| A page-set can be only pages Prime already init'd, with no blanks. | `wf assign-set` still requires a non-empty `--blank-paths`, even when `--blanks` is omitted. The command refuses an empty path list. |

### 4.4 What this means for day one

Sets 1 through 6 do not need `wf build` or `wf work`. They need `init-page`, `face-write`, `assign-set`, the pass loop, and `wf board`. Those are on the pin.

Set 7 needs `wf build`. That command is on the work-session tip and not on the pin. The set stays behind a yes, and behind a choice of tree.

The drawings' sign-in screen and band-open screen are ahead of the tool. The work orders use the commands that exist, and they say so.

---

## Phase 5 — Questions for Matthew

Four parts each. Nothing in this section is decided. The suggested default is what the queue already does, so a silence leaves the draft as written.

### Q1. May Stage 2 passes open when Stage 1 is a go?

Why it matters. The cores still say builder passes are parked. If they stay parked, this plan waits on the shelf. If the go opens them, Prime can init the doors the same day.

Options. (a) The go opens Stage 2 passes. (b) Stage 2 stays parked until a separate sentence. (c) Only the plan-band pages (set 1) may open. Dev and labs wait.

Suggested default. (b) is the safer reading of the cores. The goal you set for this fire sale was that Stage 2 be ready to start the same day. Default here: (a), and only because you asked for that readiness. Say (b) if the park still stands.

### Q2. Do these pages live on desk `90.50.10`?

Why it matters. Every address in the work orders uses that desk. A different desk changes every line.

Options. (a) Keep `90.50.10`, the desk Stage 1 already uses. (b) A new desk for Stage 2. (c) A new book on shelf 50.

Suggested default. (a). S2-Q2 already assumed it. It is still your call.

### Q3. Are these page numbers the ones to reserve?

Why it matters. The cores left the job range open. This plan fills 1002–1006, 1402–1408, and 1702–1705. A clash with a number you already have in mind would move every work order.

Options. (a) Reserve these numbers. (b) Reserve only the six doors and masters, and pick job numbers on the day. (c) Give a different block.

Suggested default. (a). Doors and masters stay as the cores drew them. The added numbers are the smallest block that gives each goal a page.

### Q4. Does the first band open also create NN99?

Why it matters. Note 2 says the door is NN00 and NN99. wf cannot create a pointer page. Set 7 does not create 1099, 1499, or 1799.

Options. (a) Leave those three empty until a later pass. (b) Prime inits them by hand as pointer pages with face 08 only, in set 1. (c) Band open is not done until NN99 exists, so set 7 waits on a wf change that can make a pointer.

Suggested default. (a). The four goals do not need the continuation page.

### Q5. Where does the Workshop Manager code live?

Why it matters. Sets 2 through 5 need a grant path. The wrong folder either collides with the December demo or starts a second copy.

Options. (a) New folder `apps/wm/` on the Workshop repo. (b) Continue `gbtest/wm-demo-01`. (c) A different repo.

Suggested default. (a). The demo stays a picture. D111 keeps the code in the repo. The view does not write `books/` or `pages/*/log.jsonl`.

### Q6. What do the first Stage 2 labs try?

Why it matters. S2-Q9, a Prima assumption, named a `books/` refuse and a writer list. You later moved lock the door out of Stage 2. This plan's labs try the board, the sign-in, and the walk instead.

Options. (a) Labs try the four goals, as set 6. (b) Keep the S2-Q9 themes on the lab pages, still without building the lock. (c) Open 1700 and 1701 only. Add lab pages when you name the trials.

Suggested default. (a). A lab that only describes a lock does not help the four goals. The lock stays unbuilt either way.

### Q7. Is band open in this queue, and on which wf tree?

Why it matters. Sets 7 and 8 need `wf build`. That command is on `cursor/wf-work-session-2026-12-09` (`e801b06f`). It is not on pin `f8ae3863`. S2-Q7 (no new command name, inside `wf build`) is a Prima assumption.

Options. (a) Queue sets 7 and 8, and change the work-session tree only after you name it. Do not move the pin in this plan. (b) Drop sets 7 and 8. Prime keeps using `init-page` by hand. (c) Move the pin first, then run set 7. That move is a separate ruling, like D161.

Suggested default. (a). Sets 1 through 6 do not wait on it.

### Q8. Does Note 5 move the Stage 1 labs off 0700?

Why it matters. t434 seated labs at 0700–0799. Note 5 puts Stage 2 labs at 1700 and the cores say shared 0700 is dropped for Stage 2 and later. Reading that as "move 0701" would reopen a closed Stage 1 choice.

Options. (a) 0700 stays Stage 1. 1700 is added for Stage 2. (b) Stage 2 labs also use 0700, and 1700 is not opened. (c) Move Stage 1 labs to some later band. That is a new ruling and is not in these work orders.

Suggested default. (a).

### Q9. Is the first view a local browser page?

Why it matters. Goal 1 says you can see the work without running commands. `wf board` already shows the rows in a terminal. A browser page is new code. A terminal alias is smaller and is not "without a command".

Options. (a) A local browser page that reads the log, as sets 2 through 5. (b) Stay with `wf board` until Stage 7. (c) Extend the 8 Dec demo instead of a new folder.

Suggested default. (a), with (c) rejected by Q5's default. Goal 1 is the reason. The page stays local and read-only.

### Q10. What counts as "who is working" in this stage?

Why it matters. D150 gives the punch clock to Codex-2. D139 says sign-in works before it is secured. The log knows who holds a pass. It does not know who is present and idle.

Options. (a) A local name marked not secured, plus a separate list of open claims. No clock states. (b) Wait until 0427's clock is real, and show only that. (c) Treat the `wf work` session name as the sign-in. That command is not on the pin, and the name is not stored.

Suggested default. (a). Set 4 is written that way.

### Q11. Do we seat `role: master` now?

Why it matters. S2-Q6 proposed page type `workflow` and `role: master`. wf has no such field. Set 1 only writes the words on 1006. Seating the type would be a spec change.

Options. (a) Leave the words as a proposal mark on 1006. Do not change wf's page types. (b) Seat the type before any NN01 is init'd. (c) Drop the role mark until a later stage.

Suggested default. (a).

---

## Phase 6 — Same-day sheet (extra)

`SAME-DAY.md` in this folder is the morning checklist.

It traces each of the four goals to a page, a proof, a work order, and a lab. It gives the `init-page` and `assign-set` shape, including the non-empty `--blank-paths` wf requires. It lists hardening ideas and does not turn them into passes.

The page count in phase 1 is 16 job and lab pages. An earlier draft of that count said 14 and missed two. The pass count stays 29.

