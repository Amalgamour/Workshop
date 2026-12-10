# Open-pass claims wording — LIST.md checker report

**Date:** 10 Dec 2026  
**Checker:** Cursor (checker)  
**Starting branch:** `firesale/open-pass-claims-wording-2026-12-10` @ `aec395441f54c571638df538acd851f50ca1148f`  
**Sources checked:** `firesale/stage2-plan-2026-12-10` @ `d132c9b4ad3c2c83accf3498264e295b40f9cd5e`; `firesale/signin-framing-2026-12-10` @ `b1911e5b2ee65c37d300d1625cba8406be31834b`

## Settled scope (not reopened)

The claims table covers every live pass that still has a claim in the log, including return and review, not only passes whose stored tail is `open`. **claimed by** is the current pass claim; **lock held by** is lockout. Stage 2 is the Workshop Manager with four approved goals. Lock the door and secured sign-in are later.

## Verdict

**Pass.** All sixteen limiting lines in LIST.md match the cited file and line at the pinned commits. Quotes are exact excerpts where LIST shows them (some rows omit surrounding table or list markup). A search of the same stage-2 plan tree and `signin-framing/NOTE.md` found no additional line that limits the claims / who-is-working list to open passes only and is missing from LIST.md.

---

## Stage 2 plan (`d132c9b`)

### `stage2-plan/PLAN.md`

| Line | LIST quote matches? | Limits list to open passes only? |
|------|---------------------|----------------------------------|
| 90 | Yes. Cell text includes: `Add sign-in. Done when the view shows a local name, marked not secured, and a separate list of who holds an open pass in wf.` | Yes. Explicitly `open pass in wf`. |
| 205 | Yes. `The view shows a local name marked not secured, and a separate list of open claims from the log.` | Yes. `open claims` in the sign-in done-when. |
| 372 | Yes. Right column begins: `Open claims are in the log.` (full cell continues with `wf work` and present-but-not-holding-a-pass.) | **Ambiguous.** See flag below. |
| 469 | Yes. `Options. (a) A local name marked not secured, plus a separate list of open claims.` | Yes. Same framing as Q10 default (a). |

**Flag — PLAN.md line 372:** The phrase `Open claims are in the log` can read two ways. It might mean claims that are still active in the log (any live pass with a `claim`), or it might echo the rest of Set 4 copy (`open pass`, `open claims` list). The same gap row says there is no list of people present without holding a pass, which points at pass-holders, not tail `open` alone. LIST is right to list this line as limiting wording, but it is the weakest cite; it does not name stored tail `open` like `signin-framing/NOTE.md` line 59.

### `stage2-plan/SAME-DAY.md`

| Line | LIST quote matches? | Limits list to open passes only? |
|------|---------------------|----------------------------------|
| 82 | Yes. Proof cell: `A local name marked not secured, and a separate list of open claims` | Yes. |

### `stage2-plan/work-orders/WO-S2-04-sign-in.md`

| Line | LIST quote matches? | Limits list to open passes only? |
|------|---------------------|----------------------------------|
| 16 | Yes. MVP sentence includes `a separate list of who holds an open pass in wf` | Yes. |
| 31 | Yes. Heading `Open passes in wf` and claim-from-log wording | Yes. Heading and block name tie the list to open passes. |
| 41 | Yes. `The open-pass list does not change.` | Yes. Names the open-pass list. |
| 42 | Yes. `A fixture log with one open claim shows that name only in the open-pass block.` | Yes. `open claim` and `open-pass block`. |
| 43 | Yes. `The open-pass block still shows the claim when the local name is blank.` | Yes. Same block label. |

### `stage2-plan/work-orders/WO-S2-06-goal-labs.md`

| Line | LIST quote matches? | Limits list to open passes only? |
|------|---------------------|----------------------------------|
| 35 | Yes. Substring `Record the open-pass block from a known claim.` appears in the lab step | Yes. Lab records the open-pass block, not a generic claims table. |

---

## Sign-in framing (`b1911e5`)

### `signin-framing/NOTE.md`

| Line | LIST quote matches? | Limits list to open passes only? |
|------|---------------------|----------------------------------|
| 45 | Yes. Bullets match, including `minimum: open passes with \`claim\` actors` | Yes. |
| 59 | Yes. Spike table row: holders from `claim` on passes with stored tail `open` | Yes. Explicit tail `open`. |
| 102 | Yes. Option A: `Claim holders on open passes` | Yes. |
| 126 | Yes. Banner + wf table `Open passes …` | Yes. |
| 147 | Yes. `working on open passes` in framing conclusion | Yes. |

---

## Search for limiting lines missing from LIST.md

Searched at the same commits, under `docs/journal/firesale-2026-12-10/stage2-plan/` (all files) and `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md`, for phrases such as `open pass`, `open claim`, `open-pass`, `stored tail`, and `open work` / `holding open`.

**No missed limiting lines.** Every hit that scopes the sign-in / who-is-working list to open passes or open claims is already one of the sixteen rows in LIST.md.

**Not counted as missed (for this search):**

- `PLAN.md` lines 201 and 346 and `WO-S2-05-walk.md` line 30 — neutral `claim list` wording; LIST already notes these.
- `signin-framing/NOTE.md` line 103 — discusses lockout without an open claim as an additive option; it does not define the primary list as open-pass-only and is not a limiting scope line in the same sense.

---

## LIST.md metadata

- Declared stage-2-plan pin `d132c9b4ad3c2c83accf3498264e295b40f9cd5e` matches files read.
- Starting-branch tip `aec395441f54c571638df538acd851f50ca1148f` matches the checkout used for LIST.md.
- Subtotal 11 + 5 = 16 limiting lines is correct for the pinned corpora.