# Decision review — 2026-12-12

For Matthew and Prima.
Review only.
Do not apply these choices by editing design files in this job.

Source: 58 mine conflict notes under `docs/survey/conflicts/`.
Rulings checked: `docs/design/DECISIONS-INDEX.md`, Dec 11 pack-why / template grammar, Dec 12 survey rulings, t881u wf→workstation, v17 overview (read only).

Rule used here: a newer design never overrides a decision already made.

---

## Counts

| Kind | Count |
| --- | ---: |
| Conflict notes (total) | 58 |
| Settled by an existing ruling (all 58 folded) | 58 |
| Open leftover conflict questions | 0 |
| Named decisions on this sheet (A1–A8) | 8 |
| Of those: settled (t885u) | 7 |
| Of those: open | 1 (A4) |

t885u (Dec 12, 2026, 12:05 PM CST) settled A1–A3 and A5–A8.
A4 stays open for discussion. Index rows: D162–D168.

---

## A. Top decisions (ws next)

Director rulings: **t885u**, Dec 12, 2026, 12:05 PM CST.
Index: **D162–D168** (A4 has no D-number yet).

### A1. OP-TG-1 — When / how to cite an axiom — SETTLED (D162)

Matthew (t885u):
> "We only point to the axioms when they would effect the outcome. We want to think about the axioms when making choices. Its to help narrow the intelligence to solve a problem."

Ruling:
- Cite by **axiom number** (D17 / `docs/spec/Axioms.md:5`), never by `file:line`.
- An axiom cite is **optional**.
- Cite only when the axiom **changes the outcome**.
- Axioms are a thinking aid to narrow the problem, not a required stamp on every why.

Status: **SETTLED** → **D162**.

---

### A2. OP-TG-7 — Skip requests on success — SETTLED (D163)

Matthew (t885u):
> "a work item that is successfully ... completed ... no request is needed. ... a request exists when it either can't complete the task, or it needs additional permissions with authority."

Ruling:
- Skip the requests line on success.
- A request exists only when the worker cannot complete the task, or needs more permission or authority.

Status: **SETTLED** → **D163**.

---

### A3. OP-TG-3 — Meaning of “gap” — SETTLED (D164)

Matthew (t885u):
> "missing is a valid state if outside of frame of the task. So we keep known gap as a space that we want to leave alone for now. Perhaps with a note on which stage it should be completed in."

Ruling:
- `gap` means a **known gap**.
- It is something missing that is **outside the task's frame** and is left alone on purpose.
- Optional note: which stage should complete it.

**ASSUME-TG-GAP-1 (opinion needed):** the old “your why missed Y” critique is **not** a `gap`.
Prima assumes it becomes a **request** (`need` / `blocked`) or a plain **note**.
Flag for Matthew.

Status: **SETTLED** → **D164** (assumption flagged).

---

### A4. OP-TG-4 — Field lines to face 01 / 04 — OPEN

Matthew (t885u):
> "No that is wrong, a pack comes from the template the ws runs. If a model needs to know the face 01 it should request it. We don't turn the 05 face into another faced page."

Direction (record only; not built):
- A pack comes from the template the workstation runs.
- If a model needs face 01, it **requests** it.
- Do **not** turn the 05 face into another faced page.
- Do **not** build a field-line-to-face map.

Status: **OPEN** (needs discussion). No D-number yet.

---

### A5. Reason vs issue — SETTLED (D165)

Matthew (t885u): confirmed.

Ruling:
- A **reason** is a plain explanation and needs no axiom.
- An **issue** is a problem found even on a successful job.

Status: **SETTLED** → **D165**.

---

### A6. ASSUME-WS-1 — Workstation branch start — SETTLED (D166)

Matthew (t885u):
> "New branch /workstation"

Ruling:
- `workstation` is the new branch that carries the new version.
- Keep the existing `workstation` branch (cut from wf tip `c5be1ad7`).

**ASSUME-WS-1:** Prima’s reading is right that keeping the cut from `c5be1ad7` matches “new branch /workstation”.
Opinion needed only if Matthew meant a different tip.

