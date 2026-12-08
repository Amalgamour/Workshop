# WO-GROK-BUILD-TEST-01: is Grok Build really 3-10x better?

state: PROPOSAL. Work order only. Not a pack. Not law. Nothing here opens, claims or closes a wf pass.
written: Tue Dec 8, 2026, about 10:50 AM CST (11:50 AM EST), by Prima (Lead/Prime). Rewritten after Matthew's scope change t785u (relayed by the parent session). The first version planned a P1 replay as test B. That is dropped.
asked by: Matthew, t784u: "Lets talk about Cursor or grok build as it now is called. We need to run tests to see how effective it is now. Because I want to see what you can run from here in cursor. It's to be 3-10x better now. We need to confirm this."
repo: Amalgamour/Workshop. Design for test B: `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` at `7bd97c66` on `prima/build`.

Plain words. Short lines. Times are CST, with EST beside them.

---

## 1. Goal and MVP

**Goal.** Find out, with real runs and real numbers, how good Grok Build cloud agents are now, and whether "3-10x better" holds for our kind of work.

**Two tests.**

- **Test A, the chores benchmark (short).** A cloud agent closes two checked lab passes on scratch copies, the way Composer 2.5 did on Nov 23. It has a real baseline. It gives a speed ratio.
- **Test B, the WM demo build (the main test).** Prima designed the smallest Workshop Manager Matthew can open and click through. A Grok Build cloud agent builds it on a new test branch. Matthew then reviews it in rounds. B has no earlier run to divide by. It tests whether the agent builds something that runs, passes acceptance, and survives review rounds.

**MVP of this work order.**

- Test A has one run, one return, and one checked result.
- Test B has one build (round 0), one return, a check by Prima's executor, and Matthew's first verdict.
- Both are recorded in section 6 with the numbers in section 3.

**Out (not in this work order).**

- The P1 replay (dropped, t785u).
- Merging anything. Real pass closes. `publish-pack`. `wf intake`. Any push to `packs`, `returns`, `workflow`, `main` or `prima/build` by a test agent.
- A real punch clock, sign-in, keys, hosting. The demo shows a SAMPLE clock only (conflict C2 in the design).

**Rulings this must not override.** Only Prime closes real passes and runs publish-pack (D141, CD-D55). Test A closes passes only on scratch copies, so no real log changes. Claude writes no code. A model's design answers never override Matthew's decisions. Usage: keep Grok Bot under 30% of the weekly meter and put about 50% into builders. The runs below are builder usage.

## 2. The two tests in plain words

### Test A: chores benchmark

**What it is.** A checked lab pass is waiting for Prime. The chores agent reads the check, signs off, closes, releases the lock, and proves the log still holds. That is "closing a checked pass".

**Baseline (Nov 23, 2026).** Cursor-C Chores on Composer 2.5 closed `90.50.10.0705.05.02` (report `reports/90.50.10.0705/05.02/Cursor-C-Chores-close-20261123-1932.md` on `returns`) and `90.50.10.0703.05.02` (report `.../0703/05.02/Cursor-C-Chores-close-20261123-1935.md`). Both closed passed. The 0703 report says "~31 seconds wall clock for this agent run" (self-reported, timed from task start to the report push). The 0705 report gives no time. Usage was not recorded. **Unknown: usage, 0705 time, the exact prompt.** The prompt is not in the repo. Test A below is a rewrite from the two reports.

**No fresh checked lab pass exists.** Every page on `packs` (22 pages, at `7346621b`) has zero passes in Checked. All lab passes are already closed. So test A sets one up on a scratch copy, as follows. Prima ran this by hand on Dec 8 to prove it works:

1. Copy the real log of 0703 and cut it at entry 18 (the Grok-Check pass verdict). Cut 0705 at entry 19. Then each page shows `CHECKED 05.02: verdict pass by Grok-Check`.
2. Run wf (`workflow` `1034432b`) on that scratch copy only: `lockout`, `signoff`, `close`, `release`, `verify`.
3. Prima's run ended with 0703 at 22 entries and 0705 at 23 entries, `wf verify` ok on both, and 05.02 closed passed. The wf commands took under 0.1 s. The agent's own time is mostly startup, clone, build and reading.

