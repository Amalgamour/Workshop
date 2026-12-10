# Stage 2 acceptance walk — checker report (overnight)

Date: 10 Dec 2026 (06:00 UTC).  
Checker: Cursor (checker).  
Walk read (not edited): `firesale/stage2-walk-2026-12-10` @ `6dd9e8b2` — `docs/journal/firesale-2026-12-10/stage2-walk/WALK.md`.  
Also read (not edited): `firesale/wm-board-spike-2026-12-10` (`wm-board-spike/REPORT.md`), `firesale/wm-board-review-2026-12-10` (`wm-board-review/REVIEW.md`), `firesale/stage2-work-orders-check-2026-12-10` (`stage2-work-orders-check/CHECK.md`).  
This report does not edit the walk, spike, plan cores, or work orders. It is not a pack.

## Verdict in one breath

The walk is **honest framing**: it states Stage 2 is not built, separates spike rehearsal from seated `apps/wm/` passes, defers lock the door to an unnamed later stage, and maps all four 9 Dec goals with explicit partial vs seated bars. Pass-cycle wording for **packed → ready → open → return** matches Matthew’s rulings and the spike review. Sign-in is correctly scoped as local display name plus log-derived claims. Matthew is cast as browser audience and four-line recorder, not wf gear. Minor gaps: the step-word table omits **draft** from the Director-facing pass cycle; Stage 1 go/hold/redo is not named as a separate touchpoint; goal-section titles still echo “WM knows who is working” before the body corrects that. Nothing in the walk asserts the band is promoted or lock the door is in queue.

---

## What matches

| Criterion | Walk behavior |
|-----------|----------------|
| **Four goals (9 Dec)** | Steps A–D and the goal table cover (1) local view without terminal lookup for Matthew, (2) book board with holder / step / next, (3) sign-in as not secured plus open claims from log, (4) wf-backed board fields with named commit parity on goal 4’s line. Spike shown as **partial** rehearsal throughout; seated bar tied to 1402–1405 and WO-S2-02–05. |
| **Lock the door deferred** | Lines 7–8, 40–41, 149–151: lock display from log ≠ lock the door; no gate, writer list, or compute refuse. No later stage named or assigned. |
| **Matthew not gear** | Team prepares view and `wf board` comparison (lines 18–22, 90–94). Matthew opens browser, reads tables, records pass/fail — aligned with WO-S2-05 audience and work-orders check (“acceptance, not gear”). No `wf` steps assigned to Matthew. |
| **Pass cycle (Matthew)** | Table lines 34–37: **packed** before issue; **ready** after issue until claim (“ready for building”); **open** after claim; **return** after completion awaiting check. Consistent with spike `displayTail` and wm-board-review. |
| **Sign-in** | Step C and Goal 3: banner not secured, local name, separate open-passes table from log; fail if merged or mislabeled secured. Matches spike REPORT and REVIEW. |
| **Framing first / no hardening** | Status header, “target” until sets 2–5 close, SAME-DAY §5 deferral, out-of-scope list (secured auth, punch clock, band-open sets 7–8). |
| **Spike cross-check** | References and “what spike shows” columns agree with REPORT (16/16 check), REVIEW (partial goals 1/3/4, yes goal 2 book lines), and work-orders check (fixture vs live `WF_ROOT` distinction). |
| **Parked questions format** | WALK Q1–Q4 use Question / Why / Options / Suggested default. |

---

## What overclaims (or could read as) “Stage 2 is built”

| Finding | Severity |
|---------|----------|
| **Header is clear** | Line 6: “**Stage 2 is not built.**” — primary guardrail is strong. |
| **Goal table “Yes for book lines”** (line 116) | Scoped to spike + checker rerun; surrounded by “Partial for product scope.” Low risk if read in context; could be skimmed as goal 2 done. |
| **“Stage 2 done for framing”** (line 100) | Points at master 1401 done-when and seated passes, not tonight’s tree. Wording is careful but “done” may blur with “built” in a quick read. |
| **Tonight’s rehearsal** (lines 12, 52) | Invites spike-only rehearsal without repeating in Step A that goal 1 **pass** still requires seated 1402 — though Goal 1 table (line 107–108) says pass only when seated bar met. |
| **No claim** the dev band is open, `apps/wm/` exists, or lock the door shipped. | — |

**Net:** The walk does **not** materially overclaim product delivery. Residual risk is skim-reading Goal 2’s “Yes” or conflating spike rehearsal with walk pass lines.

---

## What asks Matthew to do work

