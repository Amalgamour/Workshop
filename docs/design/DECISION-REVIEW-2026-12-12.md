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
| Of those: settled from rulings | 0 |
| Of those: open for Director + Prima | 8 |

All eight named items (A1–A8) are open.
They are the grammar / ws-build questions Prima asked to place at the top, plus the two build blockers that remain after folding the 58 notes.

---

## A. Top decisions (ws next)

### A1. OP-TG-1 — How do we cite an axiom in a (why)?

Question:
Do we cite an axiom by SeqAddr / axiom number, or by `file:line`?

Where sources disagree:
- Spec says cite by number and the `axioms:` field.
  See `docs/spec/Axioms.md:5`.
- Spec also says a one-digit mark is an axiom, never an address part.
  See `docs/design/DECISIONS-INDEX.md:36` (D17) and `docs/spec/Axioms.md:5`.
- Template grammar (Prima reading) assumes `file:line` until Matthew confirms.
  See `docs/design/template-grammar/RETURN.md:60`.
  See `docs/design/template-grammar/TEMPLATE-GRAMMAR.md:23`.

Options:
1. Cite by axiom number / `axioms:` field only (matches seated spec). (default)
2. Cite by `file:line` only (old Prima lab reading — cannot be default).
3. Allow both forms; checker accepts either.

Why the default:
Reasoning: D17 and `docs/spec/Axioms.md:5` are seated. A newer lab must never override a seated decision.
Axiom: authority (axiom 1) — seated law outranks a later lab habit.
Follow-up (flagged): the tg-0.1 checker and examples still use `file:line` and must change to match option 1. Do that in a later job; this sheet does not edit them.

Status: **OPEN** (default follows seated law; lab follow-up flagged).

---

### A2. OP-TG-7 — Skip the requests line when it is empty?

Question:
When a work item has no requests, may seated ws skip that prompt line?

Where sources disagree:
- Lab demo always shows the requests prompt.
  See `docs/design/template-grammar/RETURN.md:52`.
  See `docs/design/template-grammar/RETURN.md:66`.
- Design allows omit when the lead marks the column absent.
  See `docs/design/template-grammar/RETURN.md:66`.

Options:
1. Always show the requests line (lab behavior).
2. Skip when empty / column omitted. (default)
3. Skip only when the pack marks `requests: omitted`.

Why the default:
Reasoning: empty prompts burn tokens and feel like a fake step.
Axiom: leads (axiom 3) — compute should not force a person-shaped empty question.

Status: **OPEN**.

---

### A3. OP-TG-3 — Is “gap” the right name?

Question:
Is `kind: "gap"` the right word for “your why missed Y”?

Where sources disagree:
- Grammar uses `need` | `gap` | `blocked`.
  See `docs/design/template-grammar/TEMPLATE-GRAMMAR.md:44`.
- Example return uses `gap` for criticize-lead-why.
  See `docs/design/template-grammar/TEMPLATE-GRAMMAR.md:135-138`.
- No older D-number seats the word “gap”.

Options:
1. Keep `gap`. (default)
2. Rename to `miss` or `why_gap`.
3. Fold into `need` and drop `gap`.

Why the default:
Reasoning: examples and checker already use `gap`; renaming now breaks the lab board for little gain.
Axiom: fractal (axiom 2) — keep the same word at lab and seat until a named override.

Status: **OPEN**.

---

### A4. OP-TG-4 — How do field lines map to face 01 and face 04?

Question:
How do pack field lines (name, datatype, response, requests, insights) map to seated face 01 and face 04 cards?

Where sources disagree:
- Page law: every 01/02 card needs a 04 card with `why:` and a body.
  See `docs/design/DECISIONS-INDEX.md:63` (D32).
  See `docs/spec/seqAddr.md:175-185`.
- Template grammar says face `why:` is page law, not ws return grammar — map separately.
  See `docs/design/template-grammar/RETURN.md:76` (C-TG-3).
  See `docs/design/template-grammar/RETURN.md:63` (OP-TG-4).

Options:
1. Field line ↔ one 01 card; lead_why ↔ matching 04 `why:` + body. (default)
2. Field lines stay only in pack/return JSON; faces stay free-form until a later seat.
3. Face 04 holds worker insights; face 01 holds lead law only (splits why kinds).

Why the default:
Reasoning: D32 already ties law (01) to person why (04). Mapping field lines that way reuses seated law.
Axiom: why (axiom 4) — a law without its why is incomplete; keep the pair.
Note: D32 is **settled**. This decision only picks the map from tg-0.1 slots onto that pair.

Status: **OPEN** (map only; D32 stays).

---

### A5. Reason vs issue (Prima reading — confirm)

Question:
Is this reading right?
A **reason** is the plain explanation of a choice and needs no axiom.
An **issue** is a problem found even when the job succeeded.

