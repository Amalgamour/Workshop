# Morning fire-sale section — draft update for Matthew’s report

**Writer:** Cursor (checker), input for Prima only.  
**Branch:** `firesale/morning-section-update-2026-12-10` (from `firesale/morning-firesale-section-2026-12-10` @ `6dd1bdaa033d94fd89e84e833530f26c661beedb`).  
**Sources:** `firesale/index-refresh-2026-12-10`, `firesale/morning-catches-2026-12-10`, `firesale/night-summary-2026-12-10`, the prior draft on `morning-firesale-section`, and branch reports named below.  
**Status:** Trial journal only. Nothing here is merged, seated, or law.

Plain words. Prima shapes the final morning report.

---

## Standing picture (use everywhere)

**Stage 2** is the **Workshop Manager** with **four goals** you approved on **2026-12-09**: start WM without commands, show the board, sign-in, connect wf read paths.

The **Stage 2 overview** HTML and core list on `cursor/stage2-cores-2026-12-09` are **proposal, not seated**. Do not read them as adopted law.

**Lock the door** is a **later unnamed stage**. It is not Stage 2. Overnight queue and spikes did **not** build the lock.

**Pass cycle** (display): **draft → packed → ready → open → return → review → closed**. Stored tail stays **`pack`** after issue until claim; **ready** means issued and unclaimed.

You are **not** a gear in the machine. Your touchpoints are **new rulings**, **Stage 1 go / hold / redo** after your own verification, and **Stage 1 verification**, which you chose to run yourself. Staff carry queued WM work, checker follow-ups, and framing passes without putting you in the loop as operator. **Later-stage framing surveys are proposals for staff** — they do **not** wait on you to “unpark” them.

---

## Scale of the night

`firesale/index-refresh-2026-12-10` indexed **46** pushed `firesale/*` branches on origin (fetched 2026-12-10 UTC). More trial branches landed after that refresh; use a fresh `git ls-remote` or a new index pass when Prima needs an exact head count.

Work is almost all **journals**, **checker passes**, **scratch spikes**, and one **wf hostile test file** on a trial branch — **no seated fixes** on shipped `wf` source from this fire-sale set.

Inventory and rollup: `index-refresh/INDEX.md`, `night-summary/SUMMARY.md`. Consolidated wording fixes: `morning-catches/CATCHES.md` (**13** catches).

---

## Work after the first morning-section draft

These branches were pushed and checked after `firesale/morning-firesale-section-2026-12-10` was written. All trial only.

| Topic | Branch | Checker |
|-------|--------|---------|
| wf fields for WM board + sign-in | `firesale/wf-board-fields-2026-12-10` | `firesale/wf-board-fields-check-2026-12-10` |
| Stage 2 goal 3 sign-in framing | `firesale/signin-framing-2026-12-10` | `firesale/signin-framing-check-2026-12-10` |
| Branch index refresh (46 heads) | `firesale/index-refresh-2026-12-10` | — |
| Morning catches for Prima | `firesale/morning-catches-2026-12-10` | — |
| WM board reads live `pages/*/log.jsonl` | `firesale/wm-live-board-2026-12-10` | `firesale/wm-live-board-check-2026-12-10` |
| Stage 2 goal 1 (start WM) framing | `firesale/goal1-framing-2026-12-10` | `firesale/goal1-framing-check-2026-12-10` |
| Optional Stage 1 aid for you | `firesale/stage1-aid-2026-12-10` | `firesale/stage1-aid-check-2026-12-10` |
| How compute runs a template (framing) | `firesale/template-compute-2026-12-10` | `firesale/template-compute-check-2026-12-10` |

**wf board fields.** `MAP.md` ties `wf board` book lines and sign-in concepts to `log.jsonl` replay at wf pin `180d292a`. Checker confirms alignment with the fixture spike and settled display words. For sign-in adjunct tables, the **secondary claims table lists every live pass that still has a claim** (includes **return** and **review**, not only tail **open**). Lock-the-door is **not** the gate for viewer identity in Stage 2 copy.

**Sign-in framing.** Designer note separates viewer, wf **actor on record**, and floor presence; wf **Sign in** prompt today does not write the log. Journal only.

