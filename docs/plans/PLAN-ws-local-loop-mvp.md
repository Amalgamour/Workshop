# PLAN: ws-local-loop MVP (workstation runs on WHITE01, any project)

Written Dec 15, 2026, CST. For Matthew (Director, level 0). Plan only. Nothing here is started.
Source: read-only survey of the code, not of reports. Build and run done on Linux (Rust 1.85.1).

## Goal
Matthew drops one README to a fresh Prime model. Prime sets up a book, builds the core design, sets up stages and work, and runs workers through the full loop. Matthew then reads the whole record in one place. It works on any project and runs on WHITE01 (Windows).

## MVP end result (what Matthew sees and does)
1. He copies `workstation.exe` and one README into an empty folder on WHITE01. He hands the README to a Prime model.
2. Prime runs `workstation` and is guided through: set up the book, write the core design, plan the stages, add jobs, assign them.
3. A worker model opens its own folder, runs `workstation`, signs in, sees only its job, finishes it, and runs the return.
4. Prime sees the return waiting, checks it, signs off, closes it.
5. Matthew runs `workstation book` and gets one readable file: goals, core designs, stages, every job, every return, and what the workers noticed and asked for. That file is the workbook.
Test project is NOT Workshop. Every step runs without Matthew typing a pass number or a lock by hand.

## Where we are (survey, short)
- The page/pass engine works end to end on Linux. I ran init, face-write, draft, pack, issue, claim, return, check, signoff, close, verify on a non-Workshop repo. It took 27 commands, with a lockout and release around every step.
- The worker walk and session work, and a Windows .exe exists (tag `ws-tui-core-loop-0.2.0`). They are on an unmerged branch.
- Not found: a `ws` command, `job add`, `assign`, `pull`, a bootstrap README, or any "workbook" or shared-pool output.
- Hard-coded to Workshop: page address DD.SS.BB.PPPP; the nine axioms and DESIGN.md compiled into the binary; `.workshop/` paths; branch names `packs` and `returns`.
- 22 of 23 integration test files do not compile on `workstation` (tests still call the old `wf` binary). CI never runs `cargo test`.

