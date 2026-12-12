# Workstation guided CLI (framing)

Product name: **workstation** (D168 / t885u).
This is the guided grammar walk for models (D167). Framing only — no locks or hardening (t813u).

Legacy `ws.py` (old per-job why prompt) is kept for comparison only. Do not use it for the next build.

## Run (grammar walk)

```bash
cd demo/workstation/sample-grammar-worker
python3 ../ws-grammar.py
```

Config: `.ws/config.json` points at a tg-0.1 pack (see `fixtures-grammar/pong/pack.tg.json`).

## What it does

1. Sign-in confirm.
2. Shows the pack and each lead why (no “why are you taking this job”).
3. Collects a response per work item.
4. On success, skips requests (D163).
5. On cannot-finish / need-permission / known gap / need face 01, collects one request (+ optional axiom number if it changes the outcome — D162/D169).
6. Optional reason or issue insight (D165).
7. Files `.ws/outbox/return.tg.json`.

Check a return:

```bash
python3 ../../docs/design/template-grammar/check.py \
  --pack ../fixtures-grammar/pong/pack.tg.json \
  --return .ws/outbox/return.tg.json
```

## Layout

| Path | Role |
| --- | --- |
| `ws-grammar.py` | Guided workstation CLI (product walk) |
| `ws.py` | Legacy demo — do not use for next build |
| `fixtures-grammar/` | tg-0.1 pack fixture |
| `sample-grammar-worker/.ws/` | Worker station files |
