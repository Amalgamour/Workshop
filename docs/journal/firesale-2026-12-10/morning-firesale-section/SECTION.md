# Morning fire-sale section — draft for Matthew’s report

**Writer:** Cursor (checker), input for Prima only.  
**Branch:** `firesale/morning-firesale-section-2026-12-10` (from `firesale/morning-catches-2026-12-10`).  
**Sources:** `firesale/index-refresh-2026-12-10` (46 `firesale/*` heads indexed), `firesale/night-summary-2026-12-10`, `morning-catches/CATCHES.md`, and branch reports named below.  
**Status:** Trial journal only. Nothing here is merged, seated, or law.

This is a plain-words draft (~96% coverage). Prima shapes the final morning report.

---

## Standing picture (use everywhere)

**Stage 2** is the **Workshop Manager** with **four goals** you approved on **2026-12-09**: start WM without commands, show the board, sign-in, connect wf read paths.

**Lock the door** moved to a **later stage with no name yet**. It is not Stage 2. Overnight queue and spikes did **not** build the lock.

**Pass cycle** (display): **draft → packed → ready → open → return → review → closed**. Stored tail stays **`pack`** after issue until claim; **ready** means issued and unclaimed.

You are **not** a gear in the machine. Nobody should ask you to run commands except **your own Stage 1 verification**, which you chose to do yourself.

---

## Scale of the night

`firesale/index-refresh-2026-12-10` indexed **46** pushed `firesale/*` branches on origin (fetched 2026-12-10 UTC). Work is almost all **journals**, **checker passes**, **scratch spikes**, and one **wf hostile test file** on a trial branch — **no seated fixes** on shipped `wf` source from this fire-sale set.

Inventory and rollup: `index-refresh/INDEX.md`, `night-summary/SUMMARY.md`.

---

## Stage 1 — wf work verification path

Overnight work **supports** your Stage 1 check; it does not replace it.

**Newcomer path.** `firesale/newcomer-walkthrough-2026-12-10` played the shipped HOWTO on `cursor/wf-work-session-2026-12-09` and wrote where newcomers stick (shell, `WF_ROOT`, job box wording). Proposes a fuller HOWTO; **wf unchanged**.

**Check on that proposal.** `firesale/newcomer-howto-check-2026-12-10` says the draft HOWTO is useful but **not** current authority and overshoots Stage 1 scope.

**Your checklist.** `firesale/stage1-checklist-2026-12-10` lists Windows PowerShell steps for verifying `wf work` on pack 05.01.

**Snags compare.** `firesale/stage1-snags-2026-12-10` aligns HOWTO, newcomer notes, and checklist: Stage 1 **can** finish if shell and `WF_ROOT` are right and prompts are followed.

**Hostile exercise (wf unchanged).** `firesale/wf-hostile-2026-12-10` ran the HOWTO loop **twice** (build → work → check → signoff → close) on the practice page and documented odd inputs. `firesale/wf-hostile-groups-2026-12-10` groups findings for later hardening — see catches below on “loop blockers.”

**Builder map.** `firesale/wf-source-map-2026-12-10` and `firesale/wf-map-check-2026-12-10` map where `wf` behaviors live and check the map against source.

---

## Stage 2 — Workshop Manager

**Queued plan (proposal).** `firesale/stage2-plan-2026-12-10` queues WM work: eight sets, twenty-nine passes, eleven Director questions in the plan text, eight work orders. **No pass opened. No lock built.** Local browser page is the proposed default shell.

**Checker on the plan.** `firesale/stage2-plan-check-2026-12-10`: sets 1–6 cover all four goals; sets 7–8 wait on `wf build` and a separate yes.

**Work orders vs goals.** `firesale/stage2-work-orders-check-2026-12-10`: eight work orders map to the four goals; WM spike rehearses goals 2–4 on a fixture; no lock passes.

**Board spike (trial).** `firesale/wm-board-spike-2026-12-10`: static scratch page (`file://`) with fixture data from wf logs — step, claimed-by, lock holder, **next**. `check-board.mjs` reports **16/16** match vs `wf board` on that fixture (`wm-board-spike/REPORT.md`).

