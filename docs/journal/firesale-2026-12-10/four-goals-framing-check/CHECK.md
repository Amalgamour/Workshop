# Four goals framing — checker report (10 Dec 2026)

**Reviewed:** `docs/journal/firesale-2026-12-10/four-goals-framing/NOTE.md`  
**Subject branch:** `firesale/four-goals-framing-2026-12-10` @ `dab9fb1691bea9dcadd5ce0214b4b8e78ebfb5ad`  
**Checker branch:** `firesale/four-goals-framing-check-2026-12-10`  
**Compared trial notes:** `firesale/goal1-framing-2026-12-10`, `firesale/goal2-framing-fix-2-2026-12-10`, `firesale/signin-framing-2026-12-10`, `firesale/goal4-framing-2026-12-10`  
**Scope:** Report only. NOTE.md and implementation artifacts not edited by this pass.

---

## Verdict

**Fail** on one settled contradiction (goal 3 **Not seated** row). Everything else checked against Matthew’s settled four-goal framing and the trial branches reads **pass**.

Fix line 55 on the designer branch before treating the combined note as checker-clean.

---

## Settled items

| Settled rule | In NOTE? |
|--------------|----------|
| Four Stage 2 goals (t832u wording) | Pass — lines 9–12 |
| Goal 3 is not secured login | Pass — lines 11, 49–53 |
| Lock the door = later unnamed stage | Pass — lines 16, 35 (listed as later / not seated) |
| Secured sign-in is later; **not** assigned to lock-the-door stage | **Fail** — line 55 ties sign-in core’s full path **with** lock the door |
| Local browser can satisfy “see work”; terminal `wf board` does not finish goal 1 | Pass — lines 18, 33–34 |
| Claims table = every **live** pass that still has a **claim** (incl. return, review) | Pass — lines 21, 54, 64, 88 |
| Matthew never a gear | Pass — lines 18, 22 |
| Do not park goal 4 on lock-the-door | Pass — line 95 (matches `signin-framing` / `goal4-framing`) |
| Goal 2 book table only; secondary claims table is goal 3/4 | Pass — lines 43, 88 (matches `goal2-framing-fix-2`) |

---

## Prima catch — sign-in vs lock the door

**Confirm.** The goal 3 **Not seated** tail wrongly ties the sign-in core’s full path to lock the door.

Matthew’s settlement: secured sign-in is later work and was **not** assigned to the lock-the-door stage. The sign-in trial note states goal 3 is **not** “wait for lock the door” and lists writer list / gate as later without making Stage 2 sign-in ride on that stage (`signin-framing/NOTE.md` framing conclusion). Goal 4 likewise says sign-in → wf identity is **not** blocked on lock-the-door.

The combined note repeats the good guardrails (line 16, line 95) but line 55 undercuts them.

**Quoted defect:**

| Line | Text |
|------|------|
| 55 | `\| **Not seated** \| Secured auth, writer list, gate, lock the door, punch clock store, wf “presence” log lines, WM append to logs. Sign-in core’s full path is **later** with lock the door. \|` |

**Expected shape (substance, not copy):** Stage 2 keeps unsecured sign-in + wf-backed claim display; secured auth, writer list, gate, and lock-the-door are **later** work without stating that the **sign-in core’s full path** arrives **with** lock the door. Writer list and gate may align with a later unnamed stage in core HTML, but that must not read as assigning secured sign-in or the whole sign-in core to lock-the-door.

No other lines were found that explicitly pair “sign-in core” with “lock the door.” Line 35 and the comma list on line 55 group lock the door with other deferred items; only line 55’s closing sentence is a settled violation.

---

## Trial-branch alignment (summary)

| Area | Combined NOTE vs trials |
|------|-------------------------|
| Goal 1 | Matches `goal1-framing`: browser bar, read-only, spike rehearsal, title vs full board split (parked G1). |
| Goal 2 | Matches `goal2-framing-fix-2`: D152 columns, pass display cycle, claim vs lock, book-only for goal 2. |
| Goal 3 | Matches viewer / actor / floor split and honesty bar from `signin-framing`; claims scope corrected to live+claim (not spike “open” only). **Except** line 55 vs `signin-framing` conclusion. |
| Goal 4 | Matches `goal4-framing`: fold read contract, refresh, fixture parity, claims table scope, not blocked on lock-the-door. |
| Fit diagram | Consistent with per-goal trials (shell → book → sign-in/claims → live fold). |

---

## Parked questions (checker → coordinator / designer)

| Id | Question | Note |
|----|----------|------|
| C-Q1 | After line 55 fix, should the **Not seated** list split **secured auth** from **lock the door** into separate clauses so comma-grouping does not imply one stage owns both? | Default: yes — mirror `signin-framing` “later work” wording without stage coupling. |
| C-Q2 | Should the combined note carry `signin-framing` **Q1 default B** (lockout additive) explicitly in the G3 parked row? | Optional; current line 53 (“lockout additive later”) is enough for firesale framing. |
| C-Q3 | `goal1-framing` **G1-Q4** (`file://` vs host) is folded only into goal 1 rehearsals; keep as designer choice unless walk doc needs it in the combined table. | Park only if walk acceptance argues. |

Do not route these to the Director in this check pass.

---

## References

| Item | Ref |
|------|-----|
| Subject NOTE | `firesale/four-goals-framing-2026-12-10` @ `dab9fb1691bea9dcadd5ce0214b4b8e78ebfb5ad` |
| Goal 1 trial | `firesale/goal1-framing-2026-12-10` |
| Goal 2 trial | `firesale/goal2-framing-fix-2-2026-12-10` |
| Goal 3 trial | `firesale/signin-framing-2026-12-10` |
| Goal 4 trial | `firesale/goal4-framing-2026-12-10` |

Model: Cursor (checker)