# WF source map

Date: 10 Dec 2026. Branch: `firesale/wf-source-map-2026-12-10`. Base: `cursor/wf-work-session-2026-12-09` at `180d292a`.

This file tells you where each `wf` behavior lives, in plain words. You can change the tool yourself if you open the file named here.

The program is the Rust crate `wf` in this folder. `labs/0703/` is a sample lab. It is not the tool.

The log is the only stored truth. Every other page file is a view printed from the log. People do not edit page files. They run `wf`.

Line numbers are from this base. A later edit can move a line by a few. Search for the function name if a number has drifted.

Decisions are named only when the code or a doc on this tree says so. Newer rows in `docs/design/DECISIONS-INDEX.md` on `prima/build` win over older docs when the two disagree. This map does not change code.

## Summary

This is a plain-words map of the `wf` Rust source. It is so you can find each behavior and change it yourself. No file under `src/` was edited. No lock or guard was added.

### What landed

Six commits, then this one, on `firesale/wf-source-map-2026-12-10`, from `cursor/wf-work-session-2026-12-09` at `180d292a`.

| Commit | What |
|---|---|
| `e98cf8ca` | Phase 1. One section per `src` file: what it does, the main functions, the command that uses it, and the rulings the code or the docs already name. |
| `02254290` | Phase 2. Step-by-step call paths for `wf build`, `work`, `show`, `check`, `signoff`, and `close`, with file and line. |
| `a4ab2af8` | Phase 3. Every page file, plus the lock, the session scratch file, and the build draft. The examples are from a real run. |
| `738d6844` | Phase 4. Which tests cover which command, and the paths with no test. |
| `4a80bca8` | Phase 5. Dead code and duplication. Report only. |
| `ee2a8e8f` | Extra. A change cookbook: the function to open, and the test that should move. |

The same text is in `WF-SOURCE-MAP.html` in this folder, with a diagram of the modules.

### Tests

`CARGO_TARGET_DIR=target-builder cargo test -p wf --offline` exited 0. On this Linux machine, 384 tests passed and 0 failed. 75 of those are the unit tests inside `src/`. `tests/wf.rs` is 160. `tests/work_session.rs` is 23. One more test is in the source and did not run: `bracket_form_matches_a_heading_under_cmd` in `tests/page_0419.rs` is `#[cfg(windows)]`.

### Practice run

`docs/plan/wf-work/setup-practice.sh` built page `10.10.10.9091`. `wf work` as `bob` filed the return. `kim` checked it. `pri` signed off `passed` and closed it. `wf verify` said the log chain holds, 26 entries, head `6b8c8f44e2cd`. A second run, `wf build` on the no-pack kit, recorded template version 5 because the draft file has no `templates:` line. A third run stopped mid-job and left `.workshop/work-sessions/10.10.10.9091.05.01.json`. Those folders are gitignored. They are not in this commit.

### Findings

- A draft with no `templates:` line records version 5. The comment above `pack_templates` still says 4. See the question below.
- On a template 4 closing note, the session asks what you learned and does not put that answer on the return line. Template 5 keeps it.
- `WorkItem.size` is never read. The release build warns about it.
- `draft_reason` and `refuse_outside_set` are never called by a command.
- Two functions are both named `book_addr`. One means the book page `0000`. The other means the band door `NN00`.
- `wf help` does not list `assign-set`, `init-blank`, or `override-decline`. The commands exist.
- The comment on `override_decline` says the log kind is not seated. It is seated. A real run of the command writes the entry.
- `AGENTS.md` and `README.md` still say new packs record template version 2. The code does not.

### Questions for Matthew

Question: When a draft has no `templates:` line, should the pack record version 4 or version 5?

Why it matters: Version 5 returns must use the why-block. Version 4 returns use `done`, `need`, or `blocked` as the first word. `wf build` does not write a `templates:` line, so it gets this default. The running code records 5. The comment above the function still says 4. An older return on this tree also describes the blank default as 4.

Options: Leave the code at 5. Or change the blank default back to 4, and keep 5 only when the draft names it.

Suggested default: Leave the code at 5, because that is what runs today, and fix the comment so it matches. Do not change the default in a doc-only pass.

Question: Should a template 4 closing note keep the "what did you learn" answer in the return?

Why it matters: The session asks. The return line drops it. A checker cannot see it. Template 5 stores it as `why`. Packs from `wf build` are version 5 today, so those keep the answer.

Options: Leave the version 4 line short. Or add the learned text to that line.

Suggested default: Leave version 4. New interactive packs are version 5.

### Hardening ideas

These are notes only. Nothing was built. D139 already says sign-in is used now and is not secured. A later pass can secure it. This map does not add a lock.

- The name you type is the name the log stores. There is no key behind it.
- On `wf build` and `wf work`, the role word is checked for bad characters. It is not compared to a role in the log.
- `.wf-lock` is an empty file on one machine. It does not coordinate two computers. A later read trusts the log chain, not that file.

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

## 2. Command walk-throughs

Each step names the file and the line where that step starts. The line is the function or the branch, not every inner call.

Shared start for almost every command:

1. `src/main.rs:5` `main` collects arguments and calls `wf::run`.
2. `src/lib.rs:147` `run` reads the command word.
3. `src/lib.rs:150` root is `WF_ROOT` or `.`.
4. `src/lib.rs:151` the name is `--as` or `WF_AS`.

`build`, `work`, and `show` return from `run` before the shared page lock. `check`, `signoff`, and `close` use the shared path.

### `wf build`

No page argument. The session asks for the page.

1. `src/lib.rs:172` sees `build` and calls `build::run`.
2. `src/build.rs:39` `run` uses stdin. Tests call `run_with` (line 44) with a scripted prompt.
3. `src/build.rs:45` prints `Sign in.`
4. `src/build.rs:46` asks `Name?`. `src/chars.rs:236` `check_text` refuses a bad character.
5. `src/build.rs:48` asks `Role?` and checks the characters. The role word is not compared to the log. The variable is dropped at line 50.
6. `src/build.rs:52` asks `Which page?` until the address passes `page::check_addr` (`src/page.rs:117`). `stop` or end of input returns Ok and writes nothing.
7. `src/build.rs:67` the folder is `<root>/pages/<address>/`. Missing `log.jsonl` is an error.
8. `src/build.rs:71` `Lock::take` creates `.wf-lock` (`src/lib.rs:103`).
9. `src/build.rs:72` `Page::load` replays the log (`src/page.rs:247`, which calls `src/log.rs:62`).
10. `src/build.rs:73` `render::edited` (`src/render.rs:739`). A hand-edited view refuses the session.
11. `src/build.rs:81` `page_set::must_may_prime_work` (`src/page_set.rs:112`). You must be the page Prime, or the sub-lead of a set that contains this page. The returned word is the role stored on later log lines (`prime` or `delegate`).
12. `src/build.rs:83` `build_session`. If it returns an error, line 91 reloads the page and `release_wf_build_session_hold` (line 182) releases a lockout whose reason is `wf build session` and whose worker is you. It does not release someone else's lock.

