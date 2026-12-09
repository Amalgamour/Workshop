# Next queue for Prima

**Steer:** **t813u** framing first (**LATER** hardening only in **PLAN.md**); **t816u** — nothing waits on Matthew except **criterion 11** go/hold/redo (and optional crit **10** field swap at that review).

**Packs tip (fetched):** `origin/packs` @ **1ab04797** (`0405.05.01` Prime signoff + close).

**Done sets:** **16**, **17**, **13**, **02**, **18**, **21** (**0405.05.01** @ **1ab04797**, checker re-check PR **#36**, return **e9faa46f** seq **29**).

**In flight:** **SET-03** / **0424** (returned, not closed); Codex-2 **0427** design.

---

## MVP §4 — after **0405.05.01** (`packs` **1ab04797**)

| Crit | Status | Proof pointer | Scoped caveat |
| --- | --- | --- | --- |
| **1** | **Proven** | **0498** walkthrough + **seqaddr validate** in framing passes; **05.03** @ **1a6d4cb** (PR **#17**/**#18**) | |
| **2** | **Proven** | Refusal + retry in **0498** log / framing evidence | |
| **3** | **Proven** | **0498.05.09** @ **7f6a2790**; **WF-CHAIN.md** on report branch (PR **#28**/**#29**) | Chain doc post-return, not in return commit |
| **4** | **Proven** | Handoffs in **0498** / **0405** `log.jsonl`; `wf verify` on closed pages | |
| **5** | **Proven** | Multi-pass history on **0498** (**05.05**–**05.11**, failed checks retained) | |
| **6** | **Partial** | Book board labels land in **0424** — **SET-03** below | **0424.05.03** returned; check **fail**; not closed |
| **7** | **Proven** | **0498.05.09** live named-record `checks:` | No snapshot / `cmp` |
| **8** | **Proven** | Fresh-session / cite exercise in framing checks (e.g. **05.04** PR **#21**) | Matthew judges answer quality at **11** |
| **9** | **Proven** | **0498.05.11** @ **7b214599** (PR **#33**, seq **269**) | Refusal in face **06** seq **263**; wf omits claim-refusal log lines; **0413** seq **71** |
| **10** | **Proven** | **0405.05.01** @ **1ab04797**; SOP under `docs/plan/s1-crit10-0405/`; PR **#36** | Late release seq **27**; **publish-pack** / **try-out** lack log seqs; check **c3** vs stale **PAGES.csv** “unused” |
| **11** | **Open (end only)** | *No Director decision recorded* | Go / hold / redo separate from builder loop |

---

## **0424** on `packs` (planner read)

| Fact | Value |
| --- | --- |
| Log entries | **64** (`pages/90.50.10.0424/log.jsonl`) |
| Open pass | **05.03** |
| **Return** | seq **57**, builder **Grok-5**, commit **96a639bd** |
| **Check** | seq **60**, verdict **fail** (focused `page_0424` ok; packed full-suite check failed — same six Windows baseline names as return) |
| **Close** | *none* |
| Face **06** seq **63** | Recheck then **Prime** signoff + close |

**Conclusion:** **Returned** — queue **SET-03** to finish crit **6**, not the crit **11** packet yet.

---

## Ready now — FRAMING (**SET-03**, crit **6**)

### Close **90.50.10.0424.05.03** and prove MVP §4 **6**

**Goal:** Book board shows **holder / step / next** with **D152** labels (**claimed by**, **lock held by** when applicable) during live runs; **0424** pass closed **passed** on `packs`.

**Who:** Checker re-run → **Prima** signoff + close only (planner does not sign or close). Codex-2 context already in face **06**; no second sub-lead unless Prima reopens grant.

**Steps**

1. **Pin / branch** — On checker box, checkout return **96a639bd** (or successor if republished). Builder branch `grok5/0424-board-labels-2026-12-08` from pack start **1034432b**.
2. **Recheck** — Run packed checks: `cargo test --offline --test page_0424` (must pass). Treat `cargo test --offline --no-fail-fast` per face **01** done-when: **no new failing test name** vs named start baseline on the **same OS** (return already documents six pre-existing **wf.rs** names on Windows — **S1-LATER-G**, not framing blockers).
3. **Board evidence for crit 6** — Capture saved `wf board` (book) and `wf board 90.50.10.0424` (or **0498** / **0405** during a framing step) showing **holder, step, next** with D152 row text. Attach to check report or `docs/plan/stage1-finish/` evidence note (docs only; pathspec exclude from pack searches per **LATER-K**).
4. **Publish** — Push log prefix / page tree to `packs` per usual wf publish rules; return SHA on **origin** before check (**step-5 gate**).
5. **Signoff + close** — **Prima** on `packs` after independent check **passed**. Record pins in SET-03 report.

**MVP §4.6 done when:** **0424.05.03** closed **passed**; book-board row behavior cited in check; framing board captures linked from Stage 1 finish docs.

**Out of scope:** **0423** lock suite (**LATER**), full-suite green on all OSes (**LATER-G**), **0498** / **0405** re-runs.

---

## Wait

| Item | Why |
| --- | --- |
| **Criterion 11** | End-review packet + Matthew walkthrough — after **6** closes |
| **SET-20** / **0427** | Shop clock build after Codex design |
| **SET-01**, **LATER A–K** | Enforcement / hygiene — **LATER** only |

**After §4.6 closes:** Planner should draft the **criterion 11** end-review packet (plain-language list of criteria **1–10** with proof pointers and scoped caveats) for Matthew’s go/hold/redo — **no** go recorded until he acts.

Model: Cursor (planner)