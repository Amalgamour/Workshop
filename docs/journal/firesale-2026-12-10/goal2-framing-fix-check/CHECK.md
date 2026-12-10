# Goal 2 framing fix — checker report (10 Dec 2026)

Checker only. Read-only review of the designer draft `docs/journal/firesale-2026-12-10/goal2-framing-fix/NOTE.md` (@ `2bfcf62b`). No edits to the draft, the original NOTE, spikes, cores, wf source, or v17 files.

**Checked against**

| Source | Branch @ tip read |
|--------|-------------------|
| Original goal 2 framing NOTE | `firesale/goal2-framing-2026-12-10` @ `e3826d12` |
| Prior checker report | `firesale/goal2-framing-check-2026-12-10` (`goal2-framing-check/CHECK.md`) |
| Subject (fix draft) | `firesale/goal2-framing-fix-2026-12-10` @ `2bfcf62b` |

**Settled rulings (not reopened):** Goal 3 is add sign-in so the Workshop Manager knows who is working (not secured login). Lock the door is a later unnamed stage (which stage was not named). Secured sign-in is later work and was not assigned to the lock-the-door stage. Four Stage 2 goals stay as approved. Matthew is never a gear.

---

## Original branch unchanged

`firesale/goal2-framing-2026-12-10` remains at `e3826d12`. `docs/journal/firesale-2026-12-10/goal2-framing/NOTE.md` on that tip is byte-identical to the version the first checker read. The fix lives only on `goal2-framing-fix/NOTE.md`, with a draft header stating the original file was not edited.

---

## Wording diff (fix draft vs original NOTE)

Aside from the draft header (lines 1–2), **one body change**:

| Location | Change |
|----------|--------|
| Line 38, table row **Not in goal 2** | Replaced `Goal 3 secured sign-in` with expanded goal 3 sign-in wording and a trailing `secured sign-in (later unnamed stage, not Stage 2)` clause. |

All other lines (settled block, spikes, parked questions, references, line 66 deferral list) match the original NOTE at `e3826d12`.

---

## Prima catch from `goal2-framing-check` — goal 3 mislabel

**Fixed.** The first checker required correcting line 36’s `Goal 3 secured sign-in` (`goal2-framing-check/CHECK.md`, Prima catch). The fix draft now names goal 3 as unsecured sign-in and claim-holder presence:

```38:38:docs/journal/firesale-2026-12-10/goal2-framing-fix/NOTE.md
| **Not in goal 2** | Goal 3 sign-in and claim-holder presence (Workshop Manager knows who is working; unsecured — not passwords or lock the door); goal 4 live disk contract; page-board attention/stale/cards; `wf board <page>` columns; writes, gate, writer list; secured sign-in (later unnamed stage, not Stage 2) |
```

The opening clause aligns with settled goal 3 and with the prior checker’s suggested direction. Goal 3 is no longer mislabeled as secured sign-in.

---

## Prima catch on the fix — secured sign-in and “later unnamed stage”

**Confirmed: the new trailing phrase wrongly conflates secured sign-in with the lock-the-door stage label.**

In this note, **later unnamed stage** is defined only for **lock the door**:

```14:14:docs/journal/firesale-2026-12-10/goal2-framing-fix/NOTE.md
- Four Stage 2 goals: start Workshop Manager; **show the board**; add sign-in; start connecting wf. **Lock the door** is a **later unnamed stage**, not Stage 2.
```

Settled for this firesale: secured sign-in is **later work** and was **not** assigned to the lock-the-door stage. Line 38’s parenthetical `secured sign-in (later unnamed stage, not Stage 2)` reuses the same stage nickname reserved for lock the door, so a reader can treat secured auth as part of that deferral bucket.

The same file still lists lock the door and secured sign-in as **separate** deferred items (consistent with settled separation):

```68:68:docs/journal/firesale-2026-12-10/goal2-framing-fix/NOTE.md
- **Lock the door**, compute gate, secured sign-in, presence, WM write paths.
```

**Suggested fix for designer (not applied here):** Drop `(later unnamed stage, …)` from the secured-sign-in tail, or say secured sign-in is deferred **later** / **not Stage 2** without reusing the lock-the-door stage name. Keep lock the door only on line 14 (and in the goal 3 clause’s “not … lock the door” exclusion).

---

## Alignment with prior checker (substance unchanged)

The fix draft does not alter spike alignment, MAP vocabulary, G2-Q1–Q6 defaults, or Matthew-not-a-gear wording from the first checker’s **Alignment** table. The only substantive edit is the **Not in goal 2** row; prior passes on book-line columns, rehearsal vs seated, and read-only board still apply to this copy.

---

## Parked questions (checker — no Director ping)

| Id | Question | Default |
|----|----------|---------|
| G2FC-Q1 | Should line 38 drop or rephrase the secured-sign-in parenthetical before Matthew reads the fix draft? | **Yes** — remove conflation with lock-the-door “later unnamed stage” per settled rulings. |
| G2FC-Q2 | Should `writes, gate, writer list` explicitly tie to lock the door in this row? | **Optional** — original NOTE left them unlabeled; line 66 already groups lock the door with gate and writes. |

---

## Overall verdict

**Pass with one required copy fix (remaining):** The fix draft **corrects** the first checker’s goal 3 mislabel on the **Not in goal 2** row. **`secured sign-in (later unnamed stage, not Stage 2)` on line 38 should be rephrased** so secured sign-in is not placed under the same “later unnamed stage” name as lock the door.

---

Branch: `firesale/goal2-framing-fix-check-2026-12-10` (this commit).  
Subject reviewed: `firesale/goal2-framing-fix-2026-12-10` @ `2bfcf62b`.  
**Verdict:** Accept the goal 3 wording fix; **reject** tying secured sign-in to **later unnamed stage** until line 38 is corrected.

Model: Cursor (checker)