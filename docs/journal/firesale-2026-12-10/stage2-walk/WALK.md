# Stage 2 acceptance walk

Date: 10 Dec 2026.  
Author: Prima (checker).  
Audience: Matthew (Director).  
Status: framing walk only. **Stage 2 is not built.** This file does not open a pass and is not a pack.

You approved four goals on 9 Dec 2026. Lock the door was moved to a later stage. That stage is not named here. This walk does not ask you to run commands. Prima or a worker prepares the view and runs checks. You open a browser page when the walk is ready and read what you see.

**Where this walk lives in the queue:** work order WO-S2-05 (`stage2-plan/work-orders/WO-S2-05-walk.md`) asks for a written path with four pass-or-fail lines. This document is that path in plain words, written ahead of the seated `apps/wm/` work. Until sets 2–5 close on the dev band, treat this as the **target** look and the **spike** as a rehearsal snapshot.

**Tonight’s rehearsal:** the board spike at `scratch/wm-board-spike/index.html` on branch `firesale/wm-board-spike-2026-12-10` can be opened in a browser for a picture of goals 2–4 and part of goal 1. It is trial only: fixed fixture, not the seated Workshop Manager.

---

## Before you open the page

Someone on the team should have:

- Started the local Workshop Manager view on this machine (when built: page 1402 and following sets; tonight you may use the spike HTML instead).
- Pointed the view at a **practice** workshop tree, or at the spike’s embedded fixture data.
- Left the view **read-only** (no writes to wf logs from the browser).

You need only a normal browser. No terminal step is required **for you** to see the work once the page is open.

---

## Step words you should see on the board

These are the display words on each row’s **Step** column. They are not the same as every stored tail in the log.

| Word on screen | Meaning |
|----------------|---------|
| **packed** | The pass is still in tail **pack** and has **not** been issued yet. Work is packed but not ready for a builder to claim. |
| **ready** | The pass was **issued** but not yet **claimed**. Ready means ready for building. |
| **open** | Someone **claimed** the pass; building is in progress. |
| **return** | The pass is back after work was completed, waiting for check. |
| **review** / **closed** / **none** | Later states or no active pass, as wf’s board would say. |

**Held / lock:** **claimed by** is who wf recorded on the open pass. **lock held by** (when shown) comes from a **lockout** line in the log. Showing lock history is **not** lock the door. No gate, no writer list, no compute refuse runs in Stage 2.

---

## Walk steps (follow in order)

Record **pass** or **fail** for each goal after you look. One sentence per goal is enough.

### Step A — Open the view

Open the local Workshop Manager page in the browser.

**Spike tonight:** open `scratch/wm-board-spike/index.html` (file URL is fine).

**Pass looks like:** A page loads without you typing `wf` or another command. You see a title such as “Workshop Manager” or “board spike,” and at least one **real page title or address** from workshop work (not placeholder lorem).

---

### Step B — Read the book board

Find the main **book board** table. It should list workshop pages as rows.

For each row (or for several you pick at random), check:

- **Page** — address and title.
- **Step** — one of the words above (packed, ready, open, return, …).
- **Held / lock** — who **claimed** the pass; optional **lock** holder from the log.
- **Next** — plain text for what wf expects next (for example claim, work, or check).

**Pass looks like:** You can answer “who holds this page?”, “what step is it on?”, and “what’s next?” from the table without opening a terminal.

**Empty or broken log (when seated):** If a page has no log or an unreadable log, the row should say so in plain language, not a stack trace.

---

### Step C — Sign-in block

Find the **sign-in** area and the **open passes** list. They must stay **separate**.

1. **Who is looking** — a field for a **local display name**. The page must say clearly that sign-in is **not secured**: not a key, not verified, not written to wf.
2. **Who is working on open passes** — a list built from **wf claim entries** in the log (page, pass, step, claimed by).

**Pass looks like:** You can type a name and see “Viewing as: …” update. The open-claims table still shows wf’s holders even if you clear the local name or use a name wf never saw.

**Fail looks like:** The browser name is described as secured, or the two blocks are merged so it looks as if typing a name changes who wf thinks holds a pass.

---

### Step D — Match one field to wf

Someone on the team (not necessarily you) will have compared the view to `wf board` for the same tree at a **named commit**. On the page, one board field for one page should **match** that comparison. If it does not, the page should show a mismatch, not hide it.

