# Return file format — INT-LEVELS-RETURN

Save **one file** named:

`INT-LEVELS-RETURN-<MODEL>.md`

Examples: `INT-LEVELS-RETURN-Gemini.md`, `INT-LEVELS-RETURN-Codex.md`, `INT-LEVELS-RETURN-Claude.md`.

Put it in the repo root on your answer branch, or send the file to the Director by hand.

---

## Header (required)

```markdown
# Intelligence levels return
model: <your model name>
date: 2026-12-14
pack_branch: collab/int-levels-handout-2026-12-14
```

---

## Main table (required — 50 rows)

Use digits **0–4** only. Use `—` when the sheet has no second or third level.

```markdown
| task_id | primary | second | third | why_one_line |
| --- | --- | --- | --- | --- |
| HW.99 | 4 | 3 | 1 | (example only — not a real homework id) |
| HW.98 | 0 | — | — | (example only) |
```

- **why_one_line** — one short sentence: why the primary level fits (cheapest that can do the job).

---

## Stuck-fixture table (required for STUCK FIXTURE tasks only)

Tasks marked **STUCK FIXTURE** in HOMEWORK.md must have a row here.

```markdown
| task_id | climb_next | climb_why_one_line |
| --- | --- | --- |
| HW.06 | 3 | (example only — use real STUCK FIXTURE ids from HOMEWORK, e.g. HW.06) |
```

---

## Rules

- Fill **every** task_id from HOMEWORK.md (50 rows in main table).
- Do not add code blocks, patches, or repo changes.
- Do not change LEVELS-SHEET rules in your answers.
- If you cannot push a branch, email or hand the `.md` file to the Director.