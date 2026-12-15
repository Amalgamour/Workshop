# WORKSTATION-RETURN-GEMINI.md

## 1. Your reading of the workstation

The workstation (`ws`) is the place where a worker or model sits to do work.
It replaces `wf` as a guided CLI for running work.
The compute stays in charge of files, state, and checks.
Matthew is never a manual gear in the loop.
A model gets full pieces of work sized to its context window.
It can pause with `stop` and resume later without losing answers.
The page log stays the single source of truth.
Nothing in this design overrides existing rulings or changes repo files yet.

## 2. A proposed core-design outline

| Area | Proposed outline |
|---|---|
| Workspace setup | Give each worker folder a clear layout with standing prompts and config. |
| Pack pull and pin | Pull issued packs into a known spot and check their hash before running. |
| Folder scan and save | Scan active pages and write a rebuildable save file from the log. |
| Sign-in and context | Read assigned name and folder first, keep manual sign-in for dev, and size work to context. |
| Guided session loop | Show goal, links, rules, and pieces clearly; let the model answer and use `stop`. |
| Return and push | Build the return with compute fields filled, then push to the granted branch outside the chat loop. |

## 3. Conflicts with recorded decisions

| Decision / item | What conflicts | Which side to keep |
|---|---|---|
| `t828u` ("No non-interactive mode for now") vs `t848u`/`t849u` (running models / Cursor staying running) | A model that stays running or runs in a tool loop may need structured input/output alongside interactive text. | Keep `t828u` standing until Matthew rules; do not add non-interactive modes unless ruled. |
| Stage 2 sign-in / punch-clock rulings (`D145`–`D150`, `WO-PUNCH-CLOCK-01`) vs `t849u` ("punch clock is gone") | Older Stage 2 docs still mention a punch clock and local server while `t849u` says the punch clock is gone. | Keep existing rulings standing until Matthew rules in step 2 file updates. |
| Showing "exact location" vs `CD-D40`, `D42`, `D43`, `D51` (hiding addresses from models) | Telling a model an exact folder or address can clash with hiding addresses in later stages. | Keep `CD-D40`/`D42`/`D43`/`D51` standing; treat visible paths as temporary construction aid only. |
| `HOWTO.md` PowerShell steps for Matthew vs `t816u` (Matthew is never a gear) | Asking Matthew to run PowerShell steps treats him as a gear in the workflow. | Keep `t816u` standing; remove manual command steps for Matthew during updates. |

## 4. Risks

| Risk | How to catch it |
|---|---|
| Stale save file drifts from the log | Always rebuild the save file from the log on check. |
| Hash mismatch runs a changed pack | Stop immediately and report the mismatch before starting work. |
| Wrong folder or name writes bad actor data | Confirm folder and assigned name at sign-in before claiming. |
| Push fails and loses session work | Save local return and session state before any push attempt. |
| Hand-out and hand-back drift apart | Generate both from the same template source. |

## 5. Answers to the open points (section 20 of this file)

| # | Open point | Design input |
|---|---|---|
| 1 | Piece size | Start with a safe default size; fit a whole pack when context allows; fall back to smaller job groups if it exceeds budget. |
| 2 | Workspace layout | Keep standing prompts, pulled packs, save file, and resume state in clear subfolders under the worker folder, matching the git clone layout. |
| 3 | Landing place and pinning | Land pulled packs in a fixed per-pass folder, verify the hash on load, and halt with a clear message on mismatch. |
| 4 | Save file | Use a simple structured file (such as JSON) as a rebuildable cache of active pages, pack states, pulled commit, and missing links. |
| 5 | Deeper search | Check local save file first, then check local/pulled repo state, then escalate to compute search; state plainly if work is not found. |
| 6 | Sign-in | Read assigned name and role from folder config (like `.wf/config.json`) first, and allow manual sign-in flags/prompts for dev testing. |
| 7 | Claims | Report local claim state now, and flag possible cross-machine overlap when intake or remote state shows another claim. |
| 8 | Push | Run push as a separate compute step to the granted branch only, keeping local commits and answers safe if offline or blocked. |
| 9 | Templates | Render from live kit templates now while keeping the hand-out/hand-back field shape ready for `00.00.02` once seated. |
| 10 | Screen content | Print goal, links, `may touch`, checks, `done when`, commands, and exact verbatim text for hash-locked `PROMPT.md` and `AGENTS.md`. |
| 11 | Commands | Keep the six listed commands (`help`, `show pack`, `show links`, `show job`, `answers`, `stop`) and show exact valid formats on every refusal. |
| 12 | Fully filled return | Let compute fill pack hash, commit, changed files, and check results; only the model fills `why`, work notes, status, and pack review. |
| 13 | Unsure outlet | Let `help` and `answers` guide usage, and let `need`, `blocked`, or `declined` record a clear `why` without forcing a bad task. |
| 14 | Running while it works | Keep a long-lived session open across jobs on the same branch so context stays warm while `ws` manages each step. |
| 15 | Names | Add `ws` alongside `wf` first, keep `wf` working for existing downloads, and switch defaults only after transition is ready. |
| 16 | Stage 2 | Treat Stage 2 sign-in as lightweight local worker identity without the punch clock, leaving door locking for later. |
| 17 | Smallest loop | Start with one folder, one issued pack, sign-in, guided work + `stop`/resume, local return filing, and simple push. |

## 6. Questions for Matthew (only if no ruling covers them)

No new questions are needed right now.
Rulings and sections checked: `t851u`, `t852u`, `t849u`, `t848u`, `t847u`, `t845u`–`t846u`, `t840u`, `t839u`, `t832u`, `t828u`, `t823u`, `t816u`, `t813u`, `t746u`, `t743u`, `t724u`, `t706u`, `t657u`–`t662u`, `t653u`, `t649u`–`t651u`, `t637u`–`t638u`, `t626u`, `t533u`, `t530u`, `t492u`–`t493u`, `t400u`–`t402u`, `D2`, `D10`, `D139`, `D141`, `D143`, `D145`–`D150`, `D152`, `D156`, `CD-D34`, `CD-D38`, `CD-D40`, `CD-D42`, `CD-D43`, `CD-D51`, `C1`, `P1`–`P3`, and all open points in section 20.