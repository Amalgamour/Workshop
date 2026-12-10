# Checker report — four-goals framing copy-fix (10 Dec 2026)

**Subject:** `docs/journal/firesale-2026-12-10/four-goals-framing-fix/NOTE.md` on `firesale/four-goals-framing-fix-2026-12-10` @ `f9f923eee327fadf84801f25ff60e0c694a5809a`.

**Original (must stay unchanged):** `docs/journal/firesale-2026-12-10/four-goals-framing/NOTE.md` on `firesale/four-goals-framing-2026-12-10` @ `dab9fb1691bea9dcadd5ce0214b4b8e78ebfb5ad`.

## Settled points reviewed

| Point | Result |
|-------|--------|
| Matthew approved four Stage 2 goals; Goal 3 is “Add sign-in, so the Workshop Manager knows who is working”; Goal 3 is not secured login | Present in approved goals list (copy line 13). |
| “Move lock the door to a later stage” — later stage not named | Copy line 18: lock the door is a **later unnamed stage**. |
| Secured sign-in is later work; not assigned to the lock-the-door stage | Copy line 18: do not assign secured sign-in or writer gate to that stage number in Stage 2 copy. |
| Original defect: original line 55 tied sign-in core’s full path to lock the door | Fixed in trial copy; banner shifts row (see below). |

## Verdict

**Pass.**

## Quoted fix row (Goal 3 — Not seated)

Copy line **57**:

> Secured auth, writer list, gate, lock the door, punch clock store, wf “presence” log lines, WM append to logs. Sign-in core’s full path is **later work**, not Stage 2.

(Original defect at `four-goals-framing/NOTE.md` line 55 ended with: “Sign-in core’s full path is **later** with lock the door.” Trial banner adds two leading lines, so the Goal 3 **Not seated** row is line 57, not 55.)

## Sign-in / secured sign-in vs lock the door elsewhere in copy

No line couples sign-in core’s full path to lock the door.

- Line 18 explicitly **separates** secured sign-in from Stage 2 stage numbering and lock the door.
- Lines 37, 47, 55–57 mention sign-in or secured sign-in and “lock the door” only as **separate deferred items** in lists, not as one path or one stage assignment.
- Line 97: do not park goal 4 on lock-the-door (unrelated to sign-in core path).

## Original note unchanged

Confirmed: `four-goals-framing/NOTE.md` at `dab9fb1691bea9dcadd5ce0214b4b8e78ebfb5ad` matches `origin/firesale/four-goals-framing-2026-12-10` (same content hash). This checker branch does not modify that path.

## Commit body (fix branch)

Fix commit `f9f923ee` body includes `Trailers: Model: Cursor (designer)` — trailer format note only; content checked separately above.

## Parked for Prima

- Whether “later work” for sign-in core’s full path should ever name a stage once lock-the-door is seated (copy deliberately leaves that unnamed).
- Goal 3 parked table rows (G3 “who is working”, name + role frame B) — unchanged from original; confirm still current after copy-fix.
- Trial branch banner (“draft copy-fix, trial branch, not seated”) — seating criteria for merging fix into `four-goals-framing` without touching original until approved.

---

Checker branch: `firesale/four-goals-framing-fix-check-2026-12-10`.

Model: Cursor (checker)