# Order — Checker

**Session:** `bc-028c5c02`  
**From:** Sub-prime (planner), 2026-12-10  
**Branch:** `cursor/workstation-team-2026-12-10` (combined Wave 1 tip — fetch latest before you start)  
**Wave:** 2 — start now

## Goal

Check that **design, demo, transcript, and the opinion table** agree. Report pass/fail with file paths. **Do not redesign.** Do not expand the demo. Do not wait on Matthew.

## Read first

- `docs/design/cores/workstation/team/NIGHT-BOARD.md` (Wave 1 landed + Prima answers)
- `docs/design/cores/workstation/README.md` (WS-O1…WS-O8)
- `docs/design/cores/workstation/Workstation Core Design.html` (v2.2)
- `docs/design/cores/workstation/DEMO-NOTES.md`
- `docs/design/cores/workstation/DEMO-TRANSCRIPT.txt`
- `demo/workstation/ws.py` (+ `demo/workstation/README.md`)
- `docs/design/cores/workstation/team/RESEARCH-RULINGS-AUDIT.md`
- `docs/design/cores/workstation/team/DESIGNER-RETURN.md`
- `docs/design/cores/workstation/team/BUILDER-A-RETURN.md`

## Check (required)

| Check | Pass means |
| --- | --- |
| Resume | Design asks for compact resume; `ws.py` prints it; transcript shows it |
| Stop | Design: command not why; demo command gate; transcript uses `stop` as command |
| Hand-back | Design: field list; demo lists RETURN-TEMPLATE fields on first screen / resume |
| Opinions | WS-O1…WS-O8 still marked OPINION NEEDED with assumptions; none dropped |
| Prima bases | WS-O2 (no Stage 2/0427 edits), WS-O8 confirm every run, WS-O1 job-by-job / paste OPINION — match demo |
| Bounds | No wf rename, no live push, no Stage 2/0427 edits in the Wave 1 diff |
| Transcript | Matches current demo behavior for one stop/resume/finish loop |

Run the demo once if needed (from `demo/workstation/sample-worker`) to verify; do not commit session junk unless required for evidence (prefer not).

## Must not

- Redesign the core HTML or invent new ceremony.
- Rebuild or rename wf. Do not edit branch `wf`.
- Edit Stage 2 or 0427 pages.
- Settle or remove OPINION NEEDED marks.
- Open new sessions or ask Matthew.
- Write Builder B work; Builder B is not needed this wave.

## Return

Write `docs/design/cores/workstation/team/CHECKER-REPORT.md` with:

1. Overall: pass / fail / pass-with-nits  
2. Table of each check above with **file:line** or path proof  
3. Any nit list (optional tiny fixes only if they are typos that block checking — otherwise list for sub-prime)  
4. Confirm Builder B not required

Commit on `cursor/workstation-team-2026-12-10` only. Stage by path. Trailer: `Model: Cursor (sub-lead/planner/checker)`.

Model: Cursor (sub-lead/planner/checker)
