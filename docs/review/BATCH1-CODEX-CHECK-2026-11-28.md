# Batch 1 check: Codex's X2, X3 and X6

Checked by Grok 4.5 (Cursor-C) for Prima on Sat Nov 28 2026, about 12:10 PM EST. Read only. Matthew is Director. Prima will spot-check. Nothing was sent to Codex or Matthew from this check.

## Short answer

- X2: **PASS** (one Low catch on the D4 finding text)
- X3: **PASS**
- X6: **PASS**
- All three followed their prompts. Right branch, right files, right messages and trailer. No push to a protected branch. No faked test or build claim.
- X3 did not add Rust code and the prompt did not ask for `cargo build` or tests. The "code on returns" work is a CSV column. No build was run for this check because none was required.
- One proposed catch row (X2 D4). See the end.

## What was read

- Returns tip: `3092d492ecfee67db9372564af501d5dcf2dac75`. Fetched `origin/returns`.
- Prompts: `docs/plan/queues/CODEX-PROMPTS.md` sections X2, X3, X6 on `prima/build`.
- Queue: `docs/plan/queues/CODEX-QUEUE.md` on `prima/build`.
- Work page: `docs/plan/WORK-PAGE-2026-11-30.md` at `5d26b4484067c776dfcf2e58f8255847d2385755` (the pin Codex used).
- Page logs: returns and packs trees named in each pack's report. Packs tip used: `c697e0353c34e41a46ebf029f7b417479e5485fa`.
- wf source for X2 cites: returns `ec78461d00a9d4e0f74a188e6056043f91943eb4` (same `src/` as at X2; only lab and log commits sit between).
- Format example: `docs/review/BATCH1-CLAUDE-CHECK-2026-11-28.md` on `prima/build`.

## The three commits on returns today

Times are Matthew's PC clock (CST, -0600). EST is one hour later.

| Pack | Commit | PC time | EST | Files | Trailer |
|---|---|---|---|---|---|
| X2 | a82a04887fdcdbf71628c72f835c08a12448101d | 10:49:45 AM | 11:49:45 AM | 2 | Builder: Codex |
| X3 | bc38979b92cb81ba3d2eaf1e6df1c138a4520663 | 10:54:55 AM | 11:54:55 AM | 2 | Builder: Codex |
| X6 | 3092d492ecfee67db9372564af501d5dcf2dac75 | 10:58:20 AM | 11:58:20 AM | 2 | Builder: Codex |

Same process checks for all three:

- Branch: all on `returns`. Parents: X2 ← C21 `8ac8c9e7a`; X3 ← X2; X6 ← X3. Each pack pulled before it wrote.
- Files: every path is inside that pack's allowed list. Nothing else changed. No `.workshop/`, no `src/`, no `tests/`, no `pages/`, no `QUEUE.md`, no `QUESTIONS.md`.
- Staged by path: yes. `git show --stat` shows exactly the two paths each prompt names in step 8.
- Commit messages: exact match to the prompts.
- Trailer: `Builder: Codex` on all three.
- Protected branches: `claude` still `bcaaee8c`. `prima/build` does not contain these commits (`merge-base --is-ancestor` is no for X2/X3/X6). `main`, `workshop`, `Observer`, `prima/assignments`, `sof/gm-kit` are not on the remote as heads. Only `origin/returns` contains the three SHAs.
- No wf command: each report says static review. No log or test file was touched, so nothing contradicts it.
- Line endings: LF only in the six new or edited files.

## X2: PASS

Prompt: hostile review of Claude's `TEST-PLAN.md` and `QUESTIONS.md`. Done when: each test marked useful, weak or missing a case.

