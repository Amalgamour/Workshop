# v17 link inventory — doc audit branch (checker)

**Director:** Matthew · **Prime:** Prima  
**Audited branch:** `firesale/doc-audit-2026-12-10` at `277737fb`  
**Compared to:** merge-base with `prima/build` at `97c6309` (full branch delta; tip commit `8995fe80..277737fb` does not touch v17)  
**Fix commit for pack v17:** `4ca7373e`  
**Checker:** Cursor (report only; no edits on the audit branch, no edits to any `WORKSHOP-CORE-DESIGN-v17` canonical file)

## v17-named paths changed on the audit branch

Only one path whose name contains `WORKSHOP-CORE-DESIGN-v17` differs between `97c6309` and `277737fb`:

| Path | Commit |
|------|--------|
| `docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` | `4ca7373e` |

## Other v17 copies on the branch (unchanged)

These v17-related paths exist on `277737fb` but have **no** diff vs `97c6309`:

- `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` (canonical v17 markdown; not edited on the audit branch)
- `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html`
- `docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html`
- `docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html-as-text.txt`
- `docs/review/gemini-pack-2026-12-01/02-design/CORE-DESIGN-v17-REVIEW-2026-12-01.md`
- `docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md`
- `docs/plan/V17-RULINGS-TO-CONFIRM-2026-12-07.md`

## Changed lines in the pack v17 copy (link/path text only)

File: `docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`  
Line **9** (lineage bullets; visible link labels unchanged).

1. **Earlier v4 markdown target**
   - **Before:** `(WORKSHOP-CORE-DESIGN-2026-11-30.md)`
   - **After:** `(../../../design/WORKSHOP-CORE-DESIGN-2026-11-30.md)`

2. **Earlier v4 HTML target**
   - **Before:** `(WORKSHOP-CORE-DESIGN-v4-2026-11-30.html)`
   - **After:** `(../../../design/WORKSHOP-CORE-DESIGN-v4-2026-11-30.html)`

**Left unchanged on purpose (same file, line 8):** review link target `(../plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md)` — pack copy vs `docs/plan/` copy ambiguity per audit `REPORT.md` / commit `4ca7373e` message.

**Not changed on this line:** drawing link `(WORKSHOP-CORE-DESIGN-v17-2026-12-01.html)` (sibling in pack `02-design/`).

## Non–v17 link fixes on the audit branch — safe to keep later (paths only)

These commits point relative links at a single real file (or the same targets as the live `docs/design/` mirror). Wording of links was not rewritten. Listed for later cherry-pick or merge judgment only; **not applied by this checker.**

- `docs/review/gemini-pack-2026-12-01/02-design/rulings/QUESTIONS-FOR-DIRECTOR.md` (`4ea05390`, 140 targets)
- `kernel/00.00.00/00.00.00.0057.workflow-loop.01.draft.md` (`bd0abfd8`, F.2 → `docs/spec/decisions.md#f2-a26-amendment-for-workflow-sets`)

## Notes

- No file named `WORKSHOP-CORE-DESIGN-v17` under `docs/design/` was modified on `firesale/doc-audit-2026-12-10`.
- This document lives on branch `firesale/doc-audit-v17-2026-12-10` only.