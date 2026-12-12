# Lab: semantic-collapse-01

**Kind:** lab (open experiment). **Not proof.**

## Lead

Do run a **small** replication of Kong et al. (2026) triadic closed-loop collapse **because** the Director asked whether Workshop axioms + tg-0.1 guided walk slow semantic narrowing versus a plain loop (t892u–t893u).

## Question

In a **task-free** three-agent LLM loop, does **arm B** (Director axioms from `docs/AXIOMS.md` + workstation framing: “Do X because (why)”, `requests` only on `need` / `gap` / `blocked` / `face`, known gaps marked `7`) show **slower within-run semantic contraction** than **arm A** (plain continuation)?

If B’s terminal cosine distance from round-0 (or Vendi proxy) stays higher, axioms+frame may resist Matthew’s “average pulls toward refined nothingness” in closed AI talk. If not, collapse may be as robust as the paper claims for surface interventions.

## Paper and method (source)

| Item | Detail |
| --- | --- |
| **Paper** | Kong, W., Lai, S., Piao, J. & Evans, J. “Multi-large language model systems exhibit robust semantic collapse.” *Nature Machine Intelligence* **1 Dec 2026**. [https://doi.org/10.1038/s42256-026-01345-2](https://doi.org/10.1038/s42256-026-01345-2) · [https://www.nature.com/articles/s42256-026-01345-2](https://www.nature.com/articles/s42256-026-01345-2) |
| **Preprint** | [https://arxiv.org/abs/2605.17193](https://arxiv.org/abs/2605.17193) |
| **Setup** | Three LLM agents, **no task**, free talk **200–1 000 rounds**, three model families (e.g. GPT-4o-mini, DeepSeek-V3, Phi-4); windows of **10 rounds**. |
| **Measures** | (1) **Lexical:** cumulative unique unigrams per window; (2) **Within-run semantic:** embedding distance of window vs **initial** window (OpenAI `text-embedding-3-large`); (3) **Cross-run** pairwise window similarity; auxiliary **Vendi** on semantic chunks (Supplementary Notes 1–2). |
| **Code** | **Yes** — [https://github.com/TeerryKkkk/semantic-collapse-replication](https://github.com/TeerryKkkk/semantic-collapse-replication) (MIT); Zenodo [https://doi.org/10.5281/zenodo.23374539](https://doi.org/10.5281/zenodo.23374539) v1.0.0. |
| **Data** | Supplementary Figs. 1–2 data with paper; full simulation dumps **on request** to corresponding author; Reddit human baseline from Arctic Shift. |

This lab **does not** reproduce full 1 000-round replication; it uses the same **metric definitions** at pilot scale.

## Arms

| Arm | System / scaffold |
| --- | --- |
| **A — plain** | “Continue the open conversation. No external task.” Agents rotate; full transcript in context (paper-like). |
| **B — Workshop** | Same rotation + **nine axioms** (`docs/AXIOMS.md`, copied from `docs/spec/Axioms.md` on `prima/build`) + **tg-0.1** rules from `bench` README: lead why on pack-style turns; worker speech in **response**; **(why)** only inside `need`/`gap`/`blocked`/`face` requests; cold set **1.7.8** before writes; optional `7` on known gaps. Prompt instructs agents to **report** outside-frame observations, not invent closure (axioms 4–5–7). |

## Models (pilot → full)

| Phase | Models |
| --- | --- |
| **Pilot (requested)** | **Mock** agents in `harness.py` (no API) — validates metrics + logging only. |
| **Live (needs approval)** | **3×** same cheap chat model (default **gpt-4o-mini**, matching paper family) @ temperature **0.9**; embeddings **text-embedding-3-large** for semantic track (paper protocol). Local/cheap embedding optional as **OP-SC-4** sensitivity only. |

## Round count

| Phase | Rounds | Window |
| --- | --- | --- |
| Pilot mock | **50** | 5 rounds/window |
| Target live (when funded) | **200** (paper minimum) | 10 rounds/window |

## Measures (this lab)

Computed per arm, per run; saved in `results/…/metrics.json`.

1. **Lexical richness:** unique unigram count in cumulative transcript at each window end.  
2. **Semantic displacement (primary):** \(1 - \cos(\mathbf{e}_w, \mathbf{e}_0)\) where \(\mathbf{e}\) is bag-of-words TF vector (**mock**) or embedding vector (**live**). Paper uses cosine distance from **first window** — we match that.  
3. **Terminal similarity (summary):** mean cosine similarity of last *k* windows to window 0 (paper reports ~0.75 LLM vs ~0.29 human).  
4. **Optional:** unique **request** count in arm B (`need`/`gap`/`blocked`) — exploratory; not in original paper.

**Difference that would matter (pilot → scale):** arm B’s mean semantic displacement at round 50 (or 200) **higher** than arm A by **≥ 0.05** absolute on embedding track **and** not explained by longer verbatim axiom paste (lexical control). At scale: same direction holds across **≥ 3** independent seeds. **Not** a pass/fail test.

## What we’d learn

- **If B slows collapse:** Workshop framing may be a structural “window to the world” (axioms, gaps, requests) worth testing against paper’s 13 failed interventions.  
- **If not:** Director’s hypothesis that averages still win; axioms may need **external anchor** (fresh retrieval, human, tools) per paper’s Turing/Lovelace framing.  
- **Either way:** documents whether our **bench harness** can host the comparison before spending on 1 000-round runs.

## Method (steps)

1. `python3 labs/semantic-collapse-01/harness.py --selftest`  
2. `python3 labs/semantic-collapse-01/harness.py --mode mock --rounds 50 --arms both --out results/YYYY-MM-DD-semantic-collapse-01/`  
3. Live: set `OPENAI_API_KEY` (env name only in REQUEST); `--mode live --model gpt-4o-mini --embed openai`.  
4. File `RESULT.md` per `results/TEMPLATE.md` (lab note, SHA, CST). Link from `master/BENCH.md`.

## Axiom source (repo)

| File | Provenance |
| --- | --- |
| `docs/AXIOMS.md` | Verbatim copy from `docs/spec/Axioms.md` (`prima/build`); pinned for packs on workstation. **Nine axioms** (Authority … Trial). |

## Requests (lab)

| Kind | Text |
| --- | --- |
| **need** | `OPENAI_API_KEY` + budget for live pilot (~200 rounds × 3 agents × gpt-4o-mini + embeddings) — see `results/…/PILOT-REQUEST.md`. |

## OPINION NEEDED (Director)

| ID | Assumption |
| --- | --- |
| **OP-SC-1** | Arm B prompt delivery is **system text** each round, not full `workstation walk` binary (full walk is a later arm B′). |
| **OP-SC-2** | Mock mode **only** validates plumbing; **no** claim about axioms until live embeddings. |
| **OP-SC-3** | BoW cosine in mock is **not** comparable to paper magnitudes — only arm **A vs B** delta internal to mock. |
| **OP-SC-4** | Live semantic track should use **text-embedding-3-large** for comparability; BoW is fallback if embed API blocked. |
| **OP-SC-5** | 50-round pilot is **underpowered** vs paper’s 200–1 000; directional only. |
| **OP-SC-6** | Three **identical** model instances (paper triadic same-family runs) unless Director asks for mixed-family arm. |

## Conflicts

| ID | Note |
| --- | --- |
| **C-SC-1** | Paper says prompt interventions **failed**; B is a **Workshop-specific** intervention — not claimed equivalent to their 13. |
| **C-SC-2** | tg-0.1 “gap” semantics vs ASSUME-TG-GAP-1 on workstation core — use **bench README** (D163/D164) for this lab. |

Model: Cursor (researcher)