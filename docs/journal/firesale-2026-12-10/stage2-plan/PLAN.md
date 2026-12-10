# Stage 2 queued plan (10 Dec 2026)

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
| Job and lab pages in the first queue | 14 |
| Of those, waiting on a yes before they start | 3 (1407, 1408, 1705) |
| Named addresses left empty until he seats the pair | 3 (1099, 1499, 1799) |

Face 01 lines above are proposals. Prime writes the real face 01 with `wf face-write` after Matthew says the passes may open. A sub-lead does not write face 01. On the wf that was read for this plan, face 01 is a Prime write.
