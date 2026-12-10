# Order — Builder A

**Session:** `bc-2b6a68a2`  
**From:** Sub-prime (planner), 2026-12-10  
**Branch:** `cursor/workstation-team-2026-12-10`  
**Wave:** 1 — start now  
**Note:** You know wf work. Tonight you do **not** change wf. Stay in the demo.

## Goal

Implement the three **minimum** demo fixes already listed in DEMO-NOTES so the practice loop matches the core learnings. Keep the demo small.

## Read first

- `docs/design/cores/workstation/team/NIGHT-BOARD.md`
- `docs/design/cores/workstation/DEMO-NOTES.md`
- `docs/design/cores/workstation/DEMO-TRANSCRIPT.txt`
- `demo/workstation/README.md`
- `demo/workstation/ws.py`
- Practice pack under `demo/workstation/fixtures/packs/`

## Do

1. **Resume compact context:** on resume, print short frame (page, pass, jobs already answered, next job, goal one-liner)—not only “Resuming at job N”.
2. **Stop as command:** accept `stop` as a command between prompts (and from why only as today’s hack if needed, but prefer real command path). Session still saves; next run resumes.
3. **Hand-back block:** on first screen, list RETURN-TEMPLATE field names (from the fixture file), not a single vague line.
4. Re-run one full practice loop (stop after job 1, resume, finish). Refresh:
   - `docs/design/cores/workstation/DEMO-TRANSCRIPT.txt`
   - `docs/design/cores/workstation/DEMO-NOTES.md` (what you fixed / what remains)
5. Keep WS-O1…WS-O7 behavior (job-by-job, `.ws/`, hash withhold, full pack, PUSH-STUB, no wf rename).

## Must not

- Check out, edit, or push branch `wf`.
- Rebuild wf → ws. No rename of wf binary or packs pipeline.
- Live git push from the demo. PUSH-STUB only.
- Edit Stage 2 / 0427 punch pages.
- Large refactors. No second practice page unless fixtures are broken.
- Wait on Matthew or open new sessions.

## Files you may touch

- `demo/workstation/ws.py`
- `demo/workstation/README.md`
- `demo/workstation/fixtures/**` (only if needed for hand-back fields)
- `demo/workstation/sample-worker/**` (local run artifacts only if you must commit a clean example; prefer not to commit session junk)
- `docs/design/cores/workstation/DEMO-TRANSCRIPT.txt`
- `docs/design/cores/workstation/DEMO-NOTES.md`

## Return

| Deliverable | What |
| --- | --- |
| Working demo | Three fixes above |
| Transcript + notes | Updated paths above |
| Builder note | `docs/design/cores/workstation/team/BUILDER-A-RETURN.md` (commands run, tip SHA) |

Commit on `cursor/workstation-team-2026-12-10` only. Stage by path. Trailer: `Model: Cursor (sub-lead/planner/checker)` unless Prima names another.

Model: Cursor (sub-lead/planner/checker)
