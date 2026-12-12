# Test: practice-01

**Kind:** test (pass / fail only). Throwaway warm-up for Director local Codex (t896u).

## Lead

Complete `workstation walk` on the **practice pack** living on branch `workstation` at:

`demo/workstation/practice/` (see `PRACTICE.md` there).

**ASSUME-PRAC-1:** terminal tic-tac-toe in Python 3 stdlib only.

## Pass when

1. `cargo build` produces `target/debug/workstation` at the pinned workstation SHA.
2. From `demo/workstation/practice/worker/`, `WORKSTATION_ROOT=. ../../../target/debug/workstation walk` finishes all five items.
3. `python3 demo/workstation/practice/accept_check.py` prints **PASS** (includes template `check.py` **OK**).
4. `w03` carries `requests[]` with `kind: face` and `face: "01"` (D169 exercise).

## Fail when

`accept_check.py` prints **FAIL**, or the return breaks D162–D169 framing.

## Bench checker (return artifact only)

```bash
python3 tests/practice-01/check.py \
  --pack tests/practice-01/pack.tg.json \
  --return results/2026-12-12-practice-01/return.tg.json \
  --worker results/2026-12-12-practice-01/worker
```

## Newest result

[results/2026-12-12-practice-01/](../../results/2026-12-12-practice-01/) — **pass** against workstation `92ae309f` (2026-12-12 CST).