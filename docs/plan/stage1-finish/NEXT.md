# Next queue for Prima

**Steer:** **t813u** framing first; **t816u** — never cast the person in the loop; **11** is end-only go. Nothing waits on Matthew except new rulings, crit **10** field pick, and final go.

**Done sets:** **16**, **17**, **13**, **02** (`packs` **2087d7c**, check PR **#19**).

**In flight:** Codex-2 **SET-03** (**0424**); Codex-2 **0427**.

**0498 pass tail:** **05.05** fail (PR **#23**); **05.06** withdrawn; **05.07** fail (PR **#25**); **05.08** fail (PR **#27**); **05.09** **closed** @ **7f6a2790** (PR **#28** / **#29**). Lessons → **S1-LATER-K** in **PLAN.md**.

---

## MVP §4 — after **0498.05.09** (`packs` **7f6a2790**)

| Crit | Status | Notes |
| --- | --- | --- |
| **1** | **Proven** | |
| **2** | **Proven** | |
| **3** | **Proven** | Scoped: **WF-CHAIN.md** on report branch (post-return), matches log |
| **4** | **Proven** | |
| **5** | **Proven** | |
| **6** | **Partial** | Awaits **0424** / **SET-03** (Codex-2) |
| **7** | **Proven** | Live checks: lines must hit **named** records; no snapshot / `cmp` |
| **8** | **Proven** | |
| **9** | **Open** | **Ready now** → **05.10** |
| **10** | **Open** | **90.50.10.0405** after **9** — see **PLAN.md** |
| **11** | **Open (end only)** | Director go — separate record |

---

## Ready now — FRAMING

### **0498.05.10** — MVP §4 **9** one worker per page (SET-18)

Hand one Cursor sub-lead **0498** only, pass **05.10**. **No** **0423.05.08** / lock suite (**t813u**).

**Goal:** One **refusal** on this page while a **second page** (e.g. **0413**) shows parallel progress in its log — MVP §4.9 evidence without hardening closes.

**Walkthrough (builder + sub-lead orchestration)**

1. Open an **active** hold on **0498** face **05** (or **01**/**04** per pack) via normal claim/return through **step 5** only.
2. In the same window, drive **0413** (or other assigned page) one visible step forward (claim/return or equivalent) so its `log.jsonl` advances.
3. Attempt a **second worker** action on **0498** that wf must **refuse** (second claim, face-write, draft, pack, etc. — pack names which).
4. Sub-lead stops at **return**; **return SHA pushed to origin** before any check (**step-5 gate**). Sub-lead **does not** log check, signoff, or close.

**Evidence** — same design as **05.09** / **S1-LATER-K**

- Pack **`checks:`** — **live** commands that must find **named** records (refusal text, seq ids, parallel page lines). **No** empty snapshot; **no** `cmp` to a saved grep file; **no** evidence file inside the search pathspec.
- Pathspec **excludes** evidence artifacts (`docs/plan/s1-framing-*`, transcripts, snapshots).
- After return is on **origin**, checker/report branch carries **`WF-CHAIN.md`** narrating the scenario and pointing at log lines (written **after** return — must not embed the return commit SHA as proof inside the searched tree).
- Checker PR + report PR; **Prima** signoff + close only.

**Authority:** **D156**; wf pin **f8ae3863**. **Out of scope:** crit **6**, **10**, **0423** assign-set (**LATER-J**).

---

## Criteria **10** (after **05.10** closes)

Reserve **90.50.10.0405**; Matthew picks the non-code job on face **01**. Smallest proof in **PLAN.md** (init → one pass → close + misfit list).

---

## Wait

| Item | Why |
| --- | --- |
| **SET-03** / **0424** | Full MVP **§4.6** |
| **SET-20** | After Codex **0427** design |
| **SET-01**, **LATER A–K** | Hardening / evidence hygiene (**PLAN.md**) |

Model: Cursor (planner)