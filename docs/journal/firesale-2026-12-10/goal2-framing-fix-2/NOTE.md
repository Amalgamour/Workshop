**Second draft copy.** The original `docs/journal/firesale-2026-12-10/goal2-framing/NOTE.md` on branch `firesale/goal2-framing-2026-12-10` (@ `e3826d12`) was not edited. The earlier designer draft `docs/journal/firesale-2026-12-10/goal2-framing-fix/NOTE.md` on branch `firesale/goal2-framing-fix-2026-12-10` (@ `2bfcf62b`) was not edited. This file keeps the checker-required goal 3 fix on the “Not in goal 2” row and corrects the secured-sign-in tail per `goal2-framing-fix-check/CHECK.md` (@ `8f840703`).

# Stage 2 goal 2 — framing note

Date: 10 Dec 2026.  
Author: Cursor (designer).  
Audience: Prima, builders, Matthew (read when seated).  
Status: **framing only.** Stage 2 is not built. Core HTML on `cursor/stage2-cores-2026-12-09` is **proposal, not seated**. No pass opened by this file.

Matthew approved four goals on 9 Dec 2026 (t832u). This note covers **goal 2 only**: *Show the board in the Workshop Manager: who holds each page, what step it's on, and what's next.*

Settled for this firesale:

- Four Stage 2 goals: start Workshop Manager; **show the board**; add sign-in; start connecting wf. **Lock the door** is a **later unnamed stage**, not Stage 2.
- **Pass cycle (display):** draft → packed → ready → open → return → review → closed. **Ready** = issued and ready for building (after `issue`, before `claim`). **Return** = work completed from the builder’s side; tail is `return` while claim may still name the builder.
- **Book line words (D152):** **claimed by** = current pass’s claim (wf `actor` on `claim`); **lock held by** = separate session **lockout**, not the same field as claim.
- **Matthew is never a gear.** He sees the board in a **browser**; he does not run `wf board` in a terminal to satisfy this goal.
- **Stage 2 is not built.** Board spikes are **rehearsals**. **Framing first** (t813u).

---

## What goal 2 needs for framing (not build)

Framing states what “show the board” means before seated page `90.50.10.1403` and WO-S2-03 passes.

| Need | Source |
|------|--------|
| **Director bar** | Overview goal 2 card (S2-D13); plan WO-S2-03 on face `1403` |
| **One row per page** | Enumerate pages under the run’s `pages/` (same scope as `wf board` book lines) |
| **Columns Matthew named** | Address/title, **step**, **claimed by**, **lock held by**, **next** — D152 labels on screen, not “holder” |
| **Step vocabulary** | wf `display_tail`: packed / ready / open / return / review / closed / draft / none; stored tail stays `pack` after `issue` until `claim` |
| **Claim on book line** | Holder on the main row = **current pass** claim or nobody; after return, wf can still show the builder under claimed by until unclaim/close |
| **Lockout** | Optional second column when page `hold` is set; may differ from claimant |
| **Next text** | Match wf `pass_next` (and halt) for that page — checker fails if sentences disagree (WO-S2-03) |
| **Failure surfaces** | Empty workshop → plain line, no fake rows; one bad log → unreadable line for that page, others still render (like `wf board`) |
| **Read-only** | Board view does not append to `log.jsonl` (aligns with goal 1 shell; D85 / lock deferred) |
| **Depends on goal 1** | Board mounts inside Workshop Manager Matthew opens in the browser — not a separate terminal product |
| **Not in goal 2** | Goal 3 sign-in and claim-holder presence (Workshop Manager knows who is working; unsecured — not passwords or lock the door); goal 4 live disk contract; page-board attention/stale/cards; `wf board <page>` columns; writes, gate, writer list; secured sign-in (later work, not Stage 2) |

**Framing deliverable for goal 2:** shared vocabulary for book-line fields, pass display words, claim vs lock, and acceptance tied to WO-S2-03 — not “spike HTML = done.”

---

## What the spikes already show (rehearsal)

