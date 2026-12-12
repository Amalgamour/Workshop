# Fenton Lab — Thoth Evidence Analyst plan

**Work order:** CURSOR-FENTON-PLAN-01  
**Date:** 2026-12-09 (plan written)  
**Planner:** Cursor (sub-lead/planner/checker)  
**Randy's repo:** [scottymicfree/fenton-lab-thoth](https://github.com/scottymicfree/fenton-lab-thoth) (private; read-only for us)

---

## For Matthew

Randy is building **Thoth Evidence Analyst** for Fenton Lab. You give it a **claim** and **local text files**. It finds relevant passages, asks a **small local AI** (via Ollama) how each part of the claim lines up with the text, then applies **fixed rules** to pick a label: `SUPPORTS`, `CONTRADICTS`, `INSUFFICIENT`, or `MIXED`. Every answer must cite **real quotes** from the files. A person still makes the final call; Thoth is advisory only.

The working code is **not on `main`**. It lives on branch **`feature/evidence-agent-001`**. `main` is still the early dataset spec.

**Do this first:** On your Windows PC, with Codex beside you, clone that branch, install **Python 3.10+** and **Ollama**, pull model **`qwen3.5:4b`**, run **`python -m thoth_ea doctor`** until it says READY, then run one example task and **`verify`** the report. Follow **§2** below step by step. Use this file as your map.

---

## 1. Repo snapshot (2026-12-09)

| Branch | SHA read (full) | Short | Moved since Dec 8 brief? |
|--------|-----------------|-------|---------------------------|
| `main` | `4c1979d50069889af348f1d7c071cabeb845076f` | `4c1979d5` | **No** — still early spec only |
| `feature/evidence-agent-001` | `9437aaf806d9d4f03ab7941a879f836752f78110` | `9437aaf8` | **No** — agent 0.2.0 + docs |

Last push on the repo: 2026-12-03. Repo is **private** (not public despite older links).

**Where things live on `feature/evidence-agent-001`:**

| Area | Paths |
|------|--------|
| Agent code | `thoth_ea/` (stdlib only — no `pip install` for the agent) |
| User docs | `README.md`, `docs/AGENT.md`, `docs/MODEL-CARD.md`, `docs/EVALUATION.md` |
| Build log & next steps | `docs/PROGRESS.md` |
| Annotation / data | `docs/ANNOTATION-GUIDE.md`, `docs/DATASET-FORMAT.md`, `data/seed-examples.jsonl` |
| Pilot (blocked) | `docs/PILOT-PLAN.md` — needs named second reviewer **B1** |
| Bench & scores | `bench/`, `evidence/` |
| Tests | `tests/` — `python -m unittest discover -s tests` |
| Randy's open idea | GitHub issue #1 — outcome-driven “Fable harness” (future; not in Thoth 0.2.0) |

---

## 2. Local setup on Windows (Matthew's PC)

Markings: **[RAN Linux]** = run on a Linux cloud worker with the repo cloned; **[Windows]** = for Matthew's machine; **[RAN ✓]** / **[FAIL]** = outcome.

### 2.1 Prerequisites

