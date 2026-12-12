# Using workstation on your machine

Plain words for a person running **workstation** locally with Codex (or another model) as the worker. Framing only—no locks yet (t813u).

## Install and build

You need **Rust** ([rustup](https://rustup.rs)) and **Git**.

```bash
git clone -b workstation https://github.com/Amalgamour/Workshop.git
cd Workshop
cargo build --release
# binary: target/release/workstation
```

| OS | Status in this agent environment |
| --- | --- |
| **Linux** | **Tested** (build + `workstation walk` + `check.py`). |
| **macOS** | Not tested here. Same `cargo build` path; use Unix paths in config. |
| **Windows** | Not tested here. Use `target\release\workstation.exe`. Prefer forward slashes or escaped backslashes in `.ws/config.json` paths. Avoid mixing `\` with JSON escape issues—double-backslash or use `/`. |

**ASSUME-S1-WIN-1:** Windows path separators in `grammar_pack` / `packs_root` may need `/` form until someone reports a break. The binary uses `std::path::Path` (OS-native), so absolute Windows paths should work if JSON is valid.

## Point a local Codex worker at a pack

1. Make a worker folder (any empty directory you own).
2. Copy a config:

```json
{
  "worker": "codex-local",
  "role": "builder",
  "grammar_pack": "path/to/pack.tg.json",
  "packs_root": "packs",
  "face05": { "page": "10.10.10.9091", "pass": 1 }
}
```

Save as `.ws/config.json` inside the worker folder.  
`grammar_pack` is the **template pack** the walk runs (D169).  
`face05` names the pass folder under `packs/pages/<page>/05.NN/` for the `FF.return` tail.

3. Tell Codex (or the model):

- Working directory = that worker folder.
- Run: `WORKSTATION_ROOT=. /path/to/workstation walk`  
  (Windows: `set WORKSTATION_ROOT=.` then `workstation walk`.)
- Answer every `>` prompt. Type **`stop`** to pause; run again and choose resume.
- On **blocked**, fill the **report** fields (`attempted`, `verdict`, `body`)—required (core design §2c).

## What the worker types

Typical success item:

1. Confirm sign-in (`yes`).
2. Outcome text for the item.
3. `yes` = completed (no requests).
4. Optional insight: empty / `reason` / `issue`.

Blocked item: after `no` → `blocked` → why → optional axiom → one-line label → report `attempted` / `verdict` / `body`.

## Where the return lands

| File | Role |
| --- | --- |
| `.ws/outbox/return.tg.json` | Filed tg-0.1 return |
| `.ws/outbox/PUSH-STUB.json` | Reminder that compute/person pushes (not the walk) |
| `packs/pages/<page>/05.NN/FF.return` | Face 05 **tail** (same JSON; not a new faced page) |
| `packs/pages/<page>/05.NN/log.jsonl` | Pass log (`return`, optional `report-override`) |
| `.ws/sessions/` | Stop/resume state |
| `.ws/sign-in.log` | Sign-in history |
| `.ws/folder-view.json` | Rebuildable scan |

Check:

```bash
python3 docs/design/template-grammar/check.py \
  --pack path/to/pack.tg.json \
  --return .ws/outbox/return.tg.json
```

## How it gets pushed

**ASSUME-S1-PUSH:** Commit the worker outputs (at least `FF.return`, `log.jsonl`, and/or outbox return) and push to branch **`codex/work`**.

Example:

```bash
git checkout -B codex/work
git add packs/pages/<page>/05.NN/FF.return packs/pages/<page>/05.NN/log.jsonl
git commit -m "codex return for <page> 05.NN"
git push -u origin codex/work
```

Prime/intake later pulls that branch. The binary does **not** push for you (WS-D9: compute pushes on the routine path).

## Prime override of a report

```bash
workstation report-override \
  --page 10.10.10.9091 --pass 1 --item w01 \
  --decision accept_report \
  --note "Honor blocked report; fix grant next pass" \
  --as yourname
```

Must run with `WORKSTATION_ROOT` pointing at the worker folder that holds `.ws/config.json` and the packs tree.

## Do not

- Do not edit page files by hand when using the legacy page path; use workstation commands.
- Do not treat a **lab** result on `bench` as a Stage 1 pass.
- Do not claim Director criterion 11 (his walkthrough)—only he closes that.
