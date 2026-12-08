# ROUND 4 — confirm checks fail

SCAFFOLDING. Tester notes. Not a wf page.

- Run: CURSOR-WF-TEST-01, round 4, one loop
- Start (CST): 2026-12-08 14:13:45 CST
- End (CST): 2026-12-08 14:14:37 CST
- Tip read, not merged: `2a1e01145434f0348d71e6874f95132dab654b5b`
- Pin: `/tmp/wf-pin` at `1034432b`
- Log: `/opt/cursor/artifacts/round4-checks-on-pin.log`

## Result

Ready for builders.

Every pack `checks` field exits 1 on the pin. Zero-run and missing tests fail the whole field because the commands are joined with `&&`. The generator, DESIGN.md §8, and PAGE-0448 describe that same wrapper. Q3, Q6, and Q7 match the settled defaults, including "any `tests/` change is full." Pack `0447-05.09` is marked do not issue until Matthew rules on Q8.

The full section is in `REPORT.md`.

Model: Cursor (tester)