**You can pass this step by sight if:** For a page you pick, the **step**, **claimed by**, **next**, or **lock** line on the screen matches what the team wrote down from `wf board` for that page.

**Spike tonight:** Parity was checked with `check-board.mjs` (16 pages vs exported reference). You are not asked to rerun that check.

---

## Four goals — what you see, what “done” means, what the spike shows

Stage 2 **done** for framing is the master done-when on page 1401: you can open the local view, see the board, see who is signed in (in the Stage 2 sense), and see that the view matches what wf records — **without you running commands for that look-up**. The four lines below map your 9 Dec goals to that bar. Nothing here says the band is promoted or lock the door is built.

### Goal 1 — Start the Workshop Manager; see the work without running commands

| | |
|---|---|
| **What you would see** | A local browser page that is clearly the Workshop Manager (or its first shell): header, work visible, read-only tag if appropriate. Workshop page titles or addresses come from wf’s world, not dummy text. You did not open a terminal to get that picture. |
| **Done for the framing loop** | Face 01 on 1402: a page opens on the machine and shows at least one title from the wf log; the view does not write the log. WO-S2-02 acceptance: bind to the practice tree (`WF_ROOT`), handle missing log with a plain line. The walk line for goal 1 is **pass** only when that seated bar is met, not merely when scratch HTML opens. |
| **What the board spike already shows** | **Partial.** Opening `index.html` in a browser shows sixteen rows from an embedded fixture — no `wf` command for you. It is a single scratch page, not a seated WM entry at `apps/wm/`, and data stays static until someone re-exports the fixture. Good firesale rehearsal; not “WM started” as product. |

### Goal 2 — Show the board: who holds each page, what step it is on, what’s next

| | |
|---|---|
| **What you would see** | A **Book board** table: Page, Step, Held / lock, Next, and log hint. Steps use **packed**, **ready**, **open**, **return**, and the other wf display words. **Claimed by** and optional **lock held by** match the log. A second table lists **open passes in wf** with claim-derived holders. |
| **Done for the framing loop** | Face 01 on 1403: each row shows page, step, claimed by, lock held by, next; empty and unreadable logs each get a plain line. WO-S2-03: four incremental passes through real fold logic; lab 1702 tries the board from another view. Walk goal 2 **pass** when your table read matches wf for the practice pages you care about. |
| **What the board spike already shows** | **Yes for book lines.** Main and claims tables match the exported `wf board` reference on claimed-by, lock, step, and next (checker rerun: 16 ok, 0 fail). **Partial** for product scope: no attention, stale, columns, or full cards — only book lines, as documented in the spike report. |

### Goal 3 — Add sign-in, so the Workshop Manager knows who is working

| | |
|---|---|
| **What you would see** | A banner: **sign-in is not secured.** A **local display name** field and “Viewing as: …” (browser storage only). Separately, **open passes in wf (from log)** with who wf recorded on **claim**. Punch clock on page 0427 is out of scope. |
| **Done for the framing loop** | Face 01 on 1404: local name marked not secured, plus separate open-claim list; name is not a key. WO-S2-04: two blocks do not merge; clearing site data does not change the claim list. Walk goal 3 **pass** when that separation is obvious on screen. **Not** done: wf treating the typed name as identity, or idle presence. |
| **What the board spike already shows** | **Partial.** Exact labeling (“Sign-in is not secured,” local name vs log table) matches the plan. WM does **not** know “who is looking” in wf terms — only who holds open passes from the log. No secured sign-in; spike does not mislabel it as secured. |

### Goal 4 — Start connecting wf; board and sign-in read what wf records

| | |
|---|---|
| **What you would see** | Board rows and open claims reflect **log.jsonl** folding the same way wf’s board does. One named field is explicitly comparable to `wf board` at a pinned commit. Mismatch is visible if someone broke parity. The **local display name** is **not** read from wf. |
| **Done for the framing loop** | Face 01 on 1405: one board field on the view matches `wf board` for the same page; mismatch shown. WO-S2-02 step 3 and walk goal 4 cite **which field** and **which wf commit**. Live or practice-tree read on each load is the seated bar; fixture-only proof is a dev helper, not a substitute for closing 1405. |
| **What the board spike already shows** | **Partial.** Fold logic reads **copied** fixture logs and passes automated parity vs reference. No live read of `pages/` or `.workshop/logs` on disk; sign-in name is local-only. Real connection direction, not finished product wiring. |

