# DRAFT — Hand-out and hand-back (t662u)

**DRAFT. Not seated.** Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.

## 1. The purpose

Matthew (TF:20): "Templates of how work should be able to be handed so it know what it needs to hand back so it can do the work correctly."

- A **work template** is the compute's main way of handing work to a model (t662u; TF:22).
- It is always **one pair**. A hand-out without its hand-back is not a work template, and a hand-back without its hand-out is not one either.
- The model sees both sides **before** it starts. So it knows what "done correctly" looks like before it works (TF:27).

## 2. The two sides

| Side | What it holds | Who writes it | When |
|---|---|---|---|
| **Hand-out** | instructions (goal, jobs, axioms, stop-if), inputs (start SHA, read-first files, pins), authority (grant, may-touch, must-not), Done-when | person or Prime (instruction fields); compute (hashes, pins) | draft and pack (KD §5 steps 2-3) |
| **Hand-back** | the exact return fields, each with its data kind, its owner, and the checks the compute runs on it | model (answers); compute (SHAs, file list, times) | return (KD §5 step 5) |

- Each field card on the template page carries `side: hand-out` or `side: hand-back` (KINDS.md §1).
- The hand-out is the frame (axiom 5). It names what the work is for, where, what to do, where to stop, and what done looks like.
- The hand-back is the promise the compute checks. Every required hand-back card names at least one compute check (KINDS.md §4).

## 3. Strong in time

- A template changes only by a new step: climb 05.CC on the template page, try it, seat it, and later reseat an update. The older seat stays in the line (R24; axiom 6).
- A **work page that used a template** keeps pointing to the template **page** (address plus title). Following the link gives the current page (R32 item 1). Each pack also records which seat it was printed from, as a compute-filled field (WORKED-PACK.md, `template-seat`). So an old pack can still be read against the version it really used. Nothing is rewritten to match a newer seat.
- This is how today's kit already behaves: each pack records its `templates` version, and render.rs picks that version's files (render.rs:39-52). The design keeps that habit. It moves it from file folders onto the template page's 05 line (MIGRATION.md).

## 4. Worked: a pack and its return, as one pair

This is today's live shape (pack text printed from `templates/pack.txt`, return from `templates/v4/return.txt`, render.rs:52). The pair is pack 90.50.10.0706.05.03 itself.

### Hand-out (what the builder got)

| Field (card key) | Value in this pack | Kind | Owner |
|---|---|---|---|
| `page` | 90.50.10.0706 | compute-filled | compute |
| `branch` | claude-build/template-fields-2026-11-29 | instruction | person (Prime) |
| `start` | 67726e03... | compute-filled (Prime picks, compute pins) | compute |
| `grant` / `may-touch` | `docs/spec/template-fields/` | person ruling | person |
| `axioms` | 1.3.4.5.9 | instruction | person (Prime) |
| `outcome`, `overview` | the goal and frame text | instruction | person (Prime) |
| `jobs` w01-w13 | the job texts | instruction | person (Prime) |
| `checks` | 14 `git ls-files --error-unmatch` lines | instruction (run by compute and checker) | person (Prime) |
| `done-when` | three lines | instruction | person (Prime) |
| `stop-if` | the stop list | instruction | person (Prime) |
| `pack-hash` | `6a2b83b5...` for 05.01 (each pass gets its own) | compute-filled | compute |
| `pins` | face 06 entry 13, face 01 v2 entry 12, kit AXIOMS and DESIGN hashes | compute-filled | compute |

### Hand-back (what the builder must return)

| Field (card key) | Kind | Owner | Compute check today (v4) |
|---|---|---|---|
| `pack` | compute-filled (today the builder copies it) | compute | must equal the pack hash (cmd.rs `parse_return`) |
| `done`, `changed`, `noticed`, `proof`, `not-done`, `unprompted`, `overflow` | model answer | model | filled in and not starting with `<` (cmd.rs RETURN_KEYS) |
| `design-review` | model answer | model | filled in on a v4 pack (t416u; cmd.rs `parse_return`) |
| `wNN` status word | model answer, choice | model | first word is `done`, `need` or `blocked` (cmd.rs `parse_return`) |
| `wNN` why, did, issues | model answer | model | none in v4. The v5 candidate adds shape checks (WFY §2) |
| `pack-review` | model answer | model | none in v4. On v5 it is required (WFY Q4) |
| changed files | compute-filled | compute | every path inside may-touch, or the return file (cmd.rs `ret`) |
| return commit | compute-filled | compute | on the branch, descended from `start` (cmd.rs `ret`) |

What the pair shows:

- Every hand-back field already has a compute check, except `why`, `did`, `issues` and `pack-review` under v4. Those are exactly what the v5 candidate is for (WFY §2, §4).
- `pack` is typed by the builder today, but the compute already knows it. In this design it moves to compute-filled (TF Q4; KINDS.md §2). That ends the "copy the hash" step and the SHA-chase fault (TF §5).
