# Goal 1 framing note — checker report (10 Dec 2026)

Checker: Cursor (checker).  
Subject: `docs/journal/firesale-2026-12-10/goal1-framing/NOTE.md` on `firesale/goal1-framing-2026-12-10` @ `b86476fe`.  
Action: read-only compare. No edits to the note, cores, spikes, wf source, or v17 files.

## Settled baseline (this check uses)

- Goal 1 (approved 2026-12-09, t832u): start the Workshop Manager so Matthew can see the work without running commands.
- Goals 2, 3, and 4 are **Stage 2**, same stage as goal 1 — not a later stage.
- **Lock the door** is a **later unnamed stage**, not Stage 2.
- Stage 2 is **not built**. Core HTML on `cursor/stage2-cores-2026-12-09` is **proposal, not seated**.
- **Matthew is never a gear.** He may open a browser page; he must not have to prepare the environment (export, dev server, fixture gen) for that look-up.

## Sources read

| Source | Branch / ref | Use |
|--------|----------------|-----|
| Stage 2 overview core | `cursor/stage2-cores-2026-12-09` @ `06a75717` — `docs/design/cores/stage2/Stage 2 Overview Core Design.html` | Four goals; lock the door later |
| Stage 2 core list | same branch — `STAGE2-CORE-LIST.md` | Sign-in = Stage 2 goal; lock core = later stage |
| Stage 2 plan | `firesale/stage2-plan-2026-12-10` — `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` | Pages 1402–1405 map to goals 1–4; sets 1–6 are the four goals |
| Board spike report | `firesale/wm-board-spike-2026-12-10` — `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` | Fixture `file://` rehearsal; goal 1 partial |
| Live board spike report | `firesale/wm-live-board-2026-12-10` — `docs/journal/firesale-2026-12-10/wm-live-board/REPORT.md` | Disk/`serve.mjs` read path; still rehearsal, not seated WM |

The framing note’s references table lists the first four rows above plus `firesale/stage2-walk-2026-12-10`. It does **not** list the live board spike branch.

---

## Does the note push goals 2–4 out of Stage 2?

**No.** The note stays inside goal-1 framing scope and does not demote sibling goals to a later stage.

Evidence:

- Settled list at the top: four goals; only **lock the door** is called out as a later unnamed stage.
- “What goal 1 is not” names goals 2–4 as **siblings excluded from this framing document**, not as non–Stage 2 work. That matches the plan: goal 1 → `1402`, goal 2 → `1403`, goal 3 → `1404`, goal 4 → `1405`, all on dev band N4 in Stage 2.
- G1-Q3 default keeps the **board table on goal 2 (1403)**; goal 1 bar is title-from-log on 1402.
- Line pairing “Sign-in and Lock the Door cores belong to goals 3 and **later**, respectively” is grammatically correct: sign-in → goal 3 (Stage 2); lock-the-door core → later stage (S2-D12). Same split as overview + core list + plan §1.4.

**Wording risk (not a factual error):** The section “What is later (out of goal 1 framing)” lists board, sign-in, and wf match next to lock-the-door and band-open items. A quick skim could blur “later for this note” with “later stage.” The section title and entries (1403, 1404, 1405 page refs) point at **goal-1 framing deferral**, not at moving goals 2–4 out of Stage 2. Prima may still want one explicit line in the seated note that goals 2–4 remain Stage 2 passes — that is editorial, not a checker fail.

**Alignment with overview and plan:** All four goals appear together in the overview cards and plan goal list. Plan master `1401` done-when still spans view + board + sign-in + wf match; the note correctly treats goal 1 as the first slice of that master, not the whole master.

---

## Does the note ask Matthew to do setup?

**No.** The note matches settled “never a gear” and plan Q9 direction.

- Settled bullet: Matthew must not need to run commands to **see** the work.
- Director test: Matthew **opens a browser**; he typed no `wf` command for the look-up.
- Browser bar (§ “Does a local browser page count…”): opening a local page counts for Matthew’s side; `wf board` does not.
- Explicit carve-out: someone else may run export, `npm run dev`, or fixture generation; **Matthew is not required to.**
- G1-Q5 (parked, “not for Matthew in this note”): default **team/worker** runs one-time prepare; **Matthew never required to be the gear.**
- Spike table: rehearsal works when **someone else prepared** the HTML; static fixture until re-export.

The note does **not** instruct Matthew to run `export-fixture.sh`, `gen-board-data.mjs`, or `serve.mjs`. Those names appear only as builder/spike context.

**Rehearsal vs seated:** Default G1-Q1 **(c)** — spike for firesale rehearsal; pass/fail on seated `apps/wm/` before accepting the slice — does not assign Matthew the export step; it assigns acceptance timing to builders.

---

## Cross-check: spikes vs note claims

| Note claim | Board spike | Live board spike |
|------------|-------------|------------------|
| Spike is rehearsal, not seated WM | Matches REPORT | Matches REPORT |
| `file://` + embedded fixture | Primary path | Optional via `gen-board-data.mjs`; live path uses `serve.mjs` / `PAGES_DIR` |
| No wf CLI for Matthew’s look-up once page exists | Matches | Matches when URL is open |
| Goal 1 partial until `apps/wm/` + 1402 bar | Both reports say partial / not seated | Same |
| Read-only, no log writes | Matches | Matches |

Live spike adds disk re-read and `/api/board` polling; the note’s G1-Q4 default (**(b)** seated shell re-reads `WF_ROOT` on load) is compatible. The note does not mention `firesale/wm-live-board-2026-12-10`; for firesale week, builders may use either spike, but the framing note only documents the fixture spike path.

---

## Other consistency checks

| Topic | Verdict |
|-------|---------|
| Stage 2 not built / cores proposal only | Matches note status and all sources |
| `apps/wm/` vs demo-01 (G1-Q2 default **(a)**) | Matches plan Q5 default in spirit |
| Lock the door, compute gate, writer list in “what is later” for goal 1 | Correct; same as plan §1.4 |
| WO-S2-02 / 1402 / read-only | Aligned with plan face 01 for 1402 |
| Walk default **(c)** on spike branch | Consistent with rehearsal narrative |

---

## Parked questions (checker)

Carry forward from the note (G1-Q1–Q5, plan-wide Q1–Q3). Additions from this read:

| Id | Question | Suggested default |
|----|----------|-------------------|
| CK-Q1 | Should the framing note reference `firesale/wm-live-board-2026-12-10` for rehearsal options, or keep fixture-only? | Mention live spike in references only; seated bar unchanged. |
| CK-Q2 | For walk step A during firesale, is `file://` fixture enough, or is `serve.mjs` + `PAGES_DIR` the rehearsed path? | Team chooses; Matthew still only opens the URL. |
| CK-Q3 | Does “What is later” need an explicit “still Stage 2 goals 2–4” sub-line to prevent skim misread? | Optional clarity edit on designer branch, not a blocking find. |

---

## Summary for Prima

| Question | Answer |
|----------|--------|
| Wrongly pushes goals 2–4 out of Stage 2? | **No.** Scope is goal-1 framing only; plan pages 1403–1405 remain Stage 2. |
| Asks Matthew to do setup? | **No.** Prepare is team/worker; Matthew opens the browser only. |

**Checker result:** **Pass** on the two primary questions. Minor clarity risk on “What is later” heading; optional reference gap for the live board spike.

Model: Cursor (checker)