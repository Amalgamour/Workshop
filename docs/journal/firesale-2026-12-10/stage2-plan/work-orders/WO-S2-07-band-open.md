# WO-S2-07 — Band open

Status: draft work order. Not a pack. wf issues packs. Nothing here opens, claims, or closes a pass.
Date: 10 Dec 2026. Author: Prima.
Plan: `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` phase 2, set 7.
Door: `90.50.10.1400`. Passes: 4.
Gate: do not start until Matthew says band open is in this queue.

## Goals

Let Prime open a Stage 2 band from the template text on 1005 and 1006.

The cores draw this inside the Prime `wf build` session. They do not add a new command name (S2-Q7, a Prima assumption).

## MVP

- 1407 face 01: the prompts cover the band address and the template, and the result line says drafted. No new command name.
- 1408 face 01: the new register matches 1005, the new master matches 1006, and they link both ways. The job list grows no page that 1005 did not already name.

## What must be done, and how

Do not start on the live pin `f8ae3863`. That pin has `init-page`, `assign-set`, and `wf board`. It does not have `wf build`. The work-session branch `cursor/wf-work-session-2026-12-09` at `e801b06f` does have `wf build`. Using it for this set means Matthew has said that tree is the one to change. This order does not move the pin.

Also wait until set 1 is closed and set 5 is closed, so door 1400 has no other live set.

Prime:

1. Init 1407 and 1408 after the yes.
2. Proposed grant: `src/build.rs` and the help line in `src/lib.rs` that lists `build`. No grant on `apps/wm/`.
3. Write faces 01, 04, and 06. Assign the page-set for 1407 and 1408 only. Omit `--blanks`. Still pass a non-empty `--blank-paths` (`src/build.rs`). Note on face 06 that this set inits no blank.
4. The practice root is a throwaway folder. The pass does not init pages on the live desk.

Sub-lead:

1. `1407.05.01`. In `wf build`, add a band path. It asks which band address, then whether to open the register from the template. It still uses `init-page` under the prompts. Help text does not gain a new command.
2. `1407.05.02`. The success line says drafted. It does not say ready. Pack "ready" stays the pass-cycle word (t828u). A band is not a pack.
3. `1408.05.01`. The register page receives only the fields on 1005. State is draft.
4. `1408.05.02`. The master page receives only the fields on 1006. Face 08 links the pair both ways. If 1005's job list is empty, the tool does not invent 1402 or any other job.

Run this on the practice root. Show the transcript in the return.

## Acceptance tests

1. `wf help` on the result tree has `build` and does not have a new band command.
2. A transcript shows the band question, the template question, and a line with the word drafted.
3. The same transcript has no band line that says ready.
4. The new register's fields are a subset of 1005. The new master's fields are a subset of 1006.
5. The two new pages link both ways.
6. No job page exists that 1005 did not name.
7. `apps/wm/` is untouched.
8. Checker is not the builder. Prime closes.

## Decisions this relies on

- S2-D5, S2-D8. Templates have to exist before this open. Set 1 wrote the text. D140: the template book is still temporary.
- S2-D6, Note 2. The door pair is NN00 and NN99. This set opens NN00 and NN01. It does not create NN99. That address stays empty until question 4 is answered.
- S2-Q5. State draft. Say drafted.
- S2-Q7. Inside `wf build`. No new command name. Assumption, not a ruling. The gate at the top is the ruling we still need.
- S2-Q6. `role: master` is copied as a proposal mark. It is not seated.
- C1 on the band-open core. wf holds templates. Matthew: "Yes that is correct."
- t828u. Ready means ready for building, on a pack.
- D141, D153, D156, D159.
- t813u. This is framing of the open. It is not the lock on `books/`.

## Links

1407 needs 1408, and the reverse. 1408 needs 1005 and 1006, and the reverse. 1407 names 1705.

## Stop

Stop if the yes is missing. Stop if the tree you were given has no `wf build`. Stop when the four passes are closed on a practice root. Do not point the practice root at the live books.
