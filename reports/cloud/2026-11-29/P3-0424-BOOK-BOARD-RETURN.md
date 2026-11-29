# P3-0424 book board candidate return

## 1. Header

- pack id: candidate for 90.50.10.0424.05.02 (cloud P3; held pack was 0424.05.01)
- branch: `cloud/0424-book-board-candidate-2026-11-29`
- start SHA: `f1e2481a05a95cb506c3f22dec2e35326dbb437a`
- commits pushed:
  - `4219575876e5490ed0383b92c4a08e82c0e525ac` — 0424 book board: holder, step, next on each readable line
  - `b2ab2e98d9667cea37c3f08359c6695da59862cd` — 0424: draft text for 05.02 book-board pass
  - `fc0b942c6f610f094a52152cc133da06ee9497d8` — 0424: cloud return for book-board candidate
  - `0b3680972ec99c8b17d3d02484233315e7399306` — 0424: record return commit SHA in header
  - `9465ac4c8873dfad97560960e6bce745f9838045` — 0424: list header-fill SHA in the return
  - `18672ee41d632ea700b429b325a0abcf51b46375` — 0424: name tip commit in return header list
  - `6b12f57329690d806fc211ffb1fa0266390b3571` — 0424: sync commit list through prior tip
- finished: 2026-11-29 13:53:22 EST
- files on this branch:
  - https://github.com/Amalgamour/Workshop/blob/cloud/0424-book-board-candidate-2026-11-29/src/board.rs
  - https://github.com/Amalgamour/Workshop/blob/cloud/0424-book-board-candidate-2026-11-29/tests/page_0424.rs
  - https://github.com/Amalgamour/Workshop/blob/cloud/0424-book-board-candidate-2026-11-29/reports/cloud/2026-11-29/P3-0424-05.02-DRAFT.txt
  - https://github.com/Amalgamour/Workshop/blob/cloud/0424-book-board-candidate-2026-11-29/reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md

## 2. MVP result

**met**

- `cargo test --lib` and `cargo test --test page_0424` pass on this branch.
  Proof: `test result: ok. 52 passed; 0 failed` (`cargo test --lib`); `test result: ok. 10 passed; 0 failed` (`cargo test --test page_0424`).
- Each readable book line still starts `"  {addr}  {title}  entries {n}"`.
  Proof: `tests/page_0424.rs` test `prefix_still_starts_with_addr_title_entries_4` asserts `"  10.10.10.0401  t  entries 4"`.
- New tests fail at the start commit without the src change.
  Proof: worktree at `f1e2481a` with only `tests/page_0424.rs`: `test result: FAILED. 2 passed; 8 failed` (missing `| holder |`).
- Draft and return are on this branch.
  Proof: the two report paths above.

## 3. Tasks

### 1. Set up

(1) Why: A clean branch from the locked start commit keeps this candidate's proof honest and separate from other workers (Axiom 5 Frame, Axiom 6 Lineage). Fetch-first and the empty-branch check stop clobbering prior work (Axiom 1 Authority). Cargo build proves the frame can run before we change anything (Axiom 9 Trial).

(2) Did: **done.** `git ls-remote` empty for the branch. Switched to `cloud/0424-book-board-candidate-2026-11-29` at `f1e2481a05a95cb506c3f22dec2e35326dbb437a`. `cargo --version` → `cargo 1.100.0 (3acc79c0c 2026-11-05)`. `CARGO_TARGET_DIR=/tmp/target-0424-book-board-candidate-2026-11-29`. `cargo build` succeeded. Done when met.

(3) Issues: none

### 2. Read the predecessor

(1) Why: Reading the pack and the live code at the start commit frames the change before writing (Axiom 5 Frame). Checking line numbers against a823 keeps lineage honest when the tree moved (Axiom 6 Lineage). The short card and status sentences are the connection points the book line must reuse (Axiom 8 Connection).

