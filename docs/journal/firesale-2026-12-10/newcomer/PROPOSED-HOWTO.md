# wf practice — start here (proposed)

This is a draft for Matthew. It does not replace `docs/plan/wf-work/HOWTO.md`. It is the same practice, with the stuck points from the Dec 10 walkthrough filled in.

Use **Windows PowerShell** (the blue window), not Git Bash and not Command Prompt. The blocks below are PowerShell. If you paste them into Git Bash, the backslashes disappear and `$env:` is not a command.

You need `git` and `cargo` on the path. Close this file's practice folders before you run the setup a second time.

## 0. Your folder

The steps use the folder where you cloned Workshop. It may not be `D:\Git\Workshop`. In the examples below, that folder is the current folder.

```powershell
cd C:\path\to\Workshop
git fetch origin cursor/wf-work-session-2026-12-09
git checkout cursor/wf-work-session-2026-12-09
```

`git checkout` does not download new commits if you are already on that branch. If `git fetch` printed new commits, run `git pull` as well.

## 1. Build wf

```powershell
$env:CARGO_TARGET_DIR = "target-builder"
cargo build --release -p wf
```

A warning that `size` is never read is fine. The build still asks `Size?` later. The program is `target-builder\release\wf.exe`.

## 2. One command for `wf work`

From the Workshop folder:

```powershell
powershell -ExecutionPolicy Bypass -File .\docs\plan\wf-work\run-practice.ps1
```

That builds a practice folder named `practice-wf-work`, then starts `wf work`.

Running it **again deletes that folder**, including a stopped session. The script's own last lines tell you to run it again. Do not. To come back, use the resume block in section 4.

If delete fails ("access denied" or "in use"), close anything that has that folder open, delete `practice-wf-work` yourself, then run the command again.

## 3. What the first session asks

Sign in as the worker, not as Prime. Prime on this practice page is `pri`.

| Prompt | Type |
|---|---|
| `Name?` | `Matthew` |
| `Role?` | `worker` |
| `Which page?` | `10.10.10.9091` |
| `Take it? (yes / no)` | `yes` |

The log will call this claim a **builder** even though you typed `worker`. Both words mean the person doing the pass. `builder` is the role name in `docs/DESIGN.md`. `worker` is the word this practice uses at sign-in. Either is accepted here.

Then job 1 (`Write docs/practice.md line one`):

| Prompt | Type |
|---|---|
| `Why does this job exist?` | any short sentence |
| `>` after "Type your words" | one or more lines, then a blank line |

A blank line ends the typed words. The word `stop` on its own line ends the session instead. Do not type `stop` as a line of the document.

| Prompt | Type |
|---|---|
| `How did it go?` | `done` |
| `What did you do?` | any words |
| `Any issues?` | `none` |

Job 2 is a note. Answer in short words:

| Prompt | Type |
|---|---|
| `What were you doing?` | any words |
| `What did not work?` | any words, or `nothing` |
| `What did you learn?` | any words |
| `Where did you stop?` | any words |
| `What comes next?` | any words |

Then the whole pack:

| Prompt | Type |
|---|---|
| `What did you notice?` | `none` |
| `What is not done?` | `none` |
| `Anything unprompted?` | `none` (means "nobody asked me to do this") |
| `Anything that did not fit?` | `none` (the file stores this as `overflow`) |
| `Design review (files compared and result)?` | see the note below |
| `Pack done summary?` | any words |
| `Pack-typo ...?` | `none` |
| `File it? (yes / no)` | `yes` |

This first kit does **not** ask `Pack review`. That question appears only after `wf build` (section 6).

`How did it go?` accepts only `done`, `partly-done`, `declined`, `need`, or `blocked`. Any other word is refused, and the line is asked again.

`yes` and `no` are the words to type. A single `y` was also accepted in the walkthrough. Type the full word.

### Design files

The job text says to read `docs/AXIOMS.md`, `docs/DESIGN.md`, and `AGENTS.md` in "the kit folder". On this practice page those files are in the **Workshop folder you cloned**, not in `practice-wf-work\game`. The `game` folder is the small repo for the pass. It starts with only `src\a.rs`.

For the design-review line, this is an honest answer:

```text
compared Workshop docs/AXIOMS.md and docs/DESIGN.md; the game folder has neither
```

`wf verify` can say the links hold even when you are not looking at those files. Open the two files in the Workshop folder yourself.

### Do not follow the job box's other path

After you type `yes` at `Take it?`, wf has already claimed the pass and made the branch. Stay in the prompts until `File it?`.

The printed job also says to copy `RETURN-TEMPLATE.md`, commit by hand, and run `wf return`. That is the other way. This practice uses the prompts. Mixing the two is how people get stuck.

### Words you can ignore on the way in

Setup prints `Next: wf try-out ... before work`. That is not your next step. `try-out` also needs `--as <name>`, which that line leaves out.

After `File it?`, a line may say `Publish skipped`. For this practice that is normal. You are not pushing to the `packs` branch.

## 4. Stop, resume, and a closed window

Type `stop` at a prompt to leave. Answers are saved in `practice-wf-work\.workshop\work-sessions\`.

Come back with the **same** folder. Do not run `run-practice.ps1` again.

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
$wf = (Get-Content .\practice-wf-work\.wf-path.txt).Trim()
& $wf work
```

Type the name, role, and page again. If a session was saved, the next prompt is `Resume where you stopped? (yes / no)`. Type `yes`. If you stopped while typing the document, wf shows the saved lines and lets you add more, then a blank line.