---

## Record your four lines

After steps A–D, write or dictate four lines for the return on 1406:

1. **Goal 1** — pass or fail — one sentence.
2. **Goal 2** — pass or fail — one sentence.
3. **Goal 3** — pass or fail — one sentence.
4. **Goal 4** — pass or fail — one sentence naming the field compared and the wf commit the team used.

A **fail** stays a **fail**. It does not mean someone should patch another page from this walk without a new pass.

---

## What this walk deliberately does not check

- Lock the door, compute gate, machine account, writer list, `books/` refuse, fsync, or guards.
- Secured sign-in, keys, or punch clock behavior.
- Band-open screens inside `wf build` (sets 7–8; separate yes).
- Hardening ideas listed in `SAME-DAY.md` §5 (log rewrite refusal, copying browser name into `--as`, and similar). Those stay report-only.

---

## Parked Director questions

Four parts each. Suggested defaults follow the Stage 2 plan and checker notes. Silence leaves the draft queue as written.

### Q1. For this walk, is the spike HTML enough for you to rehearse, or wait for `apps/wm/`?

**Why it matters.** Goal 1’s bar includes a seated shell on 1402. The spike already shows sixteen rows without commands. Your time may be spent on a rehearsal snapshot or only on the dev-band view.

**Options.**

- (a) Rehearse on the spike until 1402–1405 exist; run this walk seated on `apps/wm/`.
- (b) Use the spike as the only browser demo for the firesale week; seated walk waits for go-day.
- (c) Rehearse spike now; repeat the same four lines on `apps/wm/` before you call Stage 2’s slice accepted.

**Suggested default.** (c) — spike proves direction; seated pass/fail lines use the practice tree and WO-S2-05.

---

### Q2. Which single field should goal 4’s line name every time?

**Why it matters.** WO-S2-02 and 1405 allow any one board field. A fixed choice makes your four lines comparable across walks and checkers.

**Options.**

- (a) **Step** (display word) for one named page.
- (b) **Claimed by** for one page with an open pass.
- (c) **Next** text for one page.
- (d) Checker picks the richest row; the walk return must still name the field.

**Suggested default.** (a) — step words (packed / ready / open / return) are the Director-facing vocabulary.

---

### Q3. When you look at the board, must rows refresh from disk without pressing a button?

**Why it matters.** The spike is static until re-export. Goal 1 does not spell refresh. Stale data avoids the terminal but may not match “see the work.”

**Options.**

- (a) Manual **Refresh** on the page is enough for Stage 2.
- (b) Re-read logs on each full page load only.
- (c) Live filesystem watch — defer past the first walk pass.

**Suggested default.** (b) — aligns with WO-S2-02 pointing at `WF_ROOT` when the page opens or reloads.

---

### Q4. Does goal 3 **pass** if you only see wf claim holders and a local name, with no “who is idle in the room”?

**Why it matters.** D139 and plan Q10 separate log truth from presence. Expanding “who is working” changes sign-in scope and 0427.

**Options.**

- (a) **Yes** for Stage 2: local name not secured + open-claim list only.
- (b) **No**: wait until punch clock or `wf work` storage exists.
- (c) **Yes**, but the walk must say idle workers are explicitly out of scope in one visible sentence on the page.

**Suggested default.** (a), with (c) as good UX on 1404 — plan set 4 is already written for (a).

---

## References (read-only)

| Source | Branch / path |
|--------|----------------|
| Board spike page | `scratch/wm-board-spike/index.html` — `firesale/wm-board-spike-2026-12-10` |
| Spike builder report | `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` |
| Spike checker review | `docs/journal/firesale-2026-12-10/wm-board-review/REVIEW.md` — `firesale/wm-board-review-2026-12-10` |
| Stage 2 plan | `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md`, `SAME-DAY.md` — `firesale/stage2-plan-2026-12-10` |
| Work orders check | `docs/journal/firesale-2026-12-10/stage2-work-orders-check/CHECK.md` — `firesale/stage2-work-orders-check-2026-12-10` |
| Walk work order | `docs/journal/firesale-2026-12-10/stage2-plan/work-orders/WO-S2-05-walk.md` |

Starting ref for this walk branch: `firesale/wm-board-spike-2026-12-10` @ `f1a70ad9`.

Model: Cursor (checker)