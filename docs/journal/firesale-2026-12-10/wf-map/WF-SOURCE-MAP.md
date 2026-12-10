# WF source map

Date: 10 Dec 2026. Branch: `firesale/wf-source-map-2026-12-10`. Base: `cursor/wf-work-session-2026-12-09` at `180d292a`.

This file tells you where each `wf` behavior lives, in plain words. You can change the tool yourself if you open the file named here.

The program is the Rust crate `wf` in this folder. `labs/0703/` is a sample lab. It is not the tool.

The log is the only stored truth. Every other page file is a view printed from the log. People do not edit page files. They run `wf`.

Line numbers are from this base. A later edit can move a line by a few. Search for the function name if a number has drifted.

Decisions are named only when the code or a doc on this tree says so. Newer rows in `docs/design/DECISIONS-INDEX.md` on `prima/build` win over older docs when the two disagree. This map does not change code.

Phases still to land in this same file: command walk-throughs, the data map from a practice run, the test map, dead code, one extra section, then a summary at the top.

## How a command starts

`src/main.rs` is 11 lines. It reads the arguments and calls `wf::run`. On an error it prints `wf: …` and exits 1.

`src/lib.rs` function `run` (line 147) is the front door.

1. The first word is the command. No word means help.
2. Flags are `--name value`. A flag with no value is stored as empty. `Args` is lines 67–97.
3. The root folder is `WF_ROOT`, or the current folder.
4. Who you are is `--as`, or the env var `WF_AS`.
5. `help` and `--help` print `HELP` (line 28) and stop.
6. `re-pack` and `repack` are refused. The message cites D157 (line 157).
7. `builder-prompt`, `work`, `build`, `show`, `board`, `init-page`, `init-blank`, and `intake` leave `run` early. They do not share the later match.
8. Every other command needs a page address. The page folder is `<root>/pages/<address>/`. It must already have `log.jsonl`.
9. A command that writes takes the page lock first (`Lock::take`, line 103). Read-only commands do not. `writes` is lines 131–140.
10. The page is loaded by replaying the log (`Page::load`).
11. If a view file was hand-edited, a write is refused. `verify --fix` can reprint views. `check` takes its own lock later, after the checks run.
12. The command name is matched (lines 291–314). An unknown name says `unknown command`.
13. After a successful write, `render::write_after_append` reprints the views.
14. If the command returns an error after the log was updated, `run` still tries `render::write` (lines 316–319) so the views catch up, then the error is returned.

`Lock` (lines 99–128) creates `pages/<address>/.wf-lock` with create-new. It retries for 5 seconds. Dropping the lock deletes the file. Two `wf` processes on one page wait, then one is refused.

## Pass tails, in one picture

A pass number is 01 through 98. R9 refuses 0. After 98 the message says ask Prime (QD16). Both strings are in `src/cmd.rs` `pass_number_ok` (lines 150–158) and again in `src/page.rs` `order` (line 440).

The log tail moves like this. `src/page.rs` `apply` (line 500) is the fold. `order` (line 409) is the rule that refuses a step out of sequence.

| Log tail | Meaning | What may come next |
|---|---|---|
| (no pass) | Not drafted | `draft` |
| `draft` | Fields saved, not sealed | `draft` again, or `pack` |
| `pack` | Sealed. Not issued yet, or issued and waiting | `issue`, `claim`, or `withdraw` |
| `open` | Claimed | `return`, `return-refused`, or `unclaim` |
| `return` | Return filed | `check` |
| `review` | A check was filed | `check` again only after a fail, or `signoff`, then `close` |
| `closed` | Done | A new draft on a later number |
| `withdrawn` | Prime took back a packed pass that nobody claimed | A new draft. The old number stays in the log |

Display words are not the log tail. `src/status.rs` `display_tail` (line 29): log tail `pack` with an issue entry prints `ready`. Log tail `pack` with no issue prints `packed`. Status, show, and the board use that split. The log itself stays `pack`.

