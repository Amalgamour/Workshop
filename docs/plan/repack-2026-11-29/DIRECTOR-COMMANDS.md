# Director commands (person only)

Exact commands for Matthew.
Syntax from wf help on branch `pass/90.50.10.0423.05.03` (`src/lib.rs` lines 24–25):

- `set-prime <page> <name> --ref tNNNu` — person or current prime
- `grant <page> --paths "a,b" --ref t301u [--answers <entry>]` — person

Do not invent a t-number. Mark UNKNOWN when the repo has none.

---

## 1. Grant `tests/page_0407.rs` to page 90.50.10.0423

Ruling: approved (t628u). Cite: `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md` (0407 grant); week page L236–238.

Exact command:

```
wf grant 90.50.10.0423 --paths "tests/page_0407.rs" --ref t628u --as matthew
```

What it unblocks: packing and claiming **0423.05.04** (Wave 1). N1 and N2 still use their defaults.

---

## 2. Set-prime 0426 to prima

Ruling: M1 — yes, move 0426's Prime to Prima.
t-number: UNKNOWN in repo text (rg finds no M1 t-number).

Exact command (ref filled when Matthew names it):

```
wf set-prime 90.50.10.0426 prima --ref UNKNOWN --as matthew
```

Replace `UNKNOWN` with his real t-number before running.
Who may run it: Matthew (the person) or the current Prime (Claude).
What it unblocks: withdraw of 0426.05.01 by Prima, then pack of 0426.05.02 (golden test; Wave 4). Also needed before Prima can act as Prime on that page.

Note: 0422 also has Claude as Prime (week page issue 5). Same M1 fold. Not expanded here unless Matthew asks.

---

## 3. Proposed grant: `tests/page_0423.rs` to page 90.50.10.0408

Ruling: proposal only. Not approved yet.
Why needed: the withdraw `--why` fix breaks `tests/page_0423.rs:235` (withdraw with no why). That file is outside 0408's grant (`src/cmd.rs, src/lib.rs, src/page.rs, tests/page_0408.rs`, t461u). Cite: work page `docs/plan/WORK-PAGE-2026-11-29.md` issue 5.

Exact command (only after Matthew says yes and gives a ref):

```
wf grant 90.50.10.0408 --paths "tests/page_0423.rs" --ref UNKNOWN --as matthew
```

What it unblocks: fixing the broken withdraw call inside `tests/page_0423.rs` on the 0408 pass (or a follow-on pass that holds that grant). Until then, expect that test to fail after the fix lands; do not edit the file without this grant.
