# Goal 2 framing note — checker report (10 Dec 2026)

Checker only. Read-only review of `docs/journal/firesale-2026-12-10/goal2-framing/NOTE.md`. No edits to NOTE, spikes, cores, wf source, or v17 files.

**Checked against**

| Source | Branch @ tip read |
|--------|-------------------|
| Fixture board spike + report | `firesale/wm-board-spike-2026-12-10` @ `f1a70ad9` |
| Live board spike + report | `firesale/wm-live-board-2026-12-10` @ `d588d3ac` |
| wf board fields map | `firesale/wf-board-fields-2026-12-10` @ `e641b2a2` |
| Board spike checker review | `firesale/wm-board-review-2026-12-10` @ `82142e73` |
| Sign-in framing note | `firesale/signin-framing-2026-12-10` |
| Subject NOTE | `firesale/goal2-framing-2026-12-10` @ `e3826d12` |

**Settled rulings (not reopened)** match NOTE and sign-in framing: four Stage 2 goals; lock the door later; pass display cycle; claimed by vs lock held by; Matthew not a gear; spikes are rehearsals; Stage 2 not built.

---

## Prima catch — NOTE line 36 (“Goal 3 secured sign-in”)

**Confirmed: wording is wrong for the approved goal.**

- Matthew’s goal 3 (2026-12-09): **Add sign-in, so the Workshop Manager knows who is working** — intentionally **not** secured login, passwords, or lock the door (`firesale/signin-framing-2026-12-10`, conclusion paragraph).
- NOTE row **Not in goal 2** lists `Goal 3 secured sign-in` as out of scope for goal 2. That phrase **mislabels goal 3** as if secured sign-in were the goal, when sign-in framing and MAP both state goal 3 is **unsecured / honest** WM identity + **log-derived** claim holders.
- Same NOTE file is consistent elsewhere: line 66 defers **secured sign-in** to later work; line 76 parks the secondary claims table as goal 3/4 adjunct; spikes label viewer name **not secured**.

**Suggested fix for designer (not applied here):** In the “Not in goal 2” cell, replace `Goal 3 secured sign-in` with something like **goal 3 sign-in UX and claim-holder presence** (or **unsecured sign-in; wf claim tables**), and keep **secured sign-in** explicitly under “later / not Stage 2” if needed.

---

## Alignment (NOTE vs map + spikes)

| Topic | Verdict |
|-------|---------|
| Book-line columns (step, claimed by, lock held by, next) | **Matches** MAP book row table and both spike reports; `check-board.mjs` 16/16 vs `wf board` reference. |
| Display tail vs stored tail (`pack` + issue → ready; claim → open) | **Matches** MAP “Display words vs stored tail” and `board-core.mjs` `displayTail`. |
| Claimed by = current pass claim at return | **Matches** MAP Q1 default **A**; NOTE G2-Q1 default **Yes**. |
| Lock held by = session lockout, separate from claim | **Matches** MAP D152 / `Page.hold`; spikes show optional lock display. |
| Pass cycle wording in settled block | **Matches** MAP and Director wording; includes **draft** in the need table (line 29). |
| Spikes = rehearsal, not seated goal 2 | **Matches** spike REPORTs and wm-board REVIEW; NOTE does not over-claim. |
| Live read path `pages/<addr>/log.jsonl` | **Matches** live spike REPORT and MAP Q2 default **A**; NOTE G2-Q6 **pages/**. |
| Secondary claims table (live passes with claim, incl. return/review) | **Matches** `openClaims` filter in `board-core.mjs` on both spike branches; NOTE line 53 accurate. Fixture spike **UI copy** still says “open passes” while data includes return/review — cosmetic only; NOTE documents the real behavior. |
| Goal 2 scope = book table only | **Matches** G2-Q3 **No** and MAP Q4 default **A** (book lines first). |
| Read-only board | **Matches** spikes and MAP (“no log writes” for WM board). |

**Minor presentation nit (not a framing error):** WO-S2-03 / D152 name a separate **lock held by** column; fixture `board.js` nests lock under the claim cell. Framing vocabulary is still correct; seated UI may split columns per plan.

**Cross-doc nit:** Fixture spike REPORT goal-3 row still describes “open claims” only; live spike REPORT and NOTE line 53 describe the broader **live pass + claim** rule. NOTE follows the code and live report.

---

## Sign-in framing consistency (goal 2 note scope)

NOTE correctly treats sign-in as **dependent on goal 1 shell** and **not goal 2 deliverable**, while acknowledging spike **rehearsal** of viewer label + claim table for goals 3/4. That does not contradict `firesale/signin-framing-2026-12-10`, which separates viewer vs wf actor vs floor presence and rules out secured auth in Stage 2.

---

## Parked questions (checker — no Director ping)

| Id | Question | Default |
|----|----------|---------|
| G2C-Q1 | Should NOTE line 36 be edited before Matthew reads goal 2 framing? | **Yes** — fix the “Goal 3 secured sign-in” label per Prima catch above. |
| G2C-Q2 | Should seated board show lock in its own column vs nested under claim? | **Match D152 / WO-S2-03** when seating; spikes are allowed to differ. |

NOTE’s own G2-Q1–Q6 defaults align with MAP Q1–Q4; no checker override.

---

## Overall verdict

**Pass with one required copy fix:** The goal 2 framing note is **substantially accurate** against the board spikes, `MAP.md`, and the sign-in framing note on vocabulary, scope boundaries, claim vs lockout, and rehearsal vs product. **Line 36 must be corrected** so goal 3 is not named “secured sign-in”; secured auth remains explicitly out of Stage 2 per sign-in framing.

---

Model: Cursor (checker)