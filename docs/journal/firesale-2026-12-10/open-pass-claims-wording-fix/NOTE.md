# Open-pass claims wording — proposed copy (designer trial note)

**Date:** 10 Dec 2026  
**Author:** Cursor (designer)  
**Branch:** `firesale/open-pass-claims-wording-fix-2026-12-10` (from `firesale/open-pass-claims-wording-check-2026-12-10` @ `c53011bfbfa8b2015b4d12f7a4cb018a14588056`)  
**Inputs:** `open-pass-claims-wording/LIST.md` @ `aec395441f54c571638df538acd851f50ca1148f`; `open-pass-claims-wording-check/CHECK.md` on the check branch

## Proposed copy only

This note is **proposed replacement wording** for the sixteen limiting lines in LIST.md. **The Stage 2 plan, work orders, SAME-DAY.md, sign-in framing note, and all other repo files stay unchanged** until Matthew or a builder chooses to apply edits. Nothing here is seated, merged, or opened as a pull request from this pass.

**Stage 2** remains the Workshop Manager with four approved goals. **Secured sign-in** is later work, not Stage 2. **Lock the door** is a **later unnamed stage** — do not tie sign-in in these lines to lock-the-door gates, writer lists, or `books/` enforcement.

## Settled scope (same as checker; not reopened)

The **claims table** lists every **live** pass that still has a **claim** in the log, including passes at **return** and **review**. It is **not** limited to passes whose stored tail is `open`.

- **claimed by** = the current pass claim (on the book line and in wf records).
- **lock held by** = a separate **lockout** session, not the same field as claim.

Replacements below swap open-pass / open-claim list scope for **live pass + claim in the log** scope. They do not change other meaning (local name not secured, no keys, punch clock on 0427, gap rows about presence-without-a-pass, and so on).

---

## Sixteen lines — current text and proposed replacement

Pin for Stage 2 corpus: `d132c9b4ad3c2c83accf3498264e295b40f9cd5e`. Pin for sign-in framing: `b1911e5b2ee65c37d300d1625cba8406be31834b`.

### Stage 2 plan and work orders (11)

#### 1 — `stage2-plan/PLAN.md` line 90

**Current:** `Add sign-in. Done when the view shows a local name, marked not secured, and a separate list of who holds an open pass in wf.`

**Proposed:** `Add sign-in. Done when the view shows a local name, marked not secured, and a separate list of who holds a claim on each live pass in wf (every live pass that still has a claim in the log, including return and review).`

---

#### 2 — `stage2-plan/PLAN.md` line 205

**Current:** `The view shows a local name marked not secured, and a separate list of open claims from the log.`

**Proposed:** `The view shows a local name marked not secured, and a separate list of claims from the log for every live pass that still has a claim (including return and review, not only tail open).`

---

#### 3 — `stage2-plan/PLAN.md` line 372 (weakest cite)

**Current:** `Open claims are in the log.` (gap row left column: “Sign-in tells the Workshop Manager who is working.”)

**Weakest line:** CHECK is right to list this row, but it is the **weakest** of the sixteen. The phrase can mean “claim data already lives in wf” without naming the UI list’s filter. The sibling gap (“no list of people present but not holding a pass”) points at pass-holders, not stored tail `open` alone.

**If this sentence is meant to name the sign-in / claims list** (not merely that wf logs claims somewhere), use:

**Proposed (conditional):** `Claims on live passes are in the log (every live pass that still has a claim, including return and review).`

**If it only means wf already records claims** and the list scope is defined elsewhere, **leave the line as-is** and fix the other fifteen cites; do not infer tail `open` from this phrase alone.

---

#### 4 — `stage2-plan/PLAN.md` line 469

**Current:** `Options. (a) A local name marked not secured, plus a separate list of open claims.`

**Proposed:** `Options. (a) A local name marked not secured, plus a separate list of claims on live passes from the log (including return and review).`

---

