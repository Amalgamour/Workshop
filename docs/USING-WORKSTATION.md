# Using workstation on your machine

For a person running **workstation** with a local Codex worker.  
Supported now: **Windows** and **Linux**. macOS is **not supported yet**.

**Default (t918u / t939u / t944u):** with no args, `workstation` opens the **guided plain-text session** (`workstation>`). Same commands for a person and a model. The grammar walk stays available as `workstation walk`.

For the core-loop board (page / 05.NN / wNN), Windows exe, and “watch a model” steps, use **[PLAY.md](../PLAY.md)** on branch `cursor/ws-tui-core-loop-2026-12-15` (or the tip that carries PLAY.md).

## Install and build

Need **Rust** ([rustup](https://rustup.rs)) and **Git**.

### Linux

```bash
git clone -b workstation https://github.com/Amalgamour/Workshop.git
cd Workshop
cargo build --release
# binary: target/release/workstation
```

### Windows (PowerShell)

```powershell
git clone -b workstation https://github.com/Amalgamour/Workshop.git
cd Workshop
cargo build --release
# binary: target\release\workstation.exe
```

Or download a **Windows binary**:

- Core-loop prerelease: https://github.com/Amalgamour/Workshop/releases/tag/ws-tui-core-loop-0.1.0 (`workstation.exe`)
- Or CI artifact from https://github.com/Amalgamour/Workshop/actions/workflows/workstation-os.yml — newest green run, artifact **`workstation-windows-latest`**.

| OS | Status |
| --- | --- |
| **Linux** | Supported — proven in CI / agent runs. |
| **Windows** | Supported — proven in CI (`windows-latest`) when the workflow runs. |
| **macOS** | Not supported yet. |

**Paths:** In `.ws/config.json`, prefer forward slashes (`../pack.tg.json` or `demo/workstation/practice/pack.tg.json`).  
`WORKSTATION_ROOT=.` is supported: the walk turns `.` into the real worker directory before applying `..` segments, so a pack path like `../pack.tg.json` still resolves.

## Practice pack (recommended first run)

Prefer the **session** (no args). Inside it: `help`, `show board`, `claim w01`, then `walk` for the grammar return path. Details and sample screens: **[PLAY.md](../PLAY.md)**.

### Linux

```bash
cargo build -q
cd demo/workstation/practice/worker
WORKSTATION_ROOT=. ../../../target/debug/workstation
# or explicit grammar walk only:
# WORKSTATION_ROOT=. ../../../target/debug/workstation walk
# when done:
python3 ../accept_check.py
```

### Windows (PowerShell)

```powershell
cargo build -q
cd demo\workstation\practice\worker
$env:WORKSTATION_ROOT = "."
..\..\..\target\debug\workstation.exe
# or explicit grammar walk only:
# ..\..\..\target\debug\workstation.exe walk
# when done:
py -3 ..\accept_check.py
# if py is missing: python ..\accept_check.py
```

Point **local Codex** at `demo\workstation\practice\worker` as the working directory.  
Tell it to run `workstation` with no args, answer sign-in `yes`, and use only the printed session commands (or run `walk` inside the session).  
On **w03**, choose request kind **face** and face **01** (see `PRACTICE.md`).

## Point Codex at any pack

1. Make a worker folder.
2. Put `.ws\config.json` (Windows) or `.ws/config.json` (Linux):

```json
{
  "worker": "codex-local",
  "role": "builder",
  "grammar_pack": "path/to/pack.tg.json",
  "packs_root": "packs",
  "face05": { "page": "10.10.10.9091", "pass": 1 }
}
```

3. Run walk from that folder with `WORKSTATION_ROOT` / `$env:WORKSTATION_ROOT` set to `.` (dot root is fine with `../` pack paths).
4. Type **`stop`** to pause; run again and choose resume.
5. On **blocked**, fill report fields (`attempted`, `verdict`, `body`).
6. On a **face** request, you may give a path to face text; the walk writes `packs/pages/<page>/<01-08>/FACE.md` (needs `face05.page` in config).
7. Optional pack field **`verify`**: a shell command the walk runs and logs on the pass log. If it exits non-zero, the item is **blocked + report**, not done.
8. Optional pack field **`outputs`**: file paths; the walk stores sha256 on the return. You can also list extra paths when prompted.

Queued (not built yet): see `docs/plan/WORKSTATION-QUEUED.md`.

## Where the return lands

| File | Role |
| --- | --- |
| `.ws/outbox/return.tg.json` | Filed return |
| `.ws/outbox/PUSH-STUB.json` | Reminder to push |
| `packs/pages/<page>/05.NN/FF.return` | Face 05 tail |
| `packs/pages/<page>/05.NN/log.jsonl` | Pass log |
| `.ws/sessions/` | Stop/resume |

## Push (local Codex)

**ASSUME-S1-PUSH:** push returns on branch **`codex/work`**.

```powershell
git checkout -B codex/work
git add packs/pages/<page>/05.NN/FF.return packs/pages/<page>/05.NN/log.jsonl
git commit -m "codex return"
git push -u origin codex/work
```

## Report override

```powershell
.\target\release\workstation.exe report-override `
  --page 10.10.10.9091 --pass 1 --item w01 `
  --decision accept_report `
  --note "Honor blocked report" `
  --as yourname
```

## Do not

- Do not treat a **lab** on `bench` as a Stage 1 pass.
- Do not claim Director criterion 11 for him.
