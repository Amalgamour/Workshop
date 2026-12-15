# Prime Core Design (public) — use test v1.1

**Design under test:** `Prime Core Design - Public.md` public v1.1 · commit `d83c91b15563f84474b71b1dfda755a2e39d6bbc` on branch `cursor/prime-core-design-2026-12-15`  
**Checker model:** Cursor (checker)  
**Scratch root:** `/tmp/prime-use-test/workshop-prime`  
**Test rule:** Only the public Markdown file was read for setup and Prime exercise (no private design, supplements, inventory, or other repo docs during the run).

---

## Verdict: **PARTIAL**

**Why:** Items **1–3** and **5** of the design’s own use test (git + branches, governance skeleton + embedded template, path-only commit practice, Director check-in table) are doable from the page alone. Item **4** (execute the full first-day Prime order with moment-table fidelity) is only partially doable: the file gives clear *order* and failures-log discipline, but most M1–M3 checks point at **inventory**, **PRIME-FAILURES-LOG** paths, **wf** / pack **05.NN** tooling, **research** artifacts, and a **level 3 companion** explicitly marked not built. A fresh session can **stand up the repo** and **draft plan + brief + done/not-done** for a toy project, but cannot honestly run “approved designs at named paths and SHAs,” hostile checker independence, or pack issuance without guessing or inventing external material.

---

## What worked from the page alone

| Capability | Evidence |
| --- | --- |
| Git init, `protected-records`, later `public-integration` | Step 0–6 bash blocks followed literally |
| Governance skeletons (RULES, FAILURES-LOG, RULINGS, DECISIONS-INDEX) | Copy-paste from steps 2–4 |
| `cores/core-template.html` | Saved from embedded HTML in step 5 |
| Commit safety (path-only `git add`, no force push) | Step 6 file list used |
| First Prime day **sequence** (read log → design → use test on hand-outs → plan gate → hand off → return check → Director visibility) | Step 7 + check-in table |
| Sample Prime artifacts | Plan, builder brief, imagined return assessment (below) |

---

## Gaps (quote → need → suggested fix)

| # | Quote (from public v1.1) | What I needed | Suggested fix |
| --- | --- | --- | --- |
| G1 | Step 1 tree lists `logs/catches.csv` but step 6 `git add` omits it and gives no skeleton. | Whether to create empty CSV, header row, or tie to FAILURES-LOG only | Add catches skeleton in step 2–4 or include in step 6 `git add`; one line on relationship to FAILURES-LOG |
| G2 | Step 1 lists `cores/README`; step 6 stages it; **no skeleton text** in the doc | Minimum README content | One-line placeholder in step 1 or a tiny step 5b block |
| G3 | `Assumption: Companion is design-only (not built). It searches inventory, this page's moment tables, failures log` (§ companion) | Inventory text, PRIME-FAILURES-LOG location, search procedure | Public appendix: “bootstrap inventory” excerpt OR explicit “until inventory exists, use only this file + governance/” |
| G4 | M2: `Briefs start from approved core designs at named paths and SHAs—not memory of the plan.` | Path/SHA for “this” Prime core in the scratch repo | Use-test step: “cite this file by filename + paste SHA from your clone” or ship a one-line `cores/prime/CHECKOUT.txt` in Workshop only after seated—not needed in public, but public should say how to cite **self** when bootstrapping |
| G5 | M2 table: `public branch Core Design v2.3, Core Design.html (public branch); Layered Intelligence core,` | Real paths/host; scrubbed “public branch” vs branch name `public-integration` | Glossary line: `public branch` = git branch `public-integration` + promotion flow; remove dangling partial list or replace with “names only, paths in private twin” |
| G6 | `Research is shown to him before any build starts.` (M2) | Research artifact template / gate | Minimal “research summary” skeleton beside plan brief in step 7 |
| G7 | `Every pack lives on its page's 05.NN space and is issued by workflow public branch from its template` (M3) | Page addressing, wf command, template | Mark as post-bootstrap; or public “pack stub” for use-test projects only |
| G8 | `Full level table and levels command are not approved` vs long level 0–4 table still present | Which rows are binding in public-only session | Banner on level table: “reference; obey RULES + moments only until seated” |
| G9 | Moment rules cite `4 script (long-word check)`, `usage report`, `git ls-remote`, PowerShell `wf` | Scripts/tools not in repo | For public copy: map each check type to “Prime manual self-check” vs “requires Workshop toolchain” |
| G10 | Q8: `public branch public for models; protected branch protected` | Exact git branch names | Align scrubbed labels with step 0 table (`public-integration` / `protected-records`) in one glossary |

**Guesses made during test (no line to follow):**

- Invented one-line `cores/README` (G2).
- Omitted `logs/catches.csv` until after first commit; added empty header afterward (G1).
- Placed sample plan/brief under `designs/` (not specified; step 1 only creates empty `designs/`).
- Treated “team” as a single Cursor builder brief (fixed sessions named but not spawnable in scratch).
- Cited axioms as `1.7.8` without opening axiom file body (only cold-set line at bottom of public doc).

