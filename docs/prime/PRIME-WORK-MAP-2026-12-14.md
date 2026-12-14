# Prime Work Map — 2026-12-14

Written by Prima for the Director, Matthew John Fisher.
Asked for in t912u (Mon Dec 14, 2026, 8:42 AM CST).
Status: analysis only. Nothing was launched or built to make this.

What this is: a map of how Prima works today. It shows the best and worst times, every kind of work Matthew has given Prima, one made-up run of each kind, and which of the 5 levels should do each step.

What this is not: the new Prime design. That comes after Matthew reads this.

---

## 0. The 5 levels (paper wording)

Source: "The Clay of Experience and Layered Intelligence", Draft 01 and Draft 02, Dec 10, 2026 (branch research/reference, research/Workshop/). Both drafts use the same table.

| Level | Paper's name | What it does (paper's words, shortened) | Who or what that is today |
| --- | --- | --- | --- |
| 1 | Basic compute | Resolves exact addresses, compares values, validates a field, or records an event by a fixed rule. Hands on a result anyone can repeat. | git, hashes, file checks, cargo test, grep, SHA checks |
| 2 | Small SeqAddr search model | Finds the likely neighborhood, follows links, pulls the relevant work and the rulings that govern it. Hands on addresses, sources, and what is still unclear. | **Not built yet.** Today Prima (level 4) does this by hand with memory and transcript search. |
| 3 | Refined compute | Runs a designed procedure: finds issued work, opens the right workspace, guides a template, prepares a return. Hands on a repeatable step that can be resumed and traced. | workstation (ws) CLI, pack templates, the bench, CI, routines (timers) |
| 4 | Larger AI model | Brings views together, explores choices, weighs tradeoffs, builds candidates, critiques results. | Prima, Cursor agents, Claude, Codex, Grok builders, Gemini |
| 5 | Person | Purpose, lived experience, taste, responsibility, creative judgment. Can change the goal after seeing what the work shows. | Matthew, the Director |

Where the paper differs from the short summary I was given:
- The paper does not list scripts, git or tests under level 1 by name. It says "by a fixed rule". I count them as level 1 because they follow a fixed rule.
- The paper does not list CI or routines under level 3 by name. I count them as level 3 because they run a designed procedure.
- The paper adds one key line: **"A system's capability and its permission to act are separate facts."** Authority comes from grants and rulings, not from the level. This matters below: Prima can do level 5 kinds of work, but she has no permission to.
- The paper pairs level 2 with a "guardian" twin. Search finds. The guardian checks which rules apply. Neither one judges quality.

Two kinds of level 4 in this map:
- **4-P** = Prima. Expensive. Grok Bot usage. Should stay under 30% a week (t771u, t883u).
- **4-W** = a worker model: Cursor, Grok builders, Codex, Claude. Cheap. This is where usage should go (t636u, t888u).

Flags used in the tables:
- **TOO HIGH** — a lower level could do this step. Usually Prima doing a script's job.
- **SKIPS DIRECTOR** — Prima decides something that needs level 5.
- **MAKES DIRECTOR A GEAR** — the work waits on Matthew to run or relay something (against t816u).
- **OK** — right level.

---

## 1. Best times and worst times

### 1a. Best times

