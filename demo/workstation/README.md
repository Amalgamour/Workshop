# Workstation guided CLI (framing)

Product name: **workstation** (D168 / t885u).
The **real program** is the guided tg-0.1 grammar walk inside the `workstation` binary (D167). Framing only — no locks or hardening (t813u).

`ws-grammar.py` is the reference walk kept in sync for design; prefer the binary.

## Run (binary — preferred)

```bash
cargo build -q
cd demo/workstation/loop-worker   # or sample-grammar-worker
../../../target/debug/workstation walk
# bare `workstation` (no args) also starts the walk
```

Config: `.ws/config.json` points at a tg-0.1 pack from the template the ws runs (D169).
Optional `face05_return` files the same return onto a face 05 path (via tails; no new faced page).

## Run (Python reference)

```bash
cd demo/workstation/sample-grammar-worker
python3 ../ws-grammar.py
```

## What it does

1. Sign-in confirm (framing only).
2. Shows the pack and each lead why (no “why are you taking this job”).
3. Collects a response per work item.
4. On success, skips requests (D163).
5. On cannot-finish / need-permission / known gap / need face 01, collects one request (+ optional axiom number — D162/D169).
6. Optional reason or issue insight (D165).
7. Files `.ws/outbox/return.tg.json` and, when configured, the face 05 return path.

Check a return:

```bash
python3 ../../docs/design/template-grammar/check.py \
  --pack ../templates/loop-01/pack.tg.json \
  --return .ws/outbox/return.tg.json
```

## Layout

| Path | Role |
| --- | --- |
| `workstation` binary (`walk` / default) | Real guided CLI |
| `ws-grammar.py` | Python reference walk |
| `ws.py` | Legacy demo — do not use for next build |
| `templates/loop-01/` | Loop pack (comes from the template the ws runs) |
| `fixtures-grammar/` | tg-0.1 pong fixture |
| `loop-worker/.ws/` | Loop worker station |
| `sample-grammar-worker/.ws/` | Sample station |
