# Stage 2 goal 1 — framing note

Date: 10 Dec 2026.  
Author: Cursor (designer).  
Audience: Prima, builders, Matthew (read when seated).  
Status: **framing only.** Stage 2 is not built. Core HTML on `cursor/stage2-cores-2026-12-09` is **proposal, not seated**. No pass opened by this file.

Matthew approved four goals on 9 Dec 2026 (t832u). This note covers **goal 1 only**: *Start the Workshop Manager, so you can see the work without running commands.*

Settled for this firesale:

- Four goals; **lock the door** is a **later unnamed stage**, not Stage 2.
- **Matthew is never a gear.** He must not need to run commands to see the work.
- The **board spike** (`firesale/wm-board-spike-2026-12-10`) is a **rehearsal**, not the seated Workshop Manager.
- **Framing first** (t813u). No hardening, no gate, no writer list in this framing.

---

## What goal 1 needs for framing (not build)

Framing answers what “start the Workshop Manager” means before anyone hardens or seats pages.

| Need | Source |
|------|--------|
| A **named bar** for done on the dev band | Plan page `90.50.10.1402` face 01; master `1401` done-when (open view, board, sign-in, wf match — goal 1 is the first slice) |
| **Director test** | Walk step A + goal 1 line on `1406`: Matthew opens a **browser** page; sees a real workshop title or address from wf’s world; **he** typed no `wf` command for that look-up |
| **Read-only contract** | View does not write `log.jsonl`, `books/`, or run claim/return/close (WO-S2-02; S2-D12; D85 enforcement deferred) |
| **Practice tree** | Point at `WF_ROOT` (practice first); empty log → plain line, no fake rows |
| **Where code will live** (proposal) | `apps/wm/` — separate from Dec WM demo design (`docs/design/WM-DEMO-01-DESIGN-2026-12-08.md`, branch `gbtest/wm-demo-01`) per plan Q5 default |
| **What goal 1 is not** | Goals 2–4 (board columns, sign-in blocks, live wf parity), band open (sets 7–8), seated plan-band pages 1000–1006, lock the door core |

Sibling cores on the design branch frame the thousand and bands; **N4 dev (`1400–1499`)** is where goal 1’s job page `1402` was proposed in `firesale/stage2-plan-2026-12-10`. Overview lists all four goals; Sign-in and Lock the Door cores belong to goals 3 and **later**, respectively.

**Framing deliverable for goal 1:** shared vocabulary (local browser shell, read-only, one title from log, no command for Matthew to *see*), acceptance tied to WO-S2-02 and the walk — not a merged spike and not demo-01 seated as law.

---

## What already exists as a trial page

| Artifact | Branch / path | Role for goal 1 |
|----------|----------------|-----------------|
| Board spike | `scratch/wm-board-spike/index.html` on `firesale/wm-board-spike-2026-12-10` | **Rehearsal:** `file://` open shows “Workshop Manager” + 16 fixture rows; **no wf CLI for Matthew** when someone else prepared the HTML. Static until `export-fixture.sh` / `gen-board-data.mjs`. |
| Spike report | `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` | Documents partial coverage of all four goals; goal 1 **partial** — browser replaces terminal, not seated `apps/wm/`. |
| Acceptance walk | `docs/journal/firesale-2026-12-10/stage2-walk/WALK.md` on `firesale/stage2-walk-2026-12-10` | Default **(c):** rehearse on spike; record pass/fail on seated `apps/wm/` when sets 2–5 close. |
| WM demo 01 design | `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` | **Earlier proposal** for a clickable demo on `gbtest/wm-demo-01`. Informs “smallest WM Matthew can open,” but Stage 2 plan default is **new** `apps/wm/`, not extending that trial as the seated shell. |

None of these **is** goal 1 done. They reduce ambiguity for framing and for Matthew’s eyes during the firesale week.

---

## What is later (out of goal 1 framing)

- **Seated passes** on `1402` / `1405` (WO-S2-02) and closing set 2 on door `1400`.
- **Board** as product scope (1403, WO-S2-03): full row columns, empty/unreadable handling beyond a shell title.
- **Sign-in** (1404), **wf field match** at practice-tree read on load (1405), **four-line walk return** (1406).
- **Lock the door**, compute gate, writer list, fsync, secured sign-in, punch clock (0427), `wf build` band-open (sets 7–8).
- **Hardening** in `SAME-DAY.md` (report-only, not passes).

---

## Does a local browser page count as “see the work without running commands”?

**Yes for Matthew’s side of the bar**, with boundaries spelled out in plan Q9 (suggested default **(a)**):

- **Counts:** He opens a **normal browser** to a **local** page (hosted dev server or `file://` for rehearsal). He sees workshop work represented from wf logs (title, and later board fields) **without typing `wf` or other terminal commands** for that look-up.
- **Does not count:** `wf board` in a terminal, even if aliased — that still **is** a command and fails goal 1’s intent.
- **Does not by itself close goal 1:** Someone else may still run export, `npm run dev`, or fixture generation; Matthew is not required to. **Seated** goal 1 also requires the **1402** bar (practice `WF_ROOT`, read-only, at least one real title, WO-S2-02 acceptance), not scratch HTML alone.
- **Spike vs product:** Opening the spike proves **direction** for framing; it does **not** replace “Workshop Manager started” on `apps/wm/` at page `1402`.

---

## Parked questions (not for Matthew in this note)

Defaults follow `PLAN.md` phase 5 and `WALK.md` parked block. Silence leaves the draft queue.

| Id | Question | Default |
|----|----------|---------|
| G1-Q1 | Spike enough for firesale rehearsal, or wait for `apps/wm/` only? | **(c)** Spike now; seated pass/fail on `apps/wm/` before accepting the slice. |
| G1-Q2 | `apps/wm/` vs continue demo tree? | **(a)** New `apps/wm/`; demo stays a picture. |
| G1-Q3 | Minimum visible work on first open: title only vs board table? | **Title from log** on 1402; board table is goal 2 (1403). Spike shows both for rehearsal only. |
| G1-Q4 | `file://` + embedded fixture vs local server reading disk? | Framing allows both for **rehearsal**; seated shell default **(b)** re-read logs on full page load from `WF_ROOT` (walk Q3). |
| G1-Q5 | Who may run the one-time “prepare the page” step before Matthew opens the browser? | Team/worker; Matthew never required to be the gear. |

Plan-wide Q1 (Stage 2 passes when Stage 1 go), Q2 (desk `90.50.10`), Q3 (page numbers) also affect goal 1 seating but sit in the plan, not here.

---

## References read

| Item | Branch |
|------|--------|
| Stage 2 cores (overview, list, siblings) | `cursor/stage2-cores-2026-12-09` @ `06a75717` |
| Stage 2 plan + WO-S2-02 | `firesale/stage2-plan-2026-12-10` |
| Board spike report | `firesale/wm-board-spike-2026-12-10` |
| Acceptance walk | `firesale/stage2-walk-2026-12-10` |

Base for this branch: `cursor/stage2-cores-2026-12-09` @ `06a75717687a097686251e6c04cec28207bdae7b`.

Model: Cursor (designer)