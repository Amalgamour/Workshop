# Morning report — overnight fire sale (full trial draft)

**For:** Matthew, Director.  
**Writer:** Cursor (designer).  
**Branch:** `firesale/morning-report-firesale-full-2026-12-10`.  
**Base:** `firesale/morning-report-firesale-2026-12-10` @ `5ab34a37ab5a8b95d9dc98283a3f8da116309669`.  
**This is a trial draft.** Prima still shapes the finished morning report.  
**Nothing from the fire sale is merged or seated.**

Carried forward from `docs/journal/firesale-2026-12-10/morning-report-firesale/SECTION.md` and `docs/journal/firesale-2026-12-10/morning-section-stage3/SECTION.md`.

---

## Standing picture

Stage 2 is the **Workshop Manager**.

You approved **four goals on 2026-12-09**.

Goal 1 is start the Workshop Manager so work can be seen **without commands**.

Goal 2 is **show the board**.

Goal 3 is **sign-in** so the Workshop Manager knows **who is working**.

Goal 4 is **start connecting wf** into the Workshop Manager.

Sign-in in this stage is **not** secured login.

**Secured sign-in** is **later work**. It is **not** Stage 2.

**Lock the door** moved to a **later stage**. That stage is **not named here**. It is **not** Stage 2.

The Stage 2 overview and core list on `cursor/stage2-cores-2026-12-09` @ `06a75717` are **a proposal**. They are **not seated**.

On `docs/design/cores/NIGHT-INDEX-2026-12-09.md` at that commit, **line 37** is the Matthew / roadmap Stage 2 line and **line 213** is the unpark summary row.

The **pass cycle** is **draft** → **packed** → **ready** → **open** → **return** → **review** → **closed**.

The **claims table** lists every **live** pass that still has a **claim**, including **return** and **review**. It is **not** only passes whose tail is **open**.

**Claimed by** and **lock held by** stay **separate** fields.

Staff carry queued Workshop Manager work and checker passes without putting you in the operator loop.

Your touchpoints are **new rulings**, **your own Stage 1 verification**, and **Stage 1 go / hold / redo** after that.

---

## Stage 1

The **Stage 1 framing loop works on Linux through round 10**, on `cursor/wf-work-session-2026-12-09` @ `180d292ad50fed8731697539d3bbaed93e930c5f`.

**You still verify Stage 1 yourself** on Windows PowerShell.

This draft does **not** report that verification as done.

Your **go**, **hold**, or **redo** on Stage 1 is **still open**.

Overnight trial journals support your check. They do not replace it.

---

## Scale on origin

When this draft was written, origin had **92** `firesale/*` branch heads.

The short report on `firesale/morning-report-firesale-2026-12-10` counted **90**.

The stage3 morning input counted **88**.

**The count keeps rising** while the fire sale continues.

Almost all of it is **trial journals**, **checker passes**, and **scratch spikes**.

No seated fixes landed on shipped `wf` source from this set.

---

## Stage 1 — hands-on path and checklists

**Original checklist** — `firesale/stage1-checklist-2026-12-10` gives a PowerShell walk for `wf work` on page `10.10.10.9091`.

