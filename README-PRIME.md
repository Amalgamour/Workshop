# Prime bootstrap (workstation / ws)

You are setting up a **new project book** on this machine. You only need this file and the `ws` (or `workstation`) program. Nothing here names paths inside any other repository.

## What you have

- `ws` or `workstation` — the same program (`ws` on Windows is `ws.exe`).
- This README.

## Step 1 — Create the book (this pass)

In an **empty folder** that will hold the project (not inside the executable’s source tree unless you intend that):

```bash
ws init --project-name YOUR_PROJECT --person YOUR_NAME --prime YOUR_NAME --title "First page" --as YOUR_NAME
```

On Windows PowerShell, use the same flags with `ws.exe` or `workstation.exe`.

This creates:

- `.ws/book.json` — project name and page addressing mode (`plain` by default).
- `.ws/config.json` — session hints for the guided CLI.
- `pages/p000001/` — first page (plain counter IDs: `p000001`, `p000002`, …).

To use Workshop-style addresses (`DD.SS.BB.PPPP` bands) instead, add `--workshop` to `init` (only when the project is explicitly a Workshop book).

Check the log chain:

```bash
ws verify p000001
```

You should see a line saying the log chain holds.

## Step 2 — Open the guided session

From the same folder:

```bash
ws
```

No arguments starts the **plain-text guided session** (board lines are page / pass / worker). Inside the session, `help` lists commands. Use `walk` for the grammar walk when you need it.

Write goals on faces **01** and **04**, then **draft**, **pack**, **issue** work using the existing subcommands (`face-write`, `draft`, `pack`, …). Every write needs `--as YOUR_NAME` (or set `WORKSTATION_AS`).

*Coming in a later pass:* a dedicated guided step to author the core design from the core template; `stage add`, `job add`, and `assign`; hiding lockout/release in prompts; one combined worker return format; `pull` for worker folders; `workstation book` workbook export.

## Step 3 — Workers (this pass, manual)

Workers still use the same binary and session. A worker needs a page address, an issued pass, and claim rights on that pass. Assigning jobs by name and pulling job folders is **coming in a later pass**.

## Environment variables

| Variable | Meaning |
|----------|---------|
| `WORKSTATION_ROOT` or `WF_ROOT` | Book root (default: current directory) |
| `WORKSTATION_AS` or `WF_AS` | Your actor name for `--as` |

## Build from source (optional)

If you have Rust installed (1.85+; CI uses current stable):

```bash
cargo build --release
# binaries: target/release/ws and target/release/workstation
```

## Verify you are done with this pass

1. `ws init` succeeded in an empty folder.
2. `ws verify p000001` (or the address printed by `init`) passes.
3. `ws` starts the session without error.

Stop here for pass 1. Do not assume commands that are marked “coming in a later pass” exist yet.