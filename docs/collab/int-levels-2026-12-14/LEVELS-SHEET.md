# Workshop intelligence levels — sheet (t924u)

**Read this first.** Short words. One idea per line.

---

## The five levels

**0 — Person (Director)**  
The source and the start.  
Like zero in math, 0 holds place value.  
A human life has randomness we cannot copy or predict.  
Only a person brings in what was not already in the system.  
Purpose, taste, responsibility. Can change the goal.

**1 — Large model (LLM)**  
Explore, draft, weigh tradeoffs, critique.  
Builder, checker, designer, researcher models.  
High cost. Do not use for fixed rules.

**2 — Refined compute (procedure)**  
Designed steps with state. Can resume and trace.  
Example: workstation walk, file a return, bench routine.  
Medium cost.

**3 — Small SeqAddr search model**  
Search only: find addresses, links, rulings, context.  
Returns quotes and what is unclear. Does not judge quality.  
Low–medium cost. (In production this is a small model; not built yet.)

**4 — Basic compute (script / rule)**  
Same inputs → same outputs. No judgment.  
Hashes, tests, schema checks, git facts, validators.  
Lowest cost.

---

## Rules you must follow

- **Cheapest level that can do the job does the job.**  
  Try higher numbers first: **4**, then **3**, then **2**, then **1**, then **0**.

- **Never use an LLM (1) for level-4 work.**  
  If a script can check it, the primary level is **4**, not **1**.

- **Stuck work climbs toward 0.**  
  Example path: **4 → 3 → 1 → 0**.  
  Level **2** fits when a **procedure** is the right next step (see each task).

- **Wrong level is wrong** even if the answer looks fine.  
  Pick the level, not just the output.

---

## Number reminder

| Number | Who / what |
| --- | --- |
| 0 | Director (person) |
| 1 | LLM |
| 2 | Procedure |
| 3 | Search |
| 4 | Script |

This pack uses **Director numbers** (0 = most authority, 4 = cheapest).

---

**Answer only. Do not override this sheet. No code.**