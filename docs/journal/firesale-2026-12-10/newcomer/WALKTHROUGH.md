# Newcomer walkthrough — Dec 10 fire sale

## Summary

I played a newcomer who had only the HOWTO. I followed it on a clean checkout of `cursor/wf-work-session-2026-12-09` at `180d292a`, then compared every prompt to the stage2 designs and the decisions index, then reviewed the PowerShell scripts. No wf code was changed. The original HOWTO was not edited.

Commits on `firesale/newcomer-walkthrough-2026-12-10`:

| Commit | What |
|---|---|
| `5ec491d4` | Phase 1 transcript and stuck-point notes |
| `2eb2bd6d` | Phase 2 prompt words vs the designs |
| `126476cc` | Phase 3 PowerShell 5.1 review |
| `dbc11787` | Phase 4 walkthrough and proposed HOWTO |
| `3f0abf87` | Phase 5 glossary |
| this commit | Extra phase (the job box's manual path) and this summary |

Tests: `cargo test -p wf` on that checkout finished with exit 0. 26 suites, **384 passed, 0 failed, 0 ignored**. That is the existing suite. This branch adds no tests, because it adds no code. The practice runs are the transcripts below.

Findings, short:

- PowerShell pasted into Git Bash breaks before wf starts. The Windows scripts did run under PowerShell 7.5.4.
- The quick-start list does not name the real questions. The later sample table is labeled for a different kit.
- Forgetting `WF_ROOT` says the page does not exist.
- The practice game folder does not contain the design files the job tells you to open. `wf verify` still says the links hold.
- `stop` resumes with `Resume where you stopped?`. Closing the window leaves `.wf-lock` and then asks `Continue this pack?`.
- Role `worker` is stored on the claim as `builder`. Kind `write` is shown as `build`.
- The happy path (build, work, check, signoff, close, second build with `06 note?`) works when you use the sample answers.
- The job box's hand path (`wf claim`, commit, `wf return`) does not work from those words alone. See the extra phase.

Questions for Matthew:

1. Which face-name list should the HOWTO teach? D24 (law, schema, tasks), the tool (`agents card`, `dev space`, `work`), or pack design v5 (goal and frame, why, packs)? Suggested default: teach the words the tool prints. Do not change the tool in this pass. Details in `PHASE2-WORDS.md`.

2. Should `Kind?` keep offering `write`? The design kinds are `build`, `prove`, `judge`, `note`. After you type `write`, the job screen says `build`. Suggested default: a later pass offers `build / prove / judge` and still accepts `write` as another spelling. No code change here.

3. Should the printed job box keep the hand claim and `wf return` lines? Following them hits `lockout first`, no pass branch, and `fetch it first` on a kit with no remote. `wf work` does those steps. Suggested default: a later pass changes the box so it points at `wf work`. This fire sale only records it.

## How the walkthrough was run

I followed only `docs/plan/wf-work/HOWTO.md` and the practice scripts, on a clean checkout of `cursor/wf-work-session-2026-12-09` at `180d292a`. The checkout was `/home/ubuntu/newcomer-workshop`. This machine is Linux. Matthew's machine is Windows. PowerShell here was 7.5.4, not Windows PowerShell 5.1.

Raw terminal text is in `transcripts/`. Notes by phase: `PHASE1-NOTES.md`, `PHASE2-WORDS.md`, `PHASE3-POWERSHELL.md`. The rewritten start page is `PROPOSED-HOWTO.md`. The word list is `GLOSSARY.md`.

## What got stuck

These are the places a newcomer stops, in the order they hit them.

### The first three commands assume one machine

Step 1 says `cd D:\Git\Workshop`. That path does not exist here.

```text
cd: D:\Git\Workshop: No such file or directory
```

Step 2 is PowerShell. Pasted into bash, it does not set the variable, and the exit code is still 0:

```text
bash: line 1: :CARGO_TARGET_DIR: command not found
CARGO_TARGET_DIR=<unset>
```

The one-command path uses backslashes. Bash deletes them:

```text
bash: line 1: .docsplanwf-workrun-practice.ps1: command not found
```

Git Bash on Windows does the same. The HOWTO's Linux line is easy to miss, and it only runs setup. It does not start `wf work`.

The HOWTO says the Windows steps are untested. Under pwsh 7.5.4 they did run. See phase 3.

### Forgetting WF_ROOT

Sign-in still happens. Then:

```text
wf: no page 10.10.10.9091 under ./pages/10.10.10.9091
```

The error does not mention `WF_ROOT`. The HOWTO does, one screen above. A newcomer who trusts the error goes looking for a missing page.

### Two sets of instructions

`wf work` claims the pass when you type `yes`. The job text it tells you to read says something else: copy the return template, commit by hand, and run `wf return`. The pass `AGENTS.md` says the same, and it says to stop if `docs/AXIOMS.md` or `docs/DESIGN.md` cannot be opened.

Those files are not in `practice-wf-work/game`. Their hashes match the Workshop checkout (`docs/AXIOMS.md`, `docs/DESIGN.md`, `AGENTS.md`). `wf verify` still says `links 4 hold` when run from `/tmp`.

A careful newcomer stops. The prompts will accept any design-review sentence and continue.

### The quick start does not list the questions

The early list is: name, role, page, yes, then "follow each job". The first real question is:

```text
Why does this job exist? >
```

That sentence, the five note questions, design review, and pack-typo are only in the later table. That table is labeled for the kit after `wf build`. The first kit (`run-practice.ps1`) asks most of them too. It does not ask Pack review. The later table includes Pack review. Using the later table on the first kit makes you wait for a question that never comes.

### Stop is not the same as closing the window

`stop` prints:

```text
Stopped. Your answers are saved. Run wf work again on this page to resume.
```

The next run asks `Resume where you stopped? (yes / no)`. After a stop in the middle of typing, it showed the saved line and `Add more typed words (blank line ends).` Both lines were in `docs/practice.md`:

```text
line one
line two
```

Killing the window left `pages/10.10.10.9091/.wf-lock` and no session file. The next run said:

```text
wf: another wf command is writing this page (.../.wf-lock exists). If none is running, remove that file.
```

After the file was removed, the prompt was `Continue this pack?`, not the resume question. The HOWTO never mentions the lock file or that second prompt.

### Words that change

You type role `worker`. The status feed says the claim is `builder`.

You type kind `write`. The job screen says `JOB 1 of 2 build`. The pack line still contains `kind: write`. Pack design v5 (stage2, not seated) has kinds `build`, `prove`, `judge`, `note`. It does not have `write`. Details are in `PHASE2-WORDS.md`.

### The "next" line is not the next practice step

After lockout:

```text
locked face 05. Next: wf try-out 10.10.10.9091 before work.
```

Running that line as printed fails:

```text
wf: say who you are: --as <name> (or set WF_AS)
```

The HOWTO's next command is `wf check`, not `wf try-out`.

`wf show 10.10.10.9091 06` does not show face 06:

```text
wf: no pass 05.06 on this page
```

The 06 note is in `pages/10.10.10.9091/06.md`. The second note rendered as `- [] second pass note`. The setup note rendered as `- [note] practice note`.

### What was clear

These errors told the truth in one sentence:

```text
Pick one of: done, partly-done, declined, need, blocked.
wf: refused: only the prime (pri) or the page-set sub-lead (none) may build on this page, not Matthew
wf: refused: the builder may not check its own work
wf: refused: lockout first
```

`y` was accepted at `Take it?` and at `File it?`. The prompt says `yes / no`. It did not block the path.

## What worked when the answers matched the tables

Build:

```text
Finished `release` profile [optimized] target(s) in 6.31s
```

One warning: `WorkItem.size` is never read. `Size?` is still asked.

`setup-practice.ps1`, `setup-practice-build.ps1`, and `setup-practice.sh` all finished. `run-practice.ps1` started `wf work`.

`wf build` with the HOWTO sample table sealed and issued `05.01`. The prompts matched the table, including Enter for the repo folder and the start branch. An empty `docs/` showed no file list. Typing `docs/new.md` worked.

`wf work` on that kit filed the return. Checks passed (`file-exists:docs/new.md: ok`). This kit did ask `Pack review (whys and responses)?`.

The finish block (lockout, check, signoff, close, show, status, verify) all exited 0. Status then said Prime should write a 06 note. The next `wf build` asked `06 note? >` before the pack overview, then issued `05.02`.

`Publish skipped` printed after each seal. The following line said the pack was ready. For this practice, skipped means you are not pushing the `packs` branch.

## Extra phase — the job box's other path

The job text says claim by hand, copy the return template, commit, and run `wf return`. I did that on a fresh kit. Full notes: `EXTRA-MANUAL-PATH.md`. Transcript: `transcripts/extra-manual-return.txt`.

`wf claim` without a lockout:

```text
wf: refused: lockout first
```

After a lockout taken from `wf` help, claim succeeded and still did not create `pass/10.10.10.9091.05.01`. That sentence ("I made your branch") is only printed by `wf work`. The hand commit landed on `main`. Then:

```text
wf: return refused (recorded): branch pass/10.10.10.9091.05.01 not found (fetch it first)
```

This kit has no remote. "Fetch it first" does not say to run `wf work`.

## Transcript index

| File | What it shows |
|---|---|
| `transcripts/phase1-transcript.txt` | Literal paste failures, show, verify, the finish loop |
| `transcripts/phase1-build.log` | The cargo build |
| `transcripts/run-stop-1.txt` | `run-practice.ps1`, then `stop` |
| `transcripts/run-wf-work-discover5.txt` | First kit, `wf work` through `File it?` |
| `transcripts/run-wf-build-discover1.txt` | First `wf build` |
| `transcripts/run-wf-work-after-build.txt` | `wf work` after that build |
| `transcripts/run-wf-build-second.txt` | `06 note?` and pass 05.02 |
| `transcripts/run-bad-answers.txt` | Extra typed line, a bad status word, `y` at File it |
| `transcripts/run-wrong-name.txt` | Build as Matthew |
| `transcripts/phase3-ps-tests.txt` | CRLF pack, UTF-16 pack, BOM, read-only delete |
| `transcripts/extra-manual-return.txt` | Job-box claim and `wf return` |