**Board review.** `firesale/wm-board-review-2026-12-10` reran the checker script OK; spike and wf source **unchanged**.

**Walk-through for you.** `firesale/stage2-walk-2026-12-10` walks WM boards and sign-in against the spike; `firesale/stage2-walk-check-2026-12-10` checks it against the spike and work-order check.

**Reading order.** `firesale/morning-reading-2026-12-10` orders cores, research, plan, and spikes — with one wording slip corrected in catches below.

**WM research check.** `firesale/wm-research-review-2026-12-10` compares WM research to the four goals and Stage 2 cores; lists parked research items, **does not decide** them in the review.

**Board fields (goal 4).** `firesale/wf-board-fields-2026-12-10` frames what wf records must expose for board and sign-in; `firesale/wf-board-fields-check-2026-12-10` checks that map against the spike. `firesale/signin-framing-2026-12-10` adds a short designer note on sign-in copy (journal only).

**Stale lock language.** `firesale/stale-lock-wording-2026-12-10` and `firesale/stale-lock-proposals-2026-12-10` inventory docs that still tie lock-the-door to Stage 2 so WM-first language can stay consistent.

---

## Research and books

**Two books walk-through.** `firesale/book-setup-2026-12-10` explains two books, templates, and how WM reads wf; `firesale/book-setup-check-2026-12-10` matches it to recorded fire-sale rulings (soft gap on desk axioms noted in the check).

**Page kinds.** `firesale/page-kinds-2026-12-10` catalogs kinds and compute templates; `firesale/page-kinds-check-2026-12-10` checks against rulings (same desk-axioms gap).

**Compare proposals.** `firesale/book-page-kinds-compare-2026-12-10` cross-compares designer proposals and checker passes; useful for **wording drift**, not for reopening the pass cycle (settled — see catches).

**Wording proposals (not applied).** `firesale/research-wording-2026-12-10` marks WM research wording replacements as **proposal only**; research files on the branch were not changed.

**Stage 4 storage read-only.** `firesale/storage-research-2026-12-10` is reading for safe storage; crash-test **plan** on that line of work.

**Stand-in crash tests.** `firesale/storage-crash-tests-2026-12-10` runs a disposable-file harness (not VM power cut); supports torn-tail discussion for later Stage 4 work.

**Why collector (side experiment).** `firesale/why-collector-2026-12-10` and `firesale/why-collector-review-2026-12-10`: reading notes, design alternatives, Rust scratch spike; **no store choice seated**.

**Pong (practice only).** `firesale/pong-spike-2026-12-10` and `firesale/pong-review-2026-12-10`: practice page in scratch, not workflow work.

---

## Later stages — framing only

Surveys are **proposal, not seated**; execution passes stay **parked** until you unpark them.

| Stage | Branch | Checker |
|-------|--------|---------|
| 3 First proof | `firesale/stage3-framing-2026-12-10` | `firesale/stage3-framing-check-2026-12-10` |
| 4–5 storage / compute | `firesale/stage4-5-framing-2026-12-10` | `firesale/stage4-5-framing-check-2026-12-10` |
| 6–7 | `firesale/stage6-7-framing-2026-12-10` | (rolled into stage6–9 check) |
| 8–9 whole Workshop / bench | `firesale/stage8-9-framing-2026-12-10` | `firesale/stage6-9-framing-check-2026-12-10` |

Checks confirm page-space alignment with cores, WM reframe (lock later), and **no** new seated passes.

---

## Reviews, audit, and indexes

**Doc link audit (merge blocked).** `firesale/doc-audit-2026-12-10` fixed many broken links and tallied drift; **198** broken links remained per its report. It also edited the **Gemini-pack v17 copy** (two lineage links) and one kernel workflow draft link. `firesale/doc-audit-v17-2026-12-10` adds a v17-only inventory on the same hygiene problem. **Canonical `docs/design/` v17 was not changed.**

**First index.** `firesale/index-2026-12-10` listed **20** branches and claimed two spikes were not on origin — stale; see catches.

**Refreshed index.** `firesale/index-refresh-2026-12-10` lists **46** branches with tips and one-line summaries.

**Night rollup.** `firesale/night-summary-2026-12-10` morning summary for Prima; header counts aged quickly — body still useful.

