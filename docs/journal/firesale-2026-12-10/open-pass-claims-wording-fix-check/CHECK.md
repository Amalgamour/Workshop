# Open-pass claims wording fix — designer NOTE checker report

**Date:** 10 Dec 2026  
**Checker:** Cursor (checker)  
**Input branch:** `firesale/open-pass-claims-wording-fix-2026-12-10` @ `6ebf81c66623fe38e105e2d923cadef2c722ca89` (tip at check time)  
**Artifact checked:** `open-pass-claims-wording-fix/NOTE.md` on that tip  
**Corpus pins (unchanged):** `firesale/stage2-plan-2026-12-10` @ `d132c9b4ad3c2c83accf3498264e295b40f9cd5e`; `firesale/signin-framing-2026-12-10` @ `b1911e5b2ee65c37d300d1625cba8406be31834b`

## Settled scope (not reopened)

The claims table lists every **live** pass that still has a **claim** in the log, including **return** and **review**; it is not limited to stored tail `open`. **claimed by** is the current pass claim; **lock held by** is lockout. Stage 2 is the Workshop Manager with four approved goals. Secured sign-in is later work, not Stage 2. Lock the door is a later unnamed stage.

## Source tip confirmation

| Branch | Expected tip | `origin/` tip at check |
|--------|----------------|-------------------------|
| `firesale/stage2-plan-2026-12-10` | `d132c9b4ad3c2c83accf3498264e295b40f9cd5e` | `d132c9b4ad3c2c83accf3498264e295b40f9cd5e` |
| `firesale/signin-framing-2026-12-10` | `b1911e5b2ee65c37d300d1625cba8406be31834b` | `b1911e5b2ee65c37d300d1625cba8406be31834b` |

Plan and sign-in framing source tips are unchanged from the pins in the designer NOTE.

## Matthew / “sources stay unchanged” sentence

NOTE.md states that Stage 2 plan, work orders, SAME-DAY, sign-in framing, and other repo files **stay unchanged until Matthew or a builder chooses to apply edits**.

That sentence does **not** ask Matthew to do something as part of this trial or as a morning question. It is a scope guard: proposed copy only; corpus files are not edited by this pass. Matthew is named as one possible future applier alongside “a builder,” with no deadline or prompt directed at him alone. **Do not treat it as a morning question for Matthew.**

## Verdict

**Pass.**

All sixteen “current” excerpts match the cited file and line at the pinned commits (fragments omit surrounding table or step markup where the NOTE shows only the limiting phrase). Fifteen full replacements plus the conditional handling for PLAN.md line 372 use the settled claims-table scope, preserve non-scope meaning (local name not secured, no keys, punch clock on 0427, gap-row semantics), do not tie sign-in to lock the door, and do not call secured sign-in Stage 2.

---

## Per-line review

Pins: stage-2 paths under `docs/journal/firesale-2026-12-10/stage2-plan/` at `d132c9b`; sign-in paths under `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md` at `b1911e5`.

