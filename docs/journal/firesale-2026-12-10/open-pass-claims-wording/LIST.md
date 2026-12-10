# Open-pass vs claims-table wording — checker list

**Date:** 10 Dec 2026  
**Checker:** Cursor (checker)  
**Searched from:** `firesale/stage2-plan-2026-12-10` @ `d132c9b4ad3c2c83accf3498264e295b40f9cd5e`  
**Trial notes fetched:** `firesale/four-goals-framing-fix-2026-12-10`, `firesale/goal4-framing-2026-12-10`, `firesale/signin-framing-2026-12-10`, `firesale/goal2-framing-fix-2-2026-12-10`

## Settled (this pass)

The **claims table** lists every **live** pass that still has a **claim** in the log, including passes at **return** and **review**. It is **not** limited to passes whose stored tail is `open`.

- **claimed by** = the current pass claim (on the book line and in wf records).
- **lock held by** = a separate **lockout** session, not the same field as claim.

---

## Lines that limit the claims / “who is working” list to open passes only

### `firesale/stage2-plan-2026-12-10` — Stage 2 plan and work orders

| File | Line | Text |
|------|------|------|
| `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` | 90 | `Add sign-in. Done when the view shows a local name, marked not secured, and a separate list of who holds an open pass in wf.` |
| `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` | 205 | `The view shows a local name marked not secured, and a separate list of open claims from the log.` |
| `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` | 372 | `Open claims are in the log.` (gap row: “Sign-in tells the Workshop Manager who is working.”) |
| `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` | 469 | `(a) A local name marked not secured, plus a separate list of open claims.` |
| `docs/journal/firesale-2026-12-10/stage2-plan/SAME-DAY.md` | 82 | `A local name marked not secured, and a separate list of open claims` |
| `docs/journal/firesale-2026-12-10/stage2-plan/work-orders/WO-S2-04-sign-in.md` | 16 | `a separate list of who holds an open pass in wf` |
| `docs/journal/firesale-2026-12-10/stage2-plan/work-orders/WO-S2-04-sign-in.md` | 31 | `A second block, with its own heading: "Open passes in wf".` |
| `docs/journal/firesale-2026-12-10/stage2-plan/work-orders/WO-S2-04-sign-in.md` | 41 | `The open-pass list does not change.` |
| `docs/journal/firesale-2026-12-10/stage2-plan/work-orders/WO-S2-04-sign-in.md` | 42 | `A fixture log with one open claim shows that name only in the open-pass block.` |
| `docs/journal/firesale-2026-12-10/stage2-plan/work-orders/WO-S2-04-sign-in.md` | 43 | `The open-pass block still shows the claim when the local name is blank.` |
| `docs/journal/firesale-2026-12-10/stage2-plan/work-orders/WO-S2-06-goal-labs.md` | 35 | `Record the open-pass block from a known claim.` |

**Subtotal (stage 2 plan corpus on starting branch): 11 lines**

### `firesale/signin-framing-2026-12-10` — `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md`

| File | Line | Text |
|------|------|------|
| `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md` | 45 | `WM shows **who wf says is holding open work** from the log (minimum: open passes with \`claim\` actors), distinct from the viewer label.` |
| `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md` | 59 | `Table **Open passes in wf (from log)** — holders from \`claim\` on passes with stored tail \`open\`` |
| `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md` | 102 | `A. **Claim holders on open passes** (spike table) as primary “working”; viewer label separate.` |
| `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md` | 126 | `Banner: “Signed in as … (not secured)” + wf table “Open passes …”.` |
| `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md` | 147 | `show **who wf already recorded as working on open passes**` |

**Subtotal (signin-framing trial note): 5 lines**

**Total limiting lines: 16**

---

## Lines that correctly state every live pass with a claim (incl. return / review)

These appear in trial framing notes, not in the Stage 2 plan / work orders / SAME-DAY.md on the starting branch.

### `firesale/four-goals-framing-fix-2026-12-10` — `docs/journal/firesale-2026-12-10/four-goals-framing-fix/NOTE.md`

| Line | Text |
|------|------|
| 23 | `The **claims table** lists every **live** pass that still has a claim, including **return** and **review**.` |
| 66 | `claims table = live passes with claim` |

### `firesale/goal4-framing-2026-12-10` — `docs/journal/firesale-2026-12-10/goal4-framing/NOTE.md`

| Line | Text |
|------|------|
| 12 | `**Secondary claims table:** lists **every live pass** (not \`closed\` / \`withdrawn\`) that still has a **claim** in the log — includes **return** and **review**, not only tail \`open\`` |
| 43 | `**live passes with a claim** for the secondary table` |
| 61 | `secondary table = live + claim, not tail \`open\` only` |
| 67 | `**Claims table:** all live passes with \`claim\` (e.g. builder still named at \`return\` / \`review\`).` |
| 92 | `**Every live pass with claim** (spike + CHECK Q5 **A**); relabel UI if copy still says “open passes” only.` |

### `firesale/goal2-framing-fix-2-2026-12-10` — `docs/journal/firesale-2026-12-10/goal2-framing-fix-2/NOTE.md`

| Line | Text |
|------|------|
| 55 | `Secondary **claims** table: every **live** pass (not closed / withdrawn) that still has a **claim** in the log — includes **return** and **review**, not only tail \`open\`.` |

### Related (book line, not the secondary claims table scope)

| Branch | File | Line | Text |
|--------|------|------|------|
| `firesale/goal2-framing-fix-2-2026-12-10` | `goal2-framing-fix-2/NOTE.md` | 32 | `after return, wf can still show the builder under claimed by until unclaim/close` |

---

## Neutral mentions (not counted as limiting or as full live-claim scope)

The Stage 2 plan uses **claim list** without tail scope in a few places (`PLAN.md` lines 201 and 346; `WO-S2-05-walk.md` line 30). `WO-S2-04-sign-in.md` line 31 also says names come from **claim entries in the log**, but pairs that with the **Open passes in wf** heading above.

---

## Trial notes with no additional limiting lines

- `firesale/four-goals-framing-fix-2026-12-10` — no “open passes only” scope lines beyond the correct rows above.
- `firesale/goal4-framing-2026-12-10` — no limiting lines; documents full live-claim scope.
- `firesale/goal2-framing-fix-2-2026-12-10` — no limiting lines on the secondary table; documents full live-claim scope.