Inside `build_session` (`src/build.rs:99`):

13. `ensure_faces` (line 213). If face 01 and face 04 already have text, this returns at line 222 and writes nothing. If 01 is empty, it asks Goal and Done when, then `prime_face_write` (line 262). If 04 is empty, it asks goals and appends them. If 06 is empty, it appends the fixed note `wf build session.`
14. `prime_face_write` calls `held_start` (line 645): if no lockout is held, it appends a `lockout` on the face that write needs, reason `wf build session`. Face 06 is written under a face 01 lock (`lockout_face_for_write`, line 254). Then `page.add` writes a `face` entry (`src/page.rs:278`). Then `render::write_after_append` (`src/render.rs:813`). Then `held_end` (line 660) appends `release` and reprints. The page is reloaded from disk.
15. `list_packs` (line 310) prints each pass and `display_tail` (`src/status.rs:29`).
16. `next_pack_nn` (line 322) is one higher than the highest pass number, or 1.
17. `refuse_open_pass_before_draft` (line 285). Any pass that is not `closed` and not `withdrawn` stops the session. Same idea as `cmd::draft` lines 377–384.
18. `ensure_06_note_for_draft` (line 161). If face 06's entry is not newer than the last close, it asks `06 note?` and appends it. A second pack on a page that already closed needs this note. The first pack needs it only when step 13 did not write 06.
19. `ask_overview` (line 326). Outcome, stop if, may touch (numbers from the grant, or a typed path), checks, done when, repo (empty means `game`), start (empty means `main`).
20. `ask_task_items` (line 472). Repeats kind, title, reason, how, file, size, done when, check. Kind must be build, write, prove, or judge. File for build or write is picked from files under the grant (`pick_file_path`, line 454). You can type a new path. A `note` item is added after you say no to another item (line 515).
21. `show_pack_preview` (line 532). `Seal it?` uses `need_yes_no` (`src/prompt.rs:76`). No goes back to step 19. Yes continues.
22. `write_pack_file` (line 545) writes `<root>/.workshop/build-draft-05.NN.txt`. There is no `templates:` line in that file.
23. `seal_and_issue` (line 594):
    - Hold face 04, call `cmd::draft` (`src/cmd.rs:349`) with `--file` pointing at the draft file. Draft checks the 06 note, the open-pass rule, pass 01–98, and appends a `draft` entry. Pins of 04, 06, and the last closed 05 are stored.
    - Reload.
    - Hold face 05, call `cmd::pack` (`src/cmd.rs:465`). Pack checks fields, grant, light tier, overlap, stale pins, and the start commit. It appends a `pack` entry and prints the prompt.
    - Reload.
    - Hold face 05, call `cmd::issue` (`src/cmd.rs:590`). Issue appends an `issue` entry. The log tail stays `pack`. Status and show will say `ready`.
    - If `git rev-parse --abbrev-ref HEAD` in the kit root is `packs`, call `cmd::publish_pack` (`src/cmd.rs:1121`). Otherwise say publish was skipped.
24. `src/build.rs:146` says the pack is issued and names `wf work` as the next step.
25. The `.wf-lock` from step 8 is dropped when `run_with` returns (`src/lib.rs:124`).

Each hold in step 23 is its own lockout and release (`with_held`, line 580). That is three short locks, not one `issue` session. The D158 session lock (`--session issue`) is a different path, in `cmd::lockout` (`src/cmd.rs:788`). `wf build` does not set that flag.

### `wf work`

No page argument. The session asks.

1. `src/lib.rs:169` sees `work` and calls `work::run`.
2. `src/work.rs:24` `run_with`. `Sign in.`, then `Name?` and `Role?`. Both go through `check_text`. The role is not matched to a log role.
3. `src/work.rs:37` `Which page?` until `check_addr` accepts it. `stop` or end of input returns Ok.
4. `src/work.rs:52` missing `log.jsonl` is an error.
5. `src/work.rs:57` takes `.wf-lock`.
6. `src/work.rs:58` loads the page. `src/work.rs:59` refuses hand-edited views.
7. `resume_pass` (line 134). If you already have an `open` claim:
    - A session file at `.workshop/work-sessions/<page>.05.NN.json` (line 141) asks `Resume where you stopped?`. Yes calls `resume_session` (line 170), which loads that JSON and enters `run_session_inner` with the saved state.
    - No session file, and the tail is still `open`, asks `Continue this pack?`. Yes starts `run_session` with `already_claimed` true (line 79). No returns Ok and leaves the claim in place.
8. If you have no open claim, `next_ready` (line 126) picks the lowest pass with tail `pack`, an issue entry, and no claim. None: `nothing_ready_msg` (line 102) and return. A packed pass that was not issued says Prime must issue first.
9. `src/work.rs:95` asks `Take it?`. No returns Ok. The pass stays ready for someone else.
10. `run_session` (line 190) calls `run_session_inner` (line 203) with no saved state.

Inside a new session (`state` is None, line 214):

11. If no lockout is held, append `lockout` face `05`, reason `wf work session` (line 216). Reprint and reload.
12. `lock_block` for face 05 (`src/page.rs:291`). Someone else's lock refuses you.
13. If you did not already claim, `cmd::claim` (`src/cmd.rs:565`). Claim requires tail `pack`, an issue whose pack hash matches, no other open claim, and you are not a page-set sub-lead. It appends `claim`. The tail becomes `open`. Reprint and reload.
14. `ensure_branch` (line 1182). First claim resets the branch to the pack's start commit (`checkout -B`). A resume checks the branch out and does not reset it.
15. `show_goal` (line 1163) prints up to 8 lines of the packed face 01 text.

Then the jobs (`src/work.rs:256`):

16. `parse_items` (`src/work_item.rs:56`) and `may_touch_list`.
17. If the saved session has no `tree_snapshot`, `git::worktree_snapshot` (`src/git.rs:271`) records the repo as it is now. Later, only paths that differ from this snapshot are candidates for the return commit (`src/work.rs:1255`).
18. For each job, `show_step` (`src/work_item.rs:145`).
19. A note item calls `note_questions` (line 1043): doing, not work, learned, stopped, next. `stop` saves and returns.
20. Any other job asks, in order, unless a saved partial already has that step:
    - `Why does this job exist?` (line 370).
    - `do_work` (line 839). A code item tells you to edit the file and type `ready` (line 882). It does not write your keystrokes into the file. A document item (a `.md` path, `is_document_path` at `src/work_item.rs:182`) collects lines until a blank line and writes them (`partial_write_doc`, line 1013). `stop` or end of input flushes typed lines and saves the session (`PausedDoc`, line 411).
    - Status must be one of done, partly-done, declined, need, blocked (line 438). Those words are `why_first::STATUSES` (`src/why_first.rs:7`).
    - `What did you do?` (line 473).
    - `Any issues?` (line 495).