Open tails that still hold files: `pack`, `open`, `return`, `review`. `Pass::is_open_tail` (line 237). `closed` and `withdrawn` do not hold files.

## 1. Module by module

### `src/main.rs`

What it does: starts the program.

Main function: `main` (line 5).

Commands: every command, because every command starts here.

Rulings: none named in this file.

### `src/lib.rs`

What it does: parses arguments, picks the command, takes the page lock, loads the page, and reprints views.

Main pieces:

- `HELP` (line 28). The text of `wf help`.
- `Args::parse`, `flag`, `req` (lines 72–97).
- `Lock` (line 101). The short `.wf-lock` file. This is not the session lockout in the log.
- `writes` (line 131). Which commands append the log.
- `reprint_views` (line 143). Tests call this to print views the way a write would.
- `run` (line 147). The front door, described above.
- `need_who` (line 323). A write with no name is refused.

Commands: all of them. `work`, `build`, `show`, and `board` are sent to their own modules before the shared page path.

Rulings: D157 on the refused `re-pack` command (line 157). The help text names t300u, t301u, t401u as examples of refs and the shared returns branch.

### `src/log.rs`

What it does: reads and appends `log.jsonl`. One JSON object per line. Each line stores `prev`, the sha256 of the line before it. The first line uses `"0"`. An edit to an earlier line breaks the chain.

Main functions:

- `Event` (line 14). seq, time, actor, role, kind, data.
- `sha` (line 23) and `short` (line 28). `short` is the first 12 hex characters.
- `now` (line 33). Unix seconds. `WF_NOW` overrides it for tests.
- `iso` (line 46). UTC text like `2026-11-17T17:55:00Z`.
- `read` (line 62). Refuses a missing newline, a half-written last line, a broken `prev`, or a wrong `seq`. It does not rewrite the file.
- `append` (line 96). Writes one line plus a newline in one buffer, then syncs the file. The first create also syncs the folder.
- `Res` (line 11). Almost every error in wf is `Result<T, String>`.

Commands: every command that loads or writes a page. `Page::load` calls `read`. `Page::add` calls `append`. `init-page` and `init-blank` call `append` directly for the first line.

Rulings: none named in this file. The chain is the tool's way of keeping axiom 6 (the record is not quietly rewritten).

### `src/page.rs`

What it does: the page in memory. Nothing here is a second store. `load` replays the log. `add` checks order, appends one line, and folds that line in.

Main types:

- `FACES` (line 8). `00` through `08`.
- `Face` (line 11). version, the log entry that wrote it, and the text.
- `Pass` (line 23). One 05.NN: tail, draft fields, pins, pack, claim, return, check, signoff, close, issue.
- `Hold` (line 41). The session lockout. Not the `.wf-lock` file. A `session` of `issue` is D158 (comment on line 47): one lock covers draft, pack, and issue.
- `Elev` (line 52). A question sent up, and its answer if any.
- `Page` (line 62). Address, title, person, prime, grant, faces, passes, elevations, findings, halt, hold, page-set.

Main functions:

- `inside` (line 106) and `paths_overlap` (line 111). Grant and may-touch checks.
- `check_addr` (line 117). Letters, digits, dot, dash, underscore. No `..`. This is the loose check. Work-address rules live in `addr.rs`.
- `done_when_lines` (line 124). Text after `done when:` on face 01.
- `lock_face` (line 189). Face 01 needs a 01 lock. Face 04 needs a 04 lock. Faces 02, 06, and 08 need whatever lock the worker already holds.
- `face01_drift` (line 199). Face 01 no longer matches the text pinned at pack.
- `is_full_hash` (line 218). A commit must be 40 or 64 lowercase hex characters.
- `Page::load` (line 247), `pass` (line 257), `last_closed` (line 268), `add` (line 278).
- `lock_block` (line 291). Refuses work when the lockout is missing or held by someone else. An `issue` session skips the per-face check (D158).
- `order` (line 409). The sequence rules. Unknown kinds, a second init, a halt while a pass is open, a claim while another claim is open, a check with no verdict, a close with no signoff.
- `apply` (line 500). Folds one accepted entry into `Page`.