| # | Location | Current matches source? | Replacement uses settled scope? | Other meaning preserved? | Lock door / secured sign-in as S2? |
|---|----------|-------------------------|-----------------------------------|--------------------------|-------------------------------------|
| 1 | PLAN.md:90 | Yes. Substring of table cell includes `who holds an open pass in wf`. | Yes. Live pass + claim in log, including return and review. | Yes. Done-when slice only; full cell still carries not-a-key and 0427 elsewhere. | No. |
| 2 | PLAN.md:205 | Yes. | Yes. Explicit return/review, not only tail open. | Yes. Still local name not secured; clock/key negatives on same row. | No. |
| 3 | PLAN.md:372 | Yes. Right column opens with `Open claims are in the log.` | Conditional only if line names the list; proposed adds live-pass claim scope. | Yes. NOTE flags weakest cite; offers leave-as-is if phrase is only “wf records claims.” | No. |
| 4 | PLAN.md:469 | Yes. Option (a) fragment matches. | Yes. Live passes from log, return and review. | Yes. Options (b)(c) and clock wording untouched outside excerpt. | No. |
| 5 | SAME-DAY.md:82 | Yes. Proof cell fragment. | Yes. Claims on live passes from the log (shorter than other rows but not tail-`open`-only). | Yes. Row still goal 3 / WO-S2-04 / 1703. | No. |
| 6 | WO-S2-04:16 | Yes. | Yes. Same phrasing as PLAN.md:90. | Yes. Not a key; 0427 track unchanged on line. | No. |
| 7 | WO-S2-04:31 | Yes. Heading `Open passes in wf`. | Yes. Heading and claim-from-log scope widened. | Yes. Adjacent sentence on claim entries unchanged per NOTE. | No. |
| 8 | WO-S2-04:41 | Yes. `The open-pass list does not change.` on step 2. | Yes. Renames list to live-claims, same behavior. | Yes. Clearing site data / local name unchanged. | No. |
| 9 | WO-S2-04:42 | Yes. | Yes. One claim on a live pass; live-claims block. | Yes. Fixture / single-name test intent unchanged. | No. |
| 10 | WO-S2-04:43 | Yes. | Yes. | Yes. Blank local name case unchanged. | No. |
| 11 | WO-S2-06:35 | Yes. Substring `Record the open-pass block from a known claim.` | Yes. live-claims block. | Yes. Lab hash check unchanged on line. | No. |
| 12 | signin NOTE:45 | Yes. `holding open work` / `open passes with claim actors`. | Yes. Every live pass with claim actor, return and review. | Yes. Distinct from viewer label; not secured / not wf write elsewhere on note. | No. |
| 13 | signin NOTE:59 | Yes. Tail `open` explicit in source. | Yes. Table title + holders scoped to all live claims, not only tail open. | Yes. Spike table row role unchanged. | No. |
| 14 | signin NOTE:102 | Yes. | Yes. Claim holders on live passes; claims table named. | Yes. Primary “working” vs viewer still option A. | No. |
| 15 | signin NOTE:126 | Yes. | Yes. Wf table label widened to live passes with a claim. | Yes. Banner not secured unchanged. | No. |
| 16 | signin NOTE:147 | Yes. `working on open passes` in conclusion. | Yes. claimed by on live passes + full log scope. | Yes. Rest of conclusion still excludes secured login and lock-the-door for Stage 2 (only the listed phrase is proposed to change). | No. |

### PLAN.md line 372 (weakest)

Handled as required: NOTE labels it the weakest cite, explains dual reading (list filter vs “claims exist in wf”), gives a **conditional** replacement if the sentence names the sign-in/claims list, and says **leave as-is** if it only means wf already records claims — fix the other fifteen and do not infer tail `open` from this phrase alone. Matches prior LIST checker guidance.

### Framing guardrails in NOTE (lines 10–12)

- Stage 2 = Workshop Manager / four goals; secured sign-in later; lock the door later unnamed stage.
- Proposed line edits do not reference lock-the-door gates, writer lists, or `books/` enforcement.
- No proposed replacement elevates secured sign-in to Stage 2.

### Minor notes (not failures)

- Sign-in NOTE item 12 proposed wording uses “claimed by on live passes” (grammar is awkward); scope and meaning still match settled **claimed by** semantics.
- SAME-DAY item 5 does not repeat “including return and review” inline; it still replaces open-claims-only with live-pass claims from the log, consistent with the NOTE’s settled scope block.

---

## Summary

| Check | Result |
|-------|--------|
| Sixteen current quotes vs pins | Pass |
| Replacements vs settled claims scope | Pass |
| No unintended meaning drift on non-scope items | Pass |
| No sign-in ↔ lock the door coupling in replacements | Pass |
| Secured sign-in not labeled Stage 2 | Pass |
| PLAN.md:372 conditional / weakest handling | Pass |
| Corpus branch tips unchanged | Pass |

**Overall: Pass.**