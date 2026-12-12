# CURSOR-S1-FRAMING-10 — REPORT

**Run:** CURSOR-S1-FRAMING-10 · pass **05.10**  
**wf pin:** `workflow` @ `f8ae3863`  
**Prior check:** **05.09** passed, packs **`7f6a2790`**, CHECK PR **#29**  
**Ended (CST):** 2026-12-09 12:19:59 CST  

## For Matthew

| Crit | Line |
| --- | --- |
| **9** | **Proven** — With **0498** pass **05.10** claimed (`seq` **215**), wf refused **Cursor-Parallel-1**’s duplicate claim (`wf: refused: 05.10 is already claimed by Cursor-Builder-1 (first claim wins)`); in the same window **0413** advanced via face **06** note at `seq` **65** (no new **0413** pass). |

## Pack / return / log

| Field | Value |
| --- | --- |
| **Pack hash** | `9c26cb3d3df5a4602f23918de9a50f4e3c990846efb6e48376d451b516eb8c89` |
| **Return SHA** | `8cf3f6f7ef3f10a8d6dc57cbc059815802279385` |
| **ls-remote** | `8cf3f6f7ef3f10a8d6dc57cbc059815802279385` (match) |
| **Step 6 exits** | `c1=0` `c2=0` `c3=0` `c4=0` `c5=0` `c6=0` `c7=0` `c8=0` (detached worktree @ return SHA) |
| **Packs head** | `983afde5` |
| **0498 log seqs** | **203** pack · **204** issue · **215** claim · **226** return · **227** builder **release** |
| **0413 log seqs** | **65** face (parallel note) |
| **Refusal text** | `wf: refused: 05.10 is already claimed by Cursor-Builder-1 (first claim wins)` (also named open-claim line in `artifacts/refusal-excerpt.txt`) |

**Rule:** no sub-lead `wf check` / `signoff` / `close`.

**Note:** One `return-refused` at seq **225** (missing `noticed:`) before amend push; successful return at **226** binds **`8cf3f6f7`**.

## Status

Pass **05.10** is **RETURNED**. Awaiting independent **CHECK** / Prima close.

Model: Cursor (sub-lead/planner/checker)