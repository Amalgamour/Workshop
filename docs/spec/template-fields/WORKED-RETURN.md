# DRAFT — Worked template: the return

**DRAFT. Not seated.** Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.
Builds on TF §8. It describes the **live v4** return. v5 additions are marked `v5`, a candidate (WFY; branch `grok3/wf-why-first-impl-2026-11-29`).

## Identity (proposed)

- Address: `DD.SS.BB.?NNN`, a page in the templates band, with the hundreds digit open (Q9). Title: `return`. Once seated, this pairing is fixed forever (R31 item 1).
- Type: `workflow`, with registry `is-template: yes` (Q10; IDENTITY.md §6).
- allowed-faces: `05`. page-types: `workflow`.
- Seat 1 (after migration) = the bytes of `templates/v4/return.txt` (MIGRATION.md §3).

## The pair

- **Hand-out:** printed from the pack (see WORKED-PACK.md): goal, jobs, axioms, may-touch, stop-if, done-when, checks, start, pack hash.
- **Hand-back:** the cards below. Each is a face 02 card on the template page. The value lands on the work page's 05.NN.

### Header cards (repeat: once)

| card key | owner | kind | data | required | when | checks |
|---|---|---|---|---|---|---|
| `pass` | compute | compute-filled | text | required | pack | matches `{page}.05.{NN}` |
| `pack` | compute | compute-filled | SHA | required | pack | equals the pack hash (cmd.rs `parse_return`). Today the builder copies it. Proposed: the compute fills it (Q4) |
| `done` | model | model answer | text | required | return | filled in, not `<...>` (RETURN_KEYS) |
| `changed` | model | model answer | text | required | return | filled in. The file list itself is `changed-files` |
| `changed-files` | compute | compute-filled | list of file-path | required | return | each path inside may-touch, or the return file (cmd.rs `ret`) |
| `noticed` | model | model answer | text | required | return | filled in; `none` allowed |
| `pack-review` (v5) | model | model answer | text | required on v5 | return, after all jobs | filled in, placed before `proof` (WFY Q4) |
| `proof` | model | model answer | text | required | return | filled in |
| `return-commit` | compute | compute-filled | SHA | required | return | on the branch, descended from `start` (cmd.rs `ret`) |
| `design-review` | model | model answer | text | required on v4+ | return | filled in (t416u; cmd.rs `parse_return`) |
| `not-done` | model | model answer | text | required | return | filled in |
| `unprompted` | model | model answer | text | required | return | filled in; near the end (KD §6) |
| `overflow` | model | model answer | text | required | return | filled in; last (KD §6) |

### Per-job cards (repeat: per-job)

| card key | owner | kind | data | required | when | checks |
|---|---|---|---|---|---|---|
| `job-id` | compute | compute-filled | text | required | pack | a job on the pack |
| `job-ask` | person | instruction | text | required | draft | copied from the pack; the model may not edit it |
| `job-status` | model | model answer | choice: v4 `done`, `need`, `blocked`; v5 adds `partly-done`, `declined` (WFY Q1) | required | return | the first word is in `choices` (cmd.rs `parse_return`) |
| `job-why` (v5) | model | model answer | why-answer | required on v5 | return | filled in; names pack axioms. The compute does not grade it (WFY Q5) |
| `job-did` (v5) | model | model answer | text | required on v5 | return | filled in; `none` when declined |
| `job-issues` (v5) | model | model answer | text | required on v5 | return | filled in; `none` allowed |
| `job-decline-report` (v5) | model | model answer | text | required-if `job-status` `declined` | return | says whether any work was done and why (t638u) |

## How v4 text holds the v5 cards today

The live v4 parser takes `wNN: <first word> ...`, and joins indented lines that follow into that job's value (cmd.rs `fields`, test `fields_join_indented_lines`). So a why-first block written as:

```
w01: done - <job text>
  why: ...
  did: ...
  issues: ...
```

passes v4 and carries v5's per-job cards as indented lines. This lab's own return uses that form, as the pack asked (t637u).
