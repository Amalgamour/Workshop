# PLAY — workstation core-loop TUI (t944u)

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

Prerelease asset (tag points at the real commit):

- Release: https://github.com/Amalgamour/Workshop/releases/tag/ws-tui-core-loop-0.1.0 (target commit `046510a65f2a34b1114740bb99b73a9069ad3680`)
- Direct exe: https://github.com/Amalgamour/Workshop/releases/download/ws-tui-core-loop-0.1.0/workstation.exe

```powershell
cd D:\Git\Workshop
Invoke-WebRequest -Uri "https://github.com/Amalgamour/Workshop/releases/download/ws-tui-core-loop-0.1.0/workstation.exe" -OutFile ".\workstation.exe"
```

## Run the session (practice pack)

```powershell
cd D:\Git\Workshop\demo\workstation\practice\worker
$env:WORKSTATION_ROOT = "."
# if you built with cargo:
..\..\..\target\release\workstation.exe
# or the downloaded exe from repo root:
# ..\..\..\..\workstation.exe
```

Linux:

```bash
cd demo/workstation/practice/worker
WORKSTATION_ROOT=. ../../../target/release/workstation
```

You should see plain text (scrollable), then:

```text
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

## Guided walk (sample screens)

### 1) Full help (scroll the console — not a clipped box)

```text
workstation> help
```

### 2) Show pack / one job

```text
workstation> show pack
workstation> show job w01
```

Sample job:

```text
[codex-practice/builder] JOB 90.50.10.1701 / 05.01 / w01
name: Create tictactoe.py with board print
why: Do create the file …
done-when: …
Level 4 script, if blocked 3 search, then 1 LLM — …
next: work w01   or   walk
```

### 3) Claim an item (board moves)

```text
workstation> claim w01
workstation> show board
```

`w01` appears under **CLAIMED**. Actor stays on every line.

### 4) Do the work (grammar walk — real return path)

```text
workstation> walk
```

Sign in again when asked (`yes`). For each item: answer the outcome, `yes` if complete (on **w03** say `no` → request kind `face` → face `01` → empty path), hash paths optional, insight empty.

When the walk finishes:

```text
workstation> show board
```

Completed items show under **DONE** / blocked under **BLOCKED**. Return file:

`demo/workstation/practice/worker/.ws/outbox/return.tg.json`

Face 05 tail (when configured):

`demo/workstation/practice/packs/pages/90.50.10.1701/05.01/FF.return`

### 5) Stop / quit

```text
workstation> stop
```

Session saves under `.ws/sessions/`. Or `quit` to leave.

## How to watch a model drive it

1. Open a terminal recording (asciinema, or PowerShell `Start-Transcript` + a screen recorder).
2. Point the model at this worker folder with `WORKSTATION_ROOT=.`.
3. Tell it: run `workstation` (no args), answer sign-in `yes`, use only the printed commands (`help`, `show board`, `claim wNN`, `walk`, …).
4. You read the same stdout — every line is prefixed `[actor/role]`.

Optional person view: `workstation session --screen` reprints the board after each command.

## Cargo path (Windows)

```powershell
cd D:\Git\Workshop
cargo build --release
# → target\release\workstation.exe
```

## What this is not

- Not the Step 1 `shop/` board (PR #66) — layout reference only; do not merge that branch for this job.
- No locks/guards (t813u). Close shows who acted; non-Prime close is not blocked yet (t944u).