21. `format_job_block` (line 776). Template version 5 stores a why-block. Any other version stores `status - did`, and includes typed words when you typed some.
22. After the jobs, whole-pack questions (line 520): noticed, not done, unprompted, overflow, design review. Version 5 also asks pack review (line 538). Then pack done summary (line 553). Then pack-typo (line 1071), checked by `validate_pack_typo_answer` (`src/cmd.rs:917`, D157).
23. `run_checks` (line 819) checks out the pass branch and runs each `checks` command with `git::run_check` (`src/git.rs:218`). The output is stored as the proof line. A failed check is printed. It does not by itself refuse the return.
24. `build_return_text` (line 1195) assembles the return. The `changed:` line is a placeholder until filing.
25. The first 40 lines are shown. `ask_file_it` (line 801).
    - `no` asks the done summary again and rebuilds the text.
    - `stop` or end of input calls `save_exit` (line 689): write the session JSON, release your lockout, print that you can resume.
    - `yes` calls `file_return` (line 1282).

`file_return`:

26. Check out the pass branch (line 1299).
27. Write the return file at the pack's `return_file` path, usually `.workshop/returns/<page>.05.NN.md` inside the repo named by the pack.
28. `return_commit_paths` (line 1255). The return file is always included. Other paths changed since the snapshot are included only when they sit in may-touch. A path outside may-touch is a warning, not a commit path, unless it is under `.workshop/work-sessions/` or the return file's folder (`is_work_internal_path`, line 1103).
29. `git add` those paths. `staged_since_start` (`src/git.rs:164`) builds the `changed:` summary. The return file is rewritten with that summary and added again.
30. `parse_return` (`src/cmd.rs:876`) checks the text before the commit. A bad return does not commit.
31. `git::commit_paths` (`src/git.rs:381`) commits with message `wf work return`, using your name. If the repo has no identity, `worker_email` (`src/git.rs:64`) supplies one for that commit only.
32. `cmd::ret` (`src/cmd.rs:979`) checks branch, file, commit, ancestry, and may-touch, then appends `return`. A job that is not `done` appends `elevate` to prime. A failed check here appends `return-refused` and leaves the tail at `open`.
33. Views are reprinted (line 1363). The session file is deleted (line 591). `release_session` (line 1368) appends `release`. The session says the tail is now `return`.

The `.wf-lock` is dropped when `run_with` returns.

### `wf show <page> <NN> [--full]`

Read only. No `--as`. No lock. No log line.

1. `src/lib.rs:175` sees `show`. `--full` is set when the flag is present, even with an empty value (`flag` at line 87). It calls `show::run` (line 178).
2. `src/show.rs:11` the first positional word is the page. `page::check_addr` (`src/page.rs:117`).
3. `src/show.rs:13` the second word is the pass. `cmd::parse_pass` (`src/cmd.rs:133`) accepts `1`, `01`, or `05.01`. `+1` is refused.
4. `src/show.rs:15` missing `log.jsonl` is `no page <addr>`.
5. `src/show.rs:19` `Page::load`. A broken log chain stops here (`src/log.rs:62`). Show does not look at hand-edited views. It reads the log.
6. `src/show.rs:20` `Page::pass`. A missing pass names `05.NN` when the number is 01–98 (`src/page.rs:257`).
7. `src/show.rs:21` no pack entry is `this pass is not packed yet`.
8. `--full` (line 22): print `ret.text`, or `(no return filed yet)`.
9. Otherwise (line 33):
    - One line with the address and `display_tail` (`src/status.rs:29`). Issued pack prints `ready`. Packed and not issued prints `packed`.
    - Up to 6 lines of `face01` stored on the pack. If that field is empty, up to 6 lines of the current face 01.
    - Each job. A version 5 block that `why_first::parse_job` accepts (`src/why_first.rs:46`) prints status, why, and did. Anything else prints the raw line, escaped (`src/chars.rs:273`).
    - `render::git_changed_text` (`src/render.rs:866`) when the return stored a changed list.
    - The `proof:` line from the return text, via `fields_line` (line 82).
    - The tail word again (line 78).

Show does not reprint views and does not notice a hand edit.

### `wf check <page> <NN>`

Flags: `--note`, `--fail`, `--dry-run`, `--raise-full`, and `--as`.

1. `src/lib.rs:137` `writes` is false for `check`, so step 2 does not take `.wf-lock`. The checks can run while another command holds the file lock. The append takes the lock later.
2. `src/lib.rs:204` would take the lock for a writing command. Check skips that.
3. `src/lib.rs:205` loads the page.
4. `src/lib.rs:206` computes `edited`.
5. `src/lib.rs:256` a hand-edited view refuses check, including `--dry-run`, before `cmd::check`.
6. `src/lib.rs:267` requires a name, then calls `cmd::check` (`src/cmd.rs:1264`). The `return` means `lib.rs` does not reprint again. `cmd::check` reprints itself on success.

Inside `cmd::check`:

7. `src/cmd.rs:1265` `lock_block` for face 05. You need a lockout on 05, or an issue-session lockout in your name (`src/page.rs:291`). `wf work` released its lock at the end of the return. The checker takes a new one with `wf lockout <page> 05 --reason …` before check, and `wf release` after. The message printed by `ret` (line 1025) says that.
8. `src/cmd.rs:1267` a note or fail text is checked for bad characters.
9. `src/cmd.rs:1274` the tail must be `return` or `review`.
10. `src/cmd.rs:1275` you must not be the claim holder.
11. `src/cmd.rs:1277` you must not be the name on the issue entry (`by`).
12. A signoff already filed refuses a real check (line 1280). `--dry-run` skips that refusal and the "already passed" refusal (lines 1279–1288).
13. A real re-check is allowed only when the last verdict is `fail` (line 1286).
14. The pack and the return must be present (lines 1289–1290).
15. Check commands (line 1296). Default: the draft field `checks`, split on `;`. `--raise-full` uses `full-checks` and refuses when that field is empty.
16. Line 1303: at least one command, unless `--dry-run`. The error says a check must run at least one command.
17. `git::in_worktree` (`src/git.rs:190`) checks out the returned commit in a temporary worktree. `git::run_check` (`src/git.rs:218`) runs each command there. This is the slow part, and it does not hold `.wf-lock`.
18. `frame_ok` (line 1314): every changed path is the return file or inside may-touch.
19. Verdict is `pass` only when every command passed, the frame is ok, and `--fail` was not set (line 1315). `--fail` forces `fail` even when the commands passed. That is how a checker marks a done-when line that the commands cannot see.
20. `--dry-run` (line 1317) prints the report from `check_report` (line 1227) and returns. Nothing is appended.
21. Line 1322 takes `.wf-lock`, reloads, and refuses if views were edited during the run.
22. Line 1327: the tail, the signoff, the pack hash, the return hash, and the previous check must still match what was loaded in step 9. A change during the run refuses the append.
23. The same builder and re-check rules run again on the reloaded page (lines 1338–1341).
24. `check_report` (line 1227) builds the text: each command, the frame, each job, jobs not done, packed done-when, face 01 drift (`face01_drift`, `src/page.rs:199`), the note, and the fail text.
25. Line 1345 appends `check` with verdict, report, commit, and at most 40 lines of each command's output (`clip_check_out`, `src/git.rs:409`). The tail becomes `review` (`src/page.rs:570`).
26. Line 1347: two or more failed checks on this pass append `elevate` to prime, actor `wf`, role `tool`.
27. Line 1351 prints the verdict and the report, escaped.
28. Line 1352 `render::write_after_append`. The lock from step 21 drops when `check` returns.