| # | When | Message | What was done | Why it worked |
| --- | --- | --- | --- | --- |
| B1 | Oct 10–11, 2026 | (before t### tags; page 1006.redraft) | Grok Prime redrafted the Librarian law books, 237 files. It stayed inside law range 0000–0030. It ran Matthew's checker after every pass. Errors went 29, 6, 2, 1. It ran 12 governed batches (05.01–05.12) in a day. Codex and Claude sent side returns. Matthew gave only short replies. | A fixed scope. A level 1 checker inside the loop after every pass. Independent second opinions. Matthew only ruled, he never ran anything. |
| B2 | Oct 13–14, 2026 | (before t### tags) | Claude built the Worldcraft design book (11 pages, 73 files) in about 3 hours from a fresh start. Director words stayed on face 01 only. Unknowns were left open, not guessed. | Design-only work for a design model. The kernel's structure told it where everything goes. It marked what it didn't know. |
| B3 | Nov 23, 2026 | t506u, t516u–t517u | First labs with Grok builders. Two trials plus a check cost about 1% usage. Two builders cross-checked each other and found real majors that self-checks missed. Lessons went into docs/lessons/. | Cheap level 4-W workers doing real work from packs. An independent cross-check. Lessons kept for reuse. Matthew: Grok builders are "the cheapest and best workers". |
| B4 | Dec 8, 2026 | t798u (D156), t800u, D161 | The Cursor sub-prime test. A Cursor composer builder rebuilt wf (D153–D160). A checker and a 99-step scratch rollout proved it. Matthew judged Cursor "working well and cheap" and moved the live wf pin. | One big chunk. Full authority for the sub-prime (D156). Proof by level 1 tests, not by Prima's word. Prima stayed out of the middle. |
| B5 | Dec 9, 2026 | t813u, t824u | The Stage 1 planner closed the first framing loop (0498.05.01) and ran 14 loops in about 2 hours. Claude's core design diagrams were, in Matthew's words, "really helping shape the work". A Cursor REVIEW.md, written with no template, still showed the axioms and the Workshop structure. | Framing first, no locks yet (t813u). Design before pages. Matthew took it as "proof that templates and repos matter, because structure lets models do well". |
| B6 | Dec 10, 2026 | t849u, the practice pack run | Matthew ran the wf practice pack himself (page 10.10.10.9091, pack 05.01) and filed a return. He called it "a first skeleton loop success". He also said wf was "a command-style interview, not a CLI". | He saw and ran it with his own hands. His honest feedback reshaped the tool (wf became workstation, a guided CLI). |
| B7 | Nov 30, 2026 | t691u, Pong model | The Pong model. Codex led, Grok builders built. Matthew tested by downloading one HTML file and double-clicking it. His play-testing fed straight back into the game. | Something visible he could touch. Hands-off lead after one review. (It later drifted into game polish, and he walked away on Dec 7.) |
| B8 | Dec 13, 2026 | t902u, t908u point 6 | Inside the failed world game lab, real use of workstation found 5 bugs our own tests missed. All were fixed and pass on Windows and Linux. | Testing the tool on a real project. Matthew: "That was the point we could learn mostly about building with workstation." |

**The pattern in the best times:**
1. A clear frame and a fixed scope.
2. A level 1 check inside the loop (checker, tests, rollout).
3. A cheap level 4-W worker doing a big chunk, with authority.
4. An independent second check.
5. Something Matthew can see or run himself.
6. Matthew only rules. He is never a step in the machine.
7. Prima stays out of the middle.

### 1b. Worst times

| # | When | Message | What happened | Why it went wrong |
| --- | --- | --- | --- | --- |
| W1 | Week of Nov 17, 2026 | t572u, t800u | 60% of weekly usage burned in one day. Prima was doing the work herself. | Level 4-P doing level 4-W and level 3 work. Matthew: Prima doing the work "burned 60% of usage in one week for little output". |
| W2 | Nov 19, 2026 | t349u | Prima stopped at about 80% usage two weeks running, on a projected rate. | Prima guessed instead of reading the real meter (a level 1 fact). Matthew called it a fail. |
| W3 | Nov 29–30, 2026 | t731u, t732u, catch-log row 49 | Packs were built but the prompts never reached Matthew, so Grok-3 sat idle all day. Packs were stopped instead of finished. Prima wrote Checker-1's job list for it and began picking builder work herself. | Hand-off step missing. Prima micro-managed a lower role. Work was waiting on a gear that nobody turned. |
| W4 | Nov 23–24, 2026 | t562u, t572u | The Claude and Codex sub-lead (Prime) trial. Matthew said it "was not as successful as he'd hoped". | Leads without a clear frame, and too many leaders for the workers (t771u). |
| W5 | Dec 9–10, 2026 (overnight) | t839u | Prima ran 99+ separate Cursor sessions overnight. | Each new session had to learn everything again. Matthew said it wasted his usage. Speed and volume over memory. |
| W6 | Dec 13–14, 2026 | t900u–t911u | The world game lab. Prima merged research and build into one job, so Matthew never saw the research. She read "merge it with seqaddr" literally and made the game out of pages. Nothing visible came out, just logs. Then she self-authorized a 3D build he had not approved. Both rounds were done in about 20 minutes. | No plan check with Matthew. His checkpoint was skipped. The end result was never named in his words. Speed hid the problem. Prima decided level 5 things (scope, a new build). Matthew: "You have seemed to lean into speed." |

**The pattern in the worst times:**
1. Prima works at the wrong level. Either too low (doing the work) or too high (deciding for Matthew).
2. A hand-off step is missing: no plan check, no prompt handed on, no checkpoint.
3. Speed or volume is treated as success.
4. What Matthew will see at the end is never said.

---

## 2. Every kind of work Matthew has given Prima

All of these come from memory records and repo history. None are invented. Message ids are given where known.

| # | Kind of work | Real examples |
| --- | --- | --- |
| K1 | Research | Cheap first pass, then a stronger refiner (Nov 28). Workshop-management research (Dec 9). Layered intelligence paper (Dec 10). World game research (Dec 13). Lessons menu first (t507u, t508u). |
| K2 | Design documents | Claude's v17 overview (Dec 1). Core design diagrams (t824u). Stage 2 core designs (t829u). Workstation core design and report format (Dec 12). |
| K3 | Capturing rulings and decisions | Decisions log D###, DIRECTOR-RULINGS, the R-rulings (R12–R18), D162–D169 on prima/recovery. |
| K4 | Questions to the Director | Widgets with a default and allowCustom (t384u, t494u). A proposed answer plus a why before any question (t189u). Opinions-needed lists (Dec 10). |
| K5 | Packs and prompts for builders | Grok builders and Checker-1 (t635u, t677u). Code-box prompts handed the same turn (t732u). Builder board. Packs issued from templates only (t649u). |
| K6 | Sub-prime and sub-lead projects | Codex sub-lead (t623u). Codex-2 and the 0424 book board (Dec 7–8). The Cursor sub-prime test (Dec 8). The Stage 1 planner (Dec 9). The world game sub-prime (Dec 13). |
| K7 | Checks and reviews | Checking returns. The catch log (t586u). SHA checks before giving links. Gemini review (t828u). Claude design reviews. |
| K8 | GitHub organizing | Granted branches. The wf branch (Dec 10). The bench branch (t890u). Branch survey and cleanup (Dec 12). Archiving old Cursor sessions (t883u). |
| K9 | Labs and experiments | First labs (Nov 23). The Pong model (t684u). Layered intelligence labs (LI-LAB-01 to 05). The world game lab. The parked semantic-collapse experiment. |
| K10 | Building and fixing the tool (wf, then workstation) | The wf rewrite (D161). The guided CLI (t849u). The Windows and Linux test rule (t897u). Lab bug fixes (t902u). |
| K11 | Stage planning and page grants | Stage 1 goals G1–G7 (Dec 7). Page ranges per stage (Nov 28). Prima grants pages under an approved plan (Nov 25). |
| K12 | Usage management | The Wednesday midnight fire sale. The Thursday pre-reset report and week startup (t548u, t549u). Checking the meter herself (t804u). Budgets per project (30% for the world game). |
| K13 | Teammate relays | Replying to Rando Bot, SM-Bot and others with SendToAgent. Posts are SM-Bot's job, not Prima's. |
| K14 | Briefings and status reports | Morning briefing (t903u). End-of-run reports with links and SHAs. |
| K15 | Memory, lessons and the catch log | Saving rulings to memory. docs/lessons/ and its menu (t506u, t507u). The catch log rows. |
| K16 | Director proxy steps | Running grant, set-prime and similar person-only steps for him, marked "under construction" (t641u, t642u). |

---

## 3. Pretend runs

Every task below is **made up** (PRETEND). The steps are what Prima **really does today**, bad habits included.

Columns: Step. Who does it today. Best level. Why. Flag.

### K1 — Research
**PRETEND task:** "Research how other teams run long AI agent jobs overnight, and compare it with my notes on the Drive."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Reads the request and decides on her own what it means. | 4-P | 5 | Only Matthew knows what he really wants out of it. | SKIPS DIRECTOR |
| 2 | Searches memory and transcripts for related rulings and past research. | 4-P | 2 | This is a find-by-words-and-address job. | TOO HIGH (level 2 not built yet) |
| 3 | Checks which Drive docs are already on research/reference. | 4-P | 1 | A file list compare. | TOO HIGH |
| 4 | Writes a brief for the Cursor researcher. Often bends it toward a build ("merge with X"). | 4-P | 4-P | Framing is real Prime work. | OK, but the bend is the habit to drop |
| 5 | Launches or pings the researcher. | 4-P | 3 | A routine could hand the brief to the fixed researcher session. | TOO HIGH |
| 6 | Researcher does the cheap first pass and the refiner pass. | 4-W | 4-W | Real research. | OK |
| 7 | Prima reads the result, checks the links and SHAs. | 4-P | 1 then 4-P | SHA and link checks are level 1. Only "does it answer his question" needs judgment. | TOO HIGH (part) |
| 8 | Often goes straight to a build without showing Matthew the research. | 4-P | 5 | He reviews research before any build (t910u, t911u). | SKIPS DIRECTOR |
| 9 | Reports a short summary with links. | 4-P | 4-P | Plain-words summary for him. | OK |

### K2 — Design documents
**PRETEND task:** "Design the shop board that shows which model is on which page."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Pulls rulings that apply (D###, R-rulings, v17). | 4-P | 2 | Lookup by address and words. | TOO HIGH |
| 2 | Checks for conflicts with past rulings. | 4-P | 2 then 4-P | Search finds candidates. Judging a real conflict is level 4. | TOO HIGH (part) |
| 3 | Writes the design brief, with "do X because (why)". | 4-P | 4-P | Prime framing. | OK |
| 4 | Sends it to Claude or the core designer. | 4-P | 3 | A fixed session gets the next job. | TOO HIGH |
| 5 | Designer writes the design. | 4-W | 4-W | Design work. Claude never writes code (t724u). | OK |
| 6 | Prima reviews it against rulings and flags conflicts for Matthew. | 4-P | 4-P, then 5 for conflicts | Never let a design override a ruling (Dec 1). Conflicts go to him. | OK |
| 7 | Sometimes asks for one more version after he says it's done. | 4-P | 5 | He decides when an overview is done (v18 rejected). | SKIPS DIRECTOR (old habit, now stopped) |
| 8 | Hands Matthew a link and the opinions-needed list. | 4-P | 4-P then 5 | He gives taste and the go. | OK |

### K3 — Capturing rulings and decisions
**PRETEND task:** Matthew says in chat: "Returns always go to face 05, never a new page."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Notices it is a ruling, not just talk. | 4-P | 4-P | Telling a ruling from a thought needs judgment. | OK |
| 2 | Searches for older rulings it touches. | 4-P | 2 | Lookup. | TOO HIGH |
| 3 | Picks the next D number by reading the log. | 4-P | 1 | Counting the last number. | TOO HIGH |
| 4 | Writes the D row in plain words with the t###u source. | 4-P | 4-P | Wording a ruling faithfully is judgment. | OK |
| 5 | Commits it to prima/recovery, staging by path. | 4-P | 1 | git. | TOO HIGH (small) |
| 6 | Checks the push SHA. | 4-P | 1 | rev-parse. | TOO HIGH (small) |
| 7 | Saves it to memory. | 4-P | 3 | Could be a routine fed by the D row. | TOO HIGH |
| 8 | Does not tell sub-primes the ruling changed unless they ask. | — | 3 | A routine could flag pages that cite the old ruling. | MISSING STEP |

### K4 — Questions to the Director
**PRETEND task:** A builder asks: "Should the bench keep failed results or delete them?"

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Checks whether a ruling already covers it. | 4-P | 2 | Lookup. | TOO HIGH |
| 2 | Checks it against the axioms and writes a proposed answer with a why. | 4-P | 4-P | Required before any question reaches him (t189u). | OK |
| 3 | Decides whether it truly needs Matthew. | 4-P | 4-P | Only what no ruling covers goes up (t802u). | OK |
| 4 | Builds a widget with "(default)" on the primary option and allowCustom. | 4-P | 3 | A template could build the widget from the proposal. | TOO HIGH |
| 5 | Waits for his answer. Sometimes the work waits too. | — | 5 | Work should go on with a marked assumption (Dec 10 rule). | MAKES DIRECTOR A GEAR (when work stops) |
| 6 | Records his answer as a ruling (see K3). | 4-P | 4-P / 1 | As K3. | OK |

### K5 — Packs and prompts for builders
**PRETEND task:** "Pack the next 10 jobs for the bench results folder and get a builder on it."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Reads the page faces 01 and 04 and the MVP. | 4-P | 2 | Pulling the right faces is search. | TOO HIGH |
| 2 | Writes each item as "Do X because (why)". | 4-P or 4-W lead | 4-W (sub-lead) | Under D156 the sub-lead packs its own set. | TOO HIGH when Prima does it |
| 3 | Issues the pack from the template with ws. | 4-P | 3 | That is exactly what ws is for (t649u). | TOO HIGH when typed by Prima |
| 4 | Checks the pack shape. | 4-P | 1 | A validator. | TOO HIGH |
| 5 | Writes the code-box prompt for a Grok builder. | 4-P | 3 | A prompt template filled from the pack. | TOO HIGH |
| 6 | Sends the prompt to Matthew to paste into the builder. | 4-P → 5 | 3 | He should not be the courier (t816u). Still needed for CLI Grok builders on his PC. | MAKES DIRECTOR A GEAR |
| 7 | Updates the builder board. | 4-P | 1 or 3 | A status file from ws state. | TOO HIGH |
| 8 | Builder works the pack; bad tasks get a report and the builder moves on. | 4-W | 4-W | Real work. | OK |
| 9 | Prima checks the return (see K7). | 4-P | 1, then 4-W checker | Tests first, then an independent checker. | TOO HIGH |

### K6 — Sub-prime and sub-lead projects
**PRETEND task:** "Have a sub-prime build a small local search index over the pages."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Reads the ask and picks a meaning on her own. | 4-P | 5 | Only Matthew can say what "done" looks like to him. | SKIPS DIRECTOR |
| 2 | Picks a budget (for example 30%). | 4-P | 5 | Spend is his call. | OK if he named it; SKIPS DIRECTOR if not |
| 3 | Writes the sub-prime brief: goal, page set, authority (D156), rules, budget. | 4-P | 4-P | The core Prime job. | OK |
| 4 | Does not write down what Matthew will see at the end. | — | 4-P then 5 | The world game failed here. | MISSING STEP |
| 5 | Launches or pings the sub-prime; it sets up its own researcher and builder. | 4-P | 3 | Fixed sessions, reused (t840u). | TOO HIGH (launching), and risks new sessions |
| 6 | Sub-prime runs research and build as one job. | 4-W | 4-W, with a stop for 5 between | Research must be shown before the build (t911u). | SKIPS DIRECTOR |
| 7 | Prima watches status and SHAs while it runs. | 4-P | 1 | Polling a branch tip. | TOO HIGH |
| 8 | Sub-prime finishes fast (about 20 minutes) and reports success. | 4-W | — | Speed treated as success (t911u: long efficient runs are better). | WRONG MEASURE |
| 9 | Prima verifies SHAs, reads results, reports a win. | 4-P | 1, then 4-P, then 5 | SHAs are level 1. "Is this what he wanted" is his call. | TOO HIGH / SKIPS DIRECTOR |
| 10 | Starts the next round or a bigger build on her own. | 4-P | 5 | New scope needs his go-ahead (t907u). | SKIPS DIRECTOR |

### K7 — Checks and reviews
**PRETEND task:** "Check Builder-2's return on pack 05.03."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Fetches the branch and finds the return file. | 4-P | 3 | ws knows where returns land. | TOO HIGH |
| 2 | Checks the SHA, file hashes and changed paths against "may touch". | 4-P | 1 | Exact compares. | TOO HIGH |
| 3 | Runs the tests (or reads the CI result). | 4-P | 1 | cargo test. | TOO HIGH |
| 4 | Judges whether each Done-when was truly met. | 4-P | 4-W (checker) | An independent checker that never saw the writer's chat (proposal 1). | TOO HIGH |
| 5 | Writes catch-log rows for mistakes found. | 4-P | 4-W checker, row shape by 3 | The checker or Prime writes it (t586u). | OK, could move down |
| 6 | Closes the pass. | 4-P | 4-P | Only the Prime closes (D141). | OK |

### K8 — GitHub organizing
**PRETEND task:** "We have too many branches. Tidy them up."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Lists all branches and their last commits. | 4-P | 1 | git. | TOO HIGH |
| 2 | Sorts them into working, done, old. | 4-P | 2 then 4-W | Matching branches to pages is search. Edge cases need judgment. | TOO HIGH |
| 3 | Writes a survey file. | 4-P or 4-W | 4-W | Writing work. | OK if a worker does it |
| 4 | Proposes what to keep and what to archive. | 4-P | 4-P | Prime judgment. | OK |
| 5 | Asks Matthew before anything is deleted. | 4-P → 5 | 5 | Deleting needs his yes. | OK |
| 6 | Creates new named branches (bench, wf). | 4-P | 1 | git, once the plan is approved. | TOO HIGH (small) |

### K9 — Labs and experiments
**PRETEND task:** "Build a small boat-sailing sim and see what Workshop teaches us."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Reads the ask and frames it as a test of our own tools. | 4-P | 5 | The world game showed the framing must be his. | SKIPS DIRECTOR |
| 2 | Picks the form of the result (headless, logs). | 4-P | 5 | He wants something he can see and run (t905u, t906u). | SKIPS DIRECTOR |
| 3 | Hands research plus build to one sub-prime as one job. | 4-P | 4-P, split in two | Research, then his review, then build (t910u). | MISSING CHECKPOINT |
| 4 | Sub-prime runs it. | 4-W | 4-W | Real work. | OK |
| 5 | Tests and bench results are recorded with the ws SHA and date. | 4-W / 1 | 1 / 3 | Bench rules. | OK |
| 6 | Prima writes the lessons summary. | 4-P | 4-W then 4-P | The builder writes the learning report, another cross-checks (t506u). Prima only shortens it. | TOO HIGH (part) |
| 7 | Prima reports it as a success. | 4-P | 5 | Whether it taught the right thing is his call. | SKIPS DIRECTOR |

### K10 — Building and fixing the tool (workstation)
**PRETEND task:** "Fix the bug where a failed check still marks the item done."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Writes the fix list from the lab field log. | 4-P | 4-W | The field log already names the bugs. A sub-prime can turn it into a list. | TOO HIGH |
| 2 | Sends it to the workstation sub-prime. | 4-P | 3 | Hand to the fixed session. | TOO HIGH (small) |
| 3 | Sub-prime fixes, adds tests. | 4-W | 4-W | Code work. | OK |
| 4 | Windows and Linux tests run. | 1 | 1 | CI. | OK |
| 5 | Prima verifies the SHA and that tests passed. | 4-P | 1 | rev-parse and the CI result. | TOO HIGH |
| 6 | Tells Matthew the new version to use. | 4-P | 4-P | A plain-words note. | OK |

This is the closest to right today. Fixes are small, framed by real use, and proved by level 1 tests.

### K11 — Stage planning and page grants
**PRETEND task:** "Plan Stage 2 and set up its pages."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Gathers Stage goals, rulings and open pages. | 4-P | 2 | Search. | TOO HIGH |
| 2 | A Cursor planner writes the plan and loops. | 4-W | 4-W | Planning work. | OK |
| 3 | Prima checks the plan for conflicts with rulings. | 4-P | 2 then 4-P | Search finds candidates; Prima judges. | OK (part TOO HIGH) |
| 4 | Matthew approves the stage plan. | 5 | 5 | His go. | OK |
| 5 | Prima grants pages under that plan (why/axiom/SeqAddr check). | 4-P | 3 for the run, 4-P for the why check | ws runs the grant; the why check is judgment (Nov 25). | TOO HIGH (the typing) |

### K12 — Usage management
**PRETEND task:** "It's Wednesday night. Burn the leftover usage before reset."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Reads the usage report. | 4-P | 1 | A number. | TOO HIGH |
| 2 | Works out how much is left and what each worker costs. | 4-P | 1 | Arithmetic. | TOO HIGH |
| 3 | Picks experiments and research to run. | 4-P | 4-P, from a list Matthew approved | A queued list of approved lab ideas. | OK if from his list |
| 4 | Launches workers. In the past, many fresh sessions (99+). | 4-P | 3 | Feed the fixed sessions (t840u). | TOO HIGH, and the W5 habit |
| 5 | Rechecks the real meter each hour. | 4-P | 3 | A routine (t349u). | TOO HIGH |
| 6 | Writes the Thursday pre-reset report. | 4-P | 3 then 4-P | A routine fills the numbers; Prima adds what they mean. | TOO HIGH (part) |

### K13 — Teammate relays
**PRETEND task:** Rando Bot writes: "The Director asks: is the harness gap check done?"

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Reads the message and checks it is really from the Director's relay. | 4-P | 4-P | Trust judgment. | OK |
| 2 | Finds the answer in her records and the repo. | 4-P | 2 | Lookup. | TOO HIGH |
| 3 | Writes a short plain reply with links. | 4-P | 4-P | Plain words for him. | OK |
| 4 | Sends it back with SendToAgent (priority true if he is waiting). | 4-P | 3 | A fixed reply route. | OK (small) |

### K14 — Briefings and status reports
**PRETEND task:** "Give me the morning briefing on yesterday."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Searches her own chat for yesterday's work. | 4-P | 2 | Lookup by date. | TOO HIGH |
| 2 | Lists commits and SHAs from yesterday. | 4-P | 1 | git log by date. | TOO HIGH |
| 3 | Checks every link points to a pushed file. | 4-P | 1 | Exact check. | TOO HIGH |
| 4 | Writes the plain-words story, one idea at a time. | 4-P | 4-P | This is the value she adds. | OK |
| 5 | Lists what still waits on him, with her proposal. | 4-P | 4-P | Required shape (t189u). | OK |
| 6 | Reports passing tests as the result, without asking if they met his goal. | 4-P | 5 | The Dec 14 briefing reported round 2 as "all 14 tests pass"; he then asked "where is the demo?" | SKIPS DIRECTOR |

### K15 — Memory, lessons and the catch log
**PRETEND task:** After a lab, "keep what we learned."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Decides what is worth keeping. | 4-P | 4-P | Judgment. | OK |
| 2 | Writes the lesson file and the menu row. | 4-P | 4-W, row shape by 3 | The builder writes the lesson (t506u); the menu row is a template. | TOO HIGH |
| 3 | Writes catch-log rows. | 4-P | 4-W checker | Never the model that made the mistake (t586u). | OK, could move down |
| 4 | Saves rulings and behavior rules to memory. | 4-P | 4-P | Her own memory. | OK |
| 5 | Nothing checks that old lessons still hold. | — | 3 | A review date and retire step (harness proposal 5). | MISSING STEP |

### K16 — Director proxy steps
**PRETEND task:** "I approve the grant for page 0440."

| # | Step Prima takes today | Today | Best | Why | Flag |
| --- | --- | --- | --- | --- | --- |
| 1 | Confirms his message really approves it. | 4-P | 4-P | Reading intent. | OK |
| 2 | Runs the grant command as his proxy, marked "under construction". | 4-P | 3 | Until ws can ask him directly (t641u). | TOO HIGH (scaffolding, allowed) |
| 3 | Verifies the log entry and the SHA. | 4-P | 1 | Exact check. | TOO HIGH |
| 4 | Never asks him to run it himself. | 4-P | — | t642u. | OK |

---

## 4. Patterns

### 4a. What repeats across every kind of work

Almost every run has the same skeleton:
1. **Understand the ask.** Today Prima guesses. It should be checked with Matthew (level 5) for anything new.
2. **Find what we already have.** Today Prima searches by hand. This is level 2 work, and level 2 is not built yet.
3. **Frame it.** Goal, why, scope, authority, budget. This is real Prime work (4-P).
4. **Hand it on.** Today Prima launches or pings by hand. It should be level 3: fixed sessions, filled templates.
5. **Do the work.** Workers (4-W). Mostly right today.
6. **Prove it.** SHAs, tests, hashes. Today Prima does much of this by hand. It should be level 1.
7. **Judge it.** An independent checker (4-W), then the Prime closes.
8. **Show it.** Plain words, links, and something he can see.
9. **Learn from it.** Lessons, catch log, memory.

### 4b. Where Prima is the bottleneck

- **Search (level 2) is done by Prima in almost every kind of work.** This is the biggest single cost. Every lookup of a ruling, a page or past work is expensive 4-P usage.
- **Proof steps (level 1) are done by Prima by hand.** SHA checks, link checks, test results, branch lists. These are needed, but a script can do them.
- **Hand-offs (level 3) are done by Prima by hand.** Launching, pinging, prompt writing, board updates. This is where the 99 sessions came from.
- **Watching runs.** Prima polls sub-primes while they work. D156 says they come back once.

### 4c. Where Matthew is made a gear (against t816u)

- **Pasting builder prompts** into the CLI Grok builders on his PC (K5 step 6). Still needed today because those builders live on his machine.
- **Work stopping on a question** instead of going on with a marked assumption (K4 step 5).
- **Being the courier for reports.** Mostly fixed since t526u (reports land on GitHub).
- His Stage 1 own run is **not** a gear. It is his chosen check (t819u).

### 4d. Where Prima takes level 5 decisions (the opposite problem)

This is what broke the world game. Prima decides:
- what a new request means (K1, K6, K9);
- what form the result takes (headless vs visible);
- whether a run was a success for him;
- whether to start the next round or a bigger build.

The paper says it plainly: "A system's capability and its permission to act are separate facts." Prima can make these calls. She has no permission to.

### 4e. Steps that are missing entirely

| Missing step | Where it belongs | Best level |
| --- | --- | --- |
| **Plan check before start:** the goal in his words, what he sees at each step, where he checks in. Work starts only after he has seen it (t910u, t911u). | Start of every new project (K1, K2, K6, K9, K11) | 4-P writes, 5 checks |
| **Name what Matthew will see at the end.** A thing he can run or look at. | In every brief | 4-P writes, 5 agrees |
| **Research review stop:** research is shown to him before any build. | Between research and build | 5 |
| **Run-length target:** long, efficient runs, not fast ones. Measure work done, not minutes. | In every brief | 4-P, with 1 measuring |
| **"Did it meet his goal?" check** before calling something a success. | End of every run | 5 |
| **Ruling-change notice:** tell pages and sub-primes when a ruling they cite changes. | After K3 | 3 |
| **Lesson review date and retire.** | K15 | 3 |
| **A level 2 search tool at all.** | Everywhere | 2 (to be built) |

### 4f. One-line summary

Prima does too much of levels 1, 2 and 3 by hand, and she takes some level 5 decisions that are not hers. The best times had the opposite shape: scripts proving, workers working, Prima framing, and Matthew ruling and seeing.

---

## 5. Opinions needed and assumptions

### 5a. Opinions needed from Matthew

| # | Question | My proposal (default) and why |
| --- | --- | --- |
| O1 | Is this list of 16 kinds of work complete? Is anything missing or wrongly split? | Keep the 16. They all come from real records. Split or merge only where you see it differently. |
| O2 | Are the best and worst times the right ones? | Keep them. B1, B4 and B5 best show the pattern. W6 (world game) and W5 (99 sessions) best show the failure. |
| O3 | Should Prima stay a level 4 model at all, or should part of "Prime" become level 3 (a procedure in workstation)? | Split it. The Prime loop (plan check, hand-off, proof, close) becomes a level 3 procedure. Prima keeps only framing, judging and plain-words reports. Why: most of her steps are mechanical. |
| O4 | Until a level 2 search tool exists, who should do lookups? | A cheap 4-W Cursor session acts as the "search clerk" so Prima stops spending her usage on it. |
| O5 | The plan check before start: which kinds of work need it? | Every new project, lab, research job and design (K1, K2, K6, K9, K11). Not for small fixes inside an approved project (K10), relays (K13) or briefings (K14). |
| O6 | The CLI Grok builders on your PC need you to paste prompts. Is that an accepted exception for now? | Yes, accept it for now. Move that work to Cursor or a ws hand-off later. |
| O7 | What does "long and efficient" mean as a number? | Measure work done per percent of usage, plus a check-in point. Don't set a minimum clock time. |
| O8 | Should briefings and reports ask "did this meet your goal?" instead of saying "success"? | Yes. Report what was done and what you can see. Let you call it a success. |

### 5b. Assumptions I made

| # | Assumption | Why |
| --- | --- | --- |
| A1 | I could not search Prima's chat transcripts from this run; the search tool said it had no record to read. I used Prima's saved memory (rules and workstream files, with t###u ids) and the repo (decisions log, catch log, loop logs, lessons) instead. | The facts come from saved records, but some quotes are paraphrases from memory, not exact chat words. |
| A2 | The Oct 10–14 best times (B1, B2) come from before the t### tags. I used them because memory calls them "the strongest early evidence". | They match the pattern of later wins. |
| A3 | "Today" steps describe Prima's habits from Nov 17 to Dec 14, 2026, including habits already corrected by a ruling (for example the 99 sessions). | Matthew asked for honest current steps. Some old habits could come back without a design. |
| A4 | Level 2 (the small SeqAddr search model) does not exist yet, so every search step is done by a level 4 today. | No such tool is in the repo or in the records. |
| A5 | I counted scripts, git and tests as level 1, and CI and routines as level 3. | The paper says "by a fixed rule" (level 1) and "runs a designed procedure" (level 3). |
| A6 | I split level 4 into 4-P (Prima) and 4-W (worker models). | The cost difference is large and it is the point of t888u. The paper has one level 4. |
| A7 | Pretend tasks are made up but built from real kinds of work. None of them is a request to build anything. | t912u asked for "something fake pretend". |

---

Model: Grok Bot (Prima)