Entry kinds the log may hold (`KINDS`, line 211): init, prime, grant, face, draft, pack, issue, claim, unclaim, withdraw, return-refused, return, check, signoff, close, elevate, answer, finding, halt, resume, lockout, release, pack-delegate, override-decline, page-set.

Commands: every command that loads a page. `order` is the shared gate. The command functions in `cmd.rs` check the same tails again before they call `add`.

Rulings: D158 on the issue-session hold (line 47). R9 and QD16 on pass numbers (line 440).

### `src/cmd.rs`

What it does: the commands that write, and `check`. Each one checks the role, then appends to the log. `build` and `work` call these functions. They do not invent a second pack or claim.

Helpers you will touch often:

- `why_ref` (line 53). `--why` and `--note` need a reason and a `(ref)`, both non-blank. The example in the error is `why (t275u)`.
- `must_be` (line 83). Only the named prime, or only the person.
- `not_halted` (line 89). Draft, pack, and claim stop on a halted page.
- `fields` (line 170). `key: value` lines. A line that starts with a space continues the previous key.
- `pass_number_ok` (line 151). R9 and QD16.
- `PACK_MISTAKES` (line 21). Printed into the pack. Cites D157. No `wf re-pack`.
- `OUTCOMES` (line 18). passed, failed, blocked, needs-authority.
- `jobs_not_done` (line 71). A job whose first word is need, blocked, declined, or partly-done.

Commands in this file:

| Function | Line | Command | Who |
|---|---|---|---|
| `halt` | 102 | `wf halt` | Prime or the person. Refused while a pass is open. |
| `resume` | 114 | `wf resume` | Prime or the person. |
| `init_page` | 204 | `wf init-page` | The person named in `--person`. |
| `init_blank` | 237 | `wf init-blank` | Sub-lead, door prime, or door person. D153 blanks. |
| `set_prime` | 297 | `wf set-prime` | Person or current prime. Needs `--ref`. |
| `grant` | 304 | `wf grant` | The person. |
| `face_write` | 317 | `wf face-write` | Prime writes 01, 02, 04 (goals, decisions), 06, 08. The person appends 04 responses. 00, 03, 05 are printed, not written. |
| `draft` | 349 | `wf draft` | Prime, or a page-set sub-lead. Needs a 06 note newer than the last close. |
| `pack` | 465 | `wf pack` | Prime, pack-delegate, or page-set sub-lead. |
| `claim` | 565 | `wf claim` | A builder. First claim wins. The pass must be issued. A sub-lead may not claim. |
| `issue` | 590 | `wf issue` | Prime or page-set sub-lead. Log only. It does not publish. |
| `builder_prompt` | 619 | `wf builder-prompt` | Anyone. Read only. |
| `unclaim` | 635 | `wf unclaim` | Prime only. Needs `--why`. This is D160 in the decisions index. The function itself does not print the number D160. |
| `withdraw` | 648 | `wf withdraw` | Prime. Packed, no claim. Tail becomes withdrawn. |
| `lockout` | 780 | `wf lockout` | Any named worker. Faces 01, 04, or 05. `--session issue` is the only session word (D158). |
| `try_out` | 803 | `wf try-out` | Read only. Says whether the lockout would refuse you. |
| `release` | 823 | `wf release` | The holder, or an override by the book's prime or the person. |
| `parse_return` | 876 | used by `return` and by `wf work` | Checks the return text. |
| `ret` | 979 | `wf return` | The claim holder. |
| `publish_pack` | 1121 | `wf publish-pack` | Prime or a page-set sub-lead. A pack-delegate may not. Git only. No page lock (see `writes`). |
| `intake` | 1144 | `wf intake` | Prime. Copies new log lines from the returns branch. |
| `check` | 1264 | `wf check` | A checker who is not the builder, and not the issuer. |
| `signoff` | 1355 | `wf signoff` | Prime. Not a pack-delegate. |
| `close` | 1413 | `wf close` | Prime. Not a pack-delegate. D141 and D156 are named in the pack's close line (line 521): "Prime only (D141; D156)". |
| `override_decline` | 1448 | `wf override-decline` | Prime or the person. |
| `elevate` | 1460 | `wf elevate` | Anyone may send to prime. Only Prime may send to person. |
| `answer` | 1470 | `wf answer` | The person the elevation was sent to. |

