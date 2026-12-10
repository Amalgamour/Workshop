# Phase 1 notes — newcomer walkthrough (Dec 10)

These notes are the raw record from following `docs/plan/wf-work/HOWTO.md` and the practice scripts on a clean checkout. The polished report is `WALKTHROUGH.md` (written in a later phase). Raw terminal text is in `transcripts/`.

Clean checkout: `/home/ubuntu/newcomer-workshop`, branch `cursor/wf-work-session-2026-12-09`, commit `180d292ad50fed8731697539d3bbaed93e930c5f`. That commit matches `origin/cursor/wf-work-session-2026-12-09` after fetch. This machine is Linux. Matthew's machine is Windows. PowerShell here is pwsh 7.5.4, not Windows PowerShell 5.1.

## What a newcomer was told to do

1. `cd D:\Git\Workshop`, fetch, checkout `cursor/wf-work-session-2026-12-09`.
2. Set `CARGO_TARGET_DIR` to `target-builder` and `cargo build --release -p wf`.
3. Run `.\docs\plan\wf-work\run-practice.ps1` (or the ExecutionPolicy Bypass form).
4. Type the quick-start answers, then the later sample tables for `wf build` and `wf work`.
5. View with `wf show` and `wf verify`. Finish with lockout, check, signoff, close. Build again and answer `06 note?`.

## What worked

- `cargo build --release -p wf` finished in about 6 seconds. One warning: field `size` on `WorkItem` is never read. The build still asks `Size?`.
- `setup-practice.ps1` under pwsh succeeded. `setup-practice.sh` succeeded. `setup-practice-build.ps1` succeeded.
- `run-practice.ps1` set up the kit and started `wf work`.
- The `wf build` sample table matched the prompts, including Enter for the repo folder and the start branch.
- The `wf work` sample table matched the prompts on the kit after `wf build`, including Pack review.
- The default (old-shape) kit asked the same work questions except Pack review.
- `stop` saved `.workshop/work-sessions/10.10.10.9091.05.01.json`. The next run asked `Resume where you stopped? (yes / no)`. After a stop in the middle of typing, the next run showed the saved line and `Add more typed words (blank line ends).` Both lines landed in `docs/practice.md`.
- Check, signoff, and close succeeded when the names followed the HOWTO (`chk` then `pri`).
- The second `wf build` asked `06 note? >` before the pack overview. The note is in `pages/10.10.10.9091/06.md`.

## Stuck points

1. The folder in step 1 is `D:\Git\Workshop`. `cd` to that path failed on this machine. The HOWTO does not say "use the folder where you cloned Workshop."

2. Steps 2 and 3 are PowerShell. Pasted into bash, `$env:CARGO_TARGET_DIR = "target-builder"` becomes a missing command, and the exit code is still 0, so it looks like it worked. `CARGO_TARGET_DIR` stays unset. The backslash path `.\docs\plan\wf-work\run-practice.ps1` becomes `.docsplanwf-workrun-practice.ps1` because bash eats the backslashes. Git Bash on Windows will do the same. The Linux line (`bash docs/plan/wf-work/setup-practice.sh`) is easy to miss, and it does not start `wf work`.

3. The HOWTO says the Windows steps are untested.

4. If `WF_ROOT` is not set, sign-in still runs, then wf says `no page 10.10.10.9091 under ./pages/10.10.10.9091`. It does not mention `WF_ROOT`. The HOWTO's warning about `WF_ROOT` is not in the error.

5. The job text says to read `docs/AXIOMS.md`, `docs/DESIGN.md`, and kit `AGENTS.md`. The practice game repo has `src/a.rs` and an empty `docs/` (later only the file you typed). It has no `AGENTS.md`. The printed hashes match the Workshop checkout (`docs/AXIOMS.md`, `docs/DESIGN.md`, `AGENTS.md` at the repo root), not the game folder. The job also says the repo is `game`. Those are two different folders. `AGENTS.md` for the pass says: if a source cannot be opened, stop and tell Prime. A careful newcomer stops. `wf verify` still says `links 4 hold` even when run from `/tmp`.

6. Two ways to work. The HOWTO says stay in `wf work` and type answers. The job box and pass `AGENTS.md` say claim by hand, copy `RETURN-TEMPLATE.md`, commit, and run `wf return`. The session already claimed the pass when you typed yes. A newcomer who obeys "Read first" leaves the prompts and tries the other path.

7. Closing the window does not save a session. It leaves `pages/<page>/.wf-lock`. The next run says another wf command is writing that page, and that you may remove the file if nothing is running. The HOWTO never mentions the lock file. After a kill, the prompt is `Continue this pack?` not `Resume where you stopped?`. Resume words appear only when a session file exists (you typed `stop`).

8. The quick-start list (name, role, page, yes, then "follow each job") does not name the real questions. `Why does this job exist?`, the note questions, design review, and pack-typo are only in the later table, and that table is labeled for the kit after `wf build`. The first kit from `run-practice.ps1` asks most of those questions too, but not Pack review.

9. After lockout, wf says `Next: wf try-out <page> before work`. That line has no `--as`. Running it fails: `say who you are: --as <name>`. The HOWTO's next command is `wf check`, not `wf try-out`.

10. `wf show <page> 06` does not show face 06. It says `no pass 05.06`. The note is only in `pages/<page>/06.md`. The HOWTO does not say how to read the note back. The second note prints as `- [] second pass note`. The setup note prints as `- [note] practice note`.

11. You type role `worker`. Status records the claim as `builder`. `wf` with no arguments says see `README.md`. README calls that person a Builder, not a worker.