### `wf signoff <page> <NN> --outcome …`

1. `src/lib.rs:137` signoff writes, so `src/lib.rs:204` takes `.wf-lock` before the load.
2. `src/lib.rs:205` loads the page. `src/lib.rs:256` refuses hand-edited views.
3. `src/lib.rs:287` requires a name.
4. `src/lib.rs:288` `pack_delegate::refuse_if_delegate` (`src/pack_delegate.rs:37`). A live pack-delegate who is not Prime and not the person is refused.
5. `src/lib.rs:303` calls `cmd::signoff` (`src/cmd.rs:1355`).
6. `src/cmd.rs:1356` `lock_block` for face 05. Same lockout rule as check.
7. `src/cmd.rs:1357` `must_be` prime (`src/cmd.rs:83`). A sub-lead who is not the page Prime cannot sign off. That is the D141 / D156 close rule, enforced here by "only the prime".
8. `src/cmd.rs:1360` tail must be `review`. A check must have been filed. There is no signoff from `return`.
9. `src/cmd.rs:1361` `--outcome` is required. It must be one of passed, failed, blocked, needs-authority (`OUTCOMES`, line 18).
10. `src/cmd.rs:1364` `passed` requires the check verdict `pass`.
11. Cards named in `--cards` are split on commas (`split_list`, `src/page.rs:101`). Each piece is `wNN=word`.
12. If the outcome is `passed`, `refuse_passed` (line 1208):
    - Every job whose first word is need, blocked, declined, or partly-done (`jobs_not_done`, line 71) must appear in `--cards`.
    - An elevation to person on this pass must have an answer.
    - Face 01 drift needs a `--note`.
13. Default cards (line 1377). A declined or partly-done job becomes `carried` even when the outcome is passed (line 1381). Otherwise: passed means accepted, failed means discarded, a `done` job on blocked or needs-authority means accepted, and the rest mean carried.
14. `--cards` may replace a default. The word must be accepted, carried, discarded, or candidate (`CARD_WORDS`, line 17). The job id must already exist.
15. A note with a reason and a `(ref)` is required when the outcome is passed and a job is not done or face 01 drifted, or when you changed a default card (`why_ref`, line 53). Otherwise a note is optional and `none` is stored when you omit it.
16. Line 1408 appends `signoff`. The tail stays `review` (`apply` sets `signoff` and does not change the tail, `src/page.rs:575`).
17. The function prints the next step: `wf close`.
18. Back in `src/lib.rs:320`, `render::write_after_append` reprints views. On an error after a successful append, `src/lib.rs:317` still tries `render::write`.

### `wf close <page> <NN>`

1. Same front door as signoff: `.wf-lock` (`src/lib.rs:204`), load, refuse a hand edit (`src/lib.rs:256`), require a name (`src/lib.rs:287`), refuse a pack-delegate (`src/lib.rs:288`).
2. `src/lib.rs:308` calls `cmd::close` (`src/cmd.rs:1413`).
3. `src/cmd.rs:1414` `lock_block` for face 05.
4. `src/cmd.rs:1415` only the page Prime.
5. `src/cmd.rs:1418` tail must be `review`.
6. `src/cmd.rs:1419` a signoff must exist. The message is `Prime has not signed off this pass`.
7. `src/cmd.rs:1420` the stored signer must equal `prime_at` for that entry (`src/page.rs:273`). The caller must be the current prime (step 4). The caller does not have to be the signer. If `set-prime` ran after the signoff, the new prime may close, as long as the old signer really was prime at the signoff entry. A signature whose actor was not prime at that entry is refused.

```rust
need(p.prime_at(seq) == signer, format!("refused: {} was not prime at entry {seq}", ...))?;
```

Yes: the stored signer must have been prime at that entry. The caller must be the current prime (must_be). They can be different people if set-prime happened after the signoff. I should say that accurately and not the confused sentence.

8. Pack, return, and check must all be present (line 1421).
9. If the signoff outcome is `passed`, `refuse_passed` runs again (line 1424). The note on the signoff must itself be a valid why-ref, or the drift half of `refuse_passed` fails. Then face 01's current entry number must be less than or equal to the signoff entry (line 1426). A face 01 write after the signoff refuses a passed close. The stored note does not waive that second check.
10. `fill` (`src/render.rs:64`) fills `templates/close.txt` (`T_CLOSE` in `src/render.rs:18`). The record includes pack hash, return hash, commit, branch, checker, check summary, signer, entry, outcome, cards, and note. Git changed paths are appended when the return has them (line 1432).
11. Line 1439 appends `close` with the outcome, the cards, the record, and `record_hash`. `apply` sets the tail to `closed` (`src/page.rs:576`).
12. The record is printed, escaped.
13. `src/lib.rs:320` reprints views. Face 05 and `05.NN` views now show the close record (`src/render.rs:373`).

Close does not run the check commands again. It re-runs the passed-signoff refusals only.

## 3. Data map

These examples come from a real run on 10 Dec 2026. The binary was `target-builder/release/wf`, built from this branch. The kit script was `docs/plan/wf-work/setup-practice.sh`. It uses `wf` commands only. Nobody edited a page file by hand.

The closed page is `practice-wf-work/pages/10.10.10.9091` (that folder is gitignored). Person `mat`, prime `pri`, builder `bob`, checker `kim`. `wf verify` printed: log chain holds, 26 entries, head `6b8c8f44e2cd`, and the 05.01 hashes hold.

A second run, `wf build` on the no-pack kit, issued 05.01 with template version 5. A third run stopped in the middle of `wf work` so the scratch session file could be copied.

### What sits on the page

After close, `pages/10.10.10.9091/` held these files and no others:

