# Stage 3 framing fix — lock-the-door check

**Checker:** Cursor (checker)  
**Date:** 2026-12-10  
**Trial branch checked:** `firesale/stage3-framing-fix-2026-12-10` @ `e32f5bb5630228eb2ea8d5c507611ffa64b632eb`  
**Copy (subject):** `docs/journal/firesale-2026-12-10/stage3-framing-fix/FRAMING.md`  
**Original:** `docs/journal/firesale-2026-12-10/stage3-framing/FRAMING.md` on `firesale/stage3-framing-2026-12-10` @ `c82f8be615812ae6ba50961ed3e0045eea256edd`

## Settled (not re-litigated here)

- Matthew said: “Move lock the door to a later stage.” The later stage is not named.
- Stage 2 is the Workshop Manager, with four approved goals. Goal 3 sign-in is not secured login.
- Secured sign-in is later work and was not assigned to the lock-the-door stage.
- Original line 18 said the proof story is Stage 2 “lock the door” first.

## Diff scope (copy vs original)

Only two edits between original and copy:

1. Copy adds a two-line banner at the top (copy lines 1–2): draft copy-fix on a trial branch; original framing unchanged.
2. Proof-story bullet (copy line 20 vs original line 18): lock-the-door sequencing fix.

No other textual differences.

## Verdict: **PASS** (lock-the-door fix)

The copy no longer assigns “lock the door” to Stage 2. It names Stage 2 as the Workshop Manager and places lock the door on a later unnamed stage, matching the settled direction.

### Quotes (proof story)

| Source | Line | Text |
|--------|------|------|
| **Copy** | 20 | `3. **How** that proof is supposed to read as a story: Stage 2 is the **Workshop Manager**; **lock the door** is a **later unnamed stage** (not Stage 2). Then guard called on jobs and returns, checker reviews a bound return (not the builder), replayable log on face 09, no hand-typed canonical writes.` |
| **Original** | 18 | `3. **How** that proof is supposed to read as a story: Stage 2 “lock the door” first, guard called on jobs and returns, checker reviews a bound return (not the builder), replayable log on face 09, no hand-typed canonical writes.` |

### Stage 2 still “locks the door first” elsewhere in the copy?

**No.** Full-text search for lock-the-door / locks-the-door wording in the copy finds only copy line 20, which explicitly says lock the door is not Stage 2. Other “door” mentions (e.g. NN00/NN99 door pair, scope “no locks”) are page-space / enforcement wording, not the proof-story “lock the door” stage.

### Original unchanged?

**Yes.** `origin/firesale/stage3-framing-2026-12-10` tip is `c82f8be615812ae6ba50961ed3e0045eea256edd`; `docs/journal/firesale-2026-12-10/stage3-framing/FRAMING.md` matches that commit (no diff).

### Carryover noted (not escalated to Director)

Copy line 22 still says execution passes are parked until the Director unparks (`S3-A3 / S3-Q3`). That sentence is unchanged from the original (original line 20). It predates the lock-the-door fix; record only.

Replayable log on face 09 remains in the proof-story bullet (copy line 20), as in the original.

## Parked for Prima

1. When the copy-fix is seated or merged, confirm whether the two-line draft banner (copy lines 1–2) should move into the canonical `stage3-framing/FRAMING.md` or stay check-only metadata.
2. Proof-story line 22 still pairs “passes parked” with the updated sequencing; if Prima wants tighter cross-read between parked passes and the unnamed lock-the-door stage, that is editorial on this copy only — not a Director question on which stage owns lock the door.