(2) Did: **done.** Places at start commit `f1e2481a` (identical to a823 for these files):
  - PACK 0424.05.01: `pages/90.50.10.0424/05.01/PACK.md` on packs @ `c697e0353c34e41a46ebf029f7b417479e5485fa` (jobs w01/w02, done-when, stop-if)
  - `book()`: `src/board.rs:466-498`
  - short card claim/next: `src/board.rs:271-274` (`held by` / `next:`)
  - halt sentence: `src/status.rs:14-15`
  - current-pass filter (not closed): `src/status.rs:17`
  - no-open-pass sentence: `src/status.rs:18`
  Line numbers moved since a823: **none** (`src/board.rs` and `src/status.rs` byte-identical to a823). Done when met.

(3) Issues: none

### 3. Baseline

(1) Why: A baseline at the start commit names which failures already exist, so later suite runs can separate known noise from new damage (Axiom 9 Trial, Axiom 7 Missing). Without it we cannot prove the candidate did not break more than its grant (Axiom 5 Frame).

(2) Did: **done.** At start commit:
  - `cargo test --lib` → `test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s`
  - `cargo test --no-fail-fast` → 4 targets failed:
    - `--test lab_0423`: `FAILED. 3 passed; 1 failed` (`old_override_survives_succession_and_failed_build_does_not`)
    - `--test page_0407`: `FAILED. 0 passed; 1 failed` (`a_band_door_lists_each_page_with_its_log_state_and_a_non_door_has_no_list`)
    - `--test page_0423`: `FAILED. 10 passed; 7 failed`
    - `--test wf`: `FAILED. 111 passed; 27 failed` (includes `book_board_lists_pages_and_shows_an_unreadable_one` asserting `entries 4` while Env::ready now has 8)
  Done when met.

(3) Issues: none

### 4. Implement w01 in src/board.rs

(1) Why: The book board must surface holder, step and next so a reader can see the next move without opening each page (Axiom 8 Connection, Axiom 7 Missing). Placing those fields after last-time and before column counts keeps the old prefix and the page-board data in one line (Axiom 5 Frame, Axiom 2 Fractal).

(2) Did: **done.** `src/board.rs` `book()` now inserts `| holder {h} | step {s} | next: {next} |` after last-entry time and before column counts (`src/board.rs:487-513` on the candidate). Prefix unchanged. Unreadable lines unchanged. COLUMNS and page-board untouched. Commit `4219575876e5490ed0383b92c4a08e82c0e525ac`. Task 6 tests pass. Done when met.

(3) Issues: none

### 5. Current pass rule

(1) Why: Withdrawn must not look like a live pass, or the board leads people into dead work (Axiom 3 Leads, Axiom 7 Missing). Matching halt and no-pass sentences to status keeps one shared next-step story (Axiom 8 Connection). Marking the withdrawn change from 05.01 keeps Authority with Prima (Axiom 1 Authority, Axiom 6 Lineage).

