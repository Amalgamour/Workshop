# Test: root-dot

**Kind:** test (pass / fail only). World-game field bug: `WORKSTATION_ROOT=.` + `../pack`.

## Pass when

1. Worker folder uses `WORKSTATION_ROOT=.` and `.ws/config.json` has `grammar_pack: "../pack.tg.json"`.
2. `workstation walk` finds the pack and files a tg-0.1 return.
3. Harness `scripts/os_bench_run.py --only root-dot` prints `PASS root-dot`.

## Fail when

Walk prints `Pack not found` or collapses the path under the wrong directory.
