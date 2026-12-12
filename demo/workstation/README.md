# Workstation guided CLI (framing)

Product name: **workstation** (D168).
The **real program** is the guided tg-0.1 grammar walk inside the `workstation` binary (D167). Framing only — no locks or hardening (t813u).

## Run (binary — preferred)

```bash
cargo build -q
cd demo/workstation/loop-worker
WORKSTATION_ROOT=. ../../../target/debug/workstation walk
```

## `.ws/` layout (WS-P1)

| Path | Role |
| --- | --- |
| `.ws/config.json` | `worker`, `role`, `grammar_pack`, optional `packs_root` + `face05` `{page, pass}` |
| `.ws/folder-view.json` | Rebuildable scan (ready pack, packs root, sessions, outbox) |
| `.ws/sessions/` | Stop/resume state (WS-O12) |
| `.ws/outbox/return.tg.json` | Filed tg-0.1 return |
| `.ws/outbox/PUSH-STUB.json` | Delivery stub (compute pushes later — WS-O7) |
| `.ws/sign-in.log` | Append-only sign-in lines (WS-O2) |
| `.ws/prompts/` | Standing prompts (reserved) |
| `work/` | Optional work checkout |

Face 05 return is a **real tail** `packs_root/pages/<page>/05.NN/FF.return` plus a `log.jsonl` `return` line — never a new faced page (D169 / ASSUME-FACE05-2).

Type **`stop`** at any `>` prompt to pause; run again and choose resume.

## Check

```bash
python3 ../../docs/design/template-grammar/check.py \
  --pack ../templates/loop-01/pack.tg.json \
  --return .ws/outbox/return.tg.json
# same for the face 05 tail:
python3 ../../docs/design/template-grammar/check.py \
  --pack ../templates/loop-01/pack.tg.json \
  --return ../loop-face05/pages/90.50.10.1701/05.01/FF.return
```