| File | Who writes it | What it is |
|---|---|---|
| `log.jsonl` | `src/log.rs` `append` | The only truth. One JSON object per line. |
| `00.md` | `render::face00` | Stamp. Printed. You cannot face-write it. |
| `01.md` | `render` from the face 01 log text | Agents card. Prime replaces it. |
| `02.md` | same | Pseudo code. Prime replaces it. Empty until someone writes it. |
| `03.md` | `render::face03` | Menu. Printed. |
| `04.md` | face log text | Dev space. Prime appends goals or decisions. The person appends responses. |
| `05.md` | `render::face05` | Work index. Printed. One section per pass. |
| `06.md` | face log text | Prime notes. Append only. |
| `07.md` | fixed sentence | Labs. The text says they are not built in wf v0. |
| `08.md` | face log text | Connections. Prime replaces it. Empty until written. |
| `05.01/PACK.md` | the pack entry's `pack_text` | The sealed pack. |
| `05.01/PROMPT.md` | `render::prompt` | The job box. Hashed (t373u). |
| `05.01/AGENTS.md` | `render::agents` | Printed when this pass does not reuse an older copy (t378u). Hashed. |
| `05.01/BUILDER-PROMPT.md` | template v3 builder text | Present when the pack's templates field is 3, 4, or 5. |
| `05.01/RETURN-TEMPLATE.md` | `render::return_template` | The blank the builder copies. |
| `.wf-lock` | `Lock::take` | Empty file. Exists only while a write command is running. Gone when the command ends. |

`05.NN` is the pass folder. The log tail is not a separate file. It is a field folded from the log and printed on face 05 and in `wf status`.

### `log.jsonl`

Every line has the same keys: `seq`, `time`, `time_s`, `actor`, `role`, `kind`, `data`, `prev`. `prev` is the sha256 of the previous line. The first line uses `"0"`.

Init, from the practice page, entry 1:

```json
{"seq":1,"time":"2026-12-10T05:15:41Z","time_s":1796879741,"actor":"mat","role":"person","kind":"init","data":{"address":"10.10.10.9091","title":"practice","person":"mat","prime":"pri","grant":["src/","docs/"],"grant_ref":"t1"},"prev":"0"}
```

Claim is small. Entry 17:

```json
{"seq":17,"actor":"bob","role":"builder","kind":"claim","data":{"pass":1},"prev":"<sha256 of entry 16>"}
```

A lockout stores the face and the reason. The checker's lockout:

```json
{"face":"05","reason":"check the practice return (t1)"}
```

A close stores `pass`, `outcome`, `cards`, `record`, and `record_hash`. The record text starts:

```text
close record 10.10.10.9091.05.01
pack:       40f75a3502dc89cff6fa5ff3a24b131fd30caf3e600274ff15be2c44adf6e240
return:     6e2ca7aeff732622373e852748b97748b6a656bcc82ebe2c475067839a7bdbd6
commit:     e3fd36eb572b8e277341f059c21a9e203508dab2 on pass/10.10.10.9091.05.01 (not merged by wf v0)
```

The 26 kinds on this page, in order: init, lockout, face, release, lockout, face, face, release, lockout, draft, release, lockout, pack, issue, release, lockout, claim, return, release, lockout, check, release, lockout, signoff, close, release.

Pack and return lines are long because they store the pack text, the return text, and hashes. Open `log.jsonl` and search for `"kind":"pack"` when you need one.

### Faces, from the closed page

`00.md`:

```text
# 00 stamp: 10.10.10.9091
View printed by wf from log.jsonl. Do not edit. Version: built fresh from the log

title:   practice
person:  mat
prime:   pri (since entry 1)
previous primes:
grant:   src/, docs/ (from t1)
log:     26 entries, head 6b8c8f44e2cd
```

`01.md` keeps the text Prime wrote, plus a header. Version `v1 (entry 6, …)` means the first write of that face, at log entry 6.

`04.md` is an append. The practice goals line:

```text
- [goals] practice wf work (pri, entry 3)
```

`06.md` is the same shape with `[note]`.

`03.md` is the menu. On this page it listed `05 work  05.01 closed` and `07 labs empty`.

`05.md` is the pass index. After close the section started:

```text
## 05.01  tail: closed  claim: bob
pack: 40f75a3502dc… (see 05.01/PACK.md)
return: .workshop/returns/10.10.10.9091.05.01.md at e3fd36eb572b… (hash 6e2ca7aeff73)
git: A .workshop/returns/10.10.10.9091.05.01.md, A docs/practice.md
```

Then the return text, the check report, the signoff line (`signed off: pri at entry 24, outcome passed`), and the close record.

`02.md` and `08.md` were headers only. `07.md` was the header plus `Labs are not built in wf v0.`

### The 05.01 folder

`PACK.md` is the filled `templates/pack.txt`. The practice file starts `WORKSHOP PACK 10.10.10.9091.05.01` and includes `close: Prime only (D141; D156)`. The branch line was `pass/10.10.10.9091.05.01`. The start line was the full git hash of `game`'s `main` at pack time.

`RETURN-TEMPLATE.md` is the blank. For this template 4 pack the job lines still use the old shape:

```text
w01: <done | need | blocked> - Write docs/practice.md line one
design review: <… t416u>
```

`PROMPT.md` is what `wf pack` prints and what `wf show` does not replace. `wf verify` on this page said `PROMPT.md hash 7282a4639ae3 holds` and `AGENTS.md hash ab3ef5bd7abe holds`.

`BUILDER-PROMPT.md` starts `=== BUILDER PROMPT 10.10.10.9091.05.01 ===`. It is the Windows paste (t400u, t401u). It is not one of the two hashed files.

### The return file is not on the page

The pack names `.workshop/returns/10.10.10.9091.05.01.md`. That path is inside the repo field, here `practice-wf-work/game/`, not inside `pages/`. `wf work` wrote it, committed it on `pass/10.10.10.9091.05.01`, and copied the text into the return log entry. The committed file starts:

```text
# Return 10.10.10.9091.05.01
pack: 40f75a3502dc89cff6fa5ff3a24b131fd30caf3e600274ff15be2c44adf6e240
done: finished the practice line
changed: A .workshop/returns/10.10.10.9091.05.01.md, A docs/practice.md
noticed: none
w01: done - typed: practice line one | wrote the line
w02: done - doing: learning | stopped: stopped at the note | next: next is check
```

This pack was template 4. The note answers for "what did you learn" are not in that `w02` line. The v4 note line keeps doing, stopped, and next. The learned answer is asked, then dropped. See phase 5.

`wf show 10.10.10.9091 01` after close printed `tail: closed`, those two jobs, the git changed line, and `proof: file-exists:docs/practice.md: ok`.

### `.wf-lock`

During `wf work`, while it waited at `Take it?`, the file `pages/10.10.10.9091/.wf-lock` existed. `stat` said size 0, mode 644. It has no text. After the command exited, the file was gone. Do not commit it. `publish-pack` skips this lock on purpose so it is not staged with the page (`src/lib.rs` comment at `writes`).

