# Next queue for Prima

**Steer:** **t813u** framing first; **t816u** — never cast the person in the loop; **11** is end-only go. Nothing waits on Matthew except new rulings and final go.

**Done sets:** **16**, **17**, **13**, **02** (`packs` **2087d7c**, check PR **#19**).

**In flight:** Codex-2 **SET-03** (**0424**); Codex-2 **0427**.

---

## MVP §4 — after **0498.05.04** (`packs` **2fa564bb**)

Check: PR **#21** (`cursor/check-s1-framing-04-2026-12-09`, `docs/plan/s1-framing-04/CHECK.md`). Report: PR **#20**.

| Crit | Status | Notes |
| --- | --- | --- |
| **1** | **Proven** | |
| **2** | **Proven** | |
| **3** | **Partial** | Return-commit transcript: **14/16** wf blocks; mixes **seqaddr** with failed **publish-pack** |
| **4** | **Proven** | |
| **5** | **Proven** | |
| **6** | **Partial** | Awaits **0424** / **SET-03** (Codex-2) |
| **7** | **Partial** | Saved grep **41** lines vs **88** live re-run |
| **8** | **Proven** | |
| **9** | **Open** | See **PLAN.md** SET-18 framing plan — not **05.05** |
| **10** | **Open** | Own **04NN** page after **9** |
| **11** | **Open (end only)** | Director go — separate record |

---

## Ready now — FRAMING

### **0498.05.05** — Prove MVP §4 **3** and **7** (SET-18)

Hand one Cursor sub-lead **0498** only, pass **05.05**.

**Goal:** Close crit. **3** and **7** as **proven**, not partial.

**Crit. 3 — worker follows wf `Next:`**

- Re-run the walkthrough for this pass only; capture a **complete** transcript (**16/16** wf command blocks, or whatever count face 01 lists) **committed at the return commit** (file path fixed in pack, e.g. under `docs/plan/s1-framing-05/`).
- Transcript shows each command matching the prior wf **`Next:`** line; **no** person actor steps.
- Do **not** mix in a failed **publish-pack** or off-scope **seqaddr** side quest in the same artifact — if validate runs, it must be on the happy path or a separate named job.

**Crit. 7 — records searchable**

- At **return** time, re-run the exact **git grep** / search commands from the pack.
- Save output in the return bundle; **`checks:`** must assert **exact line counts** match live (e.g. `wc -l` equals expected), **not** `>=` thresholds (**S1-LATER-F**).
- Push includes return + evidence; checker verifies hits against addresses/titles in the why.

**Authority:** **D156**; wf pin **f8ae3863**; pack start = workflow pin for code pages (**S1-LATER-E**). **Prima** signoff + close.

**Out of scope for 05.05:** crit. **6** (0424), **9**, **10**, **0423** band-door assign-set (**S1-LATER-J**).

---

## Criteria **9** and **10** (after **05.05**)

| Crit | When | What |
| --- | --- | --- |
| **9** | **0498.05.06** (planned) | One refusal + parallel page motion in log; no **0423.05.08** / full lock suite (**t813u**). |
| **10** | New **04NN** page | Non-code second-field trial; MVP forbids growing **0498**. |

---

## Wait

| Item | Why |
| --- | --- |
| **SET-03** / **0424** | Full MVP **§4.6** |
| **SET-20** | After Codex **0427** design |
| **SET-01**, **LATER A–J** | Hardening / cleanup (**PLAN.md**) |

Model: Cursor (planner)