#### 5 — `stage2-plan/SAME-DAY.md` line 82

**Current:** `A local name marked not secured, and a separate list of open claims`

**Proposed:** `A local name marked not secured, and a separate list of claims on live passes from the log`

---

#### 6 — `stage2-plan/work-orders/WO-S2-04-sign-in.md` line 16

**Current:** `a separate list of who holds an open pass in wf`

**Proposed:** `a separate list of who holds a claim on each live pass in wf (every live pass that still has a claim in the log, including return and review)`

---

#### 7 — `stage2-plan/work-orders/WO-S2-04-sign-in.md` line 31

**Current:** `A second block, with its own heading: "Open passes in wf".`

**Proposed:** `A second block, with its own heading: "Live passes with a claim in wf".`

*(The next sentence on the same step — names from claim entries in the log — already matches settled scope; keep it.)*

---

#### 8 — `stage2-plan/work-orders/WO-S2-04-sign-in.md` line 41

**Current:** `The open-pass list does not change.`

**Proposed:** `The live-claims list does not change.`

---

#### 9 — `stage2-plan/work-orders/WO-S2-04-sign-in.md` line 42

**Current:** `A fixture log with one open claim shows that name only in the open-pass block.`

**Proposed:** `A fixture log with one claim on a live pass shows that name only in the live-claims block.`

---

#### 10 — `stage2-plan/work-orders/WO-S2-04-sign-in.md` line 43

**Current:** `The open-pass block still shows the claim when the local name is blank.`

**Proposed:** `The live-claims block still shows the claim when the local name is blank.`

---

#### 11 — `stage2-plan/work-orders/WO-S2-06-goal-labs.md` line 35

**Current:** `Record the open-pass block from a known claim.`

**Proposed:** `Record the live-claims block from a known claim.`

---

### Sign-in framing trial note (5)

#### 12 — `signin-framing/NOTE.md` line 45

**Current:** `WM shows **who wf says is holding open work** from the log (minimum: open passes with \`claim\` actors), distinct from the viewer label.`

**Proposed:** `WM shows **who wf says is claimed by on live passes** from the log (minimum: every live pass with a \`claim\` actor, including return and review), distinct from the viewer label.`

---

#### 13 — `signin-framing/NOTE.md` line 59

**Current:** `Table **Open passes in wf (from log)** — holders from \`claim\` on passes with stored tail \`open\``

**Proposed:** `Table **Live passes with a claim in wf (from log)** — holders from \`claim\` on every live pass that still has a claim in the log (including return and review, not only stored tail \`open\`)`

---

#### 14 — `signin-framing/NOTE.md` line 102

**Current:** `A. **Claim holders on open passes** (spike table) as primary “working”; viewer label separate.`

**Proposed:** `A. **Claim holders on live passes** (claims table / spike table) as primary “working”; viewer label separate.`

---

#### 15 — `signin-framing/NOTE.md` line 126

**Current:** `Banner: “Signed in as … (not secured)” + wf table “Open passes …”.`

**Proposed:** `Banner: “Signed in as … (not secured)” + wf table “Live passes with a claim …”.`

---

#### 16 — `signin-framing/NOTE.md` line 147

**Current:** `show **who wf already recorded as working on open passes**`

**Proposed:** `show **who wf already recorded as claimed by on live passes** (every live pass that still has a claim in the log, including return and review)`

---

## Summary

| Subtotal | Count |
|----------|------:|
| Stage 2 plan + work orders + SAME-DAY | 11 |
| Sign-in framing NOTE | 5 |
| **Total lines** | **16** |

**Replacement count for this note:** **15** full proposed replacements on lines 1–2 and 4–16, plus **1** conditional replacement on PLAN.md line 372 if that sentence is meant to name the list.

Correct-scope examples already in other trial notes (four-goals, goal4, goal2) are cited in LIST.md; this note does not duplicate them — it only addresses the sixteen limiting lines.