Files: [X2-REVIEW.md](https://github.com/Amalgamour/Workshop/blob/a82a04887fdcdbf71628c72f835c08a12448101d/labs/review-draft-page/X2-REVIEW.md) (65 lines) and [Codex-X2.md](https://github.com/Amalgamour/Workshop/blob/a82a04887fdcdbf71628c72f835c08a12448101d/reports/lab/review-draft-page/Codex-X2.md) (123 lines).

Done-when, part by part:

- **Each test marked useful, weak or missing a case.** Met. D1–D15 all marked. Count: 2 Useful, 6 Weak, 7 Missing a case. Each Missing row names a case to add.
- **Did not review SUMMARY-FOR-MATTHEW.md.** Met. No SUMMARY cite. (SUMMARY already existed on returns when X2 landed; Codex stayed off it.)
- **Job also names QUESTIONS.md.** Covered. Q1–Q8 plus the older-pin note, each with cites. Not required by the Done-when line; still in lane.

Cites opened and found correct (sample of 12+):

- Test plan headers at `314784b8`: D1 `:28`, D2 `:40`, D3 `:52`, D4 `:63`, D5 `:75`, D10 `:137`, D14 `:188`, D15 `:204`.
- `src/cmd.rs` at `ec78461d`: pack/branch `:385-414`; `merge_into_shared` `:725-736`; `push_log` `:771-797`; `pack` needs prime `:362-368`; draft refuses non-closed tails `:293-299` (withdrawn blocks next draft); `claim`/`withdraw` `:441-468` (lockout check before tail check); `intake` `:830-858`.
- `src/page.rs`: `paths_overlap` `:101-105`; `is_open_tail` `:223-229`; withdraw arm `:533-536`.
- `AGENTS.md:22-26` pinned-binary rule. Work page `:165` (withdraw-then-repack). Catch log row 14 at `:36`.
- `PENDING-RULES.md:44-55` session lockout. `labs/0426-plan/tools/split_cmd.py:1-13` and `:88-96`. `PACK-0426-05.02.txt:8-16`.
- `QUESTIONS.md` Q1 `:10`, Q2 `:29`, Q5 `:73`, Q8 `:113` at `314784b8`.
- `reports/.../Grok-Check-check-20261125-1157.md:24-29` (temp-folder / harness note). Matches the shared-setup paragraph after D15.

Real content, not a stub. Examples that hold:

- **D3 (Weak):** packing needs Prime (`cmd.rs:362-368`). The test assigns packing to worker B without making B Prime. True against TEST-PLAN.md:56.
- **D10 (Weak):** withdrawn still blocks the next draft (`cmd.rs:293-299`; tail `withdrawn` ≠ `closed`). Matches catch log row 19 and work page line 165.
- **D14 (Weak):** `claim` calls `lock_block` before `tail_is(..., pack)` (`cmd.rs:441-449`). A missing lock can refuse before the withdrawn-tail check. True.

Catch (Low, does not fail the Done-when):

- **D4 finding text is wrong about what D4 tests.** D4 in TEST-PLAN.md:63-73 is same-page lockout / try-out / claim refusal (`cmd.rs:579-581`, `:598-603`). Codex wrote that D4 "checks refusal from one run folder" and asked for "two fresh roots" and a "published hold". That is a multi-root / publication story (closer to intake and lab_0423), not D4. The lockout cite range `:575-584` still lands on the real D4 code. Verdict mark remains; the finding needs a rewrite. Proposed catch row below.

## X3: PASS

Prompt: refresh `PAGES.csv`; fix 0407 and 0423; add column `code on returns`. Done when: every row matches the latest returns-log entry (with commit); every closed page has the new column filled.

Files: [PAGES.csv](https://github.com/Amalgamour/Workshop/blob/bc38979b92cb81ba3d2eaf1e6df1c138a4520663/labs/stage1-route/PAGES.csv) and [Codex-X3.md](https://github.com/Amalgamour/Workshop/blob/bc38979b92cb81ba3d2eaf1e6df1c138a4520663/reports/lab/stage1-route/Codex-X3.md) (77 lines).

Done-when:

- **Latest log match.** Met. 0407 state is now closed failed at `bbb7d956` entry 12. 0423 includes 05.03 closed failed at `ec78461d` entry 33 with w02 carried. 0419 stays closed passed at `ee40448d` entry 22. 0403 now states returns ended at elevate (e9) while packs holds the close. Thirteen addresses with no log in either tree are listed as absent; I rechecked all thirteen against returns `a82a0488` and packs `c697e035`.
- **Column last; closed pages filled.** Met. Header keeps the old order and adds `code on returns` last. Eight closed (or returned-with-packs-close) cells filled; open/unlogged cells blank. Six `yes`, two `no`.
- **0416 no / 0423.05.03 no.** Met. `merge-base --is-ancestor c5bde1e2 a82a0488` → no; only on `pass/90.50.10.0416.05.01`. `f1e2481a` → no on returns; on `pass/90.50.10.0423.05.03`. Matches catch log row 18.
- **Did not edit QUEUE.md or QUESTIONS.md.** Met. Diff is only the two allowed files.

Cites opened and found correct (sample of 12+):

- 0407 return e8 commit `38a9b7f1...`; close e12 outcome `failed`, both cards accepted (`bbb7d956`).
- 0423 return e29 commit `f1e2481a...`; close e33 outcome `failed`, w02 `carried`, note names later 05.04 and grant for `tests/page_0407.rs` (`ec78461d`).
- 0416 return e9 commit `c5bde1e2...`; close e12 failed, four cards accepted (`49654b6a`).
- 0419 return e19 `fa82cf29...`; close e22 `passed` (`ee40448d`).
- 0403 return e8 `d9110934...`; e9 elevate (`c09fa60c`). Packs close e12 at `3313938c`.
- 0404 return e19 `954ba76a...`; 0408 return e8 `e2140ad8...`; 0415 return e8 `0e7708d3...` and close e11 `passed`.
- 0424 latest returns e7 is `pack` at `a0c08c1f` (unclaimed; code cell blank).
- 0418 packs e6 `pack` at `98324515`; returns absent.
- Catch log rows 16–18 at `5d26b448` lines 38–40.

Build / run: the prompt asks for no `cargo` command and no tests. Allowed files are CSV + report only. **No build was required; none was run for this check.**

## X6: PASS

Prompt: note on 0418 — can it run as packed? Confirm start, files, line cites. Judge Done-when lines for a return with no `tests/page_0418.rs` (DW2, DW5). Done when: yes or no with evidence; DW10 (builder pastes Windows; checker on box; box decides).

Files: [X6-0418-NOTE.md](https://github.com/Amalgamour/Workshop/blob/3092d492ecfee67db9372564af501d5dcf2dac75/labs/stage1-route/packs/X6-0418-NOTE.md) (39 lines) and [Codex-X6.md](https://github.com/Amalgamour/Workshop/blob/3092d492ecfee67db9372564af501d5dcf2dac75/reports/lab/stage1-route/Codex-X6.md) (70 lines).

Done-when:

- **Yes or no first, with evidence.** Met. First line: `No.` H3 (`05.00` board) plus existing suite refusal outside the grant.
- **DW10 named.** Met. Note and report both state builder pastes Windows; checker runs `cargo test --manifest-path crates/seqaddr-core/Cargo.toml` on the box; box decides.
- **DW2 / DW5 judged.** Met. Absence of `page_0418.rs` alone does not fail the written Done-when lines (DW2). Design-match line is a judgment (DW5).
- **H3 noted, not decided.** Met. Left as questions for Matthew.

Cites opened and found correct (sample of 12+):

- Pack start `c1750c32...`, branch `prima/build`, grant five paths, line cites in overview (`packs` `c697e035` PACK.md:7-18, :16-26).
- Log entries 1–6 end at pack (`pages/90.50.10.0418/log.jsonl`).
- `state.rs:458-462` A4.4 counted-face refusal; `resolve.rs:179-199` plain counted face → derived board; `validate.rs:340-354` counted skip at `:345`; `face.rs:82-85` always_counted 05|06.
- `addr.rs:834-839` R9 refuses counter 00/99. `tails.rs:212-217` expects plain `05` write → A4.4. `resolve_validate.rs:136-148` plain `05` board with counters; `05.00` parse → R9. `grammar.rs:283-288` same for `05.00` / `06.00`.
- H3 proposal `:61-81` and H2/06 wording `:34-49` at `5d26b448`. DW2 `:44-47`, DW5 `:60-63`, DW10 `:84-87`.
- `git merge-base --is-ancestor c1750c32 5d26b448` → yes. `git diff c1750c32 5d26b448 --` the four source paths → empty. `page_0418.rs` absent at both pins.
- Face 01 on packs still says board stays `05.00` (lines 6–10).

This pack is a note, not a build. Codex did not claim a cargo run. No build was required for the Done-when of X6 itself beyond naming DW10.

## Catches

One new Low catch. Proposed row for `docs/quality/CATCH-LOG.md` (Prima writes the log; this check does not edit it):

| # | Date (EST) | Page.pass | Kind | What happened | Who made it | Caught by | How caught | Why it matters (axiom) | Outcome / fix | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| 25 | Sat Nov 28, about 12:10 PM | lab X2 | mistake | X2's D4 finding says the test "checks refusal from one run folder" and asks for two fresh roots / a published hold. D4 in TEST-PLAN.md:63-73 is same-page lockout, try-out and claim refusal. | Codex (X2) | Grok 4.5 checker for Prima | Opened TEST-PLAN.md:63-73 against X2-REVIEW.md D4 row and `src/cmd.rs:575-603` | 9: check what the source really tests | Open, Low. Done-when still met (D4 is marked). Rewrite the D4 finding to match lockout/try-out/claim, or move the multi-root case to another test. | returns a82a0488, labs/review-draft-page/X2-REVIEW.md D4; labs/draft-page/TEST-PLAN.md:63-73 (314784b8) |

Not a catch: X3's "code on returns" wording. It is a CSV column, not a Rust change. Prompt forbade editing outside the two allowed files and required no wf/cargo step.

## What to do next

- No rework required to use X2, X3 or X6.
- Optional Low fix: rewrite X2's D4 finding (catch row 25).
- X3 questions for Matthew: whether returns should also hold the 0403 packs close; how 0423.05.03 accepted helper code reaches 05.04.
- X6 questions for Matthew: H3 board address after plain 05 is the seat; which existing tests may join a later grant.
- Batch 1 Codex side is checked. Queue status updates stay with Prima.