| Ask | Gear? |
|-----|--------|
| Open Workshop Manager or spike HTML in browser (Steps A–D). | **No** — acceptance walk, same as WO-S2-05. |
| Read board and sign-in; judge pass/fail per goal. | **No** — Director verification of framing, not operator. |
| Write or dictate four return lines on 1406 (lines 136–144), including field + wf commit on goal 4. | **No** — ruling/return text, not commands. |
| Answer parked Q1–Q4 when ready. | **No** — new rulings only. |
| Run terminal, `wf`, re-export fixture, or rerun `check-board.mjs`. | **Not asked** — explicitly deferred to team (lines 20–22, 94). |

**Not documented in the walk:** Stage 1 go/hold/redo as Matthew’s touchpoint alongside new rulings; user brief says that verification is his own later step, separate from this walk. Absence does not assign him Stage 1 commands, but the walk could state the separation for clarity.

---

## Walk vs upstream checks (consistency)

- **Work-orders check:** Walk implements WO-S2-05 intent (four lines, browser, no wf for Matthew). Fixture-vs-live split matches NQ2 default (live for seated proof).
- **Spike review:** Walk’s partial/yes labels per goal align with REVIEW verdicts. Walk Q1 default (c) reconciles spike rehearsal with seated walk — consistent with review Q4 default (b) in spirit.
- **Duplicate parked topics:** Refresh (walk Q3, work-orders NQ4), sign-in scope (walk Q4, review Q3), spike vs seated (walk Q1) — framed for Director, not conflicting defaults (walk favors seated pass after spike rehearse).

---

## Detail notes

### Pass-cycle vocabulary

Matthew’s full cycle includes **draft**. The walk’s Step column table lists packed, ready, open, return, review, closed, none — not **draft**. Spike `board-core.mjs` still displays `draft` as a tail when present. Fixture rows today are mostly post-draft; omission is a **walk doc gap**, not a spike bug.

### Goal 3 headline

Table title (line 118) quotes design card wording (“WM knows who is working”). Body (lines 122–124) correctly limits to local name + log claims and says WM does not know the viewer in wf terms. Headline could mislead; body fixes it.

### Step D and Matthew

Matthew may pass goal 4 “by sight” against team notes (line 92). Acceptable if team records `wf board` at pinned commit; walk does not require Matthew to verify commit hashes himself.

### References

Walk cites walk branch starting ref `f1a70ad9` on wm-board-spike (line 230). This check’s walk ref is `6dd9e8b2` on `firesale/stage2-walk-2026-12-10`.

---

## Parked Director questions (new from this check)

Walk Q1–Q4 are well formed; not repeated here. Stage 1 labs at 0700–0799 stay settled (work-orders check). New items only:

### NQ1. Should Matthew record four pass/fail lines on spike rehearsal, on seated WM only, or both?

**Why it matters.** Walk default Q1 is (c) rehearse spike then repeat on `apps/wm/`. Matthew’s time and what “fail” means for firesale week depend on whether spike lines count as official return text on 1406.

**Options.** (a) Spike lines are informal only; 1406 lines come from seated walk. (b) Spike lines may be written on 1406 with a clear “rehearsal” mark until seated repeat. (c) Spike-only for firesale week; seated walk waits for go-day (walk Q1 option b).

**Suggested default.** (a) — keeps 1406 tied to WO-S2-05 seated bar; spike is tonight’s picture only.

---

### NQ2. Should the walk’s step-word table list **draft** explicitly?

**Why it matters.** Director pass cycle includes draft before packed. Rows on future practice pages may show **draft** on the seated board; Matthew should not be surprised during Step B.

**Options.** (a) Add **draft** to the walk table with one-line meaning (no pass yet / Prime drafts). (b) Leave table as-is; draft rows are rare on Stage 2 practice tree. (c) Point to wf board card docs instead of expanding the walk table.

**Suggested default.** (a) — one row, no new pass scope.

---

### NQ3. Must the walk name Stage 1 go/hold/redo as separate from this Stage 2 browser walk?

**Why it matters.** Matthew’s touchpoints are rulings plus Stage 1 verification, not commands. This walk is Stage 2 framing only; conflating the two walks could imply Stage 1 is checked here.

**Options.** (a) One sentence in “Before you open” or out-of-scope: Stage 1 verification is a separate later walk. (b) Rely on plan master pages; no change to WALK.md. (c) Single “Director touchpoints” bullet list in the plan only.

**Suggested default.** (a) — clarity for overnight readers without opening another doc.

---

Model: Cursor (checker)