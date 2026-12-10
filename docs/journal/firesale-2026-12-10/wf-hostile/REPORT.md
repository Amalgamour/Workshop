# wf hostile fire sale — 10 Dec 2026

## SUMMARY

What I did. I built `wf` from `cursor/wf-work-session-2026-12-09`. I did not change `wf` source. I ran the test suite with a git identity and without one. I ran the HOWTO Linux loop twice (build, work, check, signoff, close). I then tried odd input, wrong actors, wrong order, cut-off sessions, stale locks, two sessions, dirty trees, missing faces, and bad packs. The extra pass compared the check `wf work` runs in the working tree with the check `wf check` runs on the returned commit.

Commits on `firesale/wf-hostile-2026-12-10`:

- `4b334145` — repro scripts under `docs/journal/firesale-2026-12-10/wf-hostile/repro/`
- `27cc2bc5` — ignored failing tests in `tests/firesale_hostile.rs`
- this report

Test counts. `cargo test --tests` also runs the library tests.

- With a git identity: **384 passed, 0 failed, 0 ignored.** Release build of `wf` finished in 6.62s (one unused-field warning on `WorkItem.size`).
- With no git identity (no user.name, no user.email, author env unset): **381 passed, 3 failed, 0 ignored.** The three failures are push tests. `git merge` has no identity, and wf says the commit does not merge cleanly. See defect 11.
- This branch adds `tests/firesale_hostile.rs`. I did not re-run the other 384 after that. The new file alone is **1 passed, 10 ignored.** `cargo test --test firesale_hostile -- --ignored` is **10 failed.** Those failures are the defects. They are ignored so the morning suite stays green. A full `cargo test --tests` on this branch is the 384, plus that 1 passed and 10 ignored.

HOWTO loop. Both rounds exited 0. Page `10.10.10.9091`. Pass 05.01 and 05.02 are closed, outcome passed, claim Matthew, checker chk. The second round used pass `2` and answered `06 note?` first. The sample commands in the HOWTO hard-code pass `1`.

Findings, ranked. Six block the frame or the loop. Five are annoying. Two are for later hardening. Four questions are parked for Matthew. I did not add locks or guards.

## What still works

These were tried and held.

- The written Linux loop, two rounds.
- A real missing git identity (env unset, no config) still files the return. wf sets the name for that commit.
- CRLF answers, unicode words (`café 文档`), a space in a file name, and a space in `WF_ROOT`.
- A dirty tree. Only files that changed during the session were committed. A pre-staged `docs/old.md` and a dirty `src/a.rs` stayed out of the return commit.
- Two `wf work` sessions. The second waits about 5 seconds, then stops.
- The same spelling cannot check its own work. `Matthew` is refused. `matthew` is not. See defect 7.
- A worker cannot run `wf build`, signoff, or close.
- Wrong order is refused (check before a return, close twice, second init).
- EOF and `stop` save the session. A second `wf work` resumes, including a half-typed document.
- A hand-edited view is refused. `wf verify --fix` is named.
- A NUL byte in a pack file is refused.
- Control characters in the name are refused. `PRI` is not `pri`.
- A planted `.wf-lock` with no process: wf waits 5 seconds, then tells you to remove the file.

## Blocks the framing loop

### 1. A job file can leave the repo

Severity: blocks the framing loop.

Steps. Issue a pack whose `w01` file is `../outside.md` or an absolute path. Run `wf work` and type a line.

Expected. wf refuses the path. Nothing is written outside `game/`.

Actual. wf writes the file and files the return. `../outside.md` lands next to `game/`. An absolute path is written at that path. `wf check` then fails, because that file is not in the returned commit. The loop cannot get a passing check, and the bytes are already outside the kit.

Repro: `repro/01-job-file-dotdot.sh`, `repro/02-job-file-absolute.sh`.
Tests: `job_file_dotdot_is_not_written_outside_the_repo`, `absolute_job_file_is_not_written`.

### 2. `file-exists` can see outside the commit, and the check passes

Severity: blocks the framing loop.

Steps. Pack `checks:` as `file-exists:../../../../../../etc/passwd`. Do the work. Run `wf check` as someone who is not the builder.

Expected. The check fails. `/etc/passwd` is not in the returned commit.

Actual. `wf work` records `proof: file-exists:../../../../../../etc/passwd: ok`. `wf check` prints `check 05.01: pass` and exits 0. A passed check does not prove the commit. Prime can sign off on it.

Repro: `repro/05-check-reads-outside-tree.sh`.
Test: `check_file_exists_stays_inside_the_returned_tree`.

### 3. `may touch: docs/../../` is inside the grant

Severity: blocks the framing loop.

Steps. In `wf build`, answer may touch with `docs/../../`.

Expected. Pack refuses. The path leaves the grant (`src/`, `docs/`).

Actual. The pack is issued. The file list walks out of the repo. It offers `docs/../../pages/...`, the page lock, and `game/src/a.rs`. Prime can point a job at those files.

