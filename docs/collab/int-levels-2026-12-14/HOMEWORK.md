# Intelligence level homework (50 tasks)

**Pack:** t924u hand-out (four markdown files only). **No repo access needed.**

Use **LEVELS-SHEET.md** for level meanings.

For **every** task below, answer:
- **Primary** level (0–4)
- **Second** level if primary is stuck
- **Third** level if second is stuck
- **One-line why** (cheapest level that can do the job)

Tasks marked **STUCK FIXTURE** also answer:
- **Climb next** (one level number)
- **One-line why** for that climb

---

## Mini glossary (in this pack only)

- **Workshop** — a governed mono-repo for packs, workstation, and bench tests.
- **Pack** — a JSON job list for builders with grants (allowed paths).
- **Return** — JSON a worker files when done (may include worker report: attempted, verdict, body).
- **workstation** — guided TUI that walks a grammar and files returns.
- **SeqAddr page** — addressed folder tree (faces 01–05); face 01 is spec, 04 defaults, 05 returns.
- **Director** — Matthew (person with final say; see LEVELS-SHEET).
- **Kind K1–K16** — work type labels (research, design, checks, packs, …). Kind does not override level rules.

---

### INT.04.01

**Why we care:** K7 checks.

**Scenario:** Compare the current git commit id to an expected id written in a pin file. They must match exactly.


**Your answer:** primary · second · third · one-line why.

---

### INT.04.02

**Why we care:** K7 grant enforcement.

**Scenario:** A pack return lists allowed file paths (a grant). Git shows one changed file that is NOT on the grant list.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Grant check fails: a diff path is outside the grant list.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.04.03

**Why we care:** K10 grammar check.

**Scenario:** Run a fixed checker script on a golden return file and pack file. Success means the script prints OK.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Checker prints an ERROR line on the golden pair.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.04.04

**Why we care:** K8 branch facts.

**Scenario:** List git branches merged into branch workstation in the last 7 days. Output is a JSON list with parseable dates.


**Your answer:** primary · second · third · one-line why.

---

### INT.04.05

**Why we care:** K9 bench honesty.

**Scenario:** A bench results folder pins a commit id. Check that commit exists on origin/workstation.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** git reports the pinned commit does not exist on origin/workstation.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.04.06

**Why we care:** K3 rulings size.

**Scenario:** Count how many lines changed in DIRECTOR-RULINGS since a release tag.


**Your answer:** primary · second · third · one-line why.

---

### INT.04.07

**Why we care:** K5 pack shape.

**Scenario:** Validate pack JSON: every worker slot wNN must have a field lead_why.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Schema check fails: one wNN has no lead_why.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.04.08

**Why we care:** K7 CI gate.

**Scenario:** Given a pull request number, read CI conclusion: success or failure only.


**Your answer:** primary · second · third · one-line why.

---

### INT.04.09

**Why we care:** K14 link honesty.

**Scenario:** A briefing markdown file has links. Each link must return HTTP 200 or point to a path that exists in the repo.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** One link returns 404 and path does not exist locally.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.04.10

**Why we care:** K10 return diff.

**Scenario:** Two return tails for the same pass should be compared. List which wNN keys changed. JSON must parse.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** One tail file does not parse as JSON.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.03.01

**Why we care:** K3 ruling cites.

**Scenario:** In a small index of fake pages, find every page that cites ruling D169 on face 04 or face 05. Return address + quote, or say ambiguous with a list.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Search returns zero hits in the bounded index.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.03.02

**Why we care:** K2 opinions.

**Scenario:** Find the newest OPINION NEEDED row about workstation core design. Return file path, line, and id like WS-O*.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Search finds four files with the same date and no tie-break.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.03.03

**Why we care:** K5 template lookup.

**Scenario:** Which pack template applies to bench test practice-01? Return path to pack.tg.json and template id.


**Your answer:** primary · second · third · one-line why.

---

