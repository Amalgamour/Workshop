# Test: verify-fail

**Kind:** test (pass / fail only). World-game round 2: non-zero pack `verify` must not file the item as done.

## Pass when

1. Pack item has `verify` that exits non-zero.
2. Worker answers the item as completed successfully.
3. Return has `requests[0].kind == blocked`, `report.verdict == incomplete`, and `verify.ok == false`.
4. Pass log contains a `verify` line with `ok: false`.
5. Harness `scripts/os_bench_run.py --only verify-fail` prints `PASS verify-fail`.

## Fail when

The item is filed without a blocked §2c report after verify failure.