## Reused pieces (branch + full SHA)
- Engine, `build` Prime session, `board`, `status`, `verify`, `intake`: `workstation` @ 36b6addb28f0fa17a61454a463ac0ac308fde70d
- Worker session, sign-in, board, walk, Windows exe, PLAY.md: `cursor/ws-tui-core-loop-2026-12-15` tip b52617fc94982f14a53dd7b4b858ee5276ecab48 (release tag target 5b80a886af31b4471d47b37e6c262ca810473469)
- Full-screen task board (new/assign/move/block/close, ratatui): `cursor/ws-tui-step1` @ 7c21f6e772d8f0b635a63f601189f9e7396a64c4 (PR #66). Hold, see risk 3.
- Windows CI that builds and runs the walk: `.github/workflows/workstation-os.yml` on `workstation`. Green at 36b6addb.
- Bench packs: `bench` @ a95cdd18b2b39553dc5c7cdd07eb49f39bf663e7.

## The five steps

### Step 1. Prime sets up a working book with WS
- Exists: `init-page` (needs a person, a grant, a ref). `build` asks Prime for name, role, page. README on `workstation` still says `wf` and branch `workflow`.
- Build: `workstation init` in an empty folder. It makes the book folder, the config, a project name, and the first page. Page addresses come from a plain counter (the DD.SS.BB.PPPP rule stays for Workshop only). A README for a fresh Prime. A `ws` alias for the binary.
- Done when: in an empty folder, one command creates a book that `verify` passes, and the README names no Workshop path.

### Step 2. Prime builds the core design with WS
- Exists: faces 01, 02, 04, 06, 08 via `face-write` (the face is the stored goal text). No guided "write a core design" step.
- Build: a guided Prime step that walks the core-design template (`core-template`) and files the result as a face. It follows the redraft rule: copy forward, note in place, integrate, strike, reread. Instructions only, no new program.
- Done when: Prime ends with a core design stored in the log, its hash pinned in every pack, and a redraft keeps every earlier section.

### Step 3. Prime sets up stages and work sections
- Exists: `draft`, `pack`, `issue`, `set-pack-delegate`, `assign-set`, page sets (band doors, blanks). Packs need repo, start, outcome, may touch, checks, stop if, done-when.
- Build: `stage add` and `job add` as guided prompts that hide lockout and release. `assign <job> <worker>` records who may claim. Today the first claim wins. Packs stop quoting Workshop's axioms and quote the project's own core design.
- Done when: Prime creates 2 stages and 3 jobs, assigns them, and `board` shows each job under the right stage and worker.

### Step 4. Workers complete the loop
- Exists: session `signin`, `claim`, `show job`, `walk`, outbox return, `FF.return`, `stop`/`resume`. Engine `return` needs branch + commit + a return file with the pack hash. These are two return formats.
- Build: one return. The session files the engine return, so the worker never types a branch or commit. A `pull` that fetches the job folder from the Prime's book. A real sign-in name that Prime must have assigned. Remove the Python `check.py` need on WHITE01 (or ship it in the book).
- Done when: a fresh model signs in, sees only its assigned job, finishes it, runs the return, and Prime's board shows it waiting for check, with no hand-typed hash.

### Step 5. The workbook afterward
- Exists: `board`, `status`, `show --full`. Returns already carry `noticed`, `unprompted`, `overflow`, `insight`. No design says what the "shared intelligence pool" file holds. `WORK-BOOK-SPEC.md` (Nov 16 draft, not ruled) is about giving out work, not the record.
- Build: `workstation book`. It reads only the logs and writes one file (the log stays the truth). It lists goals, core designs, stages, jobs, returns, checks, signoffs, and a pool section of every noticed / unprompted / overflow / insight line, tagged by level and worker. The pool format needs Matthew's word first (question box).
- Done when: the file is rebuilt from the logs alone, matches the logs on a re-run, and Matthew reads the whole project from it without opening a page.

## Core designs it must cite (docs/design/cores/ on prima/recovery @ ebdcb1b22ca3f88ca7b117b4cfb3e0ab37dbe1f7)
- Workstation: `workstation/Workstation Core Design.html`. OPEN: the `workstation` branch holds v2.3 (md5 67fc4742, commit 28f7ec4aec08c4d02e41ac527a98adea459aa3b6). Recovery holds v3.0 dated Dec 10 (md5 2a717615, commit ad206772563a8621d7ebf7e06a9535058445d3de). INDEX says A is recovery, "Public on workstation: No". Director ruling needed first.
- Prime: `prime/Prime Core Design.html` v1.3 (under review), commit 63a3bc7d84a5f9b6252266a60047ff2e4f011c7a
- Pack: `pack/Pack Design.html`, commit 63a3bc7d84a5f9b6252266a60047ff2e4f011c7a
- Redraft: `redraft/Redraft Core Design - Draft 03.html` (for step 2), commit 63a3bc7d84a5f9b6252266a60047ff2e4f011c7a
- Core template: `core-template/core-template.html`, commit 63a3bc7d84a5f9b6252266a60047ff2e4f011c7a
- Layered intelligence: `layered-intelligence/Layered Intelligence Core Design.html` (levels, pool), commit b4d7a09e7becf39c2cd57e64d4353f61485b80e2
- Workshop: `workshop/Workshop Core Design.html`, commit 3ee30b6e2f255ceb8ef47ca9b39613d1e571da96
- Every worker brief names these with paths and commits and checks its work against them before reporting.

## Use test
On a fresh machine or session: give only the README and `workstation.exe` (CI artifact, windows-latest). Sample project: a small non-Workshop repo, such as a word-count tool. A fresh Prime model runs steps 1 to 5 alone. A second fresh model plays the worker. Pass if Matthew can read the finished workbook and nothing mentions Workshop paths, and a run on WHITE01 matches the Linux run. Record what each model felt helped and what did not, plus overflow.

## Out of scope for the MVP
- Full-screen ratatui board (step1 PR #66) and level-based dispatch to scripts or LM Studio.
- Locks and hardening beyond what the engine already has (t813u). Real authentication of names.
- Many projects in one book. Auto-push and auto-merge. macOS.
- Publishing designs to `workstation`. Matthew's review comes first.

## Rough size
Small: README and `ws` alias, fix tests and add them to CI, merge the core-loop branch (it is 12 ahead, 2 behind, so it needs a merge), `init`.
Medium: hide the lockout dance, `job add`, `assign`, one return, `pull`, project-owned axioms in packs, `workstation book`.
Medium to large: guided core-design step (mostly instructions), the pool format (needs a ruling).
Total: about 6 to 8 builder passes plus one checker pass each, then the use test. Sized in passes, not hours. No time pressure.

## Is this needed? What could go wrong
- Needed: Matthew asked for this exact loop. Steps 1, 2, 3 and 5 have no command today. Step 4 works only on a demo pack and a second return format.
- Not needed (the other case): the engine already runs end to end. A README plus the existing 27 commands would "work".
- Decision: needed, but small. Do not rewrite the engine. Add a thin guided layer over it and one `book` reader.
- Risk 1: two Workstation designs (v2.3 and v3.0). Settle first or the build follows the wrong one.
- Risk 2: "tool" means a model instruction (t965u). The guided core-design step must be instructions, not a new program. If a step turns into a standalone program, stop and ask.
- Risk 3: the full-screen board (step1) and the plain-text session (core-loop) are two answers to "guided TUI". Matthew picks one. Plan assumes plain text, because a model can drive it.
- Risk 4: removing Workshop law from the binary could break the Workshop's own pages. Keep Workshop mode as a switch.
- Risk 5: Windows. The engine's page flow is not run in CI on Windows, only the walk. The use test on WHITE01 covers it.
- Stop rule: stop after the use test. If it passes and Matthew has read the workbook, no further rounds without his word.