`pack` details worth knowing before you edit it:

- Required draft fields (`REQUIRED`, line 20): outcome, repo, start, may touch, checks, stop if, done-when.
- At least one job (`w01: …`).
- May-touch paths must sit inside the page grant. The return file path is allowed even when it is outside the grant.
- `check-tier: light` is D159 (`may_touch_allows_light`, line 670). Light means docs-only, or one small path that is not under `src/` or `tests/` and is not a `.rs` file. A check is still run. It is not skipped.
- Overlapping may-touch with another open pass is refused unless `--overlap-ok NN --why "… (ref)"`.
- Pins of faces 04, 06, and the last closed 05 must still match. A stale pin means write a new 06 note and redraft.
- The start commit is resolved with git.
- Default branch is `pass/<page>.05.NN`. `--branch returns` is the shared branch (t401u, comment line 504).
- Template version: `pack_templates` (line 450). A draft may name 1, 2, 3, 4, or 5. A blank field is recorded as `5` (lines 452–453). The comment on lines 446–449 still says a plain draft records `4`. The code wins until that comment is fixed. See the question at the end of this section.
- Hashes of `AGENTS.md` and `PROMPT.md` are stored on the pack entry (t373u, comment line 543). If the agents text matches the latest released copy, no new `AGENTS.md` is printed (t378u, comment line 547).

`check` details:

- Refuses the builder and the issuing sub-lead (axiom 9, independent check).
- `--dry-run` prints the report and writes nothing.
- Commands come from the pack `checks` field, split on `;`. `--raise-full` uses `full-checks` instead.
- At least one command must run. The error says never skip check (line 1303). That is D159's "never zero check", in the code's words.
- Checks run in a git worktree of the returned commit, without holding `.wf-lock` (`writes` says check is false). After they finish, check takes the lock, reloads, and refuses if the pass changed.
- A second failed check appends an elevate to prime (line 1348).
- The report uses the packed done-when, and notes face 01 drift.

`signoff` details:

- Outcome must be one of the four words.
- `passed` needs a check verdict of `pass`.
- `passed` also refuses unfinished jobs unless each is named in `--cards`, and refuses an unanswered elevation to the person, and refuses face 01 drift unless `--note` has a reason and a ref (`refuse_passed`, line 1208).
- Card words (`CARD_WORDS`, line 17): accepted, carried, discarded, candidate.
- A declined or partly-done job defaults to `carried` even on a passed outcome (comment Q8, line 1380).

`close` details:

- Re-runs the passed-signoff refusals.
- Refuses a passed close if face 01 changed after the signoff entry (line 1426). A note stored for something else does not cover that.
- The signer must have been prime at the signoff entry (`prime_at`).
- Writes a close record from `templates/close.txt` and stores its hash.

`return` (`ret`) details:

- Branch, file, and commit must match the pack.
- The commit must be on the branch and must descend from the pack start.
- Changed paths outside may-touch are refused. The return file itself is allowed.
- A refusal is still logged as `return-refused` (the pass stays `open`).
- A job that is not `done` is elevated to prime.
- `--push` merges onto the shared branch first (t401u, t402u, comment lines 1038–1040).

`init_page` calls `addr::check_work` unless `--system` and `--system-ref` are both set (lines 207–210). `--system` alone is refused.

Rulings named in this file: D141, D156, D157, D158 (via lockout session), D159, R9, QD16, t275u (example), t373u, t378u, t401u, t402u, t416u (design review line on template 4 and 5 returns).