---

## Scratch project tree

```text
/tmp/prime-use-test/workshop-prime/
  governance/
    RULES
    FAILURES-LOG
    RULINGS
    DECISIONS-INDEX
  designs/
    plan-readme-generator.md
    brief-readme-builder.md
    assessment-imagined-return.md
  cores/
    README
    core-template.html
  logs/
    catches.csv          # added after commit (see G1)
  .git/
    branch protected-records @ d7d8641 (skeleton commit)
    branch public-integration (pointer at same commit)
```

**First commit (step 6):** `d7d8641` — `chore: governance skeleton and core template` (six paths staged per step 6).

---

## Sample Prime outputs (copied from scratch)

### Plan page — `designs/plan-readme-generator.md`

```markdown
# Plan — one-page README generator (sample)

**Goal (Director words, assumed for use test):** A tiny tool that prints a one-screen README from a title and one-sentence purpose—something I can run locally and see immediately.

**Approved designs cited:** Prime Core Design - Public.md v1.1 (this setup only; no product core yet).

**Steps**

| Step | Who | What Director sees |
| --- | --- | --- |
| 1 | Prime | This plan page (protected-records) |
| 2 | Prime | Builder brief on same branch |
| 3 | Builder (imagined) | Single script `readme_gen.py` + sample run output in MANUAL-RETURN |
| 4 | Checker (imagined) | Pass/fail on “runs with --title and --purpose” |
| 5 | Director | Plan gate: approve brief; Return gate: pasted command + 3-line sample README |

**Check-ins:** Plan gate before brief; hand-off shows brief; return shows command output only.

**Not in scope:** wf packs, GitHub push, research round (use-test only).

**axioms:** 1.7.8 (authority, missing, connection) — framed as local scratch repo only.
```

### Team and brief — one worker (Cursor builder)

**Team (named roles from design; scratch = one brief):** Checker (independent, not writer) — not launched; **Cursor** builder — brief below.

**Brief — `designs/brief-readme-builder.md`**

```markdown
# Brief — builder: README generator MVP

**Grant:** branch `protected-records` only; paths under `projects/readme-gen/`.

**Core designs:** Prime Core Design - Public v1.1 (commit TBD after skeleton).

**What you will do:** One Python script `projects/readme-gen/readme_gen.py` that accepts `--title` and `--purpose` and prints a markdown README to stdout.

**What the Director will see at the end:**  
`python3 projects/readme-gen/readme_gen.py --title "Demo" --purpose "Shows the loop"`  
and a three-section README (title, purpose, License stub).

**Done when:** Script runs without extra deps; output matches template fields; no secrets.

**Marks needing opinion:** License text (assume MIT stub).

**Return:** MANUAL-RETURN.md with command, output, and self-check (not signoff).
```

### Done / not-done — imagined first result

**File:** `designs/assessment-imagined-return.md`

| Criterion | Met? | Reason |
| --- | --- | --- |
| Command documented | Partial | Brief asked for sample command; imagined return includes it |
| README has title + purpose | Yes | Matches MVP |
| Independent checker | No | Not handed off in scratch test |
| Cited design SHA in brief | No | Brief said TBD — K5 risk if real |
| Hostile / second view | No | Axiom 9 not satisfied |

**Prime call:** **NOT DONE** for Director promotion — plausible demo, not Workshop-done.

**Director check-ins (from design table, applied):**

| When | What Director would see in this sample |
| --- | --- |
| Plan gate | Plan markdown above |
| Hand-off | Brief markdown above |
| Return | Imagined: command + stdout (no checker paste) |
| Review | Hold — no hostile pass |

---

## Five reflection answers (checker)

1. **Helped most:** The **use test block at the top** plus **steps 0–6** (concrete tree, paste-ready skeletons, embedded template, explicit branches). The **Director check-in table** made the sample plan/brief straightforward.

2. **Didn't help:** **Moment tables** as operational checklists without inventory, wf, or companion; **scrubbed “public branch”** wording vs real branch names; **missing catches.csv / README** instructions.

3. **What I'd change in v1.2 public:** Glossary for scrubbed terms; catches + README skeletons; step 6 includes `logs/catches.csv`; one **plan-page markdown skeleton** in step 7; label moment rows as “requires toolchain” vs “self-check in bootstrap repo.”

4. **Overflow:** The page is long; a fresh model may spend context on **112 rule rows** before finishing setup. Consider moving moment tables after a “bootstrap complete” divider or marking them reference-only for use-test pass.

5. **Unprompted:** I would add a **minimal research-gate one-pager** template in public so M2 “research before build” is exercisable in scratch without merging research+build. I would **not** expand pack/wf detail in public until those tools have a public-integration hand-out with its own use test.

---

*End of USE-TEST v1.1 · Model: Cursor (checker)*