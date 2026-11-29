# Prima proxy steps (person-authority commands)

Matthew ruled on Nov 29 (t641u, t642u): he never runs commands himself.
Prima runs his person-only wf steps as his proxy.
Each step below is: **run by Prima as Director proxy, under construction (t641u)**.

Matthew's job is the ruling and the yes.
Prima types the command after that.

Syntax from wf help on branch `pass/90.50.10.0423.05.03` (`src/lib.rs` lines 24–25):

- `set-prime <page> <name> --ref tNNNu` — person or current prime
- `grant <page> --paths "a,b" --ref t301u [--answers <entry>]` — person

Do not invent a t-number. Mark UNKNOWN when the repo has none.

---

## 1. Grant `tests/page_0407.rs` to page 90.50.10.0423

Ruling: approved (t628u). Cite: `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md` (0407 grant); week page L236–238.

Status today: **already being run by Prima** as Director proxy (t628u; under construction t641u).

Exact command (ref note: run by Prima as Director proxy, under construction (t641u)):

```
wf grant 90.50.10.0423 --paths "tests/page_0407.rs" --ref t628u --as matthew
```

Runner: Prima (proxy; under construction).
What it unblocks: packing and claiming **0423.05.04** (Wave 1). N1 and N2 still use their defaults.

---

## 2. Set-prime 0426 to prima

Ruling: M1 — yes, move 0426's Prime to Prima.
t-number: UNKNOWN in repo text (rg finds no M1 t-number).

Status today: **already being run by Prima** as Director proxy (M1; under construction t641u). Fill the real t-number when Matthew names it.

Exact command (ref note: run by Prima as Director proxy, under construction (t641u)):

```
wf set-prime 90.50.10.0426 prima --ref UNKNOWN --as matthew
```

Replace `UNKNOWN` with his real t-number before running.
Runner: Prima (proxy; under construction). Person authority is Matthew's; Claude (current Prime) could also set-prime by rule, but today's path is Prima as proxy.
What it unblocks: withdraw of 0426.05.01 by Prima, then pack of 0426.05.02 (golden test; Wave 4). Also needed before Prima can act as Prime on that page.

Note: 0422 also has Claude as Prime (week page issue 5). Same M1 fold. Not expanded here unless Matthew asks.

---

## 3. Proposed grant: `tests/page_0423.rs` to page 90.50.10.0408

Ruling: proposal only. Not approved yet.
Why needed: the withdraw `--why` fix breaks `tests/page_0423.rs:235` (withdraw with no why). That file is outside 0408's grant (`src/cmd.rs, src/lib.rs, src/page.rs, tests/page_0408.rs`, t461u). Cite: work page `docs/plan/WORK-PAGE-2026-11-29.md` issue 5.

Exact command (only after Matthew says yes and gives a ref; ref note: run by Prima as Director proxy, under construction (t641u)):

```
wf grant 90.50.10.0408 --paths "tests/page_0423.rs" --ref UNKNOWN --as matthew
```

Runner: Prima (proxy; under construction), after Matthew's yes.
What it unblocks: fixing the broken withdraw call inside `tests/page_0423.rs` on the 0408 pass (or a follow-on pass that holds that grant). Until then, expect that test to fail after the fix lands; do not edit the file without this grant.