**Morning catches.** `firesale/morning-catches-2026-12-10` consolidates **13** confirmed wording and inventory mistakes for Prima (`CATCHES.md`).

**Parked-questions collector.** `firesale/parked-questions-2026-12-10` indexes old Director questions from overnight docs — **orientation for staff, not your morning queue** (see catches).

---

## Trial only — not merged, not seated

- Every `firesale/*` branch above is **trial** work on origin. None of it is merged to main or seated as Workshop law.
- **WM board spike** and **why-collector / pong** scratch live on branch journals and scratch paths, not production WM.
- **wf** hostile branch adds a test file on the trial branch; **no seated `wf` fixes** from the fire-sale set.
- **Proposed** HOWTO, plans, framing journals, and research wording are **inputs**, not adopted text.
- **`firesale/doc-audit-2026-12-10`** and **`firesale/doc-audit-v17-2026-12-10` must not merge** until the Gemini-pack v17 copy edit is reverted or moved off v17 paths.

---

## Catches — correct these in the telling

From `morning-catches/CATCHES.md` (Prima should not repeat the wrong side):

1. **Doc audit** touched **Gemini-pack v17 copy** only; canonical design v17 untouched. **Do not merge** doc-audit branches or carry that v17-pack edit forward.

2. **Stage 1 checklist** §5 can read as **type words first, then why**; live `wf work` asks **why first**, then type words (`stage1-snags/COMPARE.md`).

3. **Morning reading** once called the Stage 2 overview **“seated”**; same doc labels cores as **proposal** — treat as a **wording slip**.

4. **WM board spike REPORT** listed tip `ddbcd91c`; remote spike tip is **`f1a70ad969c9a7c1f9a684422a7401d1dc723a28`** (`wm-board-review/REVIEW.md`). Board+fixture commit `66c86d43` in the report is still right.

5. **Hostile groups** labeled six edge cases as **Stage 1 loop blockers**; the normal HOWTO loop **completed twice** — those six are **later hardening**, not honest loop blockers.

6. **Book vs page-kinds compare** treated pass-cycle display as still an open Director call — pass cycle is **settled** (see top of this file).

7. **Parked-questions** summary implied **64 questions still for you** — file is a **collector** with duplicates of settled topics; **do not hand that list as tonight’s questions**.

8. **Stage 2 walk** step table omitted **draft**; settled cycle **starts at draft** (`stage2-walk-check`).

9. **Board fields map** vs spike: secondary table wording and “until lock-the-door” for viewer identity — spike lists **any live pass with a claim**; lock-the-door is **later unnamed stage**, not the sign-in gate (`wf-board-fields-check`).

10. **First index** under-counted branches and said wm-board-spike and storage-crash-tests were not pushed — both were on origin (tips `f1a70ad9…`, `307c75fd…`); refresh counts **46**.

11. **Stage 3 framing** still has a bullet saying Stage 2 **lock-the-door first** — wrong; WM / four goals is Stage 2 (`stage3-framing-check`).

12. **Night-summary** header tip and branch count (**37** / **35** in table) aged; remote tip **`006cb6f989dc2d5082d703fdfe2805aa5b5edcd9`**; use **index-refresh** for head count.

13. **Parked-questions** header said **31** heads — stale vs **46** in index-refresh; does not change catch #7.

---

## What waits on you only

1. **Stage 1 verification** — your choice to run `wf work` yourself (checklist on `firesale/stage1-checklist-2026-12-10` is optional aid, not a command to the shop).

2. **Stage 1 ruling** — **go**, **hold**, or **redo** after that verification.

Nothing else in this draft is framed as homework for you tonight. Staff carry queued WM plan work, checker follow-ups, doc-audit split, and hardening lists without putting you in the loop as operator.

---

## Short headline (optional lead)

Overnight work **framed and queued Stage 2 Workshop Manager**, **spiked a static board**, **checked** research and plans against your four goals, **exercised wf** without changing seated source, and **surveyed** Stages 3–9. **Lock the door** stays later. **Doc-audit must not merge** until v17-pack edits are removed. **Index refresh: 46 trial branches.** Your move: **Stage 1 verify**, then **go / hold / redo**.

---

*Model: Cursor (checker)*