**Live board spike.** Sibling to the fixture spike: Node reads all `pages/<addr>/log.jsonl` (or `PAGES_DIR`); `serve.mjs` can re-read per request; claims table matches fixture logic — **every live pass with a claim**. wf source and the old fixture spike tree stay untouched. Repo root has no seated `pages/` yet; trials use env or fixture fallback.

**Goal 1 framing.** Plain note on “open WM without commands”: browser-open local page counts for your side; export/serve/fixture prep is **team**, not homework for you. Checker agrees the note does not ask you to run setup commands.

**Stage 1 aid.** Thin optional helper on top of `stage1-checklist`. **Job 1:** live `wf work` asks **why first**, then type words — aid matches live wf and tells you to trust the screen over checklist §5. **Return file on disk:** after **File it?** yes, the markdown lands under `practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md` (not under `practice-wf-work\.workshop\returns\` without `game\`). `wf show` still works with `WF_ROOT` set. Checker replayed the loop on Linux; **you still own Windows PowerShell proof**.

**Template compute framing.** One plain “template run” story for books, faces, wf-as-clerk, WM read path; aligns with book-setup and page-kinds fire-sale notes; labels assumptions vs rulings; Stage 2 scope only.

---

## Stage 1 — wf work verification path

Overnight work **supports** your Stage 1 check; it does not replace it.

**Optional aid.** `firesale/stage1-aid-2026-12-10` + check (see above).

**Newcomer path.** `firesale/newcomer-walkthrough-2026-12-10` played the shipped HOWTO on `cursor/wf-work-session-2026-12-09` and wrote where newcomers stick (shell, `WF_ROOT`, job box wording). Proposes a fuller HOWTO; **wf unchanged**.

**Check on that proposal.** `firesale/newcomer-howto-check-2026-12-10` says the draft HOWTO is useful but **not** current authority and overshoots Stage 1 scope.

**Your checklist.** `firesale/stage1-checklist-2026-12-10` lists Windows PowerShell steps for verifying `wf work` on pack 05.01.

**Snags compare.** `firesale/stage1-snags-2026-12-10` aligns HOWTO, newcomer notes, and checklist: Stage 1 **can** finish if shell and `WF_ROOT` are right and prompts are followed.

**Hostile exercise (wf unchanged).** `firesale/wf-hostile-2026-12-10` ran the HOWTO loop **twice** (build → work → check → signoff → close) on the practice page and documented odd inputs. `firesale/wf-hostile-groups-2026-12-10` groups findings for later hardening — see catches below on “loop blockers.”

**Builder map.** `firesale/wf-source-map-2026-12-10` and `firesale/wf-map-check-2026-12-10` map where `wf` behaviors live and check the map against source.

---

## Stage 2 — Workshop Manager

**Queued plan (proposal).** `firesale/stage2-plan-2026-12-10` queues WM work: eight sets, twenty-nine passes, Director questions in the plan text, eight work orders. **No pass opened. No lock built.** Local browser page is the proposed default shell.

**Checker on the plan.** `firesale/stage2-plan-check-2026-12-10`: sets 1–6 cover all four goals; sets 7–8 wait on `wf build` and a separate yes.

**Work orders vs goals.** `firesale/stage2-work-orders-check-2026-12-10`: eight work orders map to the four goals; WM spike rehearses goals 2–4 on a fixture; no lock passes.

**Board spike (trial).** `firesale/wm-board-spike-2026-12-10`: static scratch page (`file://`) with fixture data from wf logs — step, claimed-by, lock holder, **next**. `check-board.mjs` reports **16/16** match vs `wf board` on that fixture (`wm-board-spike/REPORT.md`).

**Live board spike (trial).** `firesale/wm-live-board-2026-12-10` — reads real log layout when `PAGES_DIR` or symlinked logs exist; see post-draft table above.

**Board review.** `firesale/wm-board-review-2026-12-10` reran the checker script OK; spike and wf source **unchanged**.

**Walk-through for staff.** `firesale/stage2-walk-2026-12-10` walks WM boards and sign-in against the spike; `firesale/stage2-walk-check-2026-12-10` checks it against the spike and work-order check.

**Reading order.** `firesale/morning-reading-2026-12-10` orders cores, research, plan, and spikes — treat any “seated” slip as corrected in catches.

**WM research check.** `firesale/wm-research-review-2026-12-10` compares WM research to the four goals and Stage 2 cores.

**Board fields and sign-in (goal 3–4 framing).** `firesale/wf-board-fields-2026-12-10`, `firesale/wf-board-fields-check-2026-12-10`, `firesale/signin-framing-2026-12-10`, `firesale/signin-framing-check-2026-12-10` — see post-draft section.

**Goal 1 framing.** `firesale/goal1-framing-2026-12-10` + check — start WM without commands; proposal only.

**Stale lock language.** `firesale/stale-lock-wording-2026-12-10` and `firesale/stale-lock-proposals-2026-12-10` inventory docs that still tie lock-the-door to Stage 2 so WM-first language can stay consistent.

---

## Research and books

**Two books walk-through.** `firesale/book-setup-2026-12-10` explains two books, templates, and how WM reads wf; `firesale/book-setup-check-2026-12-10` matches it to recorded fire-sale rulings (soft gap on desk axioms noted in the check).

**Page kinds.** `firesale/page-kinds-2026-12-10` catalogs kinds and compute templates; `firesale/page-kinds-check-2026-12-10` checks against rulings (same desk-axioms gap).

**Template run framing.** `firesale/template-compute-2026-12-10` + check — how compute applies a template page in plain steps; not an implementation plan.

**Compare proposals.** `firesale/book-page-kinds-compare-2026-12-10` cross-compares designer proposals and checker passes; useful for **wording drift**, not for reopening the pass cycle (settled — see catches).

**Wording proposals (not applied).** `firesale/research-wording-2026-12-10` marks WM research wording replacements as **proposal only**; research files on the branch were not changed.

**Stage 4 storage read-only.** `firesale/storage-research-2026-12-10` is reading for safe storage; crash-test **plan** on that line of work.

**Stand-in crash tests.** `firesale/storage-crash-tests-2026-12-10` runs a disposable-file harness (not VM power cut); supports torn-tail discussion for later Stage 4 work.

**Why collector (side experiment).** `firesale/why-collector-2026-12-10` and `firesale/why-collector-review-2026-12-10`: reading notes, design alternatives, Rust scratch spike; **no store choice seated**.

**Pong (practice only).** `firesale/pong-spike-2026-12-10` and `firesale/pong-review-2026-12-10`: practice page in scratch, not workflow work.

---

## Later stages — framing only (proposal, not seated)

Staff overnight surveys; **not** seated passes and **not** your queue to unpark.

| Stage | Branch | Checker |
|-------|--------|---------|
| 3 First proof | `firesale/stage3-framing-2026-12-10` | `firesale/stage3-framing-check-2026-12-10` |
| 4–5 storage / compute | `firesale/stage4-5-framing-2026-12-10` | `firesale/stage4-5-framing-check-2026-12-10` |
| 6–7 | `firesale/stage6-7-framing-2026-12-10` | (rolled into stage6–9 check) |
| 8–9 whole Workshop / bench | `firesale/stage8-9-framing-2026-12-10` | `firesale/stage6-9-framing-check-2026-12-10` |

Checks confirm page-space alignment with cores, WM reframe (lock later), and **no** new seated passes.

---

## Reviews, audit, and indexes

**Doc link audit (must not merge).** `firesale/doc-audit-2026-12-10` fixed many broken links and tallied drift; **198** broken links remained per its report. It edited the **Gemini-pack v17 copy** (two lineage links) and one kernel workflow draft link. `firesale/doc-audit-v17-2026-12-10` adds a v17-only inventory on the same hygiene problem. **Canonical `docs/design/` v17 was not changed.** Do **not** merge doc-audit branches until the Gemini-pack v17 copy edit is reverted or moved off v17 paths.

**First index.** `firesale/index-2026-12-10` listed **20** branches and claimed two spikes were not on origin — stale; see catches.

**Refreshed index.** `firesale/index-refresh-2026-12-10` lists **46** branches with tips and one-line summaries.

**Night rollup.** `firesale/night-summary-2026-12-10` morning summary for Prima; header counts aged quickly — body still useful.

**Morning catches.** `firesale/morning-catches-2026-12-10` consolidates **13** confirmed wording and inventory mistakes for Prima (`CATCHES.md`). **Not** a Director question list.

---

## Trial only — not merged, not seated

- Every `firesale/*` branch above is **trial** work on origin. None of it is merged to main or seated as Workshop law.
- **WM board spikes** (fixture and live), **why-collector**, and **pong** scratch live on branch journals and scratch paths, not production WM.
- **wf** hostile branch adds a test file on the trial branch; **no seated `wf` fixes** from the fire-sale set.
- **Proposed** HOWTO, plans, framing journals, and research wording are **inputs**, not adopted text.
- **`firesale/doc-audit-2026-12-10`** and **`firesale/doc-audit-v17-2026-12-10` must not merge** because of the Gemini-pack **v17 copy** edit.

---

## Catches — correct these in the telling

From `morning-catches/CATCHES.md` (Prima should not repeat the wrong side):

1. **Doc audit** touched **Gemini-pack v17 copy** only; canonical design v17 untouched. **Do not merge** doc-audit branches or carry that v17-pack edit forward.

2. **Stage 1 checklist** §5 can read as **type words first, then why**; live `wf work` asks **why first**, then type words (`stage1-snags/COMPARE.md`). Prefer **stage1-aid** or live screen for you.

3. **Morning reading** once called the Stage 2 overview **“seated”**; same doc labels cores as **proposal** — treat as a **wording slip**.

4. **WM board spike REPORT** listed tip `ddbcd91c`; remote spike tip is **`f1a70ad969c9a7c1f9a684422a7401d1dc723a28`** (`wm-board-review/REVIEW.md`). Board+fixture commit `66c86d43` in the report is still right.

5. **Hostile groups** labeled six edge cases as **Stage 1 loop blockers**; the normal HOWTO loop **completed twice** — those six are **later hardening**, not honest loop blockers.

6. **Book vs page-kinds compare** treated pass-cycle display as still an open Director call — pass cycle is **settled** (see top of this file).

7. **Parked-questions collector** is staff orientation only — **do not** treat its rows as your morning question list.

8. **Stage 2 walk** step table omitted **draft**; settled cycle **starts at draft** (`stage2-walk-check`).

9. **Board fields map** vs spike: secondary table lists **every live pass with a claim**; lock-the-door is **later unnamed stage**, not the sign-in gate (`wf-board-fields-check`).

10. **First index** under-counted branches and said wm-board-spike and storage-crash-tests were not pushed — both were on origin; refresh counts **46**.

11. **Stage 3 framing** still has a bullet saying Stage 2 **lock-the-door first** — wrong; WM / four goals is Stage 2 (`stage3-framing-check`).

12. **Night-summary** header tip and branch count aged; remote tip **`006cb6f989dc2d5082d703fdfe2805aa5b5edcd9`**; use **index-refresh** for the indexed head count.

13. **Parked-questions** header branch count stale vs **46** in index-refresh; does not change catch #7.

---

## What waits on you only

1. **Stage 1 verification** — your choice to run `wf work` yourself (`stage1-checklist` and optional `stage1-aid` are aids, not commands to the shop).

2. **Stage 1 ruling** — **go**, **hold**, or **redo** after that verification.

3. **New rulings** when Prima brings a seated decision — not the overnight framing pile as a bulk homework list.

Nothing else in this draft assigns you operator work on WM spikes, live board export, or later-stage surveys.

---

## Short headline (optional lead)

Overnight work **framed and queued Stage 2 Workshop Manager**, **spiked fixture and live WM boards**, **mapped wf log fields and sign-in**, **checked** research and plans against your four goals, **exercised wf** without changing seated source, and **surveyed** Stages 3–9 as proposals. **Lock the door** stays a **later unnamed stage**. **Doc-audit must not merge** until v17-pack edits are removed. **Index refresh: 46 trial branches** (more since). Your move: **Stage 1 verify**, then **go / hold / redo**.

---

*Model: Cursor (checker)*