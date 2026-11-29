# DRAFT — Worked template: a grant

**DRAFT. Not seated.** Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.
Builds on TF §9.2. `wf grant` today: only the person may run it, and it needs `--paths` and `--ref` (TF §9.2; the person's command form is in `docs/plan/WORK-PAGE-2026-11-26-WEEK.md:236-237`).

## Identity (proposed)

- Address: `DD.SS.BB.?NNN` in the templates band, with the hundreds digit open (Q9). Title: `grant request`.
- Type: `workflow`, with `is-template: yes` (Q10).
- allowed-faces: `00` (the grant on the stamp, KD §2) and `05` (a builder's ask inside a return). page-types: any type whose face 00 carries a grant.

## Not a work template

A grant is a **record template** (`side: record`). The person grants. Nobody is handed work by it. Its one model-facing card is the ask: a question-to-lead inside a return.

## Cards

| card key | lands-on | owner | kind | data | who may fill | when | checks |
|---|---|---|---|---|---|---|---|
| `grant-paths` | 00 | person | person ruling | list of file-path | person | grant | not empty |
| `grant-ref` | 00 | person | person ruling | text (a t-number) | person | grant | not blank |
| `grant-who` | log | compute | compute-filled | text | compute | grant | must be the person (`init-page` / `grant` are person-only; KD §4) |
| `grant-entry` | log | compute | compute-filled | number | compute | grant | the next entry in the page log |
| `grant-time` | log | compute | compute-filled | timestamp | compute | grant | from the clock, zone named (Q8) |
| `grant-ask` | 05 | model | question-to-lead | text | builder, in a return job ending `need` | return | the model may ask. It may not grant (axiom 1) |
| `grant-answer` | 00 / log | person | answer to `grant-ask` | yes-no, plus `grant-paths` | person | grant | an empty answer is a hole, not a no (axiom 7) |

Real case: 0423.05.04 waited on a grant of `tests/page_0407.rs`. Matthew said yes in words, but the log had no grant entry yet. On this template that shows as `grant-answer` filled in words, with `grant-entry` still empty. The compute treats the grant as not given until `grant-entry` exists (axiom 1: the live record is where authority is kept).