The session lockout is different. It is a `lockout` line in `log.jsonl`, not this file.

### Files next to the page

`wf work` scratch, from a run that typed one line and then `stop`:

Path: `<WF_ROOT>/.workshop/work-sessions/10.10.10.9091.05.01.json`

```json
{
  "addr": "10.10.10.9091",
  "name": "bob",
  "role": "builder",
  "nn": 1,
  "job_index": 0,
  "partial": {
    "id": "w01",
    "step": "status",
    "why": "to stop on purpose",
    "typed": "one line",
    "doc_flushed": true,
    "status": "",
    "did": "",
    "issues": ""
  },
  "written_files": ["docs/practice.md"],
  "tree_snapshot": {}
}
```

`tree_snapshot` lists paths that were already dirty when the session started (`git status`). A clean repo stores `{}`. A later resume uses that map so a file that was already dirty is not swept into the return commit. Filing the return deletes this JSON.

`wf build` writes `<WF_ROOT>/.workshop/build-draft-05.01.txt` before it calls `wf draft`. The practice build file was:

```text
repo: game
start: main
outcome: Make a doc
may touch: docs/
checks: file-exists:docs/new.md
stop if: none
done-when: checks pass
w01: kind: write | title: Write doc | reason: learn | how: type words | file: docs/new.md | size: small | done when: file exists | check: file-exists:docs/new.md
w02: kind: note | title: Closing note | reason: Close pass on practice | how: Answer the note questions when you finish the other jobs | file: none | size:  | done when: done | check: none
```

There is no `templates:` line. The pack entry on that run recorded `"templates":"5"`. The printed job then said to fill why, status, did, issues, and pack review.

### What each command reads

| Command | Reads | Writes |
|---|---|---|
| `build` | `log.jsonl`, the view files (to refuse a hand edit), the grant, git `HEAD` to see if it is `packs` | lockout and release lines, face lines, draft, pack, issue, all view files, `.wf-lock`, the build-draft text |
| `work` | `log.jsonl`, views, the pack, git status and the pass branch | lockout, claim, return, release, views, `.wf-lock`, the session JSON, the return file and the commit in the pack's repo |
| `show` | `log.jsonl` only | nothing |
| `check` | `log.jsonl`, views, the return commit in a temporary git worktree | one `check` line, maybe an `elevate` line, views, `.wf-lock` only around the append |
| `signoff` | `log.jsonl`, views | one `signoff` line, views, `.wf-lock` for the whole command |
| `close` | `log.jsonl`, views, `templates/close.txt` inside the binary | one `close` line, views, `.wf-lock` |
| `status`, `board`, `verify` without `--fix` | `log.jsonl`, and views for the clean check | nothing. `verify --fix` rewrites view files that differ and are still readable |

## 4. Test map

There are 385 `#[test]` functions. 75 live in `src/` next to the code. 310 live in `tests/`. One of them, `bracket_form_matches_a_heading_under_cmd` in `tests/page_0419.rs`, is `#[cfg(windows)]`. The Linux run in the summary passed 384 and failed 0.

A test file named `page_04NN` or `lab_04NN` is the page that asked for that behavior.

### Counts

| File | Tests | What they cover |
|---|---|---|
| `src/addr.rs` | 3 | Address rules (t413u). |
| `src/board.rs` | 12 | Columns, stall, escape, card text. |
| `src/chars.rs` | 3 | Refused characters and escaping. |
| `src/cmd.rs` | 10 | Return parsing, template default 5, why-ref, pass numbers. |
| `src/git.rs` | 9 | Name-status, snapshots, clipped check output. |
| `src/lib.rs` | 5 | The `.wf-lock` file, and that board and try-out do not write. |
| `src/log.rs` | 6 | Torn lines, the hash chain, the folder sync. |
| `src/pack_delegate.rs` | 7 | Grant, revoke, and the commands a delegate may not run. |
| `src/page.rs` | 5 | Paths, open tails, done-when, face 01 drift. |
| `src/render.rs` | 8 | Template versions 1 through 5. |
| `src/status.rs` | 1 | `packed` versus `ready`. |
| `src/why_first.rs` | 6 | The version 5 job block. |
| `tests/wf.rs` | 160 | The long command suite: init through close, board, hashes, escapes. |
| `tests/work_session.rs` | 23 | `wf work` from claim to return, stop, and resume. |
| `tests/build_session.rs` | 7 | `wf build`. |
| `tests/page_why_first.rs` | 18 | Version 5 returns, pack-typo (D157), no re-pack. |
| `tests/page_set.rs` | 14 | Page-set grant (D153), init-blank, sub-lead pack and issue. |
| `tests/page_0423.rs` | 17 | Lockout, try-out, release, `return --push`. |
| `tests/page_0424.rs` | 12 | Status and board wording for each tail. |
| `tests/page_0408.rs` | 9 | Withdraw. |
| `tests/page_render_withdrawn.rs` | 7 | Views after withdraw. |
| `tests/page_check_tier.rs` | 6 | Light checks (D159). A check is never skipped. |
| `tests/page_pack_delegate.rs` | 6 | The pack-delegate command. |
| `tests/page_status_withdrawn.rs` | 5 | Status after withdraw. |
| `tests/lab_0423.rs` | 4 | Two workers, publish, intake. |
| `tests/page_issue_session.rs` | 4 | One lock for the issue sequence (D158). |
| `tests/page_0419.rs` | 4 | The safe `git grep` form. |
| `tests/page_issue.rs` | 3 | Issue, then claim. |
| `tests/page_unclaim.rs` | 3 | Unclaim (D160). Prime only. A why is required. |
| `tests/pass_display_states.rs` | 2 | `wf show` and status say packed or ready. |
| `tests/lab_0404.rs` | 2 | Design review on template 4 (t416u). |
| `tests/lab_0408.rs` | 1 | Withdraw, then a later claim is refused. |
| `tests/lab_0415.rs` | 1 | The log folder sync, by reading the source. |
| `tests/lab_0419.rs` | 1 | The safe grep form outside the page. |
| `tests/page_0407.rs` | 1 | A band door lists its pages on face 00. |

### The six commands from the walk-through

`wf build` is `tests/build_session.rs`:

- `wf_build_seals_and_issues_structured_pack`
- `wf_build_fills_missing_faces_and_issues_pack`
- `wf_build_refuses_open_pass_before_overview`
- `wf_build_issues_second_pass_after_close_and_06_note`
- `wf_build_existing_packs_shows_packed_tail_before_issue`
- `wf_build_existing_packs_shows_ready_tail_after_issue`
- `wf_build_refuses_out_of_set_sub_lead`

