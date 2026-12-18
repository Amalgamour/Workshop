# PLAY — workstation board (Step 1)

For Matthew on **WHITE01** (Windows 10, PowerShell, repos under `D:\Git\`).  
Branch: `cursor/ws-tui-step1`. Framing only (t813u).

## Build (PowerShell)

```powershell
cd D:\Git\Workshop
git fetch origin
git checkout cursor/ws-tui-step1
git pull origin cursor/ws-tui-step1
cargo build --release
# binary: target\release\workstation.exe
```

Linux:

```bash
git checkout cursor/ws-tui-step1
cargo build --release
# binary: target/release/workstation
```

## Download Windows binary (no Rust needed)

Prerelease asset:

https://github.com/Amalgamour/Workshop/releases/download/ws-tui-step1-0.1.0/workstation.exe  

Release page: https://github.com/Amalgamour/Workshop/releases/tag/ws-tui-step1-0.1.0  

```powershell
cd D:\Git\Workshop
# after download, or:
Invoke-WebRequest -Uri "https://github.com/Amalgamour/Workshop/releases/download/ws-tui-step1-0.1.0/workstation.exe" -OutFile ".\workstation.exe"
$env:WORKSTATION_ROOT = "."
.\workstation.exe
```

Or use the cargo build path above (needs [rustup](https://rustup.rs)).

## Run the board

```powershell
cd D:\Git\Workshop
# shop files are created under the current folder (or WORKSTATION_ROOT)
$env:WORKSTATION_ROOT = "."
.\target\release\workstation.exe
```

You should see a full-screen board: columns **OPEN / ASSIGNED / BLOCKED / DONE**, a task detail pane, and:

```text
workstation> █
```

Type `help` and press Enter for every command and key.

## 5-minute walk

### 1) Make a task

```text
workstation> new Hash the return file for smoke
```

Sample:

```text
created t0001 — Hash the return file for smoke
P4 / S3 / T1  (K4)  Exact compare / hash is script work
```

The level card comes from `shop/level-rules.txt` (level 4 rule table).

### 2) See the level card

```text
workstation> show t0001
```

Sample:

```text
id: t0001
title: Hash the return file for smoke
status: open
levels: P4 / S3 / T1  (K4)  Exact compare / hash is script work
source: rule:hash
file: shop/tasks/t0001.json
```

### 3) Assign (label only — Step 2 will hand off)

```text
workstation> assign t0001 script
```

Sample:

```text
assigned t0001 → script (label only; SEAM-STEP2)
```

The card moves to **ASSIGNED**.

### 4) Block

```text
workstation> block t0001 verify failed locally
```

The card moves to **BLOCKED**. Climb automation is Step 3.

### 5) Close

```text
workstation> close t0001
```

The card moves to **DONE**.

### 6) Levels sheet

```text
workstation> level
```

Prints levels 0–4 and how climb works (toward 0).

### 7) Open the ledger in Notepad

```powershell
notepad .\shop\ledger.jsonl
notepad .\shop\tasks\t0001.json
notepad .\shop\level-rules.txt
```

Every change is an append line in `ledger.jsonl` plus a pretty JSON task file.

## Unsure levels

If no rule matches:

```text
workstation> new Invent a new biome system for the world book
```

You see: *unsure, would ask level 3 then 1* — then set by hand:

```text
workstation> setlevel t0002 1 0
```

## Quit

```text
workstation> quit
```

## Grammar walk (unchanged)

Still available; not the board:

```powershell
cd D:\Git\Workshop\demo\workstation\practice\worker
$env:WORKSTATION_ROOT = "."
..\..\..\target\release\workstation.exe walk
```

## Demo capture (no full screen)

```powershell
$env:WORKSTATION_ROOT = "D:\Git\Workshop\play-demo"
mkdir $env:WORKSTATION_ROOT -Force
.\target\release\workstation.exe board --demo-play
```

## What Step 1 does not do

- Hand off to a script or LM Studio (Step 2)
- Auto-climb blocked work or level-0 popup (Step 3)