If the window was closed without `stop`, the next run may say another wf is writing the page, and name `pages\10.10.10.9091\.wf-lock`. If no wf is running, delete that file, then start `& $wf work` again. The prompt is then `Continue this pack? (yes / no)`, not the resume question. Typed answers from the killed window are gone. The claim is still yours.

If you see `no page 10.10.10.9091 under .\pages\...`, `WF_ROOT` is not set. Use the three lines above. The error does not say `WF_ROOT`.

## 5. Look at the return

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
$wf = (Get-Content .\practice-wf-work\.wf-path.txt).Trim()
& $wf show 10.10.10.9091 05.01
& $wf show 10.10.10.9091 01 --full
& $wf verify 10.10.10.9091
```

`05.01` is the pass, not face 05. `01` with `--full` is also the pass return, not face 01. To read Prime's notes (face 06), open `practice-wf-work\pages\10.10.10.9091\06.md`. `wf show ... 06` looks for a pass numbered 06 and says there is none.

## 6. `wf build` (Prime)

Do not use `practice-wf-work` for this. That page already has a pack. Use the no-pack kit:

```powershell
powershell -ExecutionPolicy Bypass -File .\docs\plan\wf-work\setup-practice-build.ps1
$env:WF_ROOT = Join-Path $PWD "practice-wf-build"
$wf = (Get-Content .\practice-wf-build\.wf-path.txt).Trim()
& $wf build
```

Sign in as `pri`. The role can be `prime`. Any other name is refused: only `pri` may build on this page.

| Prompt | Type |
|---|---|
| `Name?` | `pri` |
| `Role?` | `prime` |
| `Which page?` | `10.10.10.9091` |
| `Outcome (do)?` | `Make a doc` |
| `Stop if?` | `none` |
| `May touch?` | `2` (the list shows `2. docs/`) |
| `Checks?` | `file-exists:docs/new.md` |
| `Done when?` | `checks pass` |
| `Repo folder (game)?` | Enter |
| `Start branch or commit (main)?` | Enter |
| `Kind?` | `write` |
| `Title?` | `Write doc` |
| `Reason?` | `learn` |
| `How?` | `type words` |
| `File?` | `docs/new.md` |
| `Size?` | `small` |
| `Done when?` | `exists` |
| `Check?` | `file-exists:docs/new.md` |
| `Another item?` | `no` |
| `Seal it?` | `yes` |

`docs/` is empty, so `File?` has no numbered list. Type the path.

`Kind?` offers `build / write / prove / judge`. The pack stores `write`. The later job screen says `build`. That is the same step. The design pictures use `build`, `prove`, `judge`, and `note`, and do not use `write` as its own kind.

Before `Seal it?`, the draft shows a second job you did not type: a closing note. Every pack from `wf build` ends with that note. Leave it.

Enter at the start branch means the pass starts from `main`. It does not include files committed only on the previous pass branch.

`wf build` does not save a mid-session stop. Finish it in one sitting.

`Publish skipped` at the end is normal here.

### Then `wf work` on that same kit

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-build"
$wf = (Get-Content .\practice-wf-build\.wf-path.txt).Trim()
& $wf work
```

| Prompt | Type |
|---|---|
| `Name?` | `Matthew` |
| `Role?` | `worker` |
| `Which page?` | `10.10.10.9091` |
| `Take it?` | `yes` |

Job 1 is the doc. Same pattern as section 3 (why, typed lines, blank line, `done`, what you did, issues). Job 2 is the note (the five note questions).

The whole-pack questions match section 3, plus one more:

| Prompt | Type |
|---|---|
| `Pack review (whys and responses)?` | any words (your whys, and that the pack's reason was `learn`) |

Then `Pack done summary?`, `Pack-typo` = `none`, and `File it?` = `yes`.

## 7. Check, sign off, close

The checker must not be the person who claimed the pass. You claimed as `Matthew`. Use `chk`. Prime is `pri`.

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-build"
$wf = (Get-Content .\practice-wf-build\.wf-path.txt).Trim()
$page = "10.10.10.9091"

& $wf lockout $page 05 --reason check --as chk
& $wf check $page 1 --note "looks fine" --as chk
& $wf release $page --as chk

& $wf lockout $page 05 --reason signoff --as pri
& $wf signoff $page 1 --outcome passed --note "practice loop ok" --as pri
& $wf close $page 1 --as pri
& $wf release $page --as pri

& $wf show $page 05.01
& $wf status $page
& $wf verify $page
```

If you skip `lockout`, wf says `lockout first`. If `Matthew` tries to check, wf says the builder may not check its own work.

The lockout line may say `Next: wf try-out`. Your next command is `check` or `signoff`, as in the block above.

## 8. A second pack

Run `& $wf build` again as `pri`. After the page id, wf lists the closed pass and asks:

```text
06 note? >
```

Type one sentence. An empty note is refused. The sentence is appended to face 06. Read it in `pages\10.10.10.9091\06.md`. Then the same pack questions as section 6 start, for pass `05.02`.

If `docs\` already has files, `File?` shows a numbered list. You may type the number or a path.

## Linux

Same build, then the shell scripts. They do not start the prompts for you.

```bash
cd /path/to/Workshop
git fetch origin cursor/wf-work-session-2026-12-09
git checkout cursor/wf-work-session-2026-12-09
CARGO_TARGET_DIR=target-builder cargo build --release -p wf
bash docs/plan/wf-work/setup-practice.sh
export WF_ROOT="$PWD/practice-wf-work"
"$PWD/target-builder/release/wf" work
```

For build, use `bash docs/plan/wf-work/setup-practice-build.sh` and `WF_ROOT=$PWD/practice-wf-build`. The answers are the same tables as above.