Status: **SETTLED** → **D166** (assumption marked).

---

### A7. Guided CLI walk — SETTLED (D167)

Matthew (t885u):
> "We are building workstation as the new version from wf that we are turning into a guided CLI for the models to use to follow and complete work."

Ruling:
- Workstation is the new version built from wf.
- It is a guided CLI that models use to follow and complete work.
- The next build uses the **grammar walk** (Dec 11 pack-why rules).
- No “why are you taking this job” prompt.

Status: **SETTLED** → **D167**.

---

### A8. Product name now — SETTLED (D168)

Matthew (t885u):
> "Now."

Ruling:
- The product binary and its user-facing text say **workstation** now.

Status: **SETTLED** → **D168**.

---

## B. Settled from the 58 conflict notes

These mine conflicts are **SETTLED**.
Do not reopen them to favor a newer tip.

### B1. Layered Intelligence core version — SETTLED

Conflict paths:
- `docs/design/cores/layered-intelligence/README.md`
- `docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html`

Kept: v1.2 from `e0aa093f` (Director D156 mine order).
Rejected tip: combined v1.1 @ `7e165e6d`.

Cite:
- Director job order Dec 12: use v1.2 from `e0aa093f`, not v1.1.
- Recorded on recovery mine commits and `docs/survey/RETURN.md:9`.

### B2. Workstation core version on recovery — SETTLED

Conflict paths:
- `docs/design/cores/workstation/README.md`
- `docs/design/cores/workstation/Workstation Core Design.html`

Kept: v3.0 from `3587315a`.
Rejected tip: labs-check v2.2 wording @ `395f78d3`.

Cite:
- Director D156 mine order: workstation core v3.0 at `3587315a`.
- `docs/survey/RETURN.md:10`.

### B3. Stage 2 lock-the-door / sign-in wording — SETTLED

Conflict paths:
- `docs/design/cores/stage2/Lock the Door Core Design.html`
- `docs/design/cores/stage2/Sign-in and Writer Core Design.html`
- `docs/design/cores/stage2/STAGE2-CORE-LIST.md`

Kept: stage2-cores tip (`06a75717`).
Rejected: wm-research tip wording that still tied sign-in to “after the door locks.”

Cite:
- Matthew t832u: Stage 2 goals = board, sign-in, connect wf; lock the door moves later.
- `docs/design/cores/stage2/Stage 2 Overview Core Design.html:218`
- `docs/design/cores/stage2/Stage 2 Overview Core Design.html:316-317` (S2-D11, S2-D12)
- `docs/design/cores/stage2/STAGE2-CORE-LIST.md:8-10`
- `docs/design/cores/stage2/STAGE2-CORE-LIST.md:29`

### B4. CURSOR-WF-REWRITE pack/design copies (many files) — SETTLED as archive only

Conflict paths (20 notes):
- `docs/plan/cursor-wf-rewrite-0445-0449/**` (CHANGE-PLAN, DESIGN, PAGE-0445/0447/0448/0449, REPORT, packs 0445/0447/0448 drafts)

Kept: first mined recovery copies (from s1-set03 tip).
Other tip: `gbtest/wf-design-test-2026-12-08`.

Cite:
- OP-SV-5: leave HOLD PRs #8, #9, #11–#65 alone.
  `docs/survey/RETURN.md:3`
  `docs/survey/RETURN.md:36`
- These files are recovery archive copies only.
  They do not reseat the HOLD rewrite work.

### B5. v17 overview bytes — SETTLED (do not edit)

Conflict paths:
- `docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`
- `docs/review/gemini-pack-2026-12-01/02-design/rulings/QUESTIONS-FOR-DIRECTOR.md`

Kept: recovery base copy.
Rejected: firesale doc-audit edits.

Cite:
- Job rule: read v17 only; never edit it.
- v17 itself: not seated; wf tip remains authority until clerk takeover.
  `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md:5`

### B6. Index / roadmap / open-question trees on recovery — SETTLED keep earlier