| Artifact | Branch | What it proves for goal 2 |
|----------|--------|---------------------------|
| Fixture board spike | `firesale/wm-board-spike-2026-12-10` → `scratch/wm-board-spike/` | Main table: 16 pages with step, **claimed by**, **lock held by**, **next**; fold matches wf book line; `check-board.mjs` 16/16 vs `wf board` reference |
| Live board spike | `firesale/wm-live-board-2026-12-10` → `scratch/wm-live-board/` | Same book-line fields read from disk (`PAGES_DIR` or `serve.mjs` `/api/board`); fallback to fixture when repo has no `pages/` |
| Fields map | `firesale/wf-board-fields-2026-12-10` → `docs/journal/firesale-2026-12-10/wf-board-fields/MAP.md` | Log kinds → UI columns; display vs stored tail; claim vs lockout; gaps for live WM |
| Spike reports | `wm-board-spike/REPORT.md`, `wm-live-board/REPORT.md` | Goal 2 marked **yes** for demo scope; explicitly **not seated** |

**Spike behavior to keep in mind (not identical to WO-S2-03 copy):**

- Secondary **claims** table: every **live** pass (not closed / withdrawn) that still has a **claim** in the log — includes **return** and **review**, not only tail `open`. That table supports goal 3/4 rehearsal; the **book line** is still one row per page with current-pass claim.
- Viewer name is local-only (not goal 2).

Spikes let Matthew **see** the board shape in Chrome during the firesale week. They do **not** close goal 2 on `apps/wm/board/` at `1403`.

---

## What is not seated yet

- Seated **WO-S2-03** passes (`1403.05.01`–`05.04`): rows in product code under `apps/wm/board/`, headers D152, empty/unreadable cases.
- **Stable WM host** reading `pages/<addr>/log.jsonl` on the practice `WF_ROOT` without scratch fallback or ad-hoc `node serve.mjs`.
- **wf “holder” relabel** in CLI help (separate pass per WO-S2-03); WM view uses D152 words regardless.
- Full **`wf board <page>`** surface (attention, stale, cards, column board).
- **Lock the door**, compute gate, secured sign-in, presence, WM write paths.

---

## Parked questions (not for Matthew in this note)

| Id | Question | Default |
|----|----------|---------|
| G2-Q1 | Is book-line **claimed by** always current-pass claim (including at return)? | **Yes** — match wf `board.rs` (MAP Q1 **A**). |
| G2-Q2 | First seated board: fixture regression only vs live `pages/` on every load? | Live **`pages/`** under `WF_ROOT` for acceptance; keep `check-board.mjs` on fixture export (MAP Q2 **A**). |
| G2-Q3 | Include spike-style **secondary claims table** in goal 2 product scope? | **No** for goal 2 framing — book table only; multi-pass claim list is sign-in adjunct (goal 3/4). |
| G2-Q4 | Show stored tail column on screen or display step only? | **Display step** on face 01; stored tail for debug only unless plan says otherwise. |
| G2-Q5 | Poll interval / watcher when logs append during Matthew’s session? | Park for goal 4 / seated host; framing accepts reload or short poll in rehearsal. |
| G2-Q6 | `pages/` vs legacy `.workshop/logs` path? | **`pages/`** for seated WM (live spike REPORT). |

Plan-wide page numbers, desk `90.50.10`, and set-2 gate before 1403 seating sit in the plan, not here.

---

## References read

| Item | Branch / ref |
|------|----------------|
| Stage 2 overview (four goals, framing) | `cursor/stage2-cores-2026-12-09` @ `06a75717` |
| Goal 1 framing | `firesale/goal1-framing-2026-12-10` |
| Board fixture spike | `firesale/wm-board-spike-2026-12-10` |
| Board live spike | `firesale/wm-live-board-2026-12-10` |
| wf board fields map | `firesale/wf-board-fields-2026-12-10` |
| WO-S2-03 board work order | `firesale/stage2-plan-2026-12-10` |
| Goal 2 framing fix checker | `firesale/goal2-framing-fix-check-2026-12-10` @ `8f840703` |

Base for this branch: `cursor/stage2-cores-2026-12-09` @ `06a75717687a097686251e6c04cec28207bdae7b`.

Model: Cursor (designer)