Repro: `repro/03-may-touch-dotdot.sh`.
Test: `may_touch_dotdot_is_outside_the_grant`.

### 4. The repo folder may be an absolute path

Severity: blocks the framing loop.

Steps. At `Repo folder (game)?` type an absolute path of another git repo.

Expected. wf refuses. The pack stays on the kit's `game` folder.

Actual. wf issues the pack with `repo:` set to that absolute path. Later work runs there, not in the kit.

Repro: `repro/04-repo-absolute.sh`.

### 5. A broken session file strands the claim

Severity: blocks the framing loop.

Steps. Start `wf work`, type `stop`, then replace `.workshop/work-sessions/<page>.05.01.json` with `{not json`. Run `wf work` again. Say `yes`, then try `no`.

Expected. wf names the broken file, or saying no continues the open pack.

Actual. `yes` exits 1: `no saved session to resume`. `no` exits 0: `Nothing ready`. The claim stays open. `wf work` cannot finish it.

Repro: `repro/11-corrupt-session.sh`.
Test: `corrupt_session_no_does_not_strand_the_claim`.

### 6. A bad repo answer leaves a draft, and `wf build` stops

Severity: blocks the framing loop for the next `wf build`.

Steps. At `Repo folder` type `..`. Let the interview seal. Run `wf build` again.

Expected. The bad folder is refused before a draft is stored. Or the next `wf build` redrafts that pass.

Actual. Draft 05.01 is stored. Pack then fails. The next `wf build` says 05.01 is still `draft` and refuses. The hint is a hand `wf draft --pass 1`. The HOWTO loop has no step for that.

Repro: `repro/12-stuck-draft.sh`.

## Annoying

### 7. The builder check does not fold case

Severity: annoying.

Steps. Claim as `Matthew`. Check as `matthew`.

Expected. Refused. The builder may not check its own work.

Actual. `check 05.01: pass`. The same letters in a different case are a different person. See question 1.

Repro: `repro/06-case-self-check.sh`.
Test: `checker_name_matches_the_builder_ignoring_ascii_case`.

Same-case `Matthew` is refused. That part holds.

### 8. A blank worker name can claim and file

Severity: annoying.

Steps. At `Name?` press space, or send an empty line. Finish the interview.

Expected. wf refuses an empty name.

Actual. The return is filed. The log actor is empty.

Repro: `repro/07-blank-worker-name.sh`.
Test: `blank_worker_name_is_refused`.

An empty role on `wf build` is also accepted. The HOWTO already says the role line is not checked. I am not counting that as a break.

### 9. `wf show --full` prints a raw ESC

Severity: annoying.

Steps. In the typed words, include an ESC byte. File the return. Run `wf show <page> 05.01 --full`.

Expected. The 05 view escapes it as `\u{1b}`.

Actual. The raw byte is in the output. A terminal can clear or rewrite the screen. `wf status` did not print the byte, because that view does not include the job body.

Repro: `repro/08-show-raw-esc.sh`.
Test: `show_full_escapes_a_control_character`.

### 10. `wf check` exits 0 when the verdict is fail

Severity: annoying.

Steps. Pack a check of `file-exists:docs/missing.md`. File the return. Run `wf check`.

Expected. Exit non-zero, so a script can stop.

Actual. The text says `check 05.01: fail`. The exit code is 0. The fail is still written to the log.

Repro: `repro/09-check-exits-zero-on-fail.sh`.
Test: `failed_check_exits_nonzero`.

`wf work` also files the return when its own checks fail. The checker can still see the fail. That part is usable. The exit code is the trap.

### 11. No git identity, and an empty author env, are different

Severity: annoying for the push path and for an empty author env. The plain missing identity does not block `wf work`.

Steps, plain missing identity. Unset `GIT_AUTHOR_*` and `GIT_COMMITTER_*`. Point git at an empty config. Run `wf work` and file the return.

Expected. The return commit uses `worker@wf.work.local`, as the HOWTO says.

Actual. The return is filed. This held.

Steps, empty author env. Set `GIT_AUTHOR_NAME` and `GIT_AUTHOR_EMAIL` to empty strings. Run `wf work`.

Expected. The per-commit `-c user.name` still wins.

Actual. `return commit failed: fatal: empty ident name (for <>) not allowed`. Git gives the empty env precedence over `-c`.

Steps, `wf return --push` with no identity. A merge that is not a fast-forward runs `git merge` with no identity fallback.

Expected. wf says the identity is missing, or it sets one for that merge.

Actual. Any merge error becomes `does not merge cleanly into returns`. Three tests fail for this when there is no git identity:

- `divergent_push_is_refused_and_a_valid_extension_is_accepted` (`tests/lab_0423.rs`)
- `push_accepts_a_prefix_extension` (`tests/page_0423.rs`)
- `push_refuses_when_the_published_log_is_not_a_prefix` (`tests/page_0423.rs`)

