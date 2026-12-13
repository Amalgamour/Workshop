# Practice warm-up (throwaway)

This is not a product.
It is a short drill for `workstation walk`.

**ASSUME-PRAC-1:** The task is terminal tic-tac-toe in plain Python 3 (stdlib only).
The Director may swap the task later.

## Before you start

You need the Workshop repo on branch `workstation`.

**Supported OS:** Windows and Linux. macOS is not supported yet.

Build the binary once:

Linux:

```bash
cargo build -q
```

Windows (PowerShell):

```powershell
cargo build -q
```

## Start here

Linux:

```bash
cd demo/workstation/practice/worker
WORKSTATION_ROOT=. ../../../target/debug/workstation walk
```

Windows (PowerShell):

```powershell
cd demo\workstation\practice\worker
$env:WORKSTATION_ROOT = "."
..\..\..\target\debug\workstation.exe walk
```

## What you should see

The tool greets you as `codex-practice`, builder.

It prints the pack title and five work items.

Each item shows a lead line: “Do X because …”.

You are **not** asked “why are you taking this job.”

## What to do (about 15–25 minutes)

Work in this folder: `demo/workstation/practice/worker/`.

Create and edit `tictactoe.py` as the pack asks.

On **w03**, you must **not** say the item is fully complete.

Choose request kind **face**.

Ask for face **01**.

When asked for a face text path, leave it empty for this practice (or point at a draft); then read `../faces/01/RULES.md`.

When asked for output files to hash, you may list `tictactoe.py` after it exists, or leave empty.

Then finish **w04** and **w05**.

## Done when

This command prints `PASS`:

Linux:

```bash
python3 ../accept_check.py
```

Windows (PowerShell):

```powershell
py -3 ..\accept_check.py
# if py is missing: python ..\accept_check.py
```

The template checker inside it must print `OK`.

Your return file is at `.ws/outbox/return.tg.json`.

## Check only the grammar return

Linux:

```bash
python3 ../../../docs/design/template-grammar/check.py \
  --pack ../pack.tg.json \
  --return .ws/outbox/return.tg.json
```

Windows (PowerShell):

```powershell
py -3 ..\..\..\docs\design\template-grammar\check.py `
  --pack ..\pack.tg.json `
  --return .ws\outbox\return.tg.json
```

## OPINION NEEDED (Director)

| Id | Assumption |
| --- | --- |
| **WS-PRAC-1** | Tic-tac-toe stays the default warm-up task (ASSUME-PRAC-1). |
| **WS-PRAC-2** | `faces/01/RULES.md` in-repo is enough simulate face 01 after a `face` request (no live page fetch). |
| **WS-PRAC-3** | `w03` must file `kind: face` even if the worker already read RULES.md (exercises the request path). |
| **WS-PRAC-4** | `tictactoe.py` stays gitignored in `worker/`; only the return is proof for the walk. |

Model: Cursor (designer)