Question for Matthew (do not treat this map as a ruling):

- Question: When a draft has no `templates:` line, should the pack record version 4 or version 5?
- Why it matters: Version 5 returns must use the why-block (`why`, `status`, `did`, `issues`). Version 4 returns use `done`, `need`, or `blocked` as the first word. `wf build` does not write a `templates:` line (`write_pack_file` in `src/build.rs`). The running code then records `5` (`pack_templates`, `src/cmd.rs` lines 452–453). The comment above that function still says a plain draft records `4`. An older return on this tree also describes the blank default as 4.
- Options: Leave the code at 5. Or change the blank default back to 4 and keep 5 only when the draft names it.
- Suggested default: Leave the code at 5 for this branch, because that is what runs today. Fix the comment so it matches the code. Do not change the default in a doc-only pass.

### `src/build.rs`

What it does: `wf build`. An interactive Prime session. It asks questions, writes a draft file, then calls `draft`, `pack`, and `issue`.

Main functions:

- `run` (line 39) and `run_with` (line 44). Sign-in, page, lock, clean views, then `must_may_prime_work`.
- `build_session` (line 99). The steps, in order.
- `ensure_faces` (line 213). If 01 or 04 is empty, it asks and writes them. It also writes a short 06 note when 06 is empty.
- `ensure_06_note_for_draft` (line 161). If 06 is not newer than the last close, it asks for a 06 note before the draft. Same rule as `cmd::draft`.
- `ask_overview` (line 326) and `ask_task_items` (line 472). The pack fields and the jobs. Kinds: build, write, prove, judge. A closing `note` item is added for you (line 515).
- `write_pack_file` (line 545). Writes `<root>/.workshop/build-draft-05.NN.txt`. This file is not a page view. It is the draft `wf draft --file` reads.
- `seal_and_issue` (line 594). Holds face 04 and calls `cmd::draft`. Holds face 05 and calls `cmd::pack`, then `cmd::issue`.
- `held_start` / `held_end` (lines 645 and 660). Lockout reason `wf build session`, then release. On error, `release_wf_build_session_hold` (line 182) releases that same reason if this person still holds it.
- Publish: if the kit repo's current branch is `packs`, it tries `publish_pack`. Otherwise it says publish was skipped (lines 632–641).

Commands: `wf build` only. The real writes are `cmd::face_write` (through `prime_face_write`), `cmd::draft`, `cmd::pack`, `cmd::issue`.

Rulings: none named in this file. It inherits D153 (who may prime-work), D157 (no re-pack, via the pack text), D158 (separate lockouts, not one issue-session lock), and the template default question above.

### `src/work.rs`

What it does: `wf work`. An interactive worker session from claim through return.

Main functions:

- `run` / `run_with` (lines 19 and 24). Name, role, page. The role text is checked for bad characters. It is not checked against the log.
- `resume_pass` (line 134). An open claim in your name.
- `next_ready` (line 126). Lowest pass whose tail is `pack`, that has an issue entry, and that has no claim.
- `session_path` (line 141). `<root>/.workshop/work-sessions/<page>.05.NN.json`. This is scratch. It is not the page log.
- `run_session_inner` (line 203). Lockout reason `wf work session` (or `wf work session resume`). Then `cmd::claim` if you do not already hold it. Then `ensure_branch`. Then one step per job.
- `do_work` (line 839). Document items: you type lines, and they are written into the file. Code items: you edit the file yourself and type `ready`.
- `note_questions` (line 1043). The closing note item.
- `build_return_text` (line 1195) and `file_return` (line 1282). Builds the return file, commits, and calls `cmd::ret`.
- `save_exit` (line 689). On `stop` or end of input, writes the session JSON and releases the lockout if you hold it.
- `ask_file_it` (line 801). `yes` files the return. Anything else can stop and save.

Commands: `wf work`. It calls `cmd::claim` and `cmd::ret`. It uses `work_item`, `why_first`, `git`, and `prompt`.