Conflict paths:
- `docs/design/DECISIONS-INDEX.md`
- `docs/design/DESIGN.md`
- `docs/design/OPEN.md`
- `docs/design/QUESTIONS-FOR-DIRECTOR.md`
- `docs/design/ROADMAP-2026-11-18.md`
- `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md`
- `docs/plan/DOC-ALIGNMENT-2026-11-30.md`
- `docs/checks/SIGNIN-PHASE1-RULINGS.md`
- `docs/checks/GB-SUBPRIME-TEST-01-2026-12-08.md`
- `docs/checks/CURSOR-WF-REWRITE-TEST-01-2026-12-08.md`

Kept: prima/build / first recovery landing.
Later tips differ in wording only.

Cite:
- Newer design must not override seated D-numbers in `docs/design/DECISIONS-INDEX.md`.
- Status words: ruling / spec beat open proposals.
  `docs/design/DECISIONS-INDEX.md:6-9`

### B7. Firesale wording on night index / stage3 overview — SETTLED

Conflict paths:
- `docs/design/cores/NIGHT-INDEX-2026-12-09.md`
- `docs/design/cores/stage3/Stage 3 Overview Core Design.html`

Kept: cores tip on recovery.
Other: firesale research-wording (HOLD PR).

Cite: OP-SV-5 HOLD leave-alone (`docs/survey/RETURN.md:36`).

### B8. Collab Claude return — SETTLED

Conflict path:
- `docs/design/workstation-collab/WORKSTATION-RETURN-CLAUDE.md`

Kept: folded wstat tip copy.
Other: bare collab branch tip.

Cite: D156 mine order folded collab into workstation core tip (`docs/survey/RETURN.md:10`).

### B9. Checker next-pack drafts and old plan/check twins — SETTLED as archive

Conflict paths:
- `docs/checks/90.50.10.0404.05.06-NEXT-PACK-DRAFT.md`
- `docs/checks/90.50.10.0408.05.05-NEXT-PACK-DRAFT.md`
- `docs/plan/CORE-RUN.md`
- `docs/plan/repack-2026-11-29/P5-RETURN.md`
- `docs/plan/repack-2026-11-29/PIN-MOVE-CHECKLIST.md`
- `docs/plan/repack-2026-11-29/0426-05.02-DRAFT.txt`
- `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md`
- `docs/plan/workorders/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md`
- `docs/plan/WORKER-ROSTER.md`
- `docs/plan/SUB-LEADS.md`
- `docs/plan/CODEX-SUBLEAD-FRAME-0701-LAB-0408.md`
- `docs/plan/queues/CODEX-QUEUE.md`
- `docs/plan/cursor-wf-build/REVIEW.md`
- `docs/plan/WORKSHOP-MODEL-PONG-BRIEF.md`
- `docs/plan/hemi-wars-design-2026-11-30.md`
- `docs/research/00-REGISTRY-FIELDS-2026-11-29.md`
- `docs/design/workstation-collab` already covered above

Why settled:
These are duplicate archive tips from closed or HOLD lines.
Recovery kept the first landed copy.
No Director ruling asks us to reseat them now.
They do not block the next ws grammar build.

Pass close-out (not in the 58 files, listed for clarity):
- 0418 / 0427 withdrawn-abandoned — SETTLED OP-SV-3.
  `docs/survey/pass-records/90.50.10.0418.05.01-WITHDRAWN-ABANDONED.md:5`
  `docs/survey/pass-records/90.50.10.0427.05.01-WITHDRAWN-ABANDONED.md:5`

---

## C. Appendix — all 58 conflict notes

