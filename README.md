# Bench

Branch for running **tests** and **labs** against `workstation`. Framing only (t813u): no locks, guards, or enforcement tooling yet.

## Folders

| Folder | Role |
| --- | --- |
| `master/` | One short status page. For each item: what is running, who owns it, status, newest result, links. Band head that binds the bench. No long history. |
| `tests/` | Repeatable checks with **pass / fail only**. |
| `labs/` | Open experiments where the answer is not known. |
| `results/` | History. Every result names the test or lab that made it, the **workstation commit SHA** it ran against, and the **date (CST)**. |

## Hard rules

1. **Tests and labs stay apart.** A lab result never reads as proof.
2. **`bench` NEVER merges into `workstation`.** Proven lab work enters `workstation` through a normal pack.
3. Page templates use tg-0.1 where it fits: “Do X because (why)”; requests only on failure or a need for authority; known gaps with an optional stage note; axiom number only when it changes the outcome (D162–D169).

Cut from `workstation` @ `5856684d`. Product code on this branch is what tests/labs run against.