**Return path trials** — `firesale/stage1-aid-path-2026-12-10` and checker fix the aid so the filed return lives under `practice-wf-work\game\.workshop\returns\`, not only under `practice-wf-work\.workshop\returns\`.

**Checklist path drafts** — `firesale/stage1-checklist-path-2026-12-10` and `firesale/stage1-checklist-path-2-2026-12-10` @ `13430a5e` align checklist lines to  
`practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md`. The path-2 checker **passed**.

**Snags list** — `firesale/stage1-snags-2026-12-10` records Windows and HOWTO friction for your run.

**Newcomer walk-through** — `firesale/newcomer-walkthrough-2026-12-10` @ `673e7029c95dcfafbe001810c418ac946140f7eb`. A Linux agent followed only the HOWTO on the same wf pin. The happy path worked with sample answers. PowerShell pasted into Git Bash failed before wf started. The job box hand path (`wf claim`, commit, `wf return`) does not work from those words alone. Existing `cargo test -p wf` on that checkout: **384 passed, 0 failed** (no new tests on that branch).

**Hostile wf pass** — `firesale/wf-hostile-2026-12-10` @ `60a3c9422065966b5b02abac617026e5cd1fd618` stress-tested the pin without editing `wf` source. The written Linux loop ran twice and exited 0. With git identity: **384 passed, 0 failed** on the main suite. The branch adds **10 ignored** defect tests in `tests/firesale_hostile.rs` (path escape, checks reading outside the tree, `may touch` dot-dot, and related items). Those are ranked in the report; six block the framing loop.

**wf source map** — `firesale/wf-source-map-2026-12-10` @ `3d201190e368e4429230669a41dda45ef6e644a1` maps every `wf` command to `src/` files and line anchors. Checker `firesale/wf-map-check-2026-12-10` @ `0325e76055b7ac1b92a09a1de6376f2c5f68687a` **passed** the document read.

---

## Stage 2 — Workshop Manager goals and framing

**Queued build plan** — `firesale/stage2-plan-2026-12-10` @ `d132c9b4ad3c2c83accf3498264e295b40f9cd5e` (Prima). Six doors and masters, sixteen job and lab pages, eight sub-lead sets, twenty-nine passes. Sets 1–6 cover the four goals. Sets 7–8 wait on `wf build`, which is not on the pin. Eleven four-part questions sit in the plan; defaults are not rulings. Plan checker `firesale/stage2-plan-check-2026-12-10` @ `ea21577a54028fa050ddd20668e20344ac709905` validated structure locally.

**Sign-in vs lock the door** — `firesale/stage2-plan-signin-wording-2026-12-10` @ `789dc2ea69d56dc2ca6a910dd17589887122e5b2` audited the plan: **zero** rows describe Stage 2 as lock the door; **zero** real ties between sign-in / goal 3 and lock the door. Writer list and machine account stay with lock the door later (`PLAN.md` line 307; `WO-S2-04-sign-in.md` line 58).

**Per-goal framing** — trial notes and checkers on `firesale/goal1-framing-2026-12-10`, `firesale/goal2-framing-2026-12-10`, `firesale/goal2-framing-fix-2-2026-12-10`, `firesale/goal4-framing-2026-12-10`, and `firesale/signin-framing-2026-12-10` spell each goal in plain words for WM copy.

**Four goals combined** — `firesale/four-goals-framing-2026-12-10` failed on a stale goal 3 tie to lock the door. Copy-fix `firesale/four-goals-framing-fix-2026-12-10` @ `f9f923ee` and its checker **passed**; use the fix copy for morning wording.

**Stale Stage 2 / lock inventory** — `firesale/stale-stage2-wording-2026-12-10` lists **39** hits across standing docs; checker passed with weak flags on two overview lines. Do not “correct” NIGHT-INDEX **lines 37 and 213**.

**Stage 2 walk** — `firesale/stage2-walk-2026-12-10` names the step words a reader should see against cores and the plan.

**Book setup rehearsal** — `firesale/book-setup-2026-12-10` @ `8b673f9af325a503ca6c347d83124ef1b42dc004` trials NN00/NN01 register shape for desk `90.50.10` with checker.

**Open-pass wording gap** — `firesale/open-pass-claims-wording-2026-12-10` @ `aec395441f54c571638df538acd851f50ca1148f` lists **16** lines in the Stage 2 plan and framing notes that still say **open pass** or **open claims** only. Settled display needs **return** and **review** in the claims table. Prima may tighten plan language; the sign-in vs lock-the-door audit still **passes**.

---

## Research

**WM research vs four goals** — `firesale/research-four-goals-2026-12-10` @ `6e11e1a16d89dfff146613839328a794ef66d4a2` reads pinned `RESEARCH.html` and `RESEARCH-TEMPLATES.html` on `cursor/wm-research-2026-12-09` @ `8827b915`. All four goals **help**. Partial gaps remain on template pass-cycle wording vs the main research doc and on claim display vs separate **claimed by** / **lock held by** columns. Research does **not** make secured sign-in a Stage 2 gate.

Checker `firesale/research-four-goals-check-2026-12-10` @ `cb3c3b7b14f73bf579d8aded66f00fc0c3d0e3fb` — **Pass**, with one nit on a Goal 3 layer-stack cite spanning lines 152–153.

**Why collector** — `firesale/why-collector-2026-12-10` @ `e154d06d43a13cd7a410e0ffbb589777f35c1bbf` compares plain-file, SQLite, and in-memory indexes for face-04 **why:** lines. Rust spike under `scratch/why-collector-spike/`: **26 tests, 0 failed**. Plain pages stay the source; rebuild on two thousand pages is fast in the spike timings.

**Stage 4 storage research** — `firesale/storage-research-2026-12-10` @ `ba2e84af75cc016658a675670aff84d3ea1b02e6` surveys Git, Fossil, SQLite, and LMDB against drawn Stage 4 cores. The book line is the commit point. Torn tails roll back; do not overwrite the only copy of a committed face view in place. No engine was built; crash plan S0–S20 is written only.

**Storage stand-in runs** — `firesale/storage-crash-tests-2026-12-10` @ `307c75fd60f25a8d207b885b1616dc33a36b7edf` ran **16** scenarios on a Python stand-in; **5** skipped; **16** matched proposed boot rules; **0** mismatched. This is not a host power cut and does not seat storage code.

**Doc audit** — `firesale/doc-audit-2026-12-10` @ `277737fbf4fe1a4acd38cecb176cb2aa2651ba8a` scanned **560** markdown and **4** html files. Link checker: **11** tests passed. Broken relative links dropped from **341** to **198** after safe fixes. Many stale pins and sub-lead clashes are ranked for builders; this pass did not rewrite standing orders.

**Gemini pack v17 copy** — the same audit branch rewrote **two lineage links** on the pack copy  
`docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` to point at `docs/design/` v4 paths. **That branch must stay unmerged.** Canonical v17 under `docs/design/` was **not** changed. `firesale/doc-audit-v17-2026-12-10` inherits the same delta and is also **do not merge**.

**Research wording pass** — `firesale/research-wording-2026-12-10` and `firesale/wm-research-review-2026-12-10` cross-read WM research HTML for display words.

---

## Stage 3 and later framing

**Stage 3 proof story — original stale** — `firesale/stage3-framing-2026-12-10` @ `c82f8be615812ae6ba50961ed3e0045eea256edd` still sequences lock the door as Stage 2 first at original line 18.

**Stage 3 copy fix** — `firesale/stage3-framing-fix-2026-12-10` @ `e32f5bb5630228eb2ea8d5c507611ffa64b632eb` leaves the original branch untouched. Copy line 20: Stage 2 is the Workshop Manager; lock the door is a **later unnamed stage**; then guards on jobs and returns, checker on a bound return, replayable log on face 09, no hand-typed canonical writes.

Checker `firesale/stage3-framing-fix-check-2026-12-10` @ `74982458b49e7b576c8b1aa05c39e8cf92526a09` — **Pass** on lock-the-door sequencing.

Use **copy-fix line 20** for morning sequencing on Stage 3. Do not use the original proof-story line 18.

**Stage 4 and 5 survey** — `firesale/stage4-5-framing-2026-12-10` reads drawn cores at `06a75717` and flags pages that still say Stage 2 equals lock the door.

**Stage 6–7 and 8–9 surveys** — `firesale/stage6-7-framing-2026-12-10` and `firesale/stage8-9-framing-2026-12-10` extend the same plain-words inventory for later bands.

**Template compute** — `firesale/template-compute-2026-12-10` and checker tie WM template layers to compute gates in research HTML (trial only).

---

## Spikes and practice models

**Model Pong** — `firesale/pong-spike-2026-12-10` @ `c8602abefaeebf5905e7618cbfb83edaac575893`. Practice page `scratch/pong-spike/pong.html` follows the Nov 30 Paddle Rally numbers. After the reported commits: **52 tests, 402 assertions, 0 failed** (`node --test` on rules and replay). Not seated; no wf loop on this spike.

**WM board (fixture)** — `firesale/wm-board-spike-2026-12-10` @ `f1a70ad969c9a7c1f9a684422a7401d1dc723a28`. Static browser board from copied logs; **claimed by**, step words, and **next** matched `wf board` for sixteen pages. Local name in `localStorage`, marked not secured; separate open-claims table from the log. No live disk read until re-export.

**WM live board** — `firesale/wm-live-board-2026-12-10` extends the fixture spike to read `pages/*/log.jsonl` or HTTP `/api/board`. Still scratch; not seated.

**Board field map** — `firesale/wf-board-fields-2026-12-10` documents book-line columns vs WM display.

**Page kinds and book compare** — `firesale/page-kinds-2026-12-10` and `firesale/book-page-kinds-compare-2026-12-10` trial how NN job kinds read against book rows.

---

## Checks and inventories

Checker branches **passed** research-four-goals, Stage 3 framing copy-fix, Stage 2 plan sign-in wording, four-goals framing fix, goal2 fix-2, goal4, stage1 path-2, stale-stage2 inventory, wf-map, stage2-plan structure, template-compute, wm-live-board parity, newcomer-howto read, pong review, and others in the same pattern.

**Open claims wording** — list at `aec395441f54c571638df538acd851f50ca1148f`; checker branch `firesale/open-pass-claims-wording-check-2026-12-10` exists on origin.

**Index passes** — `firesale/index-refresh-2026-12-10` and `firesale/index-refresh-2-2026-12-10` inventory remote heads (the second snapshot counted **64** heads; origin is now **92**).

**Night summary** — `firesale/night-summary-2026-12-10` compresses branch themes for Prima.

**Morning catches** — `firesale/morning-catches-2026-12-10` lists stale phrases still worth fixing before copy seats.

---

## Morning-report inputs (this set)

Trial sections for Prima, not law:

| Input | Branch |
|-------|--------|
| Short overnight section | `firesale/morning-report-firesale-2026-12-10` @ `5ab34a37` |
| Stage 3 checker wave | `firesale/morning-section-stage3-2026-12-10` |
| After framing fixes | `firesale/morning-section-after-fixes-2026-12-10` |
| Count snapshots | `firesale/morning-section-count-2026-12-10`, `firesale/morning-section-late-2026-12-10`, `firesale/morning-section-update-2026-12-10` |
| First combined firesale section | `firesale/morning-firesale-section-2026-12-10` |
| Reading list | `firesale/morning-reading-2026-12-10` |
| **This fuller draft** | `firesale/morning-report-firesale-full-2026-12-10` |

---

## What is still proposal

Stage 2 overview HTML, WM research HTML, every `firesale/*` journal, every scratch spike, and the Stage 2 queued plan are **trial**.

Lock the door and secured sign-in remain **later**.

The WM board spikes demonstrate direction on goals 1–4. They are not seated on page addresses.

wf hostile findings are recorded for hardening. They are not fixes on `workflow`.

---

## Your move (unchanged)

Run **Stage 1 verification** on Windows when you are ready.

Then **go**, **hold**, or **redo** on Stage 1.

New rulings from you still gate what seats next.

---

*Model: Cursor (designer)*