| # | Path | Status | Folded into |
| ---: | --- | --- | --- |
| 1 | `docs/checks/90.50.10.0404.05.06-NEXT-PACK-DRAFT.md` | SETTLED | B9 |
| 2 | `docs/checks/90.50.10.0408.05.05-NEXT-PACK-DRAFT.md` | SETTLED | B9 |
| 3 | `docs/checks/CURSOR-WF-REWRITE-TEST-01-2026-12-08.md` | SETTLED | B6 / B4 |
| 4 | `docs/checks/GB-SUBPRIME-TEST-01-2026-12-08.md` | SETTLED | B6 |
| 5 | `docs/checks/SIGNIN-PHASE1-RULINGS.md` | SETTLED | B6 / B9 |
| 6 | `docs/design/DECISIONS-INDEX.md` | SETTLED | B6 |
| 7 | `docs/design/DESIGN.md` | SETTLED | B6 |
| 8 | `docs/design/OPEN.md` | SETTLED | B6 |
| 9 | `docs/design/QUESTIONS-FOR-DIRECTOR.md` | SETTLED | B6 |
| 10 | `docs/design/ROADMAP-2026-11-18.md` | SETTLED | B6 |
| 11 | `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md` | SETTLED | B6 |
| 12 | `docs/design/cores/NIGHT-INDEX-2026-12-09.md` | SETTLED | B7 |
| 13 | `docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html` | SETTLED | B1 |
| 14 | `docs/design/cores/layered-intelligence/README.md` | SETTLED | B1 |
| 15 | `docs/design/cores/stage2/Lock the Door Core Design.html` | SETTLED | B3 |
| 16 | `docs/design/cores/stage2/STAGE2-CORE-LIST.md` | SETTLED | B3 |
| 17 | `docs/design/cores/stage2/Sign-in and Writer Core Design.html` | SETTLED | B3 |
| 18 | `docs/design/cores/stage3/Stage 3 Overview Core Design.html` | SETTLED | B7 |
| 19 | `docs/design/cores/workstation/README.md` | SETTLED | B2 |
| 20 | `docs/design/cores/workstation/Workstation Core Design.html` | SETTLED | B2 |
| 21 | `docs/design/workstation-collab/WORKSTATION-RETURN-CLAUDE.md` | SETTLED | B8 |
| 22 | `docs/plan/CODEX-SUBLEAD-FRAME-0701-LAB-0408.md` | SETTLED | B9 |
| 23 | `docs/plan/CORE-RUN.md` | SETTLED | B9 |
| 24 | `docs/plan/DOC-ALIGNMENT-2026-11-30.md` | SETTLED | B6 |
| 25 | `docs/plan/SUB-LEADS.md` | SETTLED | B9 |
| 26 | `docs/plan/WORKER-ROSTER.md` | SETTLED | B9 |
| 27 | `docs/plan/WORKSHOP-MODEL-PONG-BRIEF.md` | SETTLED | B9 |
| 28 | `docs/plan/cursor-wf-build/REVIEW.md` | SETTLED | B9 |
| 29–48 | `docs/plan/cursor-wf-rewrite-0445-0449/**` (20 paths) | SETTLED | B4 |
| 49 | `docs/plan/hemi-wars-design-2026-11-30.md` | SETTLED | B9 |
| 50 | `docs/plan/queues/CODEX-QUEUE.md` | SETTLED | B9 |
| 51 | `docs/plan/repack-2026-11-29/0426-05.02-DRAFT.txt` | SETTLED | B9 |
| 52 | `docs/plan/repack-2026-11-29/P5-RETURN.md` | SETTLED | B9 |
| 53 | `docs/plan/repack-2026-11-29/PIN-MOVE-CHECKLIST.md` | SETTLED | B9 |
| 54 | `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` | SETTLED | B9 |
| 55 | `docs/plan/workorders/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md` | SETTLED | B9 |
| 56 | `docs/research/00-REGISTRY-FIELDS-2026-11-29.md` | SETTLED | B9 |
| 57 | `docs/review/.../WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` | SETTLED | B5 |
| 58 | `docs/review/.../rulings/QUESTIONS-FOR-DIRECTOR.md` | SETTLED | B5 |

Named sheet items A1–A8 are **not** raw conflict-note leftovers.
t885u settled A1–A3 and A5–A8 (D162–D168).
A4 stays open for discussion with Matthew.

---

## D. Suggested review order

1. A4 (only open item) — pack vs faces; no field-line map.
2. ASSUME-TG-GAP-1 — where “your why missed Y” goes now.
3. ASSUME-WS-1 — confirm tip `c5be1ad7` if needed.

---

End of sheet.