`wf work` is `tests/work_session.rs`. The names say the case: old shape, new shape, stop and resume, code items, a dirty file that must stay out of the commit, a file outside may-touch, a bad status asked again, a bad pack-typo asked again, a deleted tracked file. `draft_new` in that file leaves `templates` blank, so those packs record version 5 (`pack_templates_defaults_to_5` in `src/cmd.rs`).

`wf show` is thin. `work_old_shape_claim_return_and_show` runs `show` and `show --full` after a return. `pass_display_states.rs` checks packed versus ready, and that a claim still shows `open`.

`wf check` is mostly `tests/wf.rs`: dry-run writes nothing, the builder cannot check, done-when and drift, jobs not done, 40 lines of output, ANSI is escaped, the lock is taken only to append, a second check during the run is refused, a second failure elevates, re-check only after a fail, no check after signoff. `tests/page_check_tier.rs` covers light and `--raise-full`. `tests/page_set.rs` `sublead_cannot_check_own_issue` covers the issuer rule.

`wf signoff` is `tests/wf.rs`: a non-prime is refused, `passed` needs a passing check, unfinished jobs need `--cards` and a note, an open elevation to the person blocks `passed`, face 01 drift needs a note. `tests/page_why_first.rs` covers declined and partly-done. `tests/page_pack_delegate.rs` refuses a delegate. The four outcome words are accepted when replayed (`signoff_outcome_must_be_one_wf_accepts`). That test does not press the card defaults for `failed`, `blocked`, or `needs-authority`.

`wf close` is `tests/wf.rs`: close needs a signoff, a non-prime is refused, a passed close re-runs the signoff refusals, and a face 01 write after the signoff is refused even when a note is stored. `prime_close_after_signoff_ok` is the happy path. `tests/page_set.rs` `close_still_prime_only` keeps close with Prime inside a page set (D141, D156).

### Other commands, in one line each

- `init-page`: `page_needs_its_person_to_start_it`, the address tests at the end of `tests/wf.rs`, and `eight_init_page_runs_leave_one_init`.
- `init-blank` and `assign-set`: `tests/page_set.rs`.
- `draft` and `pack`: the first third of `tests/wf.rs` (06 note, stale pin, overlap, grant, pass 0 and pass 99).
- `issue` and `claim`: `tests/page_issue.rs` and `claim_refuses_before_issue` in `tests/wf.rs`.
- `return`: holder, missing parts, out of frame, renames, odd paths, hostile text. `return --push` is `tests/page_0423.rs`.
- `unclaim`: `tests/page_unclaim.rs`.
- `withdraw`: `tests/page_0408.rs` and `tests/lab_0408.rs`.
- `lockout`, `try-out`, `release`: `tests/page_0423.rs` and `tests/lab_0423.rs`.
- `halt` and `resume`: `halt_and_resume_need_prime_or_person_and_a_note_with_ref` and the halted-page tests in `tests/wf.rs`.
- `observe` and `status`: `observer_reports_and_files_but_prime_cannot`, the escape tests, and `tests/page_0424.rs`.
- `board`: a block in `tests/wf.rs` plus the unit tests in `src/board.rs`.
- `verify`: tamper, torn line, symlink, hard link, missing and changed views.
- `publish-pack` and `intake`: `publish_pack_prime_ok`, `publish_pack_refuses_non_prime`, and `fresh_checker_sees_the_published_release` in `tests/lab_0423.rs`.
- `set-pack-delegate`: `tests/page_pack_delegate.rs` and `src/pack_delegate.rs`.
- Hashed views: the `t373u`, `t378u`, `t379u`, and `t381u` tests in `tests/wf.rs`.

### Paths with no test, or only a glancing test

- `wf show` when the pass is not packed, when the page is missing, and `show --full` when no return is filed. The happy path after a return is tested. Those three errors are not.
- The card word `candidate` is allowed (`CARD_WORDS` in `src/cmd.rs` line 17). No test signs off with `w01=candidate`.
- `wf build` does not test the branch that calls `publish_pack` because the kit repo is on `packs` (`src/build.rs` line 632). The `publish-pack` command itself is tested.
- A template 4 note asks "what did you learn" and does not put that answer on the return line. No test asserts that line. The practice run in phase 3 showed the drop.
- `failed`, `blocked`, and `needs-authority` are tested as legal log outcomes. The card defaults those outcomes would write are not given their own test.
- `refuse_outside_set` in `src/page_set.rs` line 137 is never called, so nothing tests it. `must_may_prime_work` is the function the commands use, and `tests/page_set.rs` covers that one.
- `draft_reason` in `src/why_first.rs` line 139 is called only by its own unit test. No command reads it. The attribute on the function says so.
- The Windows folder sync is checked by reading `src/log.rs` (`sync_dir_source_keeps_unix_fsync_and_windows_does_not_use_file_open` and `tests/lab_0415.rs`). This map's run is Linux. It does not execute the Windows branch.

## 5. Dead code and duplication

Report only. Nothing in `src/` was edited for this list.

### Dead, or never called from a command

- `WorkItem.size` (`src/work_item.rs` line 24). The release build warns `field size is never read`. `wf build` still writes `size:` into the pack line. The worker session never reads that field back.
- `draft_reason` (`src/why_first.rs` line 139). It has `#[allow(dead_code)]` and the comment "read by tests". No command calls it. The unit test `draft_reason_is_optional` is the only caller. The job string still keeps a `reason:` clause. This function is a spare reader.
- `refuse_outside_set` (`src/page_set.rs` line 137). Nothing in `src/` or `tests/` calls it. `must_may_prime_work` (line 112) is the check draft, pack, issue, and `wf build` actually use. The two functions refuse the same situation in different words.

`reprint_views` (`src/lib.rs` line 143) looks unused inside `src/`. Tests call it. It is the supported way for a test to reprint views. Leave it.

### Comments that no longer match the code

These are not dead functions. They will send you to the wrong line if you trust the comment.

- `pack_templates` (`src/cmd.rs` lines 446–449) says a plain draft records `"4"` and that template 5 stays a candidate until a draft names it. The function returns `"5"` when the field is blank (lines 452–453). The unit test `pack_templates_defaults_to_5_and_refuses_an_unknown_value` expects 5. `tests/page_why_first.rs` `plain_draft_packs_as_5` expects 5. The question in phase 1 is about this mismatch.
- `override_decline` (`src/cmd.rs` lines 1444–1446) says the kind is not in `src/page.rs` yet, so the append is refused. `KINDS` in `src/page.rs` line 211 includes `override-decline`. `apply` accepts it and changes no pass field (line 603). `tests/page_why_first.rs` `override_decline_seated_in_kinds` writes the entry. The unit test `override_decline_is_refused_until_the_kind_is_seated` fails on a page with no init entry (`not the init`). The name describes an old reason.
- `AGENTS.md` and `README.md` still say new packs record template version 2. The code records 1 through 5 when the draft names one, and 5 when it does not. Newer code wins over those older sentences. This map does not edit them.