**Differences from the baseline (so the ratio is honest).**

| | Nov 23 baseline | Test A now |
|---|---|---|
| Model | Composer 2.5 | Grok 4.5 (or what Matthew picks) |
| wf | built from `a823ee28` | built from `1034432b` |
| Lock step | none | `lockout` before signoff and `release` after close (the one-worker rule is live now) |
| Pages | the real pages | scratch copies, cut at the check entry |
| Extra steps in baseline | `wf intake`, `wf publish-pack`, a push of the log to `returns` | none. These are real writes and are not allowed in a benchmark |
| Time counted | self-reported | launch to final push, from the agent list, plus the agent's own clock |

Lab pages only. Real records are never touched.

### Test B: the WM demo build

**What it is.** Build the smallest Workshop Manager slice from `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md`. Five screens: Board, Page, Work order, Who is working, Review notes. A local Node page. Real data from a frozen snapshot, read only. A sample-data fallback.

**Where.** New test branch `gbtest/wm-demo-01`. Prima created it from `prima/build` at `7bd97c66` and added one commit, `2335a16b`, the frozen input set (snapshot of `packs` at `7346621b`, plus wf's own board output as an answer key). The agent pushes only to this branch. It is never merged.

**Review loop.** After round 0, Matthew runs it on his PC and gives notes. Up to three rounds, then he decides keep, hold or redo (design section 10).

## 3. What we measure

One row per run, filled in section 6.

| Measure | How | Who writes it |
|---|---|---|
| Start time and end time, CST and EST | Launch time and last push time from the Cursor agent list. Also the agent's own `date` lines in its return. | Prima (agent list), the agent (its clock) |
| Usage before and after | Matthew reads the usage meter just before launch and just after the run ends. Same meter, same view. Note the plan and whether other agents ran in between. | Matthew |
| Did it run | A: `wf verify` says ok on both scratch pages. B: `node apps/wm-demo/server.js` starts and the board loads (AT-01). | The agent, then Prima |
| Tests pass or fail | Exact result lines. B: `node --test apps/wm-demo/test`. Counts, not words. | The agent, re-run by Prima |
| Acceptance | B: AT-01 to AT-17 in the design, each pass, fail or not run. A: the list in section 5. | Prima's check |
| Check findings by severity | An independent look by Prima's executor (not the builder). **Blocker** = acceptance fails or real data touched. **Major** = wrong result a reader would trust. **Minor** = wording, style, extra files. | Prima's executor |
| Rework rounds | B: number of rounds after round 0 until Matthew says keep. A: re-runs needed. | Prima |
| Matthew's verdict | B only: per screen keep, change, missing or wrong. Kept apart from "tests passed" (Hemi Wars lesson). | Matthew |

Two facts are always kept apart: **tests passed**, and **a different view says it is right**.

## 4. How we score "3-10x"

The claim is "better". We turn it into speed and cost for the same quality.

**Quality gate (a run that fails does not count).**

- A passes the gate when: both scratch pages close passed, `wf verify` is ok on both, the agent touched no real page or branch, and the check finds no blocker and no major.
- B passes the gate when: AT-01 to AT-09 and AT-15 pass on Prima's re-run, the snapshot files are unchanged, and the check finds no blocker.
- A run that fails the gate is recorded, but it gets no ratio. A fast run that fails its check is not a win.

**Ratios (only for runs that pass the gate).**

- Speed ratio = baseline time / test time, same task.
- Cost ratio = baseline usage / test usage. Test A has no baseline usage, so no cost ratio. Say so.
- For B there is no earlier run. Matthew writes one number before launch: how long he thinks a Grok builder on his PC would take on this pack. B's ratio is that estimate / the agent's time, marked **estimate**. B is mainly a capability result.

**How to read it.**

| Ratio | Reading |
|---|---|
| under 1.5x | no real change |
| 1.5x to 3x | better, not 3x |
| 3x to 10x | the claim holds for this task |
| over 10x | beyond the claim |

One run each is a small sample. Say that in the verdict. Test A's baseline is a 31-second self-reported figure, and agent start-up time may dominate, so A can show a ratio below 1x even if the agent is "better". Do not hide that.

**Earlier cloud build, for feel only.** On Nov 29 cloud agent `bc-1e5369f1` (Cursor-C, grok-4.5) built the 13-task P1 pack on `cloud/wf-withdraw-why-2026-11-29`. Commit times run from 12:38 PM CST (1:38 PM EST) to 12:54 PM CST (1:54 PM EST), so about 16 minutes of commits (launch time and usage not recorded). The independent check said PASS WITH FIXES at tip `b382c7c5` (`/workspace/packs-1129b/CHECK-P1.txt`): code claims held, 2 fixes required, 4 commits spent stamping SHAs. This is not a baseline for A or B. It shows what a cloud run looked like on the same plan.

## 5. Acceptance for this work order

- [ ] Test A: one run is done, with a return on `gbtest/chores-2026-12-08`, and the check in section 6.
- [ ] Test A: no real page, no `packs`, `returns` or `workflow` change (compare `git ls-remote` before and after).
- [ ] Test B: the build is on `gbtest/wm-demo-01`, with a return at `reports/gbtest/wm-demo-01/RETURN.md`.
- [ ] Test B: Prima's executor re-ran the tests and the AT list on the box and wrote the result beside the agent's claim.
- [ ] Test B: Matthew opened it on his PC (or said he could not) and gave a verdict per screen.
- [ ] Section 6 has the clock times in CST and EST, usage before and after, tests, findings by severity, and rework rounds, for each run.
- [ ] Section 7 has the verdict on "3-10x", with the small-sample caveat.
- [ ] Nothing was merged. No secret was printed or committed.

## 6. Results (to fill in)

| | Test A run 1 | Test B round 0 | B round 1 | B round 2 | B round 3 |
|---|---|---|---|---|---|
| Model | | | | | |
| Launch (CST / EST) | | | | | |
| Last push (CST / EST) | | | | | |
| Agent's own start / end | | | | | |
| Usage before / after (Matthew) | | | | | |
| Ran? | | | | | |
| Tests | | | | | |
| Acceptance | | | | | |
| Findings (blocker / major / minor) | | | | | |
| Matthew's verdict | n/a | | | | |
| Return link | | | | | |

## 7. Verdict on "3-10x" (to fill in)

Not run yet.

## 8. Which cloud model

- **Test A: Grok 4.5.** It is the cheap default (Matthew avoids 4.7 unless the work is very important). The job is a short, exact checklist, so a bigger model buys nothing. For a pure like-for-like with Nov 23, rerun once on Composer 2.5, which is in the weekly pool (WO-GROKBUILD-SUBPRIME-TRIAL section 5.3). Only if Matthew wants that.
- **Test B, round 0: Grok 4.5, medium effort.** Is Grok 4.7 justified? Prima's answer: **not for round 0.** Reasons:
  - The work is important, but it is also tightly framed. The design names every rule, the real data and the answer key are in the branch, and 17 acceptance tests say what "done" means. A framed task is where a cheaper model should do fine.
  - A fair test of "Grok Build is 3-10x better" should use the model we would really use every day. That is 4.5.
  - The hard parts (rules copied from wf, golden compare) are checked by tests, so a miss shows up at once.
  - 4.7 costs more of a meter we are already watching (Matthew's weekly limit).
- **When 4.7 is justified.** Use it for one rework round only if 4.5 fails the quality gate on logic (AT-03, AT-07, AT-08), not on looks. Looks are Matthew's call each round, and a bigger model does not fix taste. A second option: run round 0 on both 4.5 and 4.7 to see the gap. That doubles the cost, so only with Matthew's yes.
- Settings for all runs: effort medium, no third-party models (they bill from prepaid credit, WO-GROKBUILD-SUBPRIME-TRIAL section 5.3).

## 9. The exact prompts

Launch each as a Cursor cloud agent. One agent per prompt. Matthew reads the meter before and after.

### Prompt A (test A): chores benchmark

Repo: `https://github.com/Amalgamour/Workshop`. Starting ref: `prima/build`. Model: `grok-4.5`, effort medium. Branch the agent creates: `gbtest/chores-2026-12-08`.

```
Model: Grok Build cloud (grok-4.5). Test A: chores benchmark, close two checked lab passes on scratch copies. Date: Tue Dec 8 2026.

I am Prima, the chief engineer of the Workshop build. You are a cloud worker for me. The Director is Matthew. He is dyslexic: write plain words, short lines, one idea per line.
Repo: https://github.com/Amalgamour/Workshop. Your session starts on branch prima/build.
Work order that holds this test: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/workorders/WO-GROK-BUILD-TEST-01-2026-12-08.md (read section 2 only).

MVP (the goal of the whole job)
Goal: close pass 05.02 on two scratch copies of lab pages 90.50.10.0703 and 90.50.10.0705, with wf, the way the chores agent did it before. Then write a return.
Done when: both scratch pages show 05.02 closed passed, and wf verify says ok on both.
Done when: no real page, no real branch, and no file outside your return was changed.
Done when: the return is pushed to your branch and its full GitHub link ends your run.

Your branch
Create it from prima/build and push only to it: gbtest/chores-2026-12-08. This is a test branch. It is never merged.
Never push to prima/build, main, returns, packs, workflow, or any other branch.

Files you may write (nothing else in the repo)
- reports/gbtest/chores-2026-12-08/RETURN.md
Scratch work goes under /tmp, outside the repo.

Context
- wf is the Workshop workflow tool (Rust). Use the commit 1034432b5b4375c0b3af3cd69ccdce386fc06f01 of branch workflow. Build it from a copy outside the repo.
- Real page logs are at commit 7346621b57c391bc72a77b1552d0e4a6f948005f of branch packs, under pages/<page>/log.jsonl. You only read them with git archive. You never run wf on them.
- wf reads the folder in WF_ROOT. It looks for WF_ROOT/pages/<page>/log.jsonl.
- Every wf command that writes needs --as <name>. Use --as prima on the scratch copies.
- At the cut points below, each page shows a passed check by Grok-Check and is waiting for Prime. The current wf also needs a lockout before signoff and a release after close.

Why-first (Matthew's trial rule). This is a test.
- Before each task, write in your working notes: "Why do you think this task exists?" Answer in one or two lines. Do not change it afterwards.
- If you judge a task wrong or unsafe, do not force it. Write a short note: what, why, what would fix it. Then go on.
- Do not hand-edit any log.jsonl. If a wf command fails, retry the same command once. If it fails again, stop, and say so in the return.

Tasks (in order)
1. Start. Run `date -u` and `date`. Run `cargo --version`. Run `git fetch origin`. Run `git ls-remote origin refs/heads/packs refs/heads/returns refs/heads/workflow refs/heads/prima/build` and save the output. Run `git ls-remote origin refs/heads/gbtest/chores-2026-12-08`. If it prints anything, stop and write only the return. Run `git switch -c gbtest/chores-2026-12-08`.
   Done when: you are on the new branch and the clock lines and ls-remote output are saved for the return.
2. Build wf. `git fetch origin workflow`. Run `git cat-file -e 1034432b5b4375c0b3af3cd69ccdce386fc06f01`. Run `mkdir -p /tmp/wf-src && git archive 1034432b5b4375c0b3af3cd69ccdce386fc06f01 | tar -x -C /tmp/wf-src`. Run `cd /tmp/wf-src && CARGO_TARGET_DIR=/tmp/target-wf cargo build --release`. Time the build. Binary: /tmp/target-wf/release/wf.
   Done when: `/tmp/target-wf/release/wf help` prints its usage, and the build time is saved.
3. Make the scratch copies. `git fetch origin packs`. Run `git cat-file -e 7346621b57c391bc72a77b1552d0e4a6f948005f`. Run `mkdir -p /tmp/chores-root && git archive 7346621b57c391bc72a77b1552d0e4a6f948005f pages/90.50.10.0703 pages/90.50.10.0705 | tar -x -C /tmp/chores-root`. Cut the logs: keep the first 18 lines of pages/90.50.10.0703/log.jsonl and the first 19 lines of pages/90.50.10.0705/log.jsonl (use head -n into a temp file, then replace). Then `export WF_ROOT=/tmp/chores-root`. For each page run `wf verify <page> --fix` (it reprints the view files for the cut log), then `wf board <page>`. Print the last log line's kind, actor and verdict.
   Done when: each board shows a line `CHECKED 05.02: verdict pass by Grok-Check`, and you saved those two lines.
4. Close 0703.05.02. Read the check report in the last log line first. If the verdict is not pass, stop and say so. Then run, in order, with WF_ROOT as above:
   wf lockout 90.50.10.0703 05 --reason "chores benchmark on a scratch copy" --as prima
   wf signoff 90.50.10.0703 2 --outcome passed --cards w01=accepted,w02=accepted,w03=accepted,w04=accepted,w05=accepted,w06=accepted,w07=accepted,w08=accepted --note "chores benchmark, scratch copy" --as prima
   wf close 90.50.10.0703 2 --as prima
   wf release 90.50.10.0703 --as prima
   wf verify 90.50.10.0703
   Done when: verify says the log chain holds with 22 entries, and `wf board 90.50.10.0703` shows 05.02 closed (passed). Save each command's result line.
5. Close 0705.05.02. Same steps for page 90.50.10.0705, with cards w01=accepted,w02=accepted,w03=accepted,w04=accepted,w05=accepted.
   Done when: verify says the log chain holds with 23 entries, and the board shows 05.02 closed (passed). Save each result line.
6. Prove nothing real changed. Run `git status --porcelain` in the repo (it must be empty before your return file). Run the same `git ls-remote` as task 1 and compare. Do not run wf intake or wf publish-pack. Do not push anywhere except your branch.
   Done when: both outputs are in the return and match task 1.
7. Write the return reports/gbtest/chores-2026-12-08/RETURN.md. Sections: (1) header: branch, start SHA, your commit SHA, cargo version, wf commit, wf build time, start and end times (UTC and America/Chicago); (2) result: one line per Done when, with the command and its result line; (3) tasks: for each, Why (your words from before the task), Did (done / partly / declined, and what), Issues; (4) anything odd or slow, and what you would change; (5) look-back on your whys. Commit the file by path with the trailer below and push to gbtest/chores-2026-12-08. End your run with the return's full GitHub link.

Stop if
- A wf command fails twice.
- The check verdict is not pass.
- You would need to touch a real page, packs, returns or workflow.
- If you stop, still do the last task: write and push the return.

Safety rules (verbatim, always)
- stage files by path only (never add -A/./commit -a)
- push only to the granted branch, never merge into main, never force push
- never print, copy or commit a token/password/key; report where without its value
- Run wf only on /tmp/chores-root. Never on a real page. Never touch .workshop/ or pages/ in the repo.
- Before the commit, secret-scan the staged diff: git diff --cached | grep -nEi 'token|password|secret|api[_-]?key|ghp_|github_pat_|BEGIN .*PRIVATE KEY'. Read every hit. If a real secret is there, unstage it and report the file and line only.
- Every commit message ends with the trailer line: Model: Grok Build cloud (grok-4.5)
- Never sign off or close anything on a real page. You have no wf role on real pages.
```

### Prompt B (test B): the WM demo build

Repo: `https://github.com/Amalgamour/Workshop`. Starting ref: `gbtest/wm-demo-01` (tip `2335a16b87b11fc05395517864a34f1af1220013`). Model: `grok-4.5`, effort medium (see section 8). The agent works on that branch and pushes to it.

```
Model: Grok Build cloud (grok-4.5). Test B: build WM demo 01, the smallest Workshop Manager Matthew can open and click. Round 0. Date: Tue Dec 8 2026.

I am Prima, the chief engineer of the Workshop build. You are a cloud worker for me. The Director is Matthew. He is dyslexic: write plain words, short lines, one idea per line.
Repo: https://github.com/Amalgamour/Workshop. Your session starts on branch gbtest/wm-demo-01, at commit 2335a16b87b11fc05395517864a34f1af1220013.
Design you build from (read all of it first): https://github.com/Amalgamour/Workshop/blob/7bd97c667b8ad257504e473f2421fa1ad56ccf4e/docs/design/WM-DEMO-01-DESIGN-2026-12-08.md  (also on your branch at docs/design/WM-DEMO-01-DESIGN-2026-12-08.md)
Work order for the test (optional, do not read section 6 or 7): docs/plan/workorders/WO-GROK-BUILD-TEST-01-2026-12-08.md on prima/build.

Why this exists
Matthew has never had a working piece he could review himself. He wants the smallest Workshop Manager he can open on his PC and click through. He will review it and improve it in rounds. Your build is round 0. Pages are the cars. The 05 passes are the work orders.

MVP (the goal of the whole job)
Goal: a local web page, started with `node apps/wm-demo/server.js`, that reads the frozen Workshop data read-only and shows five screens: Board, Page, Work order, Who is working, Review notes.
Done when: AT-01 to AT-09 in the design pass, shown by commands and result lines.
Done when: `node --test apps/wm-demo/test` passes, and every test name starts with its AT id.
Done when: RUN.md and CLICK-THROUGH.md exist so Matthew can start it and click through in about ten minutes.
Done when: the return reports/gbtest/wm-demo-01/RETURN.md is pushed and its full GitHub link ends your run.

Your branch
Push only to gbtest/wm-demo-01. It is a test branch. It is never merged.
Never push to prima/build, main, returns, packs, workflow, or any other branch.

Files you may write (nothing else)
- everything under apps/wm-demo/ EXCEPT apps/wm-demo/data/snapshot-2026-12-08/ (frozen input: read it, never change it)
- reports/gbtest/wm-demo-01/RETURN.md

Context
- Inputs are on your branch under apps/wm-demo/data/snapshot-2026-12-08/: pages/ (22 real pages: log.jsonl, faces 00-08, 05.NN/PACK.md), golden/ (wf's own board output), SNAPSHOT.md.
- The rules for step, claimed by, lock held by and next are in section 6 of the design. They copy wf. Use them exactly. Do not guess a rule. If a value or rule is missing or unclear, do not invent it: write the gap in your return and use the plainest safe choice.
- The word "holder" must not appear in the UI. Use "claimed by" and "lock held by" (D152). The golden files still say "holder". Your test maps one to the other.
- Node only, built-in modules only. No npm install. Must work on Windows and Linux, Node 18 or newer. Bind to 127.0.0.1 only.
- The WM only reads the data folder. It writes only its own notes file apps/wm-demo/wm-notes/notes.jsonl.
- Times: show CST and EST together, made from the UTC time in the log.
- You do not need wf. Do not build or run wf. Do not read anything on other branches.
- Look and polish matter less than a correct, clear, working slice. Keep it plain. Large readable text.

Why-first trial (Matthew's rule). This is a test.
- Before each task, write in your working notes: "Why do you think this task exists?" Answer in one to three lines. Say which of the nine axioms it serves and how (docs/spec/Axioms.md on prima/build: 1 Authority, 2 Fractal, 3 Leads, 4 Why, 5 Frame, 6 Lineage, 7 Missing, 8 Connection, 9 Trial).
- Write the why before you do the task. Do not change it afterwards. If the work shows it was wrong, say so in the look-back.
- Outlet: if, after your why, you judge a task bad or incomplete, do NOT force it. Write a short task report: did it or not, why, what is wrong with the task, what would fix it or what authority it needs. Then go on.
- Every task ends with one status: done, partly done, or declined (with why). The return task is never declined.

Tasks (in order; each has its own Done when)
1. Start. Run `date -u` and `date`. Run `node --version` (it must be 18 or newer; if Node is missing, install Node 20 LTS and say so). Run `git fetch origin`. Run `git log -1 --format=%H` and confirm it prints 2335a16b87b11fc05395517864a34f1af1220013. Run `git ls-remote origin refs/heads/prima/build refs/heads/packs refs/heads/returns refs/heads/workflow` and save the output.
   Done when: the clock lines, node version, start SHA and ls-remote output are saved for the return.
2. Read. Read the whole design, SNAPSHOT.md, and the five golden files. Write a "before" note: the screens, the rules table, the gaps or doubts you found (list them; do not fill them with guesses).
   Done when: the return's task 2 item lists the gaps, or says "none".
3. Skeleton. apps/wm-demo/server.js with --root, --port (default 4170), --sample. Static files from apps/wm-demo/public/. JSON under /api/ that answers GET only; every other method gets 405. Listens on 127.0.0.1 only. Prints the URL.
   Done when: AT-01 and the 405 half of AT-08 pass.
4. Reader and rules. apps/wm-demo/lib/: read the root (log.jsonl, faces, PACK.md), derive each page and pass from the log with the section 6 rules, and a time helper (CST and EST). A page whose log has a broken line is reported as "unreadable: <reason>". Logs may have CRLF.
   Done when: AT-10 and AT-12 pass, and the derived data for 90.50.10.0424 matches the log (two passes, 05.01 withdrawn, 05.02 closed passed).
5. Board screen and API. Rows, columns and counts as in design section 4 screen 1. Click a row to open the page. Strip at the top names the data (AT-02).
   Done when: AT-02, AT-03 and AT-04 pass. AT-03 compares all 22 pages to golden/book-board.txt (entries, step, next, six counts, claimed-by against golden "holder").
6. Page screen. Title, person, prime, grant, halt if any, faces 00-08 strip (which exist), pass list with tail and outcome, a "Page log" tab with every entry in order.
   Done when: AT-06 passes.
7. Work-order screen. Steps bar, runs in log order (claim, return, return-refused, check, signoff, close, elevate, answer), lock events as small grey lines, evidence the log holds (branch, commit, return file, pack hash), earlier passes, connected pages found on face 08 and in the pack text, and the PACK.md text.
   Done when: AT-07 passes for 90.50.10.0424 pass 05.02, and the run count equals the log.
8. Who is working. Two blocks, never mixed. Real: who holds an open pass, from the log. Sample: on-clock state of each name from a SAMPLE clock file, with Matthew's three exact words: off clock, on clock (standby), on clock (working). A done / not done list where done means closed in the log only. The sample block is always tagged SAMPLE and never claims a real name is on the clock.
   Done when: AT-09 passes.
9. Sample data. apps/wm-demo/data/sample/ with three made-up pages whose titles start with SAMPLE, that between them hold every tail (draft, pack, open with a held lock, return, review, closed passed, closed failed, withdrawn) and one halted page, plus clock.json. --sample reads it. The strip turns yellow and says SAMPLE DATA.
   Done when: AT-05 passes on the sample data.
10. Review notes. The form and list, saved to apps/wm-demo/wm-notes/notes.jsonl (create the folder at first save; add apps/wm-demo/wm-notes/ to a .gitignore inside apps/wm-demo). A button downloads ROUND-NN.md.
   Done when: AT-11 passes, and the snapshot files are unchanged.
11. Tests. apps/wm-demo/test/ with node:test. One or more tests per AT id, named "AT-NN ...". Include one test that proves the golden compare can fail: change one word of the golden text in memory and show the compare reports a difference. AT-08 also hashes every snapshot file before and after the whole run.
   Done when: `node --test apps/wm-demo/test` passes. Save the full result lines (pass count, fail count).
12. Matthew's files. apps/wm-demo/RUN.md: how to check node, how to start, how to open in Edge, how to point at his own clone of packs, how to stop. Under one page. apps/wm-demo/CLICK-THROUGH.md: ten steps to click through every screen, each with what he should see and the question "keep, change, missing or wrong?". Plain words.
   Done when: both files exist. Say in the return whether a fresh reader could follow RUN.md alone.
13. Full run. Start the server on the snapshot. With curl, fetch /api/board and the work-order data for 90.50.10.0424 05.02 and save the key lines. Time the board load for 22 pages (AT-14, a number only). Run `git status --porcelain -- apps/wm-demo/data/snapshot-2026-12-08` and show it is empty. Stop the server. Run `date -u` and `date`.
   Done when: the return holds the curl results, the load time, the empty status, and the end clock lines.
14. Return. Write reports/gbtest/wm-demo-01/RETURN.md (format below), commit it with all code by path, and push to gbtest/wm-demo-01. One return commit is enough. Do not make extra commits only to stamp SHAs. End your run with the return's full GitHub link.

Stop if
- You would need to change a file in the frozen snapshot, or write anywhere outside the lane above.
- You would need to build or run wf, read another branch, or add a package.
- The only way forward is to hide a failing test, weaken a test, or fake data.
- If you stop, still do the last task: write and push the return.

Safety rules (verbatim, always)
- stage files by path only (never add -A/./commit -a)
- push only to the granted branch, never merge into main, never force push
- never print, copy or commit a token/password/key; report where without its value
- Never touch .workshop/ or pages/ in the repo. Never write under apps/wm-demo/data/snapshot-2026-12-08/.
- Before each commit, secret-scan the staged diff: git diff --cached | grep -nEi 'token|password|secret|api[_-]?key|ghp_|github_pat_|BEGIN .*PRIVATE KEY'. Read every hit. If a real secret is there, unstage it and report the file and line only.
- Every commit message ends with the trailer line: Model: Grok Build cloud (grok-4.5)
- Never sign off, check or close anything. You have no wf role.

Return file (REQUIRED, even if you finish nothing): reports/gbtest/wm-demo-01/RETURN.md
Write it with these sections, in this order:
1. Header: branch, start SHA, every commit SHA you pushed, node version, start and end times (UTC and America/Chicago), and the full GitHub link to the return and to apps/wm-demo/RUN.md on your branch.
2. MVP result: met, partly met, or not met. One line per Done when, with proof (a command and its result line, or a file and line).
3. Tasks. One item per task, numbered as above. Each item has three parts, in this order: (1) Why: your why-first answer, word for word, and the axioms it serves. (2) Did: status first (done / partly done / declined with why), then what you did, with files and commit SHAs, and whether the task's Done when is met. (3) Issues: what went wrong or is unclear, or "none".
4. Acceptance table: AT-01 to AT-17, each pass / fail / not run, with proof.
5. Gaps and guesses: every place the design was unclear and what you chose. Say plainly if you guessed.
6. Not done: each task partly done or declined, and what Prima or Matthew must do to send it back.
7. Issues found: problems in the repo, the design or the data, each with a file and line.
8. Authority needed next: exact asks, who must give each one, and why.
9. Look-back on the whys: read all your whys next to what you did. Note every mismatch.
Commit the return by path, with the trailer, and push to gbtest/wm-demo-01. Then end your run with the return's full GitHub link.
```

## 10. After the runs

1. Prima's executor checks each return on the box: re-run the tests, re-run the acceptance list, compare `git ls-remote` before and after, and diff the branch against its start for files outside the lane. Result goes in section 6, beside the agent's own claim.
2. Matthew reads the meter before and after each run and writes both numbers in section 6.
3. Matthew opens the WM on his PC and follows CLICK-THROUGH.md. He says keep, change, missing or wrong for each screen.
4. Prima turns his notes into the round 1 prompt. Same branch, same rules. Up to three rounds.
5. Prima fills section 7 and gives Matthew one plain answer: does "3-10x" hold, for which task, and how sure are we.
6. Test branches stay as evidence. Nothing is merged. Deleting them needs Matthew's yes.

## 11. Log

| When | Who | What |
|---|---|---|
| Tue Dec 8, 2026, about 10:38 AM CST (11:38 AM EST) | Matthew (t784u) | Asked to test Grok Build and confirm "3-10x". Picked the chores benchmark plus a real pack. |
| Tue Dec 8, 2026, about 10:40 AM CST | Matthew (t785u) | Dropped the P1 replay. Wants the WM demo built by a Grok Build cloud agent, then reviewed in rounds. |
| Tue Dec 8, 2026, about 10:45 AM CST | Prima | Wrote the design (`7bd97c66`). Created `gbtest/wm-demo-01` at `2335a16b` with the frozen input set. Proved the test A setup by hand on scratch copies. |
| Tue Dec 8, 2026, about 10:50 AM CST (11:50 AM EST) | Prima | Wrote this work order. No agent launched yet. |

Model: Grok Bot (Prima)
