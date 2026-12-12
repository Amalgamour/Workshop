# Result page template

Every result file names:

1. **Test or lab** that made it (path under `tests/` or `labs/`).
2. **Workstation commit SHA** it ran against.
3. **Date (CST)**.

```text
test_or_lab: tests/NAME/   # or labs/NAME/
workstation_sha: <40-hex>
date_cst: YYYY-MM-DD HH:MM CST
kind: test | lab
verdict_or_note: pass | fail | <lab note — not proof>
```

Lead why: Do stamp SHA and CST on every result because results are history and the master page only links the newest.

Link from `master/BENCH.md`. Do not put long history on master.
