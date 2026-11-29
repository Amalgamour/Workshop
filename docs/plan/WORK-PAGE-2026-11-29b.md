# Work page, Sun Nov 29 2026b: three packs for Grok-3, Grok-4 and Grok-5

**Superseded by wf packs 90.50.10.0404.05.03 (G3), 90.50.10.0423.05.04 (G4), and 90.50.10.0408.05.02 (G5).** The prompts on this page were written by hand. Do not hand them to a builder. Use the wf packs, and the short hand-off files G3-REPACK.txt, G4-REPACK.txt and G5-REPACK.txt.

Read each pack with `git fetch origin packs`, then:
- G3: `git show origin/packs:pages/90.50.10.0404/05.03/PACK.md` (also PROMPT.md and AGENTS.md). Packs commit `a8b56fe91ae666178773a9361e112eac41a92e6d`. GitHub: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0404/05.03/PACK.md
- G4: `git show origin/packs:pages/90.50.10.0423/05.04/PACK.md`. Packs commit `e1e821d23707e0cd614c003d816f26c895ba1ace`. GitHub: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0423/05.04/PACK.md
- G5: `git show origin/packs:pages/90.50.10.0408/05.02/PACK.md`. Packs commit `7f80ef6f9e4de35fb009c1509ea9e803989b3f98`. GitHub: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0408/05.02/PACK.md

For Matthew (t644u, t645u, t646u, t651u). Written by Prima's executor on Sun Nov 29, about 2:01 PM EST. All times are EST.

This is a plan page. It is not a wf page. It opens no pass by itself.

The builder roster for these lanes is [docs/plan/WORKER-ROSTER.md](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md).

Matthew's words (t644u, Nov 29):

> "Remember cursor isn't as cheap as grok builder running in SH. Not even close. I can get 100+ hours of grok builder work in a week verse about 10 hours with cursor and grok bots burning usage. So you should be handing me the work as prompts for grok builders our grok-1,2,3+"

Then (t645u): Grok-1 and Grok-2 are linked to Codex, so these packs use Grok-3, Grok-4 and Grok-5.

Then (t646u): each prompt starts with SETUP. The builder creates its local folder (for example ~/workshop/grok3), clones the repo, and pushes its own branch prefix space.

## What this page does

- Hands three big packs to Matthew as ready prompts he can paste into Grok builder in his shell.
- Each pack has an MVP and 10 or more tasks, and its own free lane (branch and files, no overlap).
- Each pack is candidate work only. A later real wf pass promotes it.
- Each pack must write a return, even if it does not finish, with why-first answers and a look-back.
- Records that P1 (wf withdraw-with-why) has returned, and starts Grok-3 and the other two from that tip.

## 1. Issues

1. **Builder time is cheaper in Matthew's shell than in Cursor** (t644u). The Nov 29 P1-P5 packs were Cursor cloud jobs. New builder work should be pasteable prompts for Grok-3, Grok-4 and Grok-5.
2. **Grok-1 and Grok-2 stay with Codex** (t645u). Do not hand them these Prima packs.
3. **P1 has returned.** Branch `cloud/wf-withdraw-why-2026-11-29`, tip `b382c7c5debf274502d1d1f9371815f37915eb96` (`git ls-remote`, about 1:56 PM EST). Return: https://github.com/Amalgamour/Workshop/blob/cloud/wf-withdraw-why-2026-11-29/reports/cloud/2026-11-29/P1-WF-WITHDRAW-WHY-RETURN.md. No PR (no common history with prima/build). Claims that hold (checked on the tip): withdraw needs --why and stores it; draft treats a withdrawn pass as final (catch 19); `cargo test --lib` 52 passed; `cargo test --test page_0408` 9 passed; expected new fail at tests/page_0423.rs:235 (`wf: missing --why`).
4. **A withdrawn pass still looks open in status and in log_state.** On the P1 tip, src/status.rs:17 and src/render.rs:444 still pick the newest pass whose tail is not "closed". src/status.rs:26-33 has no withdrawn arm, so next-step falls through to a signoff hint. P1 left this outside its grant.
5. **Two tests still call withdraw with no --why.** tests/page_0423.rs:235 on the P1 tree, and tests/lab_0408.rs:46 on `codex/0701-lab-0408/grok-1` (the lab file is not on P1 or on returns). Both will fail against P1's withdraw.
6. **Codex still cannot pack 0701 without set-prime.** pack() requires Prime (src/cmd.rs:365). 0701's Prime is still prima. Codex asked for set-prime (t640u). That is scaffolding (t643u). The pack-only role is the real fix.
7. **Why-first is still design only.** The trial spec is on `cloud/wf-why-first` (PR #2, https://github.com/Amalgamour/Workshop/blob/cloud/wf-why-first/docs/spec/WF-WHY-FIRST.md). It is not yet in the wf code.
8. **P2 may still be running.** At 1:56 PM EST, `cloud/0423-0504-candidate-2026-11-29` was not on origin. Leave P2's files alone.
9. **P3 has also returned** (tip `57592276d9408de815e78f4810a0c2501fa63db3`, return reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md). It is not checked here. Leave src/board.rs and tests/page_0424.rs alone.

## 2. The fix: candidate packs for Grok builders

Grok-3, Grok-4 and Grok-5 build **candidates** on their own branches, starting from the P1 tip `b382c7c5debf274502d1d1f9371815f37915eb96`.

- A candidate is not a pass. It promotes nothing. Only a wf pass can promote code (axiom 9).
- Each pack also writes draft text for a later real pass, in the field format `wf draft --file` reads.
- Why-first and the decline outlet (t637u, t638u) apply to every pack, including these.

**Start from P1, not from prima/build.** prima/build has no wf `src/` tree. The live wf kit lives on the returns / pass line. P1 already has withdraw --why on that line.

**Grok-3 builds on P1's withdraw code, and stays out of withdraw itself.** That is the safer split: why-first and withdraw both live in src/cmd.rs. Starting from P1 keeps catch 19. Grok-3 must not change withdraw() or the draft withdrawn-skip except to keep P1's tests green.

## 3. The three packs

All three can start now. None needs a new Matthew answer to start.

| Pack | Builder | Name | MVP in one line | Tasks | Branch (new) | Files it may write | Depends on |
|---|---|---|---|---|---|---|---|
| G3 | Grok-3 | why-first + decline outlet in wf | v5 returns require why, allow decline, and keep old packs working | 14 | `grok3/wf-why-first-impl-2026-11-29` | `src/why_first.rs`, `src/cmd.rs`, `src/render.rs`, listed templates, `tests/page_why_first.rs`, `docs/returns/wf-why-first-impl-*` | P1 tip (already returned) |
| G4 | Grok-4 | pack-only delegate role | a sub-lead can pack without being made Prime | 12 | `grok4/wf-pack-only-role-2026-11-29` | `src/pack_delegate.rs`, `src/lib.rs`, `src/page.rs`, `tests/page_pack_delegate.rs`, `docs/returns/wf-pack-only-role-*` | P1 tip; does not edit cmd.rs |
| G5 | Grok-5 | Stage 1 follow-through after P1 | status treats withdrawn as final; the two known no-why withdraw tests are fixed | 12 | `grok5/withdrawn-status-and-lab-why-2026-11-29` | `src/status.rs`, `tests/page_0423.rs`, `tests/lab_0408.rs`, `tests/page_status_withdrawn.rs`, `docs/returns/withdrawn-status-and-lab-why-*` | P1 tip; leaves render.rs alone |

### Free lanes

- No two of these packs write the same file.
- Grok-3 owns src/cmd.rs and src/render.rs. Grok-4 therefore leaves cmd.rs alone and writes an exact hook file for pack(). Grok-5 therefore leaves render.rs alone and only reports src/render.rs:444.
- Grok-4 owns src/lib.rs and src/page.rs (new pack-delegate command and log kind). Grok-3 writes a page.rs hook file for override-decline instead of editing page.rs.
- Do not touch P2 files (`tests/common/mod.rs`, `tests/wf.rs`, `tests/page_0407.rs`) or P3 files (`src/board.rs`, `tests/page_0424.rs`).
- Do not rewrite P1's tests/page_0408.rs. Run it to prove withdraw still works.

### What waits, and on what

| Next step | Waits on |
|---|---|
| Real 0408.05.02 pack | 0423.05.04 close (P2), P1 check + D4 / G5 candidate, a823 wf |
| Real why-first seating | G3 return, a hostile check, Matthew yes on Q1-Q8 defaults, then a wf pass that also applies the page.rs hook |
| Real pack-only seating | G4 return, the cmd.rs hook applied (after G3 or in the same later pass), then a 0701 pack by Codex without set-prime |
| Pin move and the held repacks | The N2 chain, as on the Nov 29 work page. G5 does not pack those passes. |
| src/render.rs:444 (log_state still treats withdrawn as current) | A later pack, after G3 is done with render.rs |

## 4. Rules for every pack

These are written out again inside each prompt, in full.

- Your own new branch only. Never push to `prima/build`, `main`, `returns`, `packs`, or another worker's branch.
- Stage files by path only. Never `git add -A`, never `git add .`, never `git commit -a`.
- Never force push. Never merge.
- Never print, copy or commit a token, password or key. If you find one, report the file and line, not the value.
- Commit trailer: `Builder: Grok-3`, `Builder: Grok-4`, or `Builder: Grok-5`, matching the builder.
- Run no wf command against real pages. Never touch `.workshop/` or `pages/`. The wf binary may run only inside `cargo test`.
- Check each task against the nine axioms (`docs/spec/Axioms.md` on `prima/build`): 1 Authority, 2 Fractal, 3 Leads, 4 Why, 5 Frame, 6 Lineage, 7 Missing, 8 Connection, 9 Trial.
- The return file is required, even if nothing else is done.
- **Why-first trial (Matthew, t637u). This is a test.** Before each task, the builder writes "Why do you think this task exists?" and answers it against the axioms. Prompts do not give the reason. Each return item has, in this order: (1) the builder's why, checked against the axioms; (2) what it did, starting with a status: done, partly done, or declined (with why); (3) issues. After all tasks, a look-back section notes any mismatch or doubt between the whys and the work.
- **Outlet (Matthew, t638u).** If, after writing its why, the builder judges a task bad or incomplete (likely to fail, or not in line with the axioms), it does not force it. It writes a short task report: did it or not, why, what is wrong with the task, and what would fix it or what authority it needs. Then it moves on. Prima or Matthew may override and send the task back.
- **Checker:** compare each task's why in the return against the pack's own reason in the checker key (section 6). Mark each one match, partial, or miss, with one line on what differs.

## 5. Ready-to-paste prompts

Paste one prompt into one fresh Grok builder session. Each prompt starts with SETUP (t646u): create `~/workshop/grokN`, clone https://github.com/Amalgamour/Workshop, create and push the `grokN/...` branch space, and confirm that in the return.

### G3: why-first and the decline outlet (candidate)

Branch: `grok3/wf-why-first-impl-2026-11-29`. Builder: Grok-3. Tasks: 14. Starts at `b382c7c5debf274502d1d1f9371815f37915eb96` (P1 tip). Builds on P1 withdraw code; stays out of withdraw itself.

```
This is a fresh Grok builder session with no prior context.

SETUP
Do this first, before any task work. Confirm every step in the return header.

1. Create your local folder and clone the repo there:
   mkdir -p ~/workshop/grok3
   cd ~/workshop/grok3
   if [ ! -d .git ]; then git clone https://github.com/Amalgamour/Workshop .; fi
   git remote -v
   # The clone must be https://github.com/Amalgamour/Workshop. If it is not, stop and write only the return.
2. Fetch the refs you need (network on):
   git fetch origin
   git fetch origin prima/build
   git fetch origin cloud/wf-withdraw-why-2026-11-29
   git fetch origin cloud/wf-why-first
3. Confirm the start commit exists:
   git cat-file -t b382c7c5debf274502d1d1f9371815f37915eb96
   # It must print "commit". If it does not, fetch the P1 branch again and retry. If it still fails, stop and write only the return.
4. Check that your pack branch is free, then create it from the start commit and push the branch space:
   git ls-remote origin refs/heads/grok3/wf-why-first-impl-2026-11-29
   # If that prints a line, someone already pushed this branch. Stop and write only the return. Do not use a different name.
   git switch -c grok3/wf-why-first-impl-2026-11-29 b382c7c5debf274502d1d1f9371815f37915eb96
   git log -1 --format=%H
   # That must print b382c7c5debf274502d1d1f9371815f37915eb96.
   git push -u origin grok3/wf-why-first-impl-2026-11-29
   # Push only this branch. Never force. Never push prima/build or main.
5. Record in your notes, for the return: the local folder path (pwd), git remote -v, the start SHA, the branch name, and the push result.
6. If cargo is missing, install Rust stable with rustup. Set CARGO_TARGET_DIR to a folder outside the repo, for example /tmp/target-grok3-2026-11-29.
7. Commit trailer for every commit on this pack, as a second -m line: Builder: Grok-3

You are Grok-3, a builder for Prima, the chief engineer of the Workshop build. The Director is Matthew. He is dyslexic: write plain words, short lines, one idea per line.
Repo: https://github.com/Amalgamour/Workshop.
Work page: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-29b.md
Roster: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md
Why-first design (read only, do not edit): https://github.com/Amalgamour/Workshop/blob/cloud/wf-why-first/docs/spec/WF-WHY-FIRST.md
  Read it with: git show origin/cloud/wf-why-first:docs/spec/WF-WHY-FIRST.md
  PR #2 is that design. It is TRIAL design only. This pack is the code candidate.

MVP (the goal of the whole pack)
Goal: Implement the why-first trial and the decline outlet in the wf Rust code as a candidate, using the Q1-Q8 defaults in WF-WHY-FIRST.md, with tests. This is not a wf pass. Only a later wf pass can promote it.
Done when: New template version 5 prints a why / status / did / issues block per job, plus pack review, and wf return refuses a missing why (return-refused), on this branch.
Done when: The Q1-Q8 defaults are in the code (see Context). Tests cover the new parse, a decline, pack review, and old v1-v4 packs still parse the old way.
Done when: cargo test --lib and cargo test --test page_why_first and cargo test --test page_0408 pass on your branch. The existing withdraw tests must stay green: you build on P1's withdraw code and stay out of withdraw itself.
Done when: The return docs/returns/wf-why-first-impl-RETURN.md is pushed.

Your branch
Push only to this new branch: grok3/wf-why-first-impl-2026-11-29
Never push to prima/build, main, returns, packs, or any other branch.

Files you may write (nothing else)
- src/why_first.rs (new)
- src/cmd.rs
- src/render.rs
- templates/pack.txt
- templates/return.txt
- templates/prompt.txt
- templates/agents.txt
- templates/v5/return.txt (new; add templates/v5/agents.txt and templates/v5/prompt.txt only if you must)
- tests/page_why_first.rs (new)
- docs/returns/wf-why-first-impl-RETURN.md (new)
- docs/returns/wf-why-first-impl-DRAFT.txt (new; draft text for a later real pass)
- docs/returns/wf-why-first-impl-PAGE-HOOK.md (new; only if a page.rs hook is required)

Do not write: src/lib.rs, src/page.rs, src/status.rs, src/board.rs, tests/page_0408.rs, tests/page_0423.rs, tests/lab_0408.rs, tests/common/mod.rs, tests/wf.rs, tests/page_0407.rs, tests/page_0424.rs. You may run tests in those files. You may not edit them.

Context
- Start commit: b382c7c5debf274502d1d1f9371815f37915eb96. It is the tip of cloud/wf-withdraw-why-2026-11-29 (P1, already returned). It sits on the wf kit line that begins at f1e2481a (0423.05.03). prima/build has no src/cmd.rs; do not start from prima/build.
- Safer start, and required: build on P1's withdraw code. Do not re-implement withdraw, and do not start from returns or from f1e2481a without P1. Why: why-first and withdraw both live in src/cmd.rs. Starting from P1 keeps withdraw --why and draft-skips-withdrawn (catch 19) working.
- Stay out of withdraw entirely, except to keep P1's tests green. Do not change src/cmd.rs withdraw() (starts at :461) or the draft withdrawn-skip at :293-294, unless a test you must keep breaks, and then say so in the return with the old and new lines.
- Line numbers below are at b382c7c5. Re-pin them if a line has moved.
- Q1-Q8 defaults you must implement (from WF-WHY-FIRST.md §9):
  Q1 Keep all five statuses: done, partly-done, declined, need, blocked. declined = bad or incomplete task; need = authority; blocked = missing prerequisite; partly-done = started, not finished; done = finished.
  Q2 Until work-card types are seated, each draft job string may carry a reason: clause. Prefer a small change to jobs() / pack fields. If you cannot do this without a file outside your list, write the hook and move on.
  Q3 Override log event name: override-decline. You do not own src/page.rs, so implement the command and parse as far as cmd.rs / why_first.rs can go, and write the exact page.rs hook in docs/returns/wf-why-first-impl-PAGE-HOOK.md. Do not invent a fake kind in an existing event.
  Q4 pack review: sits after all job blocks, before proof:.
  Q5 wf check does not fail closed on a fake why. A missing why fails at return. Fake why is checker judgment.
  Q6 Rollup after 5 closed why-first packs. No code required beyond a comment or docs note in the draft text.
  Q7 Live kit is the returns line; this candidate starts from the P1 tip on that family, not from prima/build.
  Q8 A declined job may be accepted on a passed signoff only with --cards + --note why (ref). Default card word: carried.
- Today's parse (src/cmd.rs:651-669): each job value's first word must be done, need, or blocked. RETURN_KEYS at :16 are done, changed, noticed, proof, not done, unprompted, overflow. jobs_not_done at :54-58 only treats need and blocked as not-done. ret() at :711-715 elevates any job that does not start with done. refuse_passed at :896 uses jobs_not_done.
- return_template at src/render.rs:297-303 still prints: w01: <done | need | blocked> - job text. TEMPLATE_VER is "4" (src/render.rs:32). packed_templates at :41-50 selects v1/v2/v3/v4. Do not break v1-v4. Add version "5" for why-first. Keep v4's design-review rule (parse_return :658-660) on v4, and keep it on v5 as well unless the spec clearly drops it (it does not).
- New printed stub per job for v5 (spec §6.2), and pack review after the job blocks, before proof:.
- Refuse return if any job lacks a non-empty why: (record return-refused as today at src/cmd.rs:703-705).
- Elevate declined, partly-done, need, and blocked the same way as today's non-done jobs.
- Treat declined and partly-done as not-done for a passed signoff, unless named with --cards and --note (Q8).
- The live tree already uses template 4, not template 2. Do not bump as if the kit were still at 2.
- P1 page_0408 tests must stay green: cargo test --test page_0408.
- Known leftover, not yours: src/render.rs:444 (log_state still treats withdrawn as the open page state). Do not change log_state. Leave it for the pack that owns that gap (Grok-5 reports it; a later hook may fix it). You may edit return_template, packed_templates, TEMPLATE_VER, and tests in render.rs.

Why-first trial (Matthew, t637u). This is a test.
- Before you start each task, write in your working notes: "Why do you think this task exists?"
- Answer it in one to three lines. Say which axioms it serves and how. The nine axioms are in docs/spec/Axioms.md on prima/build (read with git show origin/prima/build:docs/spec/Axioms.md): 1 Authority, 2 Fractal, 3 Leads, 4 Why, 5 Frame, 6 Lineage, 7 Missing, 8 Connection, 9 Trial. The live kit also has docs/AXIOMS.md; use the prima/build spec text for axiom numbers.
- Write your why before you do the task. Do not change it afterwards. If the work shows your why was wrong, say so in the look-back section.
- The checker will compare each of your whys against the pack's own reason for that task.
- Do not read section 6 (the checker key) of the work page until your return is pushed. It holds the pack's reasons, and reading it first spoils the test.
- Outlet (Matthew, t638u): if, after writing your why, you judge a task bad or incomplete (likely to fail, or not in line with the axioms), do NOT force it. Write a short task report instead: did you do it or not, why, what is wrong with the task, and what would fix it or what authority it needs. Then move on to the next task. Prima or Matthew may override and send the task back.
- Every task ends with one status: done, partly done, or declined (with why). The return task is never declined.
- A pack you cannot finish still writes its return: the issues found, and the authority it needs next (t635u).

Tasks (do them in order; each has its own Done when)
1. SETUP, as written above. Then cargo build.
   Done when: you are on grok3/wf-why-first-impl-2026-11-29 at b382c7c5debf274502d1d1f9371815f37915eb96, the branch is pushed, cargo build succeeds, and the return records the folder, the start SHA, and cargo --version.
2. Read, read-only: WF-WHY-FIRST.md (git show origin/cloud/wf-why-first:docs/spec/WF-WHY-FIRST.md) sections 1-6 and 9; the cite index; src/cmd.rs parse_return, RETURN_KEYS, jobs_not_done, ret, refuse_passed, signoff; src/render.rs TEMPLATE_VER, packed_templates, return_template; templates/return.txt, prompt.txt, agents.txt, templates/v4/return.txt. Write a short "before" note with file:line at the start commit.
   Done when: the return's task 2 cites each of those spots with file and line at the start commit, and restates the Q1-Q8 defaults in one short list.
3. Baseline. Run cargo test --lib and cargo test --test page_0408 at the start commit. Save the result lines. Expect lib 52 passed and page_0408 9 passed (P1 tip, confirmed).
   Done when: both result lines are in the return.
4. Add src/why_first.rs with the parse helpers: multi-line job blocks; required non-empty why:; status in the Q1 set of five; required did: and issues:; pack review required and non-placeholder. Unit-test these helpers in that file or under #[cfg(test)] so the rules can be proved without a full page.
   Done when: cargo test --lib passes and the new helper tests are named in the return.
5. Add template version 5. Bump TEMPLATE_VER to "5". Teach packed_templates to accept "5" and refuse unknown versions as today. Keep v1-v4 byte-for-byte in behaviour. Put the why-first return stub in templates/v5/return.txt (or the path packed_templates uses for v5). Add pack review: after job blocks, before proof:. Keep a design review: line on v5 if v4 has one.
   Done when: a unit test in render.rs shows v5 selects the new return text, v4 is unchanged, and TEMPLATE_VER is "5".
6. Change return_template so a v5 pack prints the four-part job stub (why, status, did, issues), not the old first-word line. Old versions keep the old line.
   Done when: a test shows the v5 stub text, and a v4 (or v2) pack still gets the old job line.
7. Wire parse_return in src/cmd.rs to use the why_first helpers when the pack's template version is 5 (and only then). A missing why refuses the return and records return-refused. Keep the first-word done|need|blocked rule for v1-v4.
   Done when: tests in tests/page_why_first.rs prove: a good v5 return is accepted; a v5 return with no why is refused and the log has return-refused; a v4 return in the old shape is still accepted.
8. Wire jobs_not_done, ret() elevate, and refuse_passed / signoff for declined and partly-done (Q1, Q8). Elevate those statuses. A passed signoff with a declined job and no --cards + --note is refused. With --cards naming the job carried (or the chosen card word) and --note why (ref), it may pass.
   Done when: tests in tests/page_why_first.rs cover both the refuse and the --cards + --note path.
9. Update templates/prompt.txt and templates/agents.txt (and v5 copies if you added them) so a new pack tells the builder: write why first, decline is allowed with a report, pack review is required after all jobs, no fake why. Do not change the v1 or v3 copies unless a test shows they must stay untouched (they must stay untouched).
   Done when: the v5 (or current, if current is only used by v5 after the bump — be careful: today's templates/prompt.txt is also used for version 2). Prefer putting why-first wording in the v5 files and leaving templates/prompt.txt / agents.txt unchanged if they still serve v2. If you must edit the shared files, say so and show that v2 tests still pass.
10. Tests in tests/page_why_first.rs, Windows-safe: no std::os::unix; no checks that are only true, grep, or test. Include at least: missing why refuses; declined job is not-done; pack review missing refuses; old v4 still works; after a declined job the next job can still be done. Also run cargo test --test page_0408 and keep it green.
    Done when: cargo test --test page_why_first and cargo test --test page_0408 and cargo test --lib all pass, and each new test name is in the return.
11. Fail as designed. Put only your new tests/page_why_first.rs on a worktree of the start commit (no src or template changes) and run cargo test --test page_why_first there. Remove that worktree after.
    Done when: the return shows that the new tests fail at the start, and the reason each fails.
12. Write the draft text for a later real pass: docs/returns/wf-why-first-impl-DRAFT.txt, using the field names wf draft --file reads (REQUIRED at src/cmd.rs:17: outcome, repo, start, may touch, checks, stop if). may touch must stay inside the files this pack was allowed to write, plus src/page.rs only if the hook file says a later pass must add the override-decline kind. start: name your final candidate commit and say Prima confirms it at draft.
    Done when: the file exists, has every REQUIRED field filled, and no field is blank.
13. If override-decline needs src/page.rs (it does: KINDS is at src/page.rs:199-200), write docs/returns/wf-why-first-impl-PAGE-HOOK.md with the exact lines to add, and do not edit page.rs. If you found you could finish without a new kind, say why.
    Done when: the hook file exists and is exact, or the return explains why no hook is needed.
14. Write the return docs/returns/wf-why-first-impl-RETURN.md (format below), commit it by path with the trailer, and push.
    Done when: the return is on your branch and its full GitHub link ends your run.

Stop if
- A file outside your list must change to make a test pass, except you may write the hook file instead and decline or partly-do that one task.
- The only way forward weakens P1's withdraw --why, or the draft withdrawn-skip, or deletes, skips or ignores a test.
- You would need to run wf on a real page, or touch .workshop/ or pages/.
- If you stop, still do the last task: write and push the return.

Safety rules (verbatim, always)
- stage files by path only (never add -A/./commit -a)
- push only to the granted branch, never merge into main, never force push
- never print, copy or commit a token/password/key; report where without its value
- Never push to prima/build, main, returns, packs, or another worker's branch.
- Run no wf command against real pages. Never touch .workshop/ or pages/. The wf binary may run only inside cargo test.
- Before each commit, secret-scan the staged diff: git diff --cached | grep -nEi 'token|password|secret|api[_-]?key|ghp_|github_pat_|BEGIN .*PRIVATE KEY'. Read every hit. If a real secret is there, unstage it and report the file and line only, never the value.
- Every commit message ends with the trailer line named in SETUP (Builder: Grok-N). Use a second -m for that trailer.
- Never sign off, check or close anything. You have no wf role.

Return file (REQUIRED, even if you finish nothing): docs/returns/wf-why-first-impl-RETURN.md
Write the return with these sections, in this order:
1. Header: pack id, branch, start SHA, every commit SHA you pushed (including the tip), the time you finished (EST), confirmation of SETUP (local folder, clone, branch push), and the full GitHub link to each file you made, on your branch.
2. MVP result: met, partly met, or not met. One line per Done when of the MVP, with proof (a command and its result line, or a file and line).
3. Tasks. One item per task, numbered like the tasks above. Each item has three parts, in this order:
   (1) Why: your why-first answer, word for word as you wrote it before the task, and the axioms it serves.
   (2) Did: status first, one of: done / partly done / declined (with why). Then what you did, with files, lines and commit SHAs, and whether the task's Done when is met. For a declined task, this is the short task report: did you do it or not, why, what is wrong with the task, and what would fix it or what authority it needs.
   (3) Issues: what went wrong or is unclear. Write "none" if none.
4. Not done: each task partly done or declined, and why. Say for each what Prima or Matthew must do to send it back.
5. Issues found: problems in the repo, the code, or this pack, each with a file and line or a commit.
6. Noticed beyond the tasks: anything else worth Prima's eye. Do not act on it.
7. Authority needed next: exact asks. For each: what, which file or command, who must give it (Prima or Matthew), and why.
8. Look-back on the whys: read all your whys again next to what you did. Note every mismatch, every why that turned out wrong or too narrow, and any doubt about why a task was in the pack.
9. Checker line, copied as is: "Checker: compare each task's Why against the pack's own reason in section 6 of docs/plan/WORK-PAGE-2026-11-29b.md. Mark match, partial or miss, with one line on what differs."
Do not add extra header-only commits after the return is filled. List the tip SHA in the header by writing the return, committing it once, and if the tip SHA is then new, make at most one follow-up commit that lists it. No third stamp.
Commit the return by path, with the trailer Builder: Grok-3, and push to grok3/wf-why-first-impl-2026-11-29. Then end your run with the return's full GitHub link.
```

### G4: pack-only delegate role (candidate)

Branch: `grok4/wf-pack-only-role-2026-11-29`. Builder: Grok-4. Tasks: 12. Starts at `b382c7c5debf274502d1d1f9371815f37915eb96`. Does not edit src/cmd.rs.

```
This is a fresh Grok builder session with no prior context.

SETUP
Do this first, before any task work. Confirm every step in the return header.

1. Create your local folder and clone the repo there:
   mkdir -p ~/workshop/grok4
   cd ~/workshop/grok4
   if [ ! -d .git ]; then git clone https://github.com/Amalgamour/Workshop .; fi
   git remote -v
   # The clone must be https://github.com/Amalgamour/Workshop. If it is not, stop and write only the return.
2. Fetch the refs you need (network on):
   git fetch origin
   git fetch origin prima/build
   git fetch origin cloud/wf-withdraw-why-2026-11-29
3. Confirm the start commit exists:
   git cat-file -t b382c7c5debf274502d1d1f9371815f37915eb96
   # It must print "commit". If it does not, fetch the P1 branch again and retry. If it still fails, stop and write only the return.
4. Check that your pack branch is free, then create it from the start commit and push the branch space:
   git ls-remote origin refs/heads/grok4/wf-pack-only-role-2026-11-29
   # If that prints a line, someone already pushed this branch. Stop and write only the return. Do not use a different name.
   git switch -c grok4/wf-pack-only-role-2026-11-29 b382c7c5debf274502d1d1f9371815f37915eb96
   git log -1 --format=%H
   # That must print b382c7c5debf274502d1d1f9371815f37915eb96.
   git push -u origin grok4/wf-pack-only-role-2026-11-29
   # Push only this branch. Never force. Never push prima/build or main.
5. Record in your notes, for the return: the local folder path (pwd), git remote -v, the start SHA, the branch name, and the push result.
6. If cargo is missing, install Rust stable with rustup. Set CARGO_TARGET_DIR to a folder outside the repo, for example /tmp/target-grok4-2026-11-29.
7. Commit trailer for every commit on this pack, as a second -m line: Builder: Grok-4

You are Grok-4, a builder for Prima, the chief engineer of the Workshop build. The Director is Matthew. He is dyslexic: write plain words, short lines, one idea per line.
Repo: https://github.com/Amalgamour/Workshop.
Work page: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-29b.md
Roster: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md
Sub-lead pyramid (read only): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/WF-SUBLEAD-PYRAMID.md
  Read with: git show origin/prima/build:docs/spec/WF-SUBLEAD-PYRAMID.md
  Also read: git show origin/prima/build:docs/plan/SUB-LEADS.md
  Also read: git show origin/prima/build:docs/plan/WF-SUBLEAD-BUILD-FRAME.md
  Also read: git show origin/prima/build:docs/plan/CODEX-SUBLEAD-FRAME-0701-LAB-0408.md

MVP (the goal of the whole pack)
Goal: Implement the pack-only delegate role as a candidate, so a sub-lead such as Codex can pack a page without being made Prime. This fixes the set-prime scaffolding gap on 0701 (t640u, t643u). This is not a wf pass.
Done when: may_pack(page, who) is true for the page Prime, or for a live pack-delegate on that page, and false for anyone else, with tests.
Done when: a pack-delegate cannot signoff, close, set-prime, withdraw, grant, or publish-pack (tests, and help text). Prime stays Prime.
Done when: cargo test --lib and cargo test --test page_pack_delegate pass, and cargo test --test page_0408 still passes.
Done when: The exact cmd.rs hook for pack() is written (you do not edit src/cmd.rs; that file belongs to Grok-3), and the return docs/returns/wf-pack-only-role-RETURN.md is pushed.

Your branch
Push only to this new branch: grok4/wf-pack-only-role-2026-11-29
Never push to prima/build, main, returns, packs, or any other branch.

Files you may write (nothing else)
- src/pack_delegate.rs (new)
- src/lib.rs
- src/page.rs
- tests/page_pack_delegate.rs (new)
- docs/returns/wf-pack-only-role-RETURN.md (new)
- docs/returns/wf-pack-only-role-CMD-HOOK.md (new; the exact pack() hook)
- docs/returns/wf-pack-only-role-DRAFT.txt (new)

Do not write: src/cmd.rs, src/render.rs, src/status.rs, src/board.rs, any file under templates/, tests/page_0408.rs, tests/page_0423.rs, tests/lab_0408.rs, tests/common/mod.rs, tests/wf.rs, tests/page_0407.rs, tests/page_0424.rs, src/why_first.rs. You may run tests in those files. You may not edit them.

Context
- Start commit: b382c7c5debf274502d1d1f9371815f37915eb96, the P1 tip (cloud/wf-withdraw-why-2026-11-29). Use this so later packs share one kit line. prima/build has no src/. Do not start from prima/build as the working tree.
- The gap: wf pack requires the page Prime (src/cmd.rs:365 must_be(p, who, "prime") at the start commit). t623u says Codex may pack its own track, no close. 0701's Prime is still prima. Codex asked for set-prime on 0701 (t640u) so it could pack. That is scaffolding (t643u). The stairs are a pack-only role: Codex packs, Prima stays Prime, Codex never signs off or closes its own build (axiom 9).
- This pack is only that role, plus tests. Do not build the whole pyramid (no spawn of child pages, no lead-return child-proof, no face 08 assign table) unless a tiny log field is required for the delegate grant. Stay thin.
- Who grants the delegate, default: the page Prime, or the person, with --ref tNNNu (same spirit as set-prime at src/cmd.rs:214-218). Record a new log kind, proposed name pack-delegate, with the delegate's name and the page. Prime may later record a new entry that ends the delegate. The past entry is not rewritten (axiom 6).
- Command shape, proposed (you may tighten the flags, but keep --ref and --as): wf set-pack-delegate <page> <name> --ref tNNNu --as <prime-or-person>
  Optional revoke: wf set-pack-delegate <page> <name> --revoke --ref tNNNu --as <prime-or-person> (or a clear equivalent recorded as a new log entry).
- may_pack(p, who) lives in src/pack_delegate.rs. pack() in cmd.rs today only checks Prime. You must not edit cmd.rs. Put the exact replacement for the must_be(..., "prime") line at pack :365 in docs/returns/wf-pack-only-role-CMD-HOOK.md, so a later pass can wire it in one short edit. Write the hook as if Grok-3 may also be editing cmd.rs for why-first: hook only the pack() prime check, nothing else.
- Wire the new command from src/lib.rs (help at HELP, around :21-51, and the match at :240-256). The handler can live in pack_delegate.rs so cmd.rs stays untouched. Add pub mod pack_delegate; next to the other mods at src/lib.rs:5-13.
- src/page.rs KINDS is at :199-200 (20 kinds). PASS_KINDS is at :203. A new kind must be accepted and replayed. Re-pin these lines at the start commit. Keep all existing kinds working. Do not break withdraw replay at :533-536.
- Help must say that pack may be done by the Prime or a pack-delegate, and that the delegate may not close or sign off.
- Tests, Windows-safe: no std::os::unix. Cover at least: Prime still packs; a granted delegate packs (assert may_pack, and if you can drive wf pack only through a test helper that uses may_pack, do that; a full wf pack path may wait on the cmd.rs hook — say so); a stranger cannot pack; a delegate cannot signoff, close, set-prime, withdraw, grant, or publish-pack; revoke ends the right; a 0701-shaped case (prime=prima, delegate=Codex, Codex may_pack true, Codex cannot close).
- cargo test --test page_0408 must stay green (P1 withdraw).

Why-first trial (Matthew, t637u). This is a test.
- Before you start each task, write in your working notes: "Why do you think this task exists?"
- Answer it in one to three lines. Say which axioms it serves and how. The nine axioms are in docs/spec/Axioms.md on prima/build (read with git show origin/prima/build:docs/spec/Axioms.md): 1 Authority, 2 Fractal, 3 Leads, 4 Why, 5 Frame, 6 Lineage, 7 Missing, 8 Connection, 9 Trial. The live kit also has docs/AXIOMS.md; use the prima/build spec text for axiom numbers.
- Write your why before you do the task. Do not change it afterwards. If the work shows your why was wrong, say so in the look-back section.
- The checker will compare each of your whys against the pack's own reason for that task.
- Do not read section 6 (the checker key) of the work page until your return is pushed. It holds the pack's reasons, and reading it first spoils the test.
- Outlet (Matthew, t638u): if, after writing your why, you judge a task bad or incomplete (likely to fail, or not in line with the axioms), do NOT force it. Write a short task report instead: did you do it or not, why, what is wrong with the task, and what would fix it or what authority it needs. Then move on to the next task. Prima or Matthew may override and send the task back.
- Every task ends with one status: done, partly done, or declined (with why). The return task is never declined.
- A pack you cannot finish still writes its return: the issues found, and the authority it needs next (t635u).

Tasks (do them in order; each has its own Done when)
1. SETUP, as written above. Then cargo build.
   Done when: you are on grok4/wf-pack-only-role-2026-11-29 at b382c7c5debf274502d1d1f9371815f37915eb96, the branch is pushed, cargo build succeeds, and the return records the folder, the start SHA, and cargo --version.
2. Read, read-only: the pyramid §2-5, SUB-LEADS.md Codex section, the 0701 frame, set_prime and pack() at the start commit, KINDS in page.rs, and lib.rs help and dispatch. Write a short "before" note with file:line, and state the 0701 gap in plain words.
   Done when: the return's task 2 cites those spots and names why set-prime is the wrong fix.
3. Baseline. Run cargo test --lib and cargo test --test page_0408 at the start commit. Save the result lines.
   Done when: both result lines are in the return.
4. Add src/pack_delegate.rs with may_pack, the grant/revoke rules, and unit tests for those rules.
   Done when: cargo test --lib passes and the new unit tests are named in the return.
5. Add the pack-delegate log kind in src/page.rs, with replay so a later load still sees the live delegate. Old logs without that kind still load.
   Done when: a test writes a pack-delegate entry, reloads the page, and may_pack agrees; a page with no such entry still loads.
6. Add the wf set-pack-delegate command in src/lib.rs (help + dispatch) calling pack_delegate.rs, not cmd.rs. Require --ref. Only the person or the current Prime may grant or revoke.
   Done when: wf help shows the new line (a test asserts it), and tests cover grant, revoke, and refusal by a stranger.
7. Write docs/returns/wf-pack-only-role-CMD-HOOK.md: the exact cmd.rs change to call may_pack from pack(), with start-commit line numbers (pack at :363, must_be at :365) and the replacement lines. No other cmd.rs edits in the hook.
   Done when: the hook file exists, is copy-paste exact, and the return quotes the old and new line.
8. Tests in tests/page_pack_delegate.rs as listed in Context, Windows-safe, including the 0701-shaped case.
   Done when: cargo test --test page_pack_delegate and cargo test --lib and cargo test --test page_0408 all pass, and each new test name is in the return.
9. Fail as designed. Put only your new tests/page_pack_delegate.rs on a worktree of the start commit (no src changes) and run cargo test --test page_pack_delegate there. Remove that worktree after.
   Done when: the return shows that the new tests fail at the start, and the reason each fails.
10. Confirm, read-only, that src/cmd.rs pack() still has only the Prime check. Do not edit it. Note in the return that end-to-end wf pack as a delegate waits on the hook being applied in a later pass (t643u: scaffolding until the hook is seated).
    Done when: the return cites cmd.rs:365 at your tip and states the hook is not yet applied.
11. Write the draft text for a later real pass: docs/returns/wf-pack-only-role-DRAFT.txt, with every REQUIRED field (src/cmd.rs:17): outcome, repo, start, may touch, checks, stop if. may touch must be inside this pack's file list plus src/cmd.rs (the hook). start: name your candidate commit and say Prima confirms it at draft.
    Done when: the file exists, has every REQUIRED field filled, and no field is blank.
12. Write the return docs/returns/wf-pack-only-role-RETURN.md (format below), commit it by path with the trailer, and push.
    Done when: the return is on your branch and its full GitHub link ends your run.

Stop if
- A file outside your list must change to make a test pass, except you may put that change in the hook file and partly-do or decline that task.
- You would make the sub-lead Prime, or allow the delegate to close or sign off.
- You would edit src/cmd.rs, or weaken P1 withdraw tests, or delete, skip or ignore a test.
- You would need to run wf on a real page, or touch .workshop/ or pages/.
- If you stop, still do the last task: write and push the return.

Safety rules (verbatim, always)
- stage files by path only (never add -A/./commit -a)
- push only to the granted branch, never merge into main, never force push
- never print, copy or commit a token/password/key; report where without its value
- Never push to prima/build, main, returns, packs, or another worker's branch.
- Run no wf command against real pages. Never touch .workshop/ or pages/. The wf binary may run only inside cargo test.
- Before each commit, secret-scan the staged diff: git diff --cached | grep -nEi 'token|password|secret|api[_-]?key|ghp_|github_pat_|BEGIN .*PRIVATE KEY'. Read every hit. If a real secret is there, unstage it and report the file and line only, never the value.
- Every commit message ends with the trailer line named in SETUP (Builder: Grok-N). Use a second -m for that trailer.
- Never sign off, check or close anything. You have no wf role.

Return file (REQUIRED, even if you finish nothing): docs/returns/wf-pack-only-role-RETURN.md
Write the return with these sections, in this order:
1. Header: pack id, branch, start SHA, every commit SHA you pushed (including the tip), the time you finished (EST), confirmation of SETUP (local folder, clone, branch push), and the full GitHub link to each file you made, on your branch.
2. MVP result: met, partly met, or not met. One line per Done when of the MVP, with proof (a command and its result line, or a file and line).
3. Tasks. One item per task, numbered like the tasks above. Each item has three parts, in this order:
   (1) Why: your why-first answer, word for word as you wrote it before the task, and the axioms it serves.
   (2) Did: status first, one of: done / partly done / declined (with why). Then what you did, with files, lines and commit SHAs, and whether the task's Done when is met. For a declined task, this is the short task report: did you do it or not, why, what is wrong with the task, and what would fix it or what authority it needs.
   (3) Issues: what went wrong or is unclear. Write "none" if none.
4. Not done: each task partly done or declined, and why. Say for each what Prima or Matthew must do to send it back.
5. Issues found: problems in the repo, the code, or this pack, each with a file and line or a commit.
6. Noticed beyond the tasks: anything else worth Prima's eye. Do not act on it.
7. Authority needed next: exact asks. For each: what, which file or command, who must give it (Prima or Matthew), and why.
8. Look-back on the whys: read all your whys again next to what you did. Note every mismatch, every why that turned out wrong or too narrow, and any doubt about why a task was in the pack.
9. Checker line, copied as is: "Checker: compare each task's Why against the pack's own reason in section 6 of docs/plan/WORK-PAGE-2026-11-29b.md. Mark match, partial or miss, with one line on what differs."
Do not add extra header-only commits after the return is filled. List the tip SHA in the header by writing the return, committing it once, and if the tip SHA is then new, make at most one follow-up commit that lists it. No third stamp.
Commit the return by path, with the trailer Builder: Grok-4, and push to grok4/wf-pack-only-role-2026-11-29. Then end your run with the return's full GitHub link.
```

### G5: Stage 1 follow-through after P1 (candidate)

Branch: `grok5/withdrawn-status-and-lab-why-2026-11-29`. Builder: Grok-5. Tasks: 12. Starts at `b382c7c5debf274502d1d1f9371815f37915eb96`. Does not edit src/render.rs, and does not touch P2 or P3 files.

```
This is a fresh Grok builder session with no prior context.

SETUP
Do this first, before any task work. Confirm every step in the return header.

1. Create your local folder and clone the repo there:
   mkdir -p ~/workshop/grok5
   cd ~/workshop/grok5
   if [ ! -d .git ]; then git clone https://github.com/Amalgamour/Workshop .; fi
   git remote -v
   # The clone must be https://github.com/Amalgamour/Workshop. If it is not, stop and write only the return.
2. Fetch the refs you need (network on):
   git fetch origin
   git fetch origin prima/build
   git fetch origin cloud/wf-withdraw-why-2026-11-29
   git fetch origin codex/0701-lab-0408/grok-1
3. Confirm the start commit exists:
   git cat-file -t b382c7c5debf274502d1d1f9371815f37915eb96
   # It must print "commit". If it does not, fetch the P1 branch again and retry. If it still fails, stop and write only the return.
4. Check that your pack branch is free, then create it from the start commit and push the branch space:
   git ls-remote origin refs/heads/grok5/withdrawn-status-and-lab-why-2026-11-29
   # If that prints a line, someone already pushed this branch. Stop and write only the return. Do not use a different name.
   git switch -c grok5/withdrawn-status-and-lab-why-2026-11-29 b382c7c5debf274502d1d1f9371815f37915eb96
   git log -1 --format=%H
   # That must print b382c7c5debf274502d1d1f9371815f37915eb96.
   git push -u origin grok5/withdrawn-status-and-lab-why-2026-11-29
   # Push only this branch. Never force. Never push prima/build or main.
5. Record in your notes, for the return: the local folder path (pwd), git remote -v, the start SHA, the branch name, and the push result.
6. If cargo is missing, install Rust stable with rustup. Set CARGO_TARGET_DIR to a folder outside the repo, for example /tmp/target-grok5-2026-11-29.
7. Commit trailer for every commit on this pack, as a second -m line: Builder: Grok-5

You are Grok-5, a builder for Prima, the chief engineer of the Workshop build. The Director is Matthew. He is dyslexic: write plain words, short lines, one idea per line.
Repo: https://github.com/Amalgamour/Workshop.
Work page: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-29b.md
Roster: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md
P1 return (read only): https://github.com/Amalgamour/Workshop/blob/cloud/wf-withdraw-why-2026-11-29/reports/cloud/2026-11-29/P1-WF-WITHDRAW-WHY-RETURN.md
P5 kit (read only, already on prima/build): git show origin/prima/build:docs/plan/repack-2026-11-29/P5-RETURN.md
  and 0701-05.05-DRAFT.txt, STAGE1-BOARD-2026-11-29.md in that same folder.
Work page waiting list: git show origin/prima/build:docs/plan/WORK-PAGE-2026-11-29.md  (section 3, What waits).

MVP (the goal of the whole pack)
Goal: The most valuable Stage 1 work that is ready now, after P1, and that does not overlap P1-P3 or Grok-3 or Grok-4: treat a withdrawn pass as final in wf status, and add the missing --why to the two known tests that still call withdraw with no why.
Done when: wf status no longer picks a withdrawn pass as the open / active / next pass, with tests.
Done when: tests/page_0423.rs:235 and tests/lab_0408.rs:46 (lab added from the Codex branch, then updated) call withdraw with a valid --why, and those tests pass on this branch (which already has P1's withdraw).
Done when: cargo test --lib, cargo test --test page_0408, cargo test --test page_0423, cargo test --test lab_0408, and cargo test --test page_status_withdrawn all pass.
Done when: The return docs/returns/withdrawn-status-and-lab-why-RETURN.md is pushed, and it names the leftover src/render.rs:444 gap (you must not edit render.rs).

Your branch
Push only to this new branch: grok5/withdrawn-status-and-lab-why-2026-11-29
Never push to prima/build, main, returns, packs, or any other branch.

Files you may write (nothing else)
- src/status.rs
- tests/page_0423.rs
- tests/lab_0408.rs (new on this tree; copy then edit)
- tests/page_status_withdrawn.rs (new)
- docs/returns/withdrawn-status-and-lab-why-RETURN.md (new)
- docs/returns/withdrawn-status-and-lab-why-DRAFT.txt (new)

Do not write: src/cmd.rs, src/lib.rs, src/page.rs, src/render.rs, src/board.rs, src/why_first.rs, src/pack_delegate.rs, templates/*, tests/common/mod.rs, tests/wf.rs, tests/page_0407.rs, tests/page_0424.rs, tests/page_0408.rs. You may run tests in those files. You may not edit them.
P2 (possibly still running) owns tests/common/mod.rs, tests/wf.rs, tests/page_0407.rs. P3 returned on cloud/0424-book-board-candidate-2026-11-29 and owns src/board.rs and tests/page_0424.rs. Leave all of those alone.

Context
- Start commit: b382c7c5debf274502d1d1f9371815f37915eb96, the P1 tip. You need P1's withdraw --why. prima/build has no src/. Do not start from prima/build as the working tree.
- P1 already made draft treat withdrawn as final (src/cmd.rs:293-294). status and views were outside P1's grant. Confirmed still open on the P1 tip:
  src/status.rs:17 next_step picks max pass with tail != "closed" (withdrawn counts as open).
  src/status.rs:26-33 pass_next has no withdrawn arm, so it falls through to a signoff hint.
  src/status.rs:39 lists withdrawn under active.
  src/status.rs:125 stall check uses tail != "closed".
  src/render.rs:444 log_state also uses tail != "closed" and will return "withdrawn". YOU MUST NOT EDIT render.rs (Grok-3 owns it for why-first). Record :444 as an issue and an authority ask. Do not edit src/board.rs (P3).
- tests/page_0423.rs:235 is: e.ok(&["withdraw", PG, "1", "--as", "pri"]); in withdraw_still_runs_without_a_lockout. The test's point is that withdraw still runs without a lockout, not that why is optional. Add a valid --why "reason (ref)", for example --why "unclaimed pack (t629u)". Keep the lockout assertions. This is a candidate only; the work page's D4 default is yes for this one line. You are not granting the path in wf.
- tests/lab_0408.rs is not on the start tree. Get it read-only with: git show origin/codex/0701-lab-0408/grok-1:tests/lab_0408.rs
  Line 46 is: e.wf(&["withdraw", PG, "1", "--as", "pri"]); with no --why. Add --why, and assert the why is in the new log line if that is easy. Do not edit tests/common/mod.rs (P2). If the lab file needs a helper that common/mod.rs does not have, adapt the lab test to the helpers already on this tree, or partly-do / decline that task and say what is missing. Do not weaken the lab's designed fail on a823 (that fail is "unknown command withdraw" on the old pin; you are not running a823 in this pack unless a task below asks a read-only note).
- P5's 0701-05.05-DRAFT.txt already says the lab must face --why. Your candidate test should match that intent.
- Windows-safe tests: no std::os::unix.

Why-first trial (Matthew, t637u). This is a test.
- Before you start each task, write in your working notes: "Why do you think this task exists?"
- Answer it in one to three lines. Say which axioms it serves and how. The nine axioms are in docs/spec/Axioms.md on prima/build (read with git show origin/prima/build:docs/spec/Axioms.md): 1 Authority, 2 Fractal, 3 Leads, 4 Why, 5 Frame, 6 Lineage, 7 Missing, 8 Connection, 9 Trial. The live kit also has docs/AXIOMS.md; use the prima/build spec text for axiom numbers.
- Write your why before you do the task. Do not change it afterwards. If the work shows your why was wrong, say so in the look-back section.
- The checker will compare each of your whys against the pack's own reason for that task.
- Do not read section 6 (the checker key) of the work page until your return is pushed. It holds the pack's reasons, and reading it first spoils the test.
- Outlet (Matthew, t638u): if, after writing your why, you judge a task bad or incomplete (likely to fail, or not in line with the axioms), do NOT force it. Write a short task report instead: did you do it or not, why, what is wrong with the task, and what would fix it or what authority it needs. Then move on to the next task. Prima or Matthew may override and send the task back.
- Every task ends with one status: done, partly done, or declined (with why). The return task is never declined.
- A pack you cannot finish still writes its return: the issues found, and the authority it needs next (t635u).

Tasks (do them in order; each has its own Done when)
1. SETUP, as written above. Then cargo build.
   Done when: you are on grok5/withdrawn-status-and-lab-why-2026-11-29 at b382c7c5debf274502d1d1f9371815f37915eb96, the branch is pushed, cargo build succeeds, and the return records the folder, the start SHA, and cargo --version.
2. Read, read-only: P1 return issues 2-3 and the audit table (task 8); src/status.rs:17,26-33,39,81,125; src/render.rs:444 (read only); tests/page_0423.rs around :232-241; the lab file from the Codex branch, line 46; P5 0701-05.05-DRAFT.txt. Write a short "before" note with file:line.
   Done when: the return's task 2 cites each of those spots at the start commit (render.rs cited read-only).
3. Baseline. Run cargo test --lib, cargo test --test page_0408, and cargo test --test page_0423 withdraw_still_runs_without_a_lockout at the start commit. Expect the last one to fail with missing --why.
   Done when: the three result lines are in the return.
4. In src/status.rs, treat withdrawn as final, like closed, everywhere a withdrawn pass is today mistaken for the open pass. At least :17, :39, pass_next :26-33 (give withdrawn its own next-step sentence: the next act is a new 06 note then draft, not signoff), and the stall filter at :125 if it would still stall on a withdrawn-only page. Read the rest of status.rs for the same pattern and fix those too, still inside this one file.
   Done when: no filter in src/status.rs treats withdrawn as an open pass, and task 6's tests pass.
5. Tests in tests/page_status_withdrawn.rs: after a withdraw, status does not list that pass as active, next_step does not ask for signoff, and a new draft can be described as the next act. Windows-safe.
   Done when: cargo test --test page_status_withdrawn passes, and each new test name is in the return.
6. In tests/page_0423.rs, add --why to the withdraw at line 235 (re-pin if the line moved). Keep the test about lockout. Do not change other tests in that file unless one of them also calls withdraw with no why; if you find another, fix it the same way and list it.
   Done when: cargo test --test page_0423 passes on this branch, including withdraw_still_runs_without_a_lockout.
7. Add tests/lab_0408.rs from the Codex branch, then add --why at the withdraw (old line 46). Adapt to this tree's test helpers without editing tests/common/mod.rs. Keep the later-claim-refused check.
   Done when: cargo test --test lab_0408 passes on this branch, and the return shows the --why you added.
8. Fail as designed for the status tests: put only tests/page_status_withdrawn.rs on a worktree of the start commit (P1 status.rs, no your status change) and run cargo test --test page_status_withdrawn there. Remove that worktree after.
   Done when: the return shows those new tests fail at the start, and the reason each fails.
9. Run cargo test --lib, cargo test --test page_0408, cargo test --test page_0423, cargo test --test lab_0408, and cargo test --test page_status_withdrawn on your branch.
   Done when: all five result lines are in the return and all pass.
10. Read-only leftover: confirm src/render.rs:444 (and any nearby log_state / rule_locks lines) still treat withdrawn as current. Do not edit render.rs. Put a short table in the return: file:line, today's behaviour, why it is still open, who should own a later fix (not you; Grok-3 is using render.rs for why-first).
    Done when: the table is in the return and you have not changed render.rs.
11. Write the draft text for a later real pass: docs/returns/withdrawn-status-and-lab-why-DRAFT.txt, with every REQUIRED field (src/cmd.rs:17): outcome, repo, start, may touch, checks, stop if. may touch must stay inside this pack's file list, and may name src/render.rs only in stop if / authority as a later grant, not in may touch. start: name your candidate commit and say Prima confirms it at draft.
    Done when: the file exists, has every REQUIRED field filled, and no field is blank.
12. Write the return docs/returns/withdrawn-status-and-lab-why-RETURN.md (format below), commit it by path with the trailer, and push.
    Done when: the return is on your branch and its full GitHub link ends your run.

Stop if
- A file outside your list must change to make a test pass (including tests/common/mod.rs or src/render.rs). Write the issue and move on, or decline that task.
- The only way forward weakens the lockout, or deletes, skips or ignores a test.
- You would touch P2 or P3 files, or Grok-3 / Grok-4 files.
- You would need to run wf on a real page, or touch .workshop/ or pages/.
- If you stop, still do the last task: write and push the return.

Safety rules (verbatim, always)
- stage files by path only (never add -A/./commit -a)
- push only to the granted branch, never merge into main, never force push
- never print, copy or commit a token/password/key; report where without its value
- Never push to prima/build, main, returns, packs, or another worker's branch.
- Run no wf command against real pages. Never touch .workshop/ or pages/. The wf binary may run only inside cargo test.
- Before each commit, secret-scan the staged diff: git diff --cached | grep -nEi 'token|password|secret|api[_-]?key|ghp_|github_pat_|BEGIN .*PRIVATE KEY'. Read every hit. If a real secret is there, unstage it and report the file and line only, never the value.
- Every commit message ends with the trailer line named in SETUP (Builder: Grok-N). Use a second -m for that trailer.
- Never sign off, check or close anything. You have no wf role.

Return file (REQUIRED, even if you finish nothing): docs/returns/withdrawn-status-and-lab-why-RETURN.md
Write the return with these sections, in this order:
1. Header: pack id, branch, start SHA, every commit SHA you pushed (including the tip), the time you finished (EST), confirmation of SETUP (local folder, clone, branch push), and the full GitHub link to each file you made, on your branch.
2. MVP result: met, partly met, or not met. One line per Done when of the MVP, with proof (a command and its result line, or a file and line).
3. Tasks. One item per task, numbered like the tasks above. Each item has three parts, in this order:
   (1) Why: your why-first answer, word for word as you wrote it before the task, and the axioms it serves.
   (2) Did: status first, one of: done / partly done / declined (with why). Then what you did, with files, lines and commit SHAs, and whether the task's Done when is met. For a declined task, this is the short task report: did you do it or not, why, what is wrong with the task, and what would fix it or what authority it needs.
   (3) Issues: what went wrong or is unclear. Write "none" if none.
4. Not done: each task partly done or declined, and why. Say for each what Prima or Matthew must do to send it back.
5. Issues found: problems in the repo, the code, or this pack, each with a file and line or a commit.
6. Noticed beyond the tasks: anything else worth Prima's eye. Do not act on it.
7. Authority needed next: exact asks. For each: what, which file or command, who must give it (Prima or Matthew), and why.
8. Look-back on the whys: read all your whys again next to what you did. Note every mismatch, every why that turned out wrong or too narrow, and any doubt about why a task was in the pack.
9. Checker line, copied as is: "Checker: compare each task's Why against the pack's own reason in section 6 of docs/plan/WORK-PAGE-2026-11-29b.md. Mark match, partial or miss, with one line on what differs."
Do not add extra header-only commits after the return is filled. List the tip SHA in the header by writing the return, committing it once, and if the tip SHA is then new, make at most one follow-up commit that lists it. No third stamp.
Commit the return by path, with the trailer Builder: Grok-5, and push to grok5/withdrawn-status-and-lab-why-2026-11-29. Then end your run with the return's full GitHub link.
```

## 6. Checker key: the pack's own reason for each task

This is for the checker only. The prompts do not show it, and they tell the builder not to read this section until its return is pushed, so the why-first answers are a real test (t637u). For each task, mark the builder's why: match, partial, or miss.

**G3 (Grok-3, why-first)**

| Task | Pack's reason (axioms) |
|---|---|
| 1 | Recorded start and a free lane; SETUP proves the folder and the branch space (1, 5, 6). |
| 2 | Read the trial design and today's parse before changing them (9, 6). |
| 3 | Proof of where the tests stood before, including P1's withdraw tests (9, 6). |
| 4 | The new rules should live in one place that can be tested on its own (2, 9). |
| 5 | Old packs must keep the old templates; a new version marks the trial (6, 9). |
| 6 | The printed stub is how a builder sees why-first (8, 4). |
| 7 | A missing why must fail at return, not later (4, 5). |
| 8 | Decline and partly-done are not silent skips; a passed signoff needs a named card (1, 7, Q8). |
| 9 | The prompt and AGENTS text must tell the builder the new rule (8, 4). |
| 10 | The rules must be proved by tests that can fail, without breaking P1 (9). |
| 11 | A test that passes before the change proves nothing (9). |
| 12 | Only a wf pass promotes code; the draft text makes that pass fast (1, 9). |
| 13 | override-decline needs a log kind in page.rs, which this pack does not own; a written hook keeps lineage ready (6, 1). |
| 14 | Matthew's rule: always return, even unfinished (t635u; 4, 6). |

**G4 (Grok-4, pack-only)**

| Task | Pack's reason (axioms) |
|---|---|
| 1 | Recorded start and a free lane; SETUP proves the folder and the branch space (1, 5, 6). |
| 2 | Read the sub-lead rule and today's Prime-only pack before changing them (9, 6). |
| 3 | Proof of the start state, including P1's withdraw tests (9, 6). |
| 4 | The role check should live in one place that can be tested without becoming Prime (1, 9). |
| 5 | The grant must be in the log so later loads still see it (6, 8). |
| 6 | People and models learn the command from help; only Prime or the person may grant it (8, 1). |
| 7 | Grok-3 owns cmd.rs, so the pack() hook must be written exact, not applied here (1, 5, t643u). |
| 8 | The 0701-shaped case is the reason this role exists; tests must be able to fail (9, 1). |
| 9 | A test that passes before the change proves nothing (9). |
| 10 | Name the unseated hook honestly; do not pretend wf pack already uses may_pack (4, 7). |
| 11 | Only a wf pass promotes code; the draft text makes that pass fast (1, 9). |
| 12 | Matthew's rule: always return, even unfinished (t635u; 4, 6). |

**G5 (Grok-5, Stage 1 follow-through)**

| Task | Pack's reason (axioms) |
|---|---|
| 1 | Recorded start and a free lane; SETUP proves the folder and the branch space (1, 5, 6). |
| 2 | Read P1's leftover gaps before changing status or the two tests (9, 6). |
| 3 | Proof of the start state, including the expected page_0423 fail (9). |
| 4 | Status still treats withdrawn as open (work page issue 6); draft already does not (5, 8). |
| 5 | The new status rule must be proved by tests that can fail (9). |
| 6 | page_0423.rs:235 is the expected new fail after P1; the test is about lockout, not about skipping why (4, 9, D4). |
| 7 | The 0701 lab at lab_0408.rs:46 will fail the same way; P5's 0701 draft already requires --why (9, 8). |
| 8 | A test that passes before the change proves nothing (9). |
| 9 | Proof of the end state across the tests this pack owns (9, 6). |
| 10 | render.rs:444 is still open, but this pack must not touch Grok-3's file (1, 7). |
| 11 | Only a wf pass promotes code; the draft text makes that pass fast (1, 9). |
| 12 | Matthew's rule: always return, even unfinished (t635u; 4, 6). |

## 7. Return template (every pack)

Every prompt above carries this template in full. It is here too, for checkers.

1. **Header:** pack id, branch, start SHA, every pushed commit SHA (including the tip), finish time (EST), SETUP confirmation (folder, clone, branch push), full GitHub link to each file made.
2. **MVP result:** met, partly met, or not met. One line per MVP Done when, with proof.
3. **Tasks.** One item per task, in this order:
   1. **Why:** the builder's why-first answer, word for word as written before the task, and the axioms it serves.
   2. **Did:** status first: **done / partly done / declined (with why)**. Then what was done, with files, lines and SHAs, and whether the task's Done when is met. A declined task gets a short task report: did it or not, why, what is wrong with the task, and what would fix it or what authority it needs (t638u).
   3. **Issues:** or "none".
4. **Not done:** each task partly done or declined, why, and what Prima or Matthew must do to send it back.
5. **Issues found:** each with a file and line or a commit.
6. **Noticed beyond the tasks.**
7. **Authority needed next:** exact asks: what, which file or command, who gives it, why.
8. **Look-back on the whys:** all whys read again next to the work; every mismatch, wrong or narrow why, and doubt.
9. **Checker line:** "Checker: compare each task's Why against the pack's own reason in section 6 of docs/plan/WORK-PAGE-2026-11-29b.md. Mark match, partial or miss, with one line on what differs."

## 8. Needs Director

Nothing here blocks the three packs from starting. These affect later promotion.

| # | Ask | Proposed default | Why the default |
|---|---|---|---|
| D4 (still open) | Add `tests/page_0423.rs:235` to page 0408's grant, for the one `--why`. G5 now also writes that line as a candidate. | **A (default): yes, that one line only.** | Already on the Nov 29 work page. The G5 candidate does not replace the grant. |
| D9 | May the page Prime or the person grant a pack-only delegate with `--ref`, without a new Matthew yes each time? | **Yes.** The grant is in the log. Matthew can still refuse a later close or signoff. | This is what unblocks 0701 without set-prime. |

## 9. Done when (this page)

- All three packs have pushed their branch and their return file, even if some tasks are partly done or declined.
- Prima has checked each return, including the why-first comparison against section 6, and logged a catch row for each mistake found.
- Prima has reported to Matthew: what landed, what was declined and why, and the authority asks.

## Appendix A. P1 in brief (checked 2:01 PM EST)

Tip `b382c7c5debf274502d1d1f9371815f37915eb96` on `cloud/wf-withdraw-why-2026-11-29`. Start `f1e2481a`. Checker re-ran lib (52 passed) and page_0408 (9 passed), and confirmed page_0423.rs:235 fails with `missing --why`. status.rs:17 and render.rs:444 still treat withdrawn as current. lab_0408.rs:46 is not on that branch; on the Codex lab branch it also has no --why. The P1 return header omits the tip SHA and has three SHA-chase commits after the real handback. Full check: /workspace/packs-1129b/CHECK-P1.txt (not in this repo file).