Repro: `repro/10-empty-author-env.sh`, `repro/16-push-merge-needs-identity.sh`.
Test: `empty_author_env_still_files_the_return`.

With `GIT_AUTHOR_NAME` set empty, two library tests also fail (`snapshot_lists_files_inside_untracked_directory`, `snapshot_diff_excludes_unchanged_preexisting_dirty_file`). They pass `-c user.name`, and the empty env overrides it. With the env unset, those two pass.

### 12. A symlink at the document path is followed

Severity: annoying.

Steps. Before `wf work`, make `game/docs/new.md` a symlink to a file outside the repo. Type the words.

Expected. The words stay in the repo. A link that leaves the repo is refused.

Actual. The words are written through the link. The commit stores the symlink (mode `120000`), not the words. `file-exists` still passes, because the link points at a file.

Repro: `repro/13-symlink-follow.sh`.

### 13. `kill -9` leaves the page lock and an open claim

Severity: annoying.

Steps. Start `wf work`, claim the pass, and kill the process with `kill -9` while it is waiting for the next line.

Expected. The next `wf work` can continue. A dead lock does not need a hand delete.

Actual. `.wf-lock` remains. There is no saved session, because the process died before `stop`. The next `wf work` waits about 5 seconds, then says another command is writing the page and tells you to remove the file. `wf status` still works and shows the claim open. After you delete the lock file by hand, you can go on.

A lock file you plant on purpose gets the same message. That part matches the text wf already prints.

Repro: `repro/14-kill9-stale-lock.sh`.

## Hardening later

Framing first (t813u). These are ideas. I did not build locks or guards.

### 14. A pack check is a shell command

A pack check that is not `file-exists:` is run with `sh -c`. I used `touch` on a marker outside the repo. `wf work` created the marker. The check's exit code became the proof.

Idea. Keep today's shell checks until Matthew says otherwise (question 4). When you do harden: allow `file-exists` only inside the returned tree, and run any other command with a short allow-list. Do not do that in this pass.

Repro: `repro/15-pack-check-is-a-shell.sh`.

### 15. No size cap on an interview answer

A 200,000 character outcome was accepted. The page log grew to about 408 KB. Nothing crashed. A later cap can wait.

## Questions for Matthew

### Question 1

Should `Matthew` and `matthew` count as the same person on the builder check?

Why it matters. The check that blocks a builder from checking their own work is an exact string compare. One letter of case is enough to get `check 05.01: pass`.

Options. Fold ASCII case. Keep exact text. Fold case only for the builder check, and leave other names exact.

Suggested default. Fold ASCII case on the builder check. Do not build it until you say so.

### Question 2

May Prime sign off a pass Prime also claimed, after a different person has checked it?

Why it matters. I ran the loop with `pri` as the worker and `chk` as the checker. Signoff and close as `pri` both succeeded. Axiom 9 is met by the other checker. D141 still has Prime close.

Options. Allow it, as now. Refuse signoff when the signer is the claimant. Refuse only a passed signoff in that case.

Suggested default. Leave it. The other checker is the second view. Say if you want the signer to be a third person.

### Question 3

Does ruling D04 (printable ASCII plus newline only) apply to words a worker types into a doc?

Why it matters. D04 on `prima/build` is a ruling. This branch's character table allows `café` and `文档`, and `wf work` saved both. The page log is not the book file D04 was written for. I did not choose.

Options. Refuse non-ASCII in typed words. Allow it in docs, and keep escaping it on the page views. Leave the current table.

Suggested default. Leave the current table for this build. The practice loop needs real words. Confirm before any refusal.

### Question 4

Should a pack check be allowed to run any shell command?

Why it matters. A bad pack ran `touch` outside the repo during `wf work`. That is how checks work today (`sh -c` on Linux).

Options. Keep the shell. Allow only `file-exists` plus a named list. Jail the command to the returned tree.

Suggested default. Keep the shell for now. Write the risk down. Do not add a lock in this pass.

## Extra phase

I compared the two checks.

`wf work` runs the pack checks in the working tree, then files the return even when a check fails. `wf check` runs the same strings in a throwaway checkout of the return commit.

That split is why defect 1 and defect 2 matter. A path with `..` can pass in the working tree and fail on the commit, or pass in both places by leaving the tree. The shell check (defect 14) runs in both places.

I also checked `wf return --push`. The merge uses `git merge` with no identity fallback. That is defect 11. It does not block the HOWTO loop. It does block a push when git has no identity.

## How to re-run

Build:

```bash
CARGO_TARGET_DIR=target-builder cargo build --release -p wf
```

One repro (exit 1 means the defect is still there):

```bash
bash docs/journal/firesale-2026-12-10/wf-hostile/repro/01-job-file-dotdot.sh
```

Ignored tests (they fail on purpose):

```bash
CARGO_TARGET_DIR=target-builder cargo test --test firesale_hostile -- --ignored
```
