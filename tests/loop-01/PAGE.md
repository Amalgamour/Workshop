# Test: loop-01

**Kind:** test (pass / fail only). Settles **WS-O11**.

## Lead

Do one complete workstation grammar-walk loop because a filed return is worthless if the binary walk is not the program that produced it (pack lead whys in `pack.tg.json`; axiom cites only where they change the outcome — D162).

## Pass when

1. `cargo build` produces `target/debug/workstation`.
2. From a worker station whose `.ws/config.json` points at this pack, `workstation walk` files a tg-0.1 return.
3. `python3 tests/loop-01/check.py --pack tests/loop-01/pack.tg.json --return <return.tg.json>` prints `OK`.
4. Successful items have **no** `requests` line (D163). Face 01 only via `kind: face` (D169).

## Fail when

Checker prints `ERROR`, or the return breaks D162–D169 framing.

## Run (repeatable)

```bash
cargo build -q
# worker config grammar_pack → tests/loop-01/pack.tg.json (or demo path that mirrors it)
WORKSTATION_ROOT=<worker-dir> ./target/debug/workstation walk
python3 tests/loop-01/check.py \
  --pack tests/loop-01/pack.tg.json \
  --return <path-to-return.tg.json>
```

## Newest result

[results/2026-12-12-loop-01/](../../results/2026-12-12-loop-01/) — **pass** against workstation `3a7c43e8` (2026-12-12 CST).
