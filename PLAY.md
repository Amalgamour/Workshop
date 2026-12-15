# PLAY — workstation core-loop TUI (t944u / t947u)

For Matthew on **WHITE01** (Windows 10, PowerShell, `D:\Git\Workshop`).  
Branch: `cursor/ws-tui-core-loop-2026-12-15`. Framing only (t813u).  
Same commands for a person and for a model (t939u). Board rows are **page / 05.NN / wNN** — no `shop/`, no `t0001`.

## Build (PowerShell)

```powershell
cd D:\Git\Workshop
git fetch origin
git checkout cursor/ws-tui-core-loop-2026-12-15
git pull origin cursor/ws-tui-core-loop-2026-12-15
cargo build --release
# binary: target\release\workstation.exe
```

Linux:

```bash
git checkout cursor/ws-tui-core-loop-2026-12-15
cargo build --release
# binary: target/release/workstation
```

## Download Windows binary (no Rust needed)

Prerelease (tag must equal the shipped tip SHA — verify on the release page):

- Release: https://github.com/Amalgamour/Workshop/releases/tag/ws-tui-core-loop-0.2.0  
  (tag target SHA `d79ed08185bb16b56bf37f9f1ed1ad661aa1511f` — verify on the release page)
- Direct exe: https://github.com/Amalgamour/Workshop/releases/download/ws-tui-core-loop-0.2.0/workstation.exe

```powershell
cd D:\Git\Workshop
Invoke-WebRequest -Uri "https://github.com/Amalgamour/Workshop/releases/download/ws-tui-core-loop-0.2.0/workstation.exe" -OutFile ".\workstation.exe"
```

## Run the session (practice pack)

Optional: copy the sample game file (worker `*.py` is gitignored):

```powershell
Copy-Item ..\tictactoe.sample.py .\tictactoe.py
```

```powershell
cd D:\Git\Workshop\demo\workstation\practice\worker
$env:WORKSTATION_ROOT = "."
..\..\..\target\release\workstation.exe
# or downloaded: ..\..\..\..\workstation.exe
```

Linux:

```bash
cd demo/workstation/practice/worker
cp ../tictactoe.sample.py ./tictactoe.py   # optional
WORKSTATION_ROOT=. ../../../target/release/workstation
```

You should see plain text (scrollable), then:

```text
workstation: Guided TUI session (plain text). Same commands for person and model (t939u).
workstation: Type help for the full command list. Type stop to pause.
workstation: You are codex-practice, builder. Right? (yes / no)
```

Type `yes`. If asked to resume, type `no` for a fresh board.

Sample board (addresses are page / pass / wNN):

```text
[codex-practice/builder] BOARD  page 90.50.10.1701  pass 05.01  pack practice-01 …
OPEN                 CLAIMED              BLOCKED              DONE
w01 Create tictact…  …
  90.50.10.1701 / 05.01 / w01  [OPEN]  Create tictactoe.py with board print
      why: Do create the file and print_board first because …
      Level 4 script, if blocked 3 search, then 1 LLM — …
```

Prompt:

```text
[codex-practice/builder] workstation>
```

## Guided walk — sample screens for every feature

### 1) Full help (scroll — not a clipped box)

```text
workstation> help
```

Sample (first lines):

```text
workstation — guided TUI session (t918u / t939u / t944u)
========================================================
Person and model use the SAME commands. Everything prints as plain text.
…
  show pack | show links | show job | show board
  answers | levels | walk | claim wNN | stop
```

### 2) show pack

```text
workstation> show pack
```

```text
[codex-practice/builder] PACK practice-01 tic-tac-toe warm-up
goals:
  - Run workstation walk start to finish on your machine
  …
done-when: return.tg.json checks OK and accept_check.py prints PASS
grant: demo/workstation/practice/worker/,demo/workstation/practice/faces/
next: show board | show job w01
```

### 3) show links

```text
workstation> show links
```