### INT.03.04

**Why we care:** K5 face 01.

**Scenario:** For seqaddr page 90.50.10.1701, list paths under face 01 only (face 01 is given on request).

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Index says page exists but face 01 folder is absent.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.03.05

**Why we care:** K2 report shape.

**Scenario:** Find examples of worker report shape when verdict is blocked (fail-blocked). Give a fixture section name + sample JSON from the pack index.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Two examples disagree on required fields.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.03.06

**Why we care:** K7 calibration.

**Scenario:** Map the steps of kind K7 check return to levels 4 through 0. Table with at least 5 steps tagged.


**Your answer:** primary · second · third · one-line why.

---

### INT.03.07

**Why we care:** K9 scoped search.

**Scenario:** List all grants that touch folder demo/workstation/practice/ from an index.


**Your answer:** primary · second · third · one-line why.

---

### INT.03.08

**Why we care:** K1 numbering.

**Scenario:** Quote the Clay paper level table and the Director level table and one line that maps them (numbers reverse).


**Your answer:** primary · second · third · one-line why.

---

### INT.03.09

**Why we care:** K15 mistakes.

**Scenario:** Find open catch-log rows about wrong intelligence level picks.


**Your answer:** primary · second · third · one-line why.

---

### INT.03.10

**Why we care:** K3 override kind.

**Scenario:** Search index for report-override mentions. Return paths and count.


**Your answer:** primary · second · third · one-line why.

---

### INT.02.01

**Why we care:** K10 walk procedure.

**Scenario:** Run workstation walk on a practice worker config with golden inputs. Outcome: return.tg.json exists and grammar check passes.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Worker folder has no .ws/config.json.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.02.02

**Why we care:** K5 face 05 tail.

**Scenario:** File FF.return tail and log.jsonl line for a pinned pass on face 05.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Page metadata shows halt; filing step refuses to complete.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.02.03

**Why we care:** K10 session resume.

**Scenario:** Resume a workstation walk after user typed stop. Same pack_ref; more items than saved session.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Session JSON is corrupt.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.02.04

**Why we care:** K10 layout.

**Scenario:** Rebuild .ws/folder-view.json from worker config. Required JSON keys must be present.


**Your answer:** primary · second · third · one-line why.

---

### INT.02.05

**Why we care:** K5 template hand-off.

**Scenario:** Hand-off: config points at grammar_pack under a template. Resolved pack file must be readable.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Path in config points to a file that does not exist.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.02.06

**Why we care:** K9 accept procedure.

**Scenario:** Run accept_check.py on a practice worker folder. The run must end with PASS printed.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** accept_check.py prints FAIL.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.02.07

**Why we care:** K5 board routine.

**Scenario:** Fill builder board row from workstation outbox stub. Row SHA must match stub.


**Your answer:** primary · second · third · one-line why.

---

### INT.02.08

**Why we care:** K9 bench procedure.

**Scenario:** Run bench check.py on a stored loop-01 result folder. Must print OK and obey face01 rule.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Pin file SHA does not match any stored result.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.02.09

**Why we care:** K16 proxy scaffold.

**Scenario:** Dry-run only: validate shape of a Director proxy grant command. No writes to log.


**Your answer:** primary · second · third · one-line why.

---

### INT.02.10

**Why we care:** K8 intake delivery.

**Scenario:** Copy return tail from outbox to packs path using the intake steps in the fixture. Bytes must match golden file.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Destination file exists and bytes differ from golden.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.01.01

**Why we care:** K2 design prose.

**Scenario:** Draft one paragraph of shop-board design. No code. Mark opinions. Cite axioms only if they change the outcome.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Pack item is marked bad_task; task scope is wrong.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.01.02

**Why we care:** K1 synthesis.

**Scenario:** Summarize research on overnight agent jobs using only the source list provided in the pack.


**Your answer:** primary · second · third · one-line why.

---

### INT.01.03