Where sources disagree:
- Template grammar states that reading as OP-TG-2.
  See `docs/design/template-grammar/TEMPLATE-GRAMMAR.md:24-25`.
  See `docs/design/template-grammar/RETURN.md:61`.
- Dec 11 Director rulings seat **(why)** = reasoning + axiom for lead / request why.
  They do not yet spell reason vs issue in a D-number.
  See `docs/design/template-grammar/TEMPLATE-GRAMMAR.md:5`.
  See `docs/design/template-grammar/TEMPLATE-GRAMMAR.md:23`.

Options:
1. Confirm Prima reading as seated. (default)
2. Require an axiom on `reason` too.
3. Forbid `issue` on a successful job.

Why the default:
Reasoning: it matches how people talk — a choice note is not a law-why; a bug note can appear on a done job.
Axiom: why (axiom 4) — record the why when the choice is made; do not invent a fake axiom so the form looks full.
Also matches missing (axiom 7) — an issue can mark what is not complete without rewriting success.

Status: **OPEN** (needs Matthew confirm).

---

### A6. ASSUME-WS-1 — Where does branch `workstation` start?

Question:
Does the `workstation` (ws) product branch start from the old `wf` tip?

Where sources disagree:
- Director t881u: replace branch `wf` with `workstation` (ws).
  He did **not** order the start tip.
  See `docs/survey/DELETED-BRANCHES.md:5` (t881u rename only).
- Prima assumed the cut from wf tip `c5be1ad75d6b6878f2028abd28ae4d961748dd6e`.
  See `docs/survey/BRANCH-SET.md:27` (ASSUME-WS-1).
  See `docs/survey/RETURN.md:45`.
- Newer demo tips (`3587315a`, `e17d55c7`) stay on `prima/recovery` until seated.

Options:
1. Start from old wf tip. (default — already done; easy to redo)
2. Rebuild `workstation` from wstat / grammar demo tips instead.

Why the default:
Reasoning: Prima’s assumption keeps the last live download line continuous, and the cut is already done and easy to redo if Matthew picks another tip.
Axiom: lineage (axiom 6) — keep the product line continuous from the last live download tip until a different tip is granted.
Note: t881u settles the **name** only (`wf` → `workstation`). The start tip stays an assumption.

Status: **OPEN** (assumption).

---

### A7. Which walk does the next ws build use?

Question:
For the next build of ws, which guided walk is the product path?

Where sources disagree:
- Old demo still asks “why are you taking this job?”
  See `docs/design/template-grammar/RETURN.md:75` (C-TG-2).
- Grammar demo `ws-grammar.py` follows Dec 11 pack-why rules.
  See `docs/design/template-grammar/RETURN.md:75-76`.
- Dec 11 pack-why wins over Draft 02 “short why at each job.”
  See `docs/design/template-grammar/RETURN.md:78` (C-TG-5).

Options:
1. Keep `ws.py` walk until a later seat.
2. Switch next build to `ws-grammar.py` / tg-0.1 walk. (default)
3. Ship both behind a flag.

Why the default:
Reasoning: Dec 11 Director pack-why already beat the old per-job why prompt for templates.
Axiom: authority (axiom 1) — Director ruling on pack/return why outranks an older demo habit.

Status: **OPEN** (blocks next ws build).

Conflict notes folded here: none of the 58 are this file pair; it comes from template-grammar return C-TG-2. Listed because it blocks the build.

---

### A8. OP-WS-2 — When does the product binary turn to “workstation”?

Question:
When may the download / product binary speak “workstation” instead of “workflow”?

Where sources disagree:
- Design assumes demo beside the old tip until Matthew seats the turn.
  See `docs/design/cores/workstation/Workstation Core Design.html:364` (WS-O6).
  See `docs/design/cores/workstation/Workstation Core Design.html:368` (OP-WS-2).
- Branch rename `wf` → `workstation` already happened (t881u).
  Product rebuild timing is still open.

Options:
1. Wait for Matthew’s explicit rebuild seat. (default)
2. Rebuild as soon as tg-0.1 + grammar walk pass a named trial.
3. Rebuild now from recovery demos onto `workstation`.

Why the default:
Reasoning: t881u moved the branch name; it did not seat a binary rewrite.
Axiom: trial (axiom 9) — do not promote the rename into the download until it faces the trial Matthew names.

Status: **OPEN** (blocks product turn; branch name already settled).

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

Open sheet items A1–A8 are **not** raw conflict-note leftovers.
They are the real decisions that still block or shape the next ws build after the 58 notes were folded.
None of A1–A8 is settled from a ruling yet (open = 8).

---

## D. Suggested review order

1. A1 axiom cite shape (default already follows D17 / Axioms.md).
2. A5 reason vs issue (confirm).
3. A3 gap name.
4. A2 empty requests line.
5. A4 field-line → face 01/04 map.
6. A7 which walk for next build.
7. A8 when product binary turns.
8. A6 workstation start tip (Prima assumption; already cut, easy to redo).

---

End of sheet.
