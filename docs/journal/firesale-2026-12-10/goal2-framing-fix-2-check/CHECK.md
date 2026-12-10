# Goal 2 framing fix (second draft) — checker report (10 Dec 2026)

Checker only. Read-only review of `docs/journal/firesale-2026-12-10/goal2-framing-fix-2/NOTE.md` on `firesale/goal2-framing-fix-2-2026-12-10` @ `6c51df0`. No edits to the subject NOTE, prior drafts, the original NOTE, spikes, cores, wf source, or v17 files.

**Checked against**

| Source | Branch @ tip read |
|--------|-------------------|
| Original goal 2 framing NOTE | `firesale/goal2-framing-2026-12-10` @ `e3826d12` |
| First designer draft (goal 3 fix; secured-sign-in tail issue) | `firesale/goal2-framing-fix-2026-12-10` @ `2bfcf62b` → `goal2-framing-fix/NOTE.md` |
| Prior checker on first draft | `firesale/goal2-framing-fix-check-2026-12-10` @ `8f840703` |
| Subject (second draft) | `firesale/goal2-framing-fix-2-2026-12-10` @ `6c51df0` → `goal2-framing-fix-2/NOTE.md` |

**Settled rulings (not reopened):** Goal 3 is add sign-in so the Workshop Manager knows who is working (not secured login). Lock the door is a later unnamed stage (which stage was not named). Secured sign-in is later work and was not assigned to the lock-the-door stage. Four Stage 2 goals stay as approved.

---

## Prior tips unchanged

| Branch | Tip | Status |
|--------|-----|--------|
| `firesale/goal2-framing-2026-12-10` | `e3826d12` | Unchanged. `goal2-framing/NOTE.md` is still the original framing note (97 lines, no draft header). |
| `firesale/goal2-framing-fix-2026-12-10` | `2bfcf62b` | Unchanged. First draft remains only in `goal2-framing-fix/NOTE.md` with the goal 3 row fix and the `secured sign-in (later unnamed stage, not Stage 2)` tail the prior checker flagged. |

The second draft lives in a **new path** (`goal2-framing-fix-2/NOTE.md`) on `firesale/goal2-framing-fix-2-2026-12-10`; it does not rewrite commits `e3826d12` or `2bfcf62b`.

---

## Body diff: second draft vs first draft

Aside from the preamble (line 1), **two body changes**:

| Location | Change |
|----------|--------|
| Line 38, table row **Not in goal 2** | Trailing clause `secured sign-in (later unnamed stage, not Stage 2)` → `secured sign-in (later work, not Stage 2)`. |
| Line 97, **References read** | Added row linking `firesale/goal2-framing-fix-check-2026-12-10` @ `8f840703`. |

All other lines (settled block, spike tables, parked questions, line 68 deferral list, base ref) match the first draft at `2bfcf62b` byte-for-byte.

---

## Body diff: second draft vs original (`e3826d12`)

Aside from the second-draft preamble (line 1), **one substantive body change** from the original — same as the first draft, with the secured-sign-in tail correction:

| Location | Change |
|----------|--------|
| Line 38, **Not in goal 2** | Replaced `Goal 3 secured sign-in` with expanded goal 3 sign-in wording, plus `secured sign-in (later work, not Stage 2)` at the end of the row. |

---

## Goal 3 wording fix (still present)

**Confirmed.** The **Not in goal 2** row no longer mislabels goal 3 as secured sign-in:

```38:38:docs/journal/firesale-2026-12-10/goal2-framing-fix-2/NOTE.md
| **Not in goal 2** | Goal 3 sign-in and claim-holder presence (Workshop Manager knows who is working; unsecured — not passwords or lock the door); goal 4 live disk contract; page-board attention/stale/cards; `wf board <page>` columns; writes, gate, writer list; secured sign-in (later work, not Stage 2) |
```

This matches settled goal 3 (unsecured sign-in for presence, not passwords or lock the door).

---

## Secured sign-in deferred without reusing “later unnamed stage”

**Confirmed.** In the second draft, **later unnamed stage** appears only for **lock the door**:

```14:14:docs/journal/firesale-2026-12-10/goal2-framing-fix-2/NOTE.md
- Four Stage 2 goals: start Workshop Manager; **show the board**; add sign-in; start connecting wf. **Lock the door** is a **later unnamed stage**, not Stage 2.
```

Secured sign-in on line 38 is deferred as **later work, not Stage 2** — it does not use the lock-the-door stage nickname. That addresses the prior checker’s required fix on the first draft (`goal2-framing-fix-check/CHECK.md`).

Line 68 still lists lock the door and secured sign-in as separate deferred items (consistent with settled separation):

```68:68:docs/journal/firesale-2026-12-10/goal2-framing-fix-2/NOTE.md
- **Lock the door**, compute gate, secured sign-in, presence, WM write paths.
```

---

## Wrong lines (second draft @ `6c51df0`)

None for the checks above. No quote block required.

The first draft’s erroneous line (for the record only; file untouched on its branch @ `2bfcf62b`):

```38:38:docs/journal/firesale-2026-12-10/goal2-framing-fix/NOTE.md
| **Not in goal 2** | Goal 3 sign-in and claim-holder presence (Workshop Manager knows who is working; unsecured — not passwords or lock the door); goal 4 live disk contract; page-board attention/stale/cards; `wf board <page>` columns; writes, gate, writer list; secured sign-in (later unnamed stage, not Stage 2) |
```

---

## Parked questions (checker — no Director ping)

| Id | Question | Default |
|----|----------|---------|
| G2FC2-Q1 | Should `writes, gate, writer list` on line 38 explicitly tie to lock the door? | **Optional** — same as first checker; line 68 already groups lock the door with gate and writes. |
| G2FC2-Q2 | Retire or keep `goal2-framing-fix/NOTE.md` on `firesale/goal2-framing-fix-2026-12-10` now that fix-2 exists? | **Park for firesale housekeeping** — checker does not require deleting the first draft branch. |

---

## Overall verdict

**Pass.** The second draft **keeps** the goal 3 **Not in goal 2** fix and **corrects** secured sign-in deferral to **later work, not Stage 2** without calling it the later unnamed stage. Original and first-draft branch tips are unchanged.

---

Branch: `firesale/goal2-framing-fix-2-check-2026-12-10` (this commit).  
Subject reviewed: `firesale/goal2-framing-fix-2-2026-12-10` @ `6c51df0ef792d34199a43d232722bc682dfd4ecb`.  
**Verdict:** Accept second draft for goal 2 framing copy fixes.

Model: Cursor (checker)