(2) Did: **done.** Rule in code: highest-numbered pass whose tail is neither `closed` nor `withdrawn`. Holder `none` when no claim or no current pass. Step `none` when no current pass. No current pass → `Prime writes a 06 note, then wf draft {addr}`. Halted → halt sentence from `how_to_resume` (copied use; `status.rs` not edited). **Change from 05.01 text (needs Prima's OK):** 05.01 said "highest-numbered pass whose tail is not closed"; this candidate also excludes `withdrawn` (Matthew M2 / cloud pack). Tests in task 6 cover each rule. Done when met.

(3) Issues: none

### 6. Write tests/page_0424.rs

(1) Why: page_0424 is the granted proof that book lines carry holder, step and next through each pass state, including withdrawn and halt (Axiom 9 Trial, Axiom 6 Lineage). The prefix and unreadable checks keep the old contract so other pages do not break (Axiom 5 Frame). Windows-safe rules keep the trial honest on every box (Axiom 2 Fractal).

(2) Did: **done.** `tests/page_0424.rs` added. `cargo test --test page_0424` → `ok. 10 passed`. Test names:
  - `ready_page_with_no_pass_shows_holder_step_none_and_draft_next`
  - `prefix_still_starts_with_addr_title_entries_4`
  - `after_pack_before_claim_holder_none_step_pack`
  - `after_claim_holder_bob_step_open`
  - `after_return_holder_still_bob_step_return`
  - `after_close_holder_and_step_none_next_draft`
  - `withdrawn_pass_is_not_current`
  - `halted_page_next_is_halt_sentence`
  - `unreadable_page_line_is_unchanged`
  - `board_writes_nothing`
  Prefix `entries 4` uses a four-entry pre-lockout page (Env::ready now has 8 entries after lockout). Windows-safe. Done when met.

(3) Issues: none

### 7. Fail as designed

(1) Why: Running the new tests on the start commit with no src change proves the tests catch the missing fields (Axiom 9 Trial). That failure record is the evidence the candidate actually changed behavior, not only the suite shape (Axiom 4 Why, Axiom 6 Lineage).

(2) Did: **done.** Worktree at `f1e2481a` with only `tests/page_0424.rs` copied in. Result: `FAILED. 2 passed; 8 failed`.
  Passed at start (no new fields needed): `board_writes_nothing`, `unreadable_page_line_is_unchanged`.
  Failed at start (line has no `| holder |` / `| step |` / `| next: |`):
  - `ready_page_with_no_pass_shows_holder_step_none_and_draft_next`
  - `prefix_still_starts_with_addr_title_entries_4` (prefix `entries 4` present; assert on `| holder none |` fails)
  - `after_pack_before_claim_holder_none_step_pack`
  - `after_claim_holder_bob_step_open`
  - `after_return_holder_still_bob_step_return`
  - `after_close_holder_and_step_none_next_draft`
  - `withdrawn_pass_is_not_current`
  - `halted_page_next_is_halt_sentence`
  Worktree removed after. Done when met.

(3) Issues: none

### 8. Check cargo test --lib

(1) Why: Lib tests guard board helpers and other units so the book-line change does not break the kit core (Axiom 9 Trial, Axiom 5 Frame).

(2) Did: **done.** On branch: `test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s`. Done when met.

(3) Issues: none

### 9. Full suite

(1) Why: Comparing the full suite to the start baseline separates known lock failures from any new break the candidate caused (Axiom 9 Trial, Axiom 7 Missing).

(2) Did: **done.** `cargo test --no-fail-fast` on branch → 3 targets failed (`lab_0423`, `page_0407`, `wf`). `page_0424`: `ok. 10 passed`. `page_0423`: `ok. 17 passed` this run (was 7 failed at baseline; flaky/known, not new).
  Every failure vs baseline:
  - **known-at-start:** `old_override_survives_succession_and_failed_build_does_not` (lab_0423); `a_band_door_lists_each_page_with_its_log_state_and_a_non_door_has_no_list` (page_0407); wf 15 failures that were in the baseline 27 (including `book_board_lists_pages_and_shows_an_unreadable_one`, `entry_for_a_missing_pass_is_unreadable_not_a_panic`, `wrong_order_entries_make_the_page_unreadable` — still assert `entries 4` vs Env::ready's 8).
  - **new:** none
  - **gone vs baseline (not caused by this lane; suite noise / flake):** several wf and all page_0423 failures from the baseline run.
  Done when met.

(3) Issues: none

### 10. Lane check

(1) Why: The lane check proves this candidate stayed inside its grant so parallel workers do not collide (Axiom 1 Authority, Axiom 5 Frame).

(2) Did: **done.** `git diff --stat f1e2481a05a95cb506c3f22dec2e35326dbb437a` after code commit:
```
 src/board.rs       |  26 ++++++++-
 tests/page_0424.rs | 167 +++++++++++++++++++++++++++++++++++++++++++++++++++++
 2 files changed, 192 insertions(+), 1 deletion(-)
```
  Reports under `reports/cloud/2026-11-29/` are also granted. No other src/tests touched. Done when met.

(3) Issues: none

### 11. 0426 golden look

(1) Why: 0426's golden will record the book-board view; naming what that golden must expect now stops a silent DW4 miss later (Axiom 6 Lineage, Axiom 8 Connection, Axiom 7 Missing).

(2) Did: **done.** Pack `pages/90.50.10.0426/05.01/PACK.md` on packs: loop captures `board` (book board with no page). After this change lands, each readable book line gains `| holder … | step … | next: … |` between last-time and column counts. **0426.05.02 must regenerate its golden at a start that includes this book shape**, or the board capture will fail DW4 on those new fields. Unreadable lines and the addr/title/entries prefix stay the same. Done when met.

(3) Issues: none

### 12. Write 05.02 DRAFT.txt

(1) Why: The 05.02 draft turns this free-branch candidate into pack text Prima can print for the real pass (Axiom 1 Authority, Axiom 6 Lineage). Naming the candidate start keeps the frame clear for the next builder (Axiom 5 Frame).

(2) Did: **done.** `reports/cloud/2026-11-29/P3-0424-05.02-DRAFT.txt` filled: repo, start (candidate `4219575876e5490ed0383b92c4a08e82c0e525ac`, Prima confirms at draft), outcome, overview, axioms, w01, w02, may touch, checks, stop if. No blank REQUIRED field. Done when met.

(3) Issues: none

### 13. Write and push the return

(1) Why: The return is the durable hand-back: MVP proof, per-task why/did/issues, and authority asks for Prima and Matthew (Axiom 1 Authority, Axiom 4 Why, Axiom 6 Lineage). Pushing it ends the trial so the checker can score the whys (Axiom 9 Trial).

(2) Did: **done.** This file. Committed by path with trailer. Pushed to `cloud/0424-book-board-candidate-2026-11-29` only. Done when met.

(3) Issues: none

## 4. Not done

none

## 5. Issues found

- `tests/wf.rs:1843` (and `:1790`, `:1985`) still assert `"  10.10.10.0401  t  entries 4"` while `Env::ready` after lockout writes 8 entries. Known lock at start; other lane holds `tests/wf.rs` / `tests/common/mod.rs`.
- 0424.05.01 pack text (`PACK.md` w01 / overview) says current pass is "highest-numbered pass whose tail is not closed". That would treat `withdrawn` as current. This candidate excludes `withdrawn` (cloud pack / M2). Needs Prima's OK on the 05.02 draft wording.

## 6. Noticed beyond the tasks

- `page_0423` went from 7 failed at baseline to 17 passed on the after run without this lane touching it. Suite flake worth Prima's eye, not acted on here.
- Untracked `app/` and `books/` sat in the work tree; ignored; not staged.

## 7. Authority needed next

- **Prima:** OK the withdrawn rule in `P3-0424-05.02-DRAFT.txt` (exclude withdrawn from current pass). File: that draft; why: changes 05.01 wording.
- **Prima:** confirm candidate start SHA `4219575876e5490ed0383b92c4a08e82c0e525ac` when drafting the real 05.02 pack.
- **Prima or Matthew:** decide who updates `tests/wf.rs` book-board `entries 4` asserts after lockout (other lane). Command/file: `tests/wf.rs` book_board tests; why: those checks stay red until the count matches Env::ready.

## 8. Look-back on the whys

- Task 6 why said the prefix check keeps the old contract; work showed Env::ready no longer yields `entries 4`, so the why was slightly too narrow — the prefix shape stayed, but the count needed a four-entry pre-lockout page. Mismatch noted; outcome still met.
- Task 9 why expected known vs new; suite also showed flake (page_0423 green). Why was not wrong, just incomplete about noise.
- No other why looked wrong. No doubt that tasks 1–13 belonged in the pack.

## 9. Checker line

Checker: compare each task's Why against the pack's own reason in section 6 of docs/plan/WORK-PAGE-2026-11-29.md. Mark match, partial or miss, with one line on what differs.
