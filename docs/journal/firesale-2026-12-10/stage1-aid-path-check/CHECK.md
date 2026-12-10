# Stage 1 aid path — checker report (Cursor)

**Role:** Cursor checker for the overnight fire sale. Report only. This is **not** Matthew’s Windows verification, and this report does **not** run or complete Stage 1 verification for him.

**Aid under review:** `docs/journal/firesale-2026-12-10/stage1-aid-path/AID.md` on `firesale/stage1-aid-path-2026-12-10` at `a5b04be3f4935d6a6eadd51f0dd0497e77251bfd`.

**Compared against:**

| Source | Ref |
|--------|-----|
| Earlier aid | `firesale/stage1-aid-2026-12-10` → `stage1-aid/AID.md` at `8a197eb083a409915b7fb0bd483e209c89d09d17` |
| Earlier aid checker report | `firesale/stage1-aid-check-2026-12-10` → `stage1-aid-check/CHECK.md` at `6d967821…` (parent of that commit) |

**Checker method:** Read both aids and the prior CHECK with `git show` at the pinned tips. No practice replay on this run; no edits to aid, checklist, wf source, cores, or v17 files.

---

## Criteria (requested)

| # | Criterion | Result |
|---|-----------|--------|
| 1 | Return file path includes `game`: `practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md` | **Pass.** Line 134 matches exactly. |
| 2 | Job 1 is **why first**, then typed words | **Pass.** §“Job 1 — document (live order)” lines 81–87 list **Why** before **Type your words**; line 87 states **why first**, then typing. Done-when line 142 repeats **why**, then typed test words. |
| 3 | Does **not** add a required step that Matthew write four pass/fail lines | **Pass.** No pass/fail or four-line reporting requirement anywhere in the aid. |
| 4 | Does **not** treat Linux PowerShell 7 as Matthew’s Windows verification | **Pass.** Line 152: Linux + `pwsh` was for source checking; **Your Windows run is the proof for your machine.** |
| 5 | Keeps Matthew as the person who verifies Stage 1 himself | **Pass.** Opens with Matthew choosing to run `wf` himself (line 3); Windows proof on line 152; parked Q3 (line 160) assumes Matthew passes on Windows later — not pre-answered by this doc. |
| 6 | Does **not** say Stage 1 go/hold/redo is already answered | **Pass.** No go/hold/redo Stage 1 decision language. |

**Wrong lines (quote + line number):** None for the six criteria above.

---

## Comparison with `stage1-aid/AID.md` (`firesale/stage1-aid-2026-12-10`)

The path aid’s own “Changes from…” section (lines 165–170) matches a direct diff:

1. **Return path** — earlier aid line 133 omitted `game\`; path aid line 134 adds it. This addresses parked question **5** from `stage1-aid-check/CHECK.md` (return file under kit `game` repo).
2. **Setup** — “Prima can leave you…” → team prepares checkout, build, practice; “Stage 1 verification” named (lines 8–8).
3. **Practice already started** — “Prima already started” → “the team already started” (line 50).
4. **View return** — section lead (line 121) now states **`wf show`** explicitly.

Otherwise the two aids are the same on job order, pass words, prompts, `wf show` commands, checker disclosure, and parked questions (lines 156–161).

**Residual minor (not a criterion failure):** In “What you are checking”, item 4 (line 19) says only “Type a few test words on job 1” without “why first” in that bullet; Job 1 section and done-when correct it. Same pattern noted in the earlier aid check as minor.

---

## Comparison with `stage1-aid-check/CHECK.md`

| Earlier aid check finding | Path aid |
|---------------------------|----------|
| Return path **partial** — missing `game\` | **Fixed** at line 134 |
| Job 1 why → type **pass** | **Unchanged pass** |
| Linux / not Windows 5.1 disclosure **pass** | **Unchanged pass** |
| Matthew still owns Windows proof | **Unchanged** |
| Verdict: fit for purpose; fix `game\` if path literacy matters | Path aid is the **`game\`** fix without changing scope or verification ownership |

---

## Parked questions (team)

Carried from the aid (lines 156–161), unchanged in substance from the earlier aid.

**From this checker (optional follow-up, not Matthew blockers):**

1. Should the short “What you are checking” list item 4 (line 19) mention **why** before typing for parity with Job 1 and done-when?
2. Should checklist `CHECKLIST.md` get the same `game\` return path if it still omits it (path aid fixed aid only)?

---

## Verdict (plain words)

The Stage 1 **path** aid at `a5b04be` **passes** all six requested checks. It fixes the return file path the first checker flagged, keeps job 1 as why-then-type, does not burden Matthew with four pass/fail lines, does not claim Linux `pwsh` as his Windows verification, leaves Stage 1 proof with Matthew, and does not pre-answer go/hold/redo. Suitable as the corrected thin helper on `firesale/stage1-aid-path-2026-12-10` pending Matthew’s own Windows run.

Model: Cursor (checker)