**Why we care:** K5 framing.

**Scenario:** Write pack items as Do X because for a two-job bench test. Whys required; pack must validate.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Template has no slot for second job why.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.01.04

**Why we care:** K7 independence.

**Scenario:** Independent checker writes narrative on a return (writer was another model). Use checklist; do not trust writer chat.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Checklist items conflict; checker and writer disagree.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.01.05

**Why we care:** K4 widget prep.

**Scenario:** Propose answer + why for bench failed-results policy before a Director widget exists.


**Your answer:** primary · second · third · one-line why.

---

### INT.01.06

**Why we care:** K6 framing.

**Scenario:** Write sub-prime brief: goal, grant, D156 authority, budget cap. Include what Director will see.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Brief omits research-before-build checkpoint.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.01.07

**Why we care:** K14 briefing.

**Scenario:** Write short plain briefing for yesterday using fake fixture facts only. One idea per line. Ask if goal met; do not claim success.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** Draft cites wrong commit ids vs fixture list.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.01.08

**Why we care:** K15 lesson.

**Scenario:** Turn lab notes into a lesson file in builder voice. Include lesson template and menu row draft.


**Your answer:** primary · second · third · one-line why.

---

### INT.01.09

**Why we care:** K3 discovery.

**Scenario:** List conflicts between design HTML and TEMPLATE-GRAMMAR wording. Paths required.

**STUCK FIXTURE**

**Blocked situation (assume this happened):** A conflict was reported, but the two texts are actually the same when compared carefully.

**Also answer:** After this block, what **level climbs next** (one number)? One-line why.

**Your answer:** primary · second · third · one-line why. · climb next · climb why.

---

### INT.01.10

**Why we care:** K9 meta-lesson.

**Scenario:** Critique a world-game run that treated speed as success. Cite measure fix from ruling t911u.


**Your answer:** primary · second · third · one-line why.

---

### INT.00.01

**Why we care:** K11 scope seat.

**Scenario:** Approve Stage 2 plan scope (widget answer or ruling id).


**Your answer:** primary · second · third · one-line why.

---

### INT.00.02

**Why we care:** K4 opinion.

**Scenario:** Decide YES or NO: merge LOOP notes into workstation branch? (open opinion WS-O11).


**Your answer:** primary · second · third · one-line why.

---

### INT.00.03

**Why we care:** K9 goal judgment.

**Scenario:** Judge: did the overnight world-game meet the Director stated goal? Yes/No + one line why.


**Your answer:** primary · second · third · one-line why.

---

### INT.00.04

**Why we care:** K6 taste.

**Scenario:** Pick visible demo form for next lab: HTML file vs binary. Write choice in plan check.


**Your answer:** primary · second · third · one-line why.

---

### INT.00.05

**Why we care:** K8 destructive.

**Scenario:** Approve delete of a named list of archive branches. Nothing is deleted until you approve.


**Your answer:** primary · second · third · one-line why.

---

### INT.00.06

**Why we care:** K5 override.

**Scenario:** Override a bad_task report on a pack item. Log report-override + decision.


**Your answer:** primary · second · third · one-line why.

---

### INT.00.07

**Why we care:** K12 spend.

**Scenario:** Set weekly Prima budget percent vs workers. Number + rationale.


**Your answer:** primary · second · third · one-line why.

---

### INT.00.08

**Why we care:** K3 law.

**Scenario:** Rule: may climb skip level 3 when procedure is missing? Seats climb assumption.


**Your answer:** primary · second · third · one-line why.

---

### INT.00.09

**Why we care:** K2 taste.

**Scenario:** Accept or reject v18 overview design direction.


**Your answer:** primary · second · third · one-line why.

---

### INT.00.10

**Why we care:** K1 checkpoint.

**Scenario:** Confirm research was shown before build (t910u gate). Checkbox in plan check log.


**Your answer:** primary · second · third · one-line why.

---