Rulings: D157 via `pack_typo_field` (line 1071) and `validate_pack_typo_answer`. Template 5 job lines are built when the pack's templates field is `"5"` (line 308).

### `src/work_item.rs`

What it does: turns pack job lines into steps `wf work` can show.

Main pieces:

- `ItemKind` (line 8). build/write, prove, judge, note, or other.
- `parse_items` (line 56). New shape is `kind: … | title: … | …`. Old shape is one line of text.
- `is_document_path` (line 182). A `.md` path is typed in the session. Other files are code: you edit them, then type `ready`.
- `may_touch_list` (line 190).

Commands: `wf work` only.

Rulings: none named.

### `src/why_first.rs`

What it does: the version 5 job block. The tool checks the shape. It does not grade whether the why is true (file comment, Q5).

Main pieces:

- `STATUSES` (line 7). done, partly-done, declined, need, blocked.
- `parse_job` (line 46). Needs `why:`, `status:`, `did:`, `issues:`.
- `require_pack_review` (line 113). The `pack review:` line on a version 5 return.
- `is_legacy_job` (line 125). The old `done - …` line. Version 5 refuses it.
- `draft_reason` (line 139).

Commands: `wf return` (through `parse_return`), `wf show` (pretty jobs), `wf work` (the answers it writes), `wf signoff` (status words).

Rulings: the file cites Q1 and Q5. t416u is checked in `parse_return`, not here. D157's blocking typo can rewrite a `status: done` into `status: need` in `apply_pack_typos` (`src/cmd.rs` line 962).

### `src/show.rs`

What it does: `wf show <page> <NN> [--full]`. Read only. No lock, no log line.

`run` (line 10):

- Needs a page and a pass. The pass must be packed.
- `--full` prints the return text, or `(no return filed yet)`.
- Without `--full`: tail (display word), up to 6 lines of the goal, each job, the git changed list, and the `proof:` line.

Commands: `wf show`.

Rulings: none named. It uses `display_tail`, so a packed-but-not-issued pass prints `packed`, and an issued pass prints `ready`.

### `src/status.rs`

What it does: the text of `wf status` and the signal list of `wf observe`.

Main functions:

- `status` (line 52). NOW strip, BOARD table, FEED of the last 10 log entries.
- `display_tail` (line 29). `packed` versus `ready`.
- `pass_next` (line 38). The "next:" line. Also used in refusal messages.
- `drift` (line 102). Face 04 or 01 changed under a live packed pass.
- `observe` (line 119). Many passes (4 asks why, 6 says halt advised), the same blocker again, two closes that did not pass, stalled hours, drift, unanswered elevations. It stops nothing.

Commands: `wf status`, `wf observe`. `pass_next` and `how_to_resume` are also used by halt and draft errors.

Rulings: the 4-pass and 6-pass lines match the old gravity note (decisions index D113 is still marked open). The code does not cite D113. Stall default is 24 hours, same as the board. WF-BOARD.md Q2 is pending. This file does not name that question.

### `src/board.rs`

What it does: `wf board`. Read only. No log entry, no view file, no lock, no git.

Main pieces:

- `COLUMNS` (line 25). Draft, Packed, Ready, Working, Waiting check, Checked, Closed. Side labels are body-shop words. The comment says this is build stage, pending WF-BOARD.md Q1.
- `STALL_HOURS` (line 37). 24. Pending WF-BOARD.md Q2.
- `run` (line 51). One page, or the book board when no page is given.
- `attention` (line 226), `page_board` (line 286), `card` (line 353), `book` (line 477).
- `CAP` (line 16). 40 lines. Person questions and the halt are not cut.

Commands: `wf board`.

Rulings: D152 in a comment (line 523): on a returned row, claimant and lock are different facts. The board omits a lock field when no lock holds. WF-BOARD.md Q1, Q2, Q3 are named as pending. t373u and t378u appear in the card's released-file lines.

### `src/render.rs`

What it does: prints every view file from the page in memory, and checks that the files on disk still match.

Main pieces:

- Template constants (lines 14–37). Current text and frozen copies: v1 (commit 8eb1fdb), v3, v4 return, v5. `TEMPLATE_VER` is `"5"` (line 37). That constant is the newest known version. `pack()` does not copy it blindly. See `pack_templates`.
- `AXIOMS`, `DESIGN`, `KIT_AGENTS` are compiled into the binary (lines 38–41).
- `packed_templates` (line 46). Picks agents, prompt, and return text from the pack's version. Unknown versions are refused.
- `fill` (line 64). Replaces `{{name}}` slots.
- `views` (line 500). The full set of files. See the data map (phase 3) for paths.
- `prompt`, `agents`, `return_template` (lines 298–310).
- `edited` (line 739). Missing, changed, or unreadable view files.
- `write`, `write_after_append`, `write_except` (lines 807–821). Atomic replace. A hash fault refuses the reprint (t373u, line 824).
- `hash_faults`, `stray_agents`, `rule_locks` (lines 232, 566, 581). t373u, t378u, t381u.

Commands: every write, `verify`, `observe` (rule locks and stray agents), `pack` (prompt text and link hashes), `check` (changed-file text in the report).

Rulings named here: t373u, t378u, t379u (links), t380u (in a test), t381u, t382u (comment, line 597), t386u (connections table), t400u and t401u (builder prompt), t416u (v4/v5 return).

### `src/git.rs`

What it does: the git calls. It runs the `git` program. It does not use a git library.

Main functions:

- `git` (line 9). `-C <repo>`, capture stdout, escape errors.
- `commit` (line 81). Resolve a branch name or a hash to a full hash.
- `changed` (line 159) and `parse_name_status` (line 115). Create, modify, delete, rename.
- `in_worktree` (line 190). A temporary checkout so `check` can run commands at the returned commit.
- `run_check` (line 218). One check command. Output is clipped later to 40 lines (`clip_check_out`, line 409).
- `worktree_snapshot` (line 271) and `paths_changed_since_snapshot` (line 358). `wf work` uses these so the return commit contains the files this session changed, not every dirty file that was already there.
- `commit_paths` (line 381). The paths `wf work` puts in the return commit.
- `worker_email` (line 64). A synthetic email when the repo has no identity. Used so a practice commit can still be made.

Commands: `pack` (start commit, remote URL), `return`, `check`, `publish-pack`, `intake`, `wf work` (branch and commit), `wf build` (only to see if HEAD is `packs`).

Rulings: none named in the header. t401u's shared branch is implemented in `cmd.rs`, using these helpers.

### `src/chars.rs`

What it does: one character rule for flags, names, and notes. The same characters are escaped when builder text is printed.

The file comment (lines 1–8) is the rule: refuse Unicode categories Cc, Cf, Zl, Zp, Co, Cn, plus Hangul fillers U+3164, U+115F, U+1160. A field that is only combining marks is refused. CR is never kept. A newline is kept only in face text, pack field values, and a multi-line builder document.

Main functions: `check_text` (line 236), `check_text_nl` (line 241), `escape_line` (line 273), `escape_text` (line 268).

Commands: every command that reads a name, a note, a path list, or prints log text. `status`, `observe`, `board`, and `show` escape. They do not reject.

Rulings: none numbered in this file. AGENTS.md states the same character rule.

### `src/prompt.rs`

What it does: one question at a time for `wf build` and `wf work`.

- `StdinPrompt` reads the terminal.
- `VecPrompt` feeds scripted answers in tests.
- `need_yes_no` accepts yes, y, no, n. `stop` ends the question with no answer. Anything else is asked again.

Commands: `wf build`, `wf work`.

Rulings: none.

### `src/addr.rs`

What it does: work-address rules for `DD.SS.BB.PPPP`. Copied so this crate does not depend on another crate. The file comment names `origin/prima/build` at `7c1c0bf1`.

Main functions: `desk_kind`, `axis_role`, `page_kind`, `band_head`, `check_work` (line 108).