```text
[codex-practice/builder] LINKS
root: .
pack: ./../pack.tg.json
.ws: ./.ws
outbox: ./.ws/outbox
face05: 90.50.10.1701 / 05.01
next: show pack | show board
```

### 4) show job (why, goal, done-when, level card)

```text
workstation> show job w01
```

```text
[codex-practice/builder] JOB 90.50.10.1701 / 05.01 / w01
name: Create tictactoe.py with board print
status: OPEN
why: Do create the file and print_board first because …
goal: File path; print_board shows a 3x3 grid
done-when: …
Level 4 script, if blocked 3 search, then 1 LLM — Print a fixed layout is script work
next: work w01   or   walk
```

### 5) levels (plain words)

```text
workstation> levels
workstation> levels --list-kinds
```

```text
Levels (Director numbering)
0 Director — person decides
…
4 script — cheapest: named script or hash check
Rules file: ./.ws/level-rules.txt
(ASSUME-WS-LEVELS-1: seated page 90.50.10.1801 not on this branch yet)
```

### 6) Claim → board moves

```text
workstation> claim w01
workstation> show board
```

```text
[codex-practice/builder] claimed w01. Next: work w01  or  walk
…
  90.50.10.1701 / 05.01 / w01  [CLAIMED]  Create tictactoe.py with board print
      holder: codex-practice
```

### 7) answers (before and after work)

```text
workstation> answers
```

Before walk: shows claimed flags. After walk: shows filed item answers from the return.

### 8) walk — real return path (request / report inside)

```text
workstation> walk
```

Sign in again (`yes`). For each item: outcome, `yes` if complete.  
On **w03**: `no` → request kind `face` → face `01` → empty path for request-only.  
Hashes optional; insight empty.

When finished:

```text
[codex-practice/builder] walk finished. Board refreshed.
workstation: Face 05 return logged as tail FF.return …
```

```text
workstation> show board
```

```text
  90.50.10.1701 / 05.01 / w01  [DONE]  …
  …
  90.50.10.1701 / 05.01 / w05  [DONE]  …
```

Return file: `demo/workstation/practice/worker/.ws/outbox/return.tg.json`  
Face 05: `demo/workstation/practice/packs/pages/90.50.10.1701/05.01/FF.return`

Checker:

```powershell
py -3 ..\accept_check.py
```

Expect: `PASS`

### 9) Refusal names accepted form + next step

```text
workstation> blarg
```

```text
[codex-practice/builder] refused: unknown command 'blarg'. Accepted form: help — next: show board
```

### 10) who / stop

```text
workstation> who
workstation> stop
```

```text
[codex-practice/builder] actor=codex-practice role=builder
[codex-practice/builder] stopped. Session: .\.ws\sessions\tui-….json
```

Close framing (shows actor; not blocked yet — t944u):

```text
workstation> close 90.50.10.1701 1
```

```text
[codex-practice/builder] close invoked by codex-practice (role builder) — framing shows actor; non-Prime not blocked yet (t944u).
```

## How to watch a model drive it

1. Record the **terminal screen** (Windows: Xbox Game Bar / OBS). Linux redo proof: agent artifact `ws-core-loop-0.2-model-drive.mp4` (+ short GIF `ws-core-loop-0.2-model-drive.gif`).
2. Point the model at `demo/workstation/practice/worker` with `WORKSTATION_ROOT=.`.
3. Tell it: run `workstation` (no args), answer sign-in `yes`, use only printed commands (`help`, `show board`, `claim wNN`, `walk`, …).
4. You watch the same stdout — every line is prefixed `[actor/role]`; the board columns change after claim and after walk.

Optional person view: `workstation session --screen` reprints the board after each command (still plain text; models use the default session).

## Cargo path (Windows)

```powershell
cd D:\Git\Workshop
cargo build --release
# → target\release\workstation.exe
```

## What this is not

- Not the Step 1 `shop/` board (PR #66) — layout reference only; do not merge that branch.
- No locks/guards (t813u). Close shows who acted; non-Prime close is not blocked yet (t944u).