| Step | What to do | Success looks like | Snags |
|------|------------|-------------------|--------|
| 1 | Install **Git for Windows** | `git --version` works in PowerShell | Use Git Bash or PowerShell consistently |
| 2 | Install **Python 3.10, 3.11, or 3.12** from python.org; check **“Add to PATH”** | `python --version` → 3.10+ | Multiple Pythons: use `py -3.12` if needed |
| 3 | Install **Ollama for Windows** from [ollama.com](https://ollama.com) | Ollama icon / service runs | Randy used **0.40.x**; newer is usually fine |
| 4 | Ensure ~**4 GB VRAM** free for default model (or use CPU — slower) | Task Manager shows GPU memory | Randy's card: RX 580 4 GB; model fits fully in VRAM at ~21 tok/s |

### 2.2 Clone and branch **[Windows]**

Use a folder **outside** Workshop, e.g. `C:\Projects\fenton-lab-thoth-scratch`.

```powershell
cd C:\Projects
git clone https://github.com/scottymicfree/fenton-lab-thoth.git fenton-lab-thoth-scratch
cd fenton-lab-thoth-scratch
git checkout feature/evidence-agent-001
git rev-parse HEAD
```

**Success:** HEAD is `9437aaf806d9d4f03ab7941a879f836752f78110`.

**Snags:** Repo is private — Matthew must be logged into GitHub with access (collaborator). `git credential-manager` helps.

**Note:** The Workshop Linux VM **could not** `git clone` this repo (Cursor bot token has no access). Reading and tests used Matthew's GitHub connection on another cloud worker instead. Matthew's PC should clone normally.

### 2.3 Python environment **[Windows]** · **[RAN ✓ Linux]**

No `requirements.txt`. Stdlib only.

```powershell
cd C:\Projects\fenton-lab-thoth-scratch
python -m venv .venv
.\.venv\Scripts\Activate.ps1
python --version
python -m pip list
```

**Success:** Python 3.10+; pip may show only `pip` — that is expected.

**[RAN ✓ Linux]:** Python 3.12.3, venv created, no extra packages.

### 2.4 Ollama and model **[Windows]**

```powershell
ollama --version
ollama pull qwen3.5:4b
ollama list
```

**Success:** `qwen3.5:4b` appears in the list.

**Snags:**

- Download is **several GB** — allow time and disk space.
- Randy stores models on `E:\` via Ollama settings; optional on Matthew's PC.
- Model tag must match **exactly** — Thoth refuses substitutes.

### 2.5 Doctor (health check) **[Windows]** · **[FAIL Linux — no Ollama]**

```powershell
cd C:\Projects\fenton-lab-thoth-scratch
.\.venv\Scripts\Activate.ps1
python -m thoth_ea doctor
```

**Success:** Ends with **`READY`** (guide hash, Ollama up, model installed, enough memory).

**[FAIL Linux]:** `ollama: command not found`; API connection refused; exit **2**, `NOT READY`.

### 2.6 Unit tests (no model) **[Windows]** · **[RAN ✓ Linux]**

```powershell
python -m unittest discover -s tests -v
```

**Success:** `OK (skipped=1)` — **97 passed**, **1 skipped**, **0 failed**.

Skipped test: `test_live.LiveRun.test_two_claims_end_to_end` — needs `THOTH_LIVE=1` and Ollama.

**[RAN ✓ Linux]:** 98 tests, 97 passed, 1 skipped, ~1 s.

### 2.7 Bench check (no model) **[Windows]** · **[RAN ✓ Linux]**

```powershell
python -m thoth_ea bench check dev
```

**Success:** Dev suite validates (5 tasks, 26 claims). Exit **0**.

**[RAN ✓ Linux]:** PASSED.

### 2.8 First real run (needs Ollama) **[Windows]**

```powershell
python -m thoth_ea run examples/project-status/task.json
```

**Success:**

- Creates `build/runs/<task>-<time>/report.json` and `report.md`
- Exit **0** if report **COMPLETE** and self-check passed
- Takes several minutes (many model calls)

**[FAIL Linux]:** Stopped — Ollama not running; exit **2**.

Optional smaller test:

```powershell
python -m thoth_ea run examples/project-status/task.json --max-calls 1
```

Still needs Ollama; only exercises first call.

### 2.9 Verify a report (no model) **[Windows]** · **[RAN ✓ Linux]**

After a local run:

```powershell
python -m thoth_ea verify build/runs/<folder>/report.json
```

**Success:** `PASSED: … 0 error(s)` — exit **0**.

**Important — Windows paths in saved reports:**

Reports Randy committed under `evidence/` were built on his PC. They embed **Windows paths** in metadata. On any machine, pass the **task file** explicitly:

```powershell
python -m thoth_ea verify evidence/held-out-bench-0009/reports/tst-bakery-results.json --task bench/suites/test/tst-bakery-results/task.json
```

Without `--task`, verify fails **V2/V11** (missing sources / task path).

**[RAN ✓ Linux]:** All **20** committed JSON reports in `evidence/held-out-bench-0009/reports/` and `evidence/kaggle-private-bench-0010/reports/` — **20/20 PASSED** with matching `--task` paths; **0/20** without `--task`.

### 2.10 Validate seed data (optional) **[Windows]** · not re-run on Linux

```powershell
python tools/validate.py data/seed-examples.jsonl
```

**Success:** 12 examples, 0 errors (AI drafts — not trusted labels).

---

## 3. How Thoth works (plain map)

### 3.1 Inputs and outputs

- **Input:** A **task JSON** (`schema/task.schema.json`): source files (paths relative to the task), plus **claims** (or a **question** Thoth turns into hypotheses).
- **Output:** A **report JSON** + **report.md** under `build/runs/…`, with verdict per claim, quotes, offsets, SHA-256 of sources, and every model call stored for audit.

### 3.2 Pipeline (claim → verdict)

```mermaid
flowchart LR
  T[Task JSON] --> L[Load sources]
  L --> P[Split claim into parts]
  P --> R[BM25 retrieve passages]
  R --> J[Judge model per passage]
  J --> C[Critics + grounding]
  C --> RC{Re-check once?}
  RC --> J
  RC --> DT[Decision table in code]
  DT --> V[Verdict + reason + confidence]
  V --> SC[Self-check verify]
  SC --> OUT[report.json / .md]
```

1. **Retrieve** — Paragraph chunks; BM25 on stems; top passages + cited sources.
2. **Judge** — Local LLM marks each part: `ESTABLISHED`, `RULED_OUT`, `CONFLICTING`, `NOT_ADDRESSED`, with quotes (structured JSON from Ollama).
3. **Critics** — Code catches bad quotes, wrong dates, hedges, fragment quotes, etc.; may **re-check** once with the model.
4. **Label** — **`rules.py`** applies the annotation guide's decision table — **the model never picks SUPPORTS/CONTRADICTS/… directly**.
5. **Verify** — `verify.py` can replay the report later **without** the model (criteria V1–V13 in `docs/AGENT.md`).

### 3.3 Main code files

| File | Role |
|------|------|
| `thoth_ea/cli.py` | Commands: `doctor`, `run`, `verify`, `bench`, … |
| `thoth_ea/agent.py` | Orchestrates the loop, checkpoints, budgets |
| `thoth_ea/retrieve.py` | Segmentation + BM25 |
| `thoth_ea/judge.py` | Prompt + Ollama calls |
| `thoth_ea/critics.py` | Rule doubts sent back to judge |
| `thoth_ea/grounding.py` | Quotes must exist in source text |
| `thoth_ea/rules.py` / `verdict.py` | Decision table + reasons |
| `thoth_ea/verify.py` | Post-hoc report audit |
| `thoth_ea/ollama.py` | Server + model digest checks |
| `docs/ANNOTATION-GUIDE.md` | Human label rules (`labels/0.1`) |

### 3.4 Ideas behind it

- **Harness, not bigger model** — Architecture (search, critics, fixed labels, verification) wraps a **small** local model (`qwen3.5:4b`).
- **Evidence-first** — No quote in source → not evidence (0 fabricated quotes in benchmarks).
- **Local-first** — No cloud API in the agent; sources are files you supply.
- **Honest evaluation** — Reference labels are **AI-written and unreviewed**; held-out test ~**71%** agreement is **not** “accuracy.”
- **Future classifier** — **UltraBERT-150M** planned on Kaggle; **not** in this agent; training blocked on legal/review gates.

### 3.5 What Randy measured (quick reference)

| Slice | Agreement | Note |
|-------|-----------|------|
| Held-out test (48 claims) | 34/48 (71%) | Unbiased; run once at frozen `judge/6` |
| Validation (32 claims) | 27/32 (84%) | Optimistic — version tuned with validation visible |
| Real project docs (13 claims) | 6/13 | Over-reading common |
| Unit tests | 97/98 run | 1 live test skipped without Ollama |

---

## 4. Glossary (Randy's terms)

| Term | Meaning |
|------|---------|
| **Claim** | A statement to check against documents. |
| **Part** | Sub-piece of a claim (time, place, number, etc.) from guide step 1. |
| **Passage** | A chunk of source text sent to the judge. |
| **Judge / judge/6** | Frozen prompt version 6 — do not change before a new held-out run without Randy's approval. |
| **Label** | `SUPPORTS`, `CONTRADICTS`, `INSUFFICIENT`, `MIXED` — from code, not free-form model text. |
| **Guide / labels/0.1** | `docs/ANNOTATION-GUIDE.md` — how humans (and references) should label. |
| **Grounding** | Quote text must match source bytes at recorded offsets. |
| **verify** | CLI command; rebuilds findings from stored model output; no LLM. |
| **Task** | `task.json` — sources + claims + optional references for scoring only. |
| **Bench** | Scripted suites under `bench/suites/` (dev / test / validation). |
| **AI_DRAFT / DRAFT** | Labels or examples not human-reviewed — do not treat as truth. |
| **B1** | Named second reviewer required for pilot and reviewed labels. |
| **Fable harness** | Randy's longer-term goal (issue #1) — outcome contracts, persistence, replanning — beyond current Thoth. |
| **rc2** | Release candidate 0.2.0 staged locally; publication blocked on reviews. |

---

## 5. Where Matthew can help Randy (ranked)

Tied to Randy's own docs (`docs/PROGRESS.md`, `docs/PILOT-PLAN.md`, `review/`, README). Focus on **understanding and support**, not rewriting his repo.

1. **Run Thoth locally and learn the CLI** — `doctor`, `run`, `verify`, `bench check`. You become a second pair of hands for repro steps and demo videos. *(No code changes.)*

2. **Read `report.md` with him** — Practice spotting **over-reading** (his #1 error). Compare verdict to quotes. Builds trust before any label review. *(MODEL-CARD, EVALUATION 6.7.)*

3. **Independent “blind” read of one bench task** — Pick a `bench/suites/dev/...` task, read sources yourself, guess labels using `ANNOTATION-GUIDE.md`, then compare to reference (knowing reference is AI draft). Prepares you to discuss **B1** / second reviewer without claiming to be B1 unless Randy asks.

4. **Pilot logistics (human)** — If Randy names a second reviewer, help schedule time, ledger checks, or dry-run `tools/validate.py` on pilot files — **only after G0 execution approval**. *(PILOT-PLAN gates.)*

5. **Reviewer / legal handoff packaging** — He already built review zips; Matthew could help track who received `review/INDEPENDENT-REVIEW.md` vs `LEGAL-REVIEW.md` and dates — **owner actions, not Workshop code.**

6. **Kaggle / Windows path hygiene** — When Randy rebuilds rc2 with the newer `kaggle/thoth_kaggle_run.py`, Matthew can re-run private notebook smoke tests if Randy wants — **only with explicit approval** (public upload grants broad licence per `evidence/kaggle-terms-2026-11-22.md`).

7. **Workshop alignment (later)** — Issue #1 describes a **Fable** harness (intent, persistence, replanning). Matthew can map concepts to Workshop/Lucy work **in conversation** — do not merge codebases without Randy's ask.

8. **Low priority for now** — UltraBERT training, changing `judge/6`, or re-running the **held-out** suite (forbidden without Randy's approval per PROGRESS).

---

## 6. Who does what

| Work | Cursor (cloud) | Codex + Matthew (Windows) | Matthew alone |
|------|----------------|---------------------------|---------------|
| This plan & Workshop PR | ✓ | Read `PLAN.md` | Approve direction with Randy |
| Clone Thoth branch | Blocked on Workshop VM; read via API | ✓ setup | Git auth |
| Install Python/Ollama/model | N/A | ✓ walkthrough | Click-through installs |
| `doctor`, `run`, `verify` | Partial (tests only) | ✓ first success path | Repeat runs |
| Explain reports / guide | Summaries in plan | ✓ interactive | Study `ANNOTATION-GUIDE.md` |
| Pilot B1 / legal / publication | None | None | Randy owner decisions |
| Changes to Thoth repo | **None** unless Randy asks later | **None** without Randy | — |
| Issue #1 harness design | Research memos if asked | Brainstorm with Randy | — |

---

## 7. Paste-ready prompt for Codex (Matthew's PC)

```text
Matthew is setting up Randy's Thoth Evidence Analyst on Windows. Read Workshop docs/plan/fenton-lab/PLAN.md (section 2) and follow it step by step with him.

Repo: github.com/scottymicfree/fenton-lab-thoth — branch feature/evidence-agent-001 at 9437aaf8.
Goals tonight: clone, venv, Ollama + qwen3.5:4b, python -m thoth_ea doctor → READY, unittest discover -s tests, run examples/project-status/task.json, verify the report.

Explain each command in plain language. If verify fails on paths, use --task with the matching bench/suites/.../task.json as in PLAN.md. Do not change Randy's repo. Log what worked and what failed.
```

---

## 8. Questions worth asking Randy

1. Can you add Matthew (or his GitHub user) as a **read collaborator** if clone fails?
2. What **Ollama version** and **model digest** are you on today — still `qwen3.5:4b` on the RX 580?
3. Has anyone started the **independent human review** (private bundle handed off)?
4. Who might serve as **B1 second reviewer** for the BLS pilot — or is pilot still on hold?
5. After the legal review, will data stay **licence-on-hold** or move to **CC BY 4.0**?
6. May Matthew run a **dev bench** (`bench run dev`) on his machine and share only aggregate agreement — not public upload?
7. For `verify` on your saved reports, do you want **relative task paths** in future exports so Linux/Mac partners do not need `--task`?
8. On issue #1 (Fable harness): what is the **next concrete milestone** vs Thoth 0.2.0 maintenance?
9. Is `feature/evidence-agent-001` still the integration branch, or will you merge to `main` soon?
10. Anything you want Matthew **not** to touch (held-out suite, Kaggle dataset, review zips)?

---

## 9. Linux VM run log (2026-12-09, ~12:30 PM CST)

Environment: Workshop cloud agent could not clone `fenton-lab-thoth` (`remote: Repository not found` with Cursor git token). A **separate cloud worker** cloned the repo with Matthew's GitHub access.

| Command / action | Result |
|------------------|--------|
| `git clone` on Workshop VM | **FAIL** — no token access |
| Checkout `9437aaf8` on worker | **OK** |
| `python3 -m venv .venv` | **OK** (after `python3.12-venv` package) |
| `python -m unittest discover -s tests -v` | **OK** — 97 passed, 1 skipped |
| `python -m thoth_ea bench check dev` | **OK** |
| `python -m thoth_ea doctor` | **FAIL** — Ollama not installed |
| `python -m thoth_ea run examples/project-status/task.json` | **FAIL** — Ollama connection refused |
| `python -m thoth_ea verify` on 20 `evidence/.../*.json` with `--task` | **OK** — 20/20 PASSED |
| Same verify without `--task` | **FAIL** — Windows path / V11 errors |

**Conclusion:** Static checks and verification replay work without a GPU model. End-to-end `run` needs **Ollama + qwen3.5:4b** on Matthew's Windows PC (or a machine with Ollama installed).

---

## 10. References (in Randy's repo, branch `feature/evidence-agent-001`)

- `README.md` — status, quick commands  
- `docs/AGENT.md` — full agent design and verify criteria  
- `docs/PROGRESS.md` — done / next / blockers  
- `docs/PILOT-PLAN.md` — BLS pilot gates  
- `docs/MODEL-CARD.md` — limitations and metrics  
- `docs/EVALUATION.md` — bench methodology  
- `review/INDEPENDENT-REVIEW.md`, `review/LEGAL-REVIEW.md`  
- GitHub issue **#1** — Fable / outcome harness vision  

---

*Plan only. No changes to Randy's repository. No issues or PRs opened there.*