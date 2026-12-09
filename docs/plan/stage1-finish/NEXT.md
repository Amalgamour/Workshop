# Next queue for Prima

**Steer:** **t813u** framing first; **t816u** — Director is not a gear in the loop; **11** is end-only go (may swap crit **10** job at that review only).

**Done sets:** **16**, **17**, **13**, **02**, **18** (0498 §4 crit **1–5, 7–9** on `packs`; **05.11** @ **7b214599**, check PR **#33**).

**In flight:** Codex-2 **SET-03** (**0424**); Codex-2 **0427**.

**0498 crit 9:** **05.10** failed @ **53751842** (PR **#31**). **05.11** **passed**, closed @ **7b214599** (PR **#33**, seq **269**). Scoped: wf does **not** log claim refusals — verbatim refusal in **0498** face **06** seq **263**; **0413** seq **71** in same window.

---

## MVP §4 — after **0498.05.11** (`packs` **7b214599**)

| Crit | Status | Notes |
| --- | --- | --- |
| **1** | **Proven** | |
| **2** | **Proven** | |
| **3** | **Proven** | Scoped **WF-CHAIN** (**05.09**) |
| **4** | **Proven** | |
| **5** | **Proven** | |
| **6** | **Partial** | **SET-03** / **0424** (Codex-2) |
| **7** | **Proven** | Live named-record checks |
| **8** | **Proven** | |
| **9** | **Proven** | Scoped (**05.11**); face **06** + **0413** seq **71** |
| **10** | **Open** | **Ready now** → **0405** (**SET-21**) |
| **11** | **Open (end only)** | Director go / hold / redo — separate record |

---

## Ready now — FRAMING (**SET-21**, crit **10**)

### **90.50.10.0405** — second-field trial

Hand one Cursor sub-lead **0405** only. **Framing only** — no **0423** locks, no enforcement suite (**t813u**).

#### Before init

- On `packs`, confirm **90.50.10.0405** is **unused** (no existing page tree / log). Stop and escalate if initialized.

#### Face **01** (goal)

| Field | Content |
| --- | --- |
| **Title** | **Cursor cloud agent setup SOP** (Prima default; Matthew may swap at end-only review) |
| **Why** | MVP §4 crit **10**: run a **non-code** job through the same grammar (page, faces, passes, board) without growing **0498**. |
| **Done-when** | One pass **05.01** closed **passed**; SOP delivered; misfit list in return; board shows **0405** once. |

#### Grant (docs only)

- **In:** `docs/plan/s1-crit10-0405/**` (and page faces / pass pack as usual).
- **Out:** `src/**`, `Cargo.toml`, force push, merge `main`, credential-bearing remotes.

#### Deliverable

A short markdown SOP under `docs/plan/s1-crit10-0405/` that tells a Cursor cloud agent how to set up for Workshop **wf** work:

1. Clone the granted repo.
2. Build **wf** from workflow pin **f8ae3863** (not `packs` tip for the binary).
3. Run **wf** with `GIT_CONFIG_GLOBAL=/dev/null` `GIT_CONFIG_SYSTEM=/dev/null` (**S1-LATER-A** recipe until code fix).
4. Fetch `packs` with an **explicit refspec** (no implied credentials in URL).
5. **Stage by path only**; never `git add -A` / `commit -a`.
6. Push **only** granted branches; **never** `--force` / force-with-lease unless Prime reopens.
7. **Never** merge `main` (or default trunk).
8. **Secret scan** on staged diff before every commit (same patterns as builder queue).
9. **Stop at return** — builder/sub-lead does **not** check, signoff, or close.

#### Pass **05.01** flow

`draft` → `pack` → `publish-pack` → `issue` → `claim` → build SOP → `return` → (**checker**) → (**Prima** signoff + close).

- Sub-lead orchestrates; **never** logs check, signoff, or close.
- **Step-5 gate:** return commit pushed to **origin** before check.
- Return body must include **misfit list**: any word or step that did not fit page / faces / passes / board grammar (or state **none**).

#### Evidence (**05.09** / **05.11**, **S1-LATER-K**)

- Pack **`checks:`** — **live** commands finding **named** records (page init, pass ids, board line for **0405**). No snapshot files; no `cmp` to saved grep; evidence paths **outside** search pathspec.
- Exclude `docs/plan/s1-framing-*` and crit-10 evidence drafts from commit pathspec if they would pollute searches.
- Checker/report branch: **`WF-CHAIN.md`** written **after** return (must not cite its own return SHA inside searched tree).
- Independent check PR + builder report PR.

#### Board

- After close, `wf board` (or book board when **0424** lands) must show **0405** at least once in the evidence packet; pack names the exact command.

**Authority:** **D156**; wf pin **f8ae3863**. **Prima** signoff + close only.

---

## After crit **10** closes — what remains for Stage 1

| Item | Kind | Notes |
| --- | --- | --- |
| MVP §4 **6** | Framing | Full board line — **SET-03** / **0424** (Codex-2); partial until check/close on pin |
| MVP §4 **11** | End-only | Matthew walkthrough + go/hold/redo in `docs/review` — **not** in builder loop |
| **G1–G7** polish | **LATER** | **SET-01**, route sets, **LATER A–K** — hardening after framing (**t813u**) |
| **0427** shop clock | Framing adj. | **SET-20** after Codex design |

Stage 1 **done** ruling unchanged: **G1–G7 + 0498 §4** (**D131**); crit **10** on **0405** completes §4 evidence except **6** and **11**.

---

## Wait

| Item | Why |
| --- | --- |
| **SET-03** / **0424** | MVP **§4.6** |
| **SET-20** | **0427** build after design |
| **SET-01**, **LATER A–K** | Post-framing hardening |

Model: Cursor (planner)