12. You pick kind `write`. The pack stores `kind: write`. The job screen says `JOB 1 of 2 build`.

13. `wf build` adds a second job you did not type (`w02` Closing note). You see it in the draft before `Seal it?`. The HOWTO says a template 5 pack includes a note. It does not say the tool writes that job for you.

14. After seal, wf says `Publish skipped (check out the packs branch and run wf publish-pack if needed).` Then it says the pack is ready. "Skipped" sounds like a failure. Publish is not in the practice steps.

15. Enter at `Start branch or commit (main)?` starts the next pass from `main`, not from the last return. `docs/new.md` from 05.01 is not on `main`. During the 05.02 build the file list still showed `docs/new.md`, because the checkout was still on the 05.01 branch. The 05.02 branch does not exist until someone claims.

16. `06 note?` does not say that a short sentence is enough. The HOWTO does not give sample words.

17. `Pack-typo (none or wNN | blocking=yes/no | note: ...)?` is a small language. The HOWTO says type `none`. If the pack really has a typo, the prompt is the only pattern.

18. Design review asks which files you compared. The practice game has no design files. Any words are accepted. Pass `AGENTS.md` says stop. The prompt and the pass file disagree.

19. `wf` with no arguments prints a long command list (halt, intake, publish-pack, unclaim, elevate, observe, and more). The HOWTO does not define them.

20. `wf show <page> 01 --full` shows the return, which is what the "View the return" step wants. `01` looks like face 01. Help says `NN` is the pass. The tool's own done line says `wf show <page> 05.01` (no `--full`).

21. A bad status word is clear: `Pick one of: done, partly-done, declined, need, blocked.` A wrong build name is clear: `only the prime (pri) ... not Matthew`. Checking your own work is clear, but only after lockout: `the builder may not check its own work`. Without lockout the error is only `lockout first`.

22. `y` is accepted for `Take it?` and `File it?`. The prompt says `yes / no`. The HOWTO says type `yes`. This did not block the path. It is a word mismatch.

23. The return puts a second typed line in the middle of the `w01` line, so the summary looks broken. The file on disk is fine (`line one` then `line two`).

24. The setup script's own last lines tell you to run `run-practice.ps1` again. That command deletes the kit, including a stopped session. The HOWTO warns you. The script does not.

25. On this machine `git init` creates `master`, then the script creates `main`, and that works. If Git is set so `git init` already creates `main`, `git checkout -b main` fails. Windows PowerShell 5.1 does not stop the script when a program exits non-zero. The kit can end up on the wrong branch while the pack says `start: main`. Not run on real Windows. See phase 3.

## Prompts actually shown

Sign-in for both `wf work` and `wf build`:

- `Sign in.`
- `Name? >`
- `Role? >`
- `Which page? >`

`wf work` on a fresh issued pack:

- `Take it? (yes / no) >`
- `Why does this job exist? >`
- `Type your words for this document item (blank line ends).` then `>`
- `How did it go? done / partly-done / declined / need / blocked >`
- `What did you do? >`
- `Any issues? >`
- Note job: `What were you doing? >`, `What did not work? >`, `What did you learn? >`, `Where did you stop? >`, `What comes next? >`
- `What did you notice? >`
- `What is not done? >`
- `Anything unprompted? >`
- `Anything that did not fit? >`
- `Design review (files compared and result)? >`
- `Pack review (whys and responses)? >` (only the new-shape pack from `wf build`)
- `Pack done summary? >`
- `Pack-typo (none or wNN | blocking=yes/no | note: ...)? >`
- `File it? (yes / no) >`

After `stop`:

- `Resume where you stopped? (yes / no) >`
- `Add more typed words (blank line ends).` then `>`

After a killed session (claim saved, no session file):

- `Continue this pack? (yes / no) >`

`wf build`:

- `Outcome (do)? >`
- `Stop if? >`
- `May touch? (comma-separated paths, or pick by number) >` after a numbered grant list
- `Checks? >`
- `Done when? >`
- `Repo folder (game)? >`
- `Start branch or commit (main)? >`
- `Kind?  build / write / prove / judge >`
- `Title? >`
- `Reason? >`
- `How? >`
- `File? (path or number) >` (numbered file list only when docs already have files)
- `Size? >`
- `Done when? >`
- `Check? >`
- `Another item? (yes / no) >`
- `Seal it? (yes / no) >`
- After a closed pass: `06 note? >` then the same overview

## Transcript index

| File | What it is |
|---|---|
| `transcripts/phase1-transcript.txt` | Literal paste failures, pwsh setup, show, verify, finish-the-loop |
| `transcripts/phase1-build.log` | `cargo build --release -p wf` |
| `transcripts/run-stop-1.txt` | `run-practice.ps1` then `stop` |
| `transcripts/run-wf-work-discover5.txt` | Old-shape `wf work` through file |
| `transcripts/run-wf-build-discover1.txt` | First `wf build` with the sample table |
| `transcripts/run-wf-work-after-build.txt` | `wf work` on that kit |
| `transcripts/run-wf-build-second.txt` | Second build, `06 note?` |
| `transcripts/run-bad-answers.txt` | Extra typed line, bad status word, `y` at File it |
| `transcripts/run-wrong-name.txt` | Build as Matthew, not pri |
| `transcripts/run-take-y.txt` | `y` at Take it |
| `transcripts/run-bad-page.txt` | Page `9091` |
| `transcripts/phase1-probes3.txt` | Same person may not check; verify from other folders |