`check_work` messages cite t413u and `seqAddr.md` line numbers (lines 97–104).

Commands: `wf init-page` (unless `--system --system-ref`). `render` uses `page_kind` and `band_head` when face 00 is a band door, so the stamp can list the band.

`page::check_addr` is the loose shape check. `addr::check_work` is the desk/shelf/book/page rule. Both must pass for a normal init.

### `src/page_set.rs`

What it does: a page-set grant on the band door. The file comment cites D153. A sub-lead may draft, pack, issue, and publish-pack inside the set. Close and signoff stay with Prime (D141, D156, enforced in `lib.rs` and `pack_delegate`).

Main functions:

- `is_band_door` (line 23). Address ends in `NN00`, and the page number is at least 0100.
- `book_addr` (line 36). The band door of a work page (`…NN00`). This is not the book identity page `…0000`. `cmd.rs` has a different `book_addr` for `…0000`. See phase 5.
- `assign_set` (line 217). Command `wf assign-set`. It is in the match in `lib.rs` (line 296). It is not in the `HELP` text.
- `must_may_prime_work` (line 112). Prime, or the sub-lead of a set that contains this page.
- `must_may_publish` (line 160). Who may `publish-pack`.
- `fold` (line 202). Replays a `page-set` log entry.

Commands: `wf assign-set`, `wf init-blank`, and the prime checks inside draft, pack, issue, publish-pack, and `wf build`.

Rulings: D153 in the file comment. D156 is the reading that publish-pack inside the set is allowed. The code allows it through `must_may_publish`. Close and signoff are still refused for a delegate in `lib.rs`.

### `src/pack_delegate.rs`

What it does: a person who may pack, and may not close, sign off, set prime, withdraw, grant, or publish-pack. The page Prime stays Prime.

Main functions:

- `may_pack` (line 12). Prime or the live delegate.
- `must_may_pack` (line 17). Also allows a page-set sub-lead.
- `refuse_if_delegate` (line 37). Called from `lib.rs` before signoff, close, set-prime, withdraw, grant, override-decline, and publish-pack.
- `set_pack_delegate` (line 115). Command `wf set-pack-delegate`.
- `check_entry` and `fold`. Replay and apply.

Commands: `wf set-pack-delegate`, and the refusal in front of the Prime-only commands. `wf pack` calls `must_may_pack`.

Rulings: the module comment states the limit. D141 and D156 are the close rule this limit protects. The file does not print those numbers.

## Which file to open

| I want to change… | Open |
|---|---|
| The help text | `src/lib.rs` `HELP` |
| Which commands take the `.wf-lock` file | `src/lib.rs` `writes` |
| The log line format or the hash chain | `src/log.rs` |
| What a log entry means, or the legal order | `src/page.rs` `apply` and `order` |
| A single command's checks and log data | `src/cmd.rs`, the function in the table above |
| The questions `wf build` asks | `src/build.rs` |
| The questions `wf work` asks | `src/work.rs` |
| How a job line becomes a step | `src/work_item.rs` |
| The version 5 why-block | `src/why_first.rs` and `templates/v5/` |
| What `wf show` prints | `src/show.rs` |
| What `wf status` prints | `src/status.rs` |
| The board columns | `src/board.rs` `COLUMNS` |
| The markdown files on the page | `src/render.rs` `views`, and `templates/` |
| What characters are refused | `src/chars.rs` |
| Which addresses `init-page` accepts | `src/addr.rs` `check_work` |
| Who a sub-lead may act for | `src/page_set.rs` |
| Who a pack-delegate may act for | `src/pack_delegate.rs` |
| How check runs git | `src/git.rs` `run_check` and `in_worktree` |

Templates live in `templates/`. `render.rs` compiles them into the binary. A wording change there is a new template version, not an edit of an old file, if you want old packs to stay byte-for-byte (axiom 6). AGENTS.md and README still say new packs record version 2. That sentence is older than the code. The code records 1–5 as named, and 5 when the draft leaves the field blank.