### The same idea in two places

- Two functions are named `book_addr`. `src/cmd.rs` line 662 turns the last part into `0000` (the book identity page, for lockout override). `src/page_set.rs` line 36 turns it into the band door `NN00`. Same name. Different page. Open the file you mean.
- "Is this pass still live?" is written twice. `status.rs` `live` (line 14) and `render.rs` `live_pass` (line 226). Both mean: not `closed` and not `withdrawn`.
- The "no other open pass" loop in `cmd::draft` (line 377) is copied in `build.rs` `refuse_open_pass_before_draft` (line 285). A change to one will not change the other. `wf draft` and `wf build` can drift.
- The "06 must be newer than the last close" check is in `cmd::draft` (line 385) and again in `build.rs` `needs_06_note_since_close` (line 152). `wf build` asks for the note, then `cmd::draft` checks it again. That second check is the one that refuses.
- `need` (a one-line ok-or-error helper) exists in `src/cmd.rs` line 36 and `src/page_set.rs` line 274.

### A field the session asks for and then drops

On a template 4 pack, the closing note asks five questions, including "What did you learn?" (`note_questions`, `src/work.rs` line 1043). `note_as_job` stores that answer as `why` (line 667). The version 4 return line is `done - {did}` (`format_job_block`, line 794). `did` is doing, stopped, and next. The learned answer is not in the line. The practice return in phase 3 showed that. Template 5 keeps `why`, so a pack from `wf build` (version 5) does not drop it.

### Help text that omits a real command

`HELP` in `src/lib.rs` does not list `assign-set`, `init-blank`, or `override-decline`. All three are in the match in `run` (lines 191, 296, 303). `wf help` will not show them. The tests for those commands call them by name. They do not check the help text.

### Not dead: the double gate

`page::order` and the command functions both check the tail. That is on purpose. `order` runs again when the log is loaded, so a hand-written line cannot skip the command. Do not delete one of them as a duplicate.

## 6. Change cookbook

This is the extra pass. It stays inside the map. It does not change `src/`. Each recipe is one edit a person can make, the function to open, and the test that should move if the edit is wrong.

Do one recipe at a time. Run the named test before you run the whole suite. Build with `CARGO_TARGET_DIR=target-builder` so you do not overwrite a pinned `wf`.

### Change the sentence a command prints

| You want | Open | Test that notices |
|---|---|---|
| The help text | `src/lib.rs` `HELP` (line 28) | `help_lists_overlap_ok_and_check_flags`, `help_says_a_pack_delegate_may_pack_and_may_not_close` |
| "Next:" after a tail | `src/status.rs` `pass_next` (line 38) | `tests/page_0424.rs` |
| Status layout | `src/status.rs` `status` (line 52) | `tests/page_0424.rs`, `tests/page_status_withdrawn.rs` |
| Board column names | `src/board.rs` `COLUMNS` (line 25) | `each_tail_shows_in_its_column`, `board_puts_each_tail_in_its_column` |
| Show layout | `src/show.rs` `run` (line 10) | `pass_display_states.rs`, `work_old_shape_claim_return_and_show` |
| Stall hours default | `src/board.rs` `STALL_HOURS` (line 37) and the `24` in `src/lib.rs` observe (line 243) | `open_pass_is_stale_after_the_stall_hours` |

`display_tail` (status line 29) is the only place that turns log tail `pack` into the words `packed` and `ready`. Change it once. Status, show, and the board all call it.

### Change who may do something

| You want | Open | Test |
|---|---|---|
| Only Prime may sign off or close | `src/cmd.rs` `signoff` (line 1357) and `close` (line 1415), and `refuse_if_delegate` | `non_prime_cannot_sign_off_and_close_needs_signoff`, `close_still_prime_only` |
| Who may pack | `src/pack_delegate.rs` `must_may_pack` (line 17) | `tests/page_pack_delegate.rs` |
| Who may draft inside a page set | `src/page_set.rs` `must_may_prime_work` (line 112) | `sublead_draft_outside_set_refused` |
| Builder cannot check | `src/cmd.rs` `check` (line 1275) | `builder_cannot_check_own_work` |
| First claim wins | `src/cmd.rs` `claim` (line 573) | `first_claim_wins_and_only_holder_returns` |

### Change what a return must contain

Open `parse_return` (`src/cmd.rs` line 876) and `RETURN_KEYS` (line 19). Version 5 shape is `src/why_first.rs` `parse_job`. The blank the builder copies is `templates/v5/return.txt` for version 5 and `templates/v4/return.txt` for version 4. `packed_templates` (`src/render.rs` line 46) picks the file.

Tests: `return_with_missing_parts_is_refused`, `v5_return_with_why_status_did_issues_and_pack_review_is_accepted`, `v4_return_in_the_old_shape_is_accepted`.

A new required line is a new template version. Do not edit `templates/v1/` or an older `vN` file if old packs must stay byte-for-byte. Add `templates/v6/`, teach `packed_templates`, and leave `TEMPLATE_VER` as the newest known number. The live default for a blank draft is `pack_templates`, not `TEMPLATE_VER`.

### Change the questions `wf build` or `wf work` asks

`wf build` questions are `ask_overview` and `ask_task_items` in `src/build.rs`. The file it writes is `write_pack_file`. Tests are the seven functions in `tests/build_session.rs`.

`wf work` questions are the loop in `run_session_inner` (`src/work.rs` line 309) and `note_questions` (line 1043). Tests are `tests/work_session.rs`. If you add a question, add one answer line to the script in the test, or the next answer will be eaten by the new question.

### Change a rule that also lives in the log

If you change which tail may come next, change both places:

1. The command, in `src/cmd.rs`.
2. `Page::order` in `src/page.rs` line 449, the `want` table.

Then add a forged-log case near `wrong_order_entries_make_the_page_unreadable` in `tests/wf.rs`. A command-only change lets a hand-written log skip your new rule. `order` is what stops that.

### Change the lock file

The 5 second wait is `Lock::take` (`src/lib.rs` line 103). The unit tests `acquire_waits_then_succeeds` and `acquire_refuses_after_the_wait` use a shorter wait on purpose. They call `Lock::acquire` directly. Changing 5 seconds does not change those tests. `eight_claim_runs_leave_one_claim` is the one that feels the real wait.

The session lockout (a log line, face 01, 04, or 05) is `cmd::lockout` and `Page::lock_block`. It is not the `.wf-lock` file.

### Characters

One table. `src/chars.rs` `check_text` and `escape_line`. Tests: `categories_and_fillers_match_the_table` and `printed_fields_refuse_every_unsafe_char_class`. If you allow a character, status, observe, board, and show will stop escaping it too. That is the same function.
