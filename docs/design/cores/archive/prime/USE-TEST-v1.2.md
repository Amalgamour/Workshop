# Prime Core Design (public) — use test v1.2

**Design under test:** `Prime Core Design - Public.md` **public v1.2** · commit `fa7305cc6c2f2494761bb01ff851d200428a7d5e`  
**Checker:** Cursor (checker)  
**Scratch root:** `/tmp/prime-use-test-v12/workshop-prime`  
**Rule:** Only the public Markdown file was used for the exercise (no v1.1 score, supplements as law, or other Workshop docs during the run).

**Skeleton commit SHA (self-cite):** `577936a54bddf8002d13dadb304b064062c1f667`  
**Sample project:** CSV → markdown table CLI (`designs/plan-csv-pretty.md` …)

---

## Verdict: **PARTIAL**

**Why:** Steps **0–6** and most of **step 7** are followable from v1.2 alone (glossary, catches, README, plan/research skeletons, S07 assessment table, bootstrap check-kinds, pack deferral). **PASS** requires every step with **no outside knowledge or guessing**; several first-day steps still need invention (Director goal wording, seating the handout on disk, builder brief shape, checker/host link). The top-level use test (items 1–5) is **not** fully PASS for that reason.

---

## Step table (first day)

| Step | Action | From page alone? | Guesses / notes |
| --- | --- | --- | --- |
| T0 | Use-test items 1–3: git, skeleton, commit safety | **yes** | — |
| T1 | Use-test item 4: first-day order | **partly** | Order is clear; launching real fixed sessions is explicitly “never create” |
| T2 | Use-test item 5: Director check-ins | **partly** | Table is clear; “link + revision” needs a host not defined in bootstrap |
| S0 | `git init`, branch `protected-records` | **yes** | — |
| S1 | `mkdir` tree + `logs/catches.csv` | **yes** | `mkdir -p` one-liner added in v1.2 |
| S2–3 | RULES, FAILURES-LOG, catches header | **yes** | — |
| S4 | RULINGS + DECISIONS-INDEX | **partly** | One combined skeleton block → **two files** (how to split content?) |
| S5a–5 | README + embedded `core-template.html` | **yes** | — |
| S6 | Path-only `git add` list + `public-integration` | **yes** | — |
| 7.1 | Read `governance/FAILURES-LOG` | **yes** | — |
| 7.2 | Read design; bootstrap before moment tables | **yes** | Reference banner helps |
| 7.3 | State use test on public hand-outs | **yes** | — |
| 7.4 | Plan page before brief | **partly** | Plan skeleton yes; **Director words** for sample goal invented |
| 7.5 | Research gate before build brief | **yes** | Research skeleton in step 7 |
| 7.6 | Hand off builder brief; fixed sessions | **partly** | No **brief skeleton**; inferred fields from M2/S16 |
| 7.7 | Imagined return + S07 assessment + failures row if miss | **partly** | S07 table yes; **independent checker** not runnable in scratch |
| 7.8 | Director visible artifact | **partly** | Would show plan/research/brief paths; no GitHub URL without remote |
| A1 | `designs/BOOTSTRAP-INVENTORY.md` | **partly** | Appendix skeleton yes; “optional but recommended” timing unclear |
| A2 | Seat Prime design under `cores/prime/` | **partly** | Bootstrap table names path; **step 1 tree omits** `cores/prime/` |

---

## Gaps (where to fix on the page)

| Id | Where in v1.2 | What was missing / unclear | Suggested fix |
| --- | --- | --- | --- |
| G1 | **Step 7** (after research skeleton) | No **builder brief** markdown skeleton (plan + research have templates) | Add `#### Brief (skeleton)` with grant, designs+SHA, deliverables, Director-visible command, marks, MANUAL-RETURN |
| G2 | **Step 4** | Single paste block for rulings **and** index but **two paths** in step 1 / step 6 | Say “split at `---` into `RULINGS` vs `DECISIONS-INDEX`” or one file only |
| G3 | **Step 1** tree vs **Appendix BOOTSTRAP-INVENTORY** + bootstrap paths table (~L345–350) | Handout cite path `cores/prime/Prime Core Design - Public.md` not in step 1 `mkdir` tree | Add `cores/prime/` to step 1 and step 6 note “after skeleton, copy seated public designs here” |
| G4 | **Step 7 plan skeleton** (~L244) | “Goal (Director words)” with no bootstrap stand-in when Director absent | Allow “[Director words TBD]” + explicit use-test phrase example |
| G5 | **Check-ins table** (~L277–286) + M6 rules | “Link + revision” / `git ls-remote` without scratch remote | Bootstrap sentence: local path + `git rev-parse HEAD` suffices until push grant exists |
| G6 | **Appendix BOOTSTRAP-INVENTORY** (~L733–735) | “Optional but recommended **before first real brief**” vs step 7.2 search list | One line in step 7.1: “create inventory after failures log read if missing” |
| G7 | **M8 / fixed team** (reference) | Cannot exercise hand-off without sessions | Already says never create sessions; add “use-test: name roles in brief only” in step 7.6 |
| G8 | **Step 3 vs 3b** | RULINGS/DECISIONS-INDEX duplicate compendium header in scratch | Clarify whether DECISIONS-INDEX is index-only rows |

---

## Scratch tree (after exercise)

```text
/tmp/prime-use-test-v12/workshop-prime/
  governance/{RULES,FAILURES-LOG,RULINGS,DECISIONS-INDEX}
  logs/catches.csv
  cores/{README,core-template.html,prime/Prime Core Design - Public.md}
  designs/{BOOTSTRAP-INVENTORY.md,plan-csv-pretty.md,research-csv-pretty.md,
           brief-csv-pretty-builder.md,assessment-csv-pretty-imagined.md}
  .git  protected-records @ 577936a… · public-integration branch
```

---

## Artifacts (representative)

- **Plan:** `designs/plan-csv-pretty.md` — goal, steps, check-ins, stop rule, self-cite v1.2 @ skeleton SHA  
- **Research:** `designs/research-csv-pretty.md` — stdlib approach; Windows command mark  
- **Brief:** `designs/brief-csv-pretty-builder.md` — Cursor builder, paths, MANUAL-RETURN  
- **Assessment:** `designs/assessment-csv-pretty-imagined.md` — S07 table; stronger case **more work** (no checker)

---

## Five reflections

1. **Helped:** v1.2 **glossary**, **step 3b catches**, **self-cite HEAD SHA**, **plan + research skeletons**, **S07 assessment table**, **check-kinds bootstrap table**, **pack/wf deferred**, moment tables marked **reference after bootstrap**.
2. **Didn’t help:** Still no brief template; step 4 dual-file ambiguity; inventory optional wording.
3. **Change:** Add brief skeleton (G1); extend step 1 tree for `cores/prime/` (G3); bootstrap check-in without GitHub (G5).
4. **Overflow:** Full moment tables remain long after setup; reference banner helps but skimming risk remains.
5. **Unprompted:** Ship a **one-page “use-test Director script”** (sample goal quote + sample CSV) so pass-2 checkers do not invent Director words.

---

Model: Cursor (checker)