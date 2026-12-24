# One command at a time — apply, check, authorize

**Branch:** `practice/2026-12-24-one-command-at-a-time`  
**Lock commit:** `8a75907b4c6defb11ca08d5817e4e788f432e8b0`  
**Cut from:** `work/cursor` @ `d0196fa8e7b1b449b22d3eb3e6a003fe803068cf`  
**Delivery:** branch push only. No pull request (Prima, Dec 24: Matthew asked to stop the GitHub emails that pull-request activity sends).  
**Date:** 2026-12-24 (America/Chicago)  
**Cores checked (read-only):** `prima/build` @ `e9b8b4eb6164030aa7ea2bc132caf85787149c92` — Workstation v3.2, Layered Intelligence v2.1. Failures log `prima/recovery` @ `1e833cdb5531417ccc0112ddd8ac21a18c79a79d`.

This file is the pull-request description that was not opened.

## What Matthew asked

When two Workstation commands reach one project at the same moment, only one is authorized. His words: apply, check, then authorize one of them. If there are two, pick the first and reject the other. The rejected command saves nothing and says another command is using this project and to run it again.

## What changed

Every gate `Store::open` now applies for the project before it reads the log or rewrites views:

1. **Apply / check:** try an exclusive OS lock on `.ws/gate/command.lock` (`std::fs::File::try_lock`; flock on Linux, `LockFileEx` on Windows). No wait.
2. **Authorize:** first caller holds the lock for the life of that `Store`. Same process may open again (reentrant count) so a nested in-process open does not reject itself.
3. **Reject:** a second process gets exit **7**, JSON `"code": "busy"`, error `another command is using this project; run it again`. No event, no view rewrite, no refusal receipt, no automatic retry.
4. **Crash / kill:** the OS drops the lock when the holder exits. The leftover `command.lock` file may stay; it is not the authority. Nobody has to delete it by hand.

Read-looking commands still apply, because `Store::open` rewrites views. That includes `projects status` and `gate status`.

Different project folders use different lock files, so they do not block each other.

The guided session takes the lock only while a command runs. Waiting at `workstation>` does not hold the project. A session `check` that starts another `ws` does not lock itself out. After `workers launch` returns, a still-running worker does not hold the project, and that worker may run `ws` on the same project.

Page-engine `.wf-lock` is unchanged (still waits up to 5 seconds and can ask a person to remove the file). That is a different lock, reported below, not fixed in this job.

## Fresh Linux baseline on `d0196fa8` (before this lock)

Debug `ws`, disposable copies, 300 paired trials each. Times: 2026-12-24 afternoon America/Chicago.

| Pair | Lock-up (`gate verify` fails) | Duplicate event `n` | At least one command failed |
| --- | --- | --- | --- |
| `projects pause` + `workers message` | **47 / 300** | **47 / 300** | 263 / 300 (mostly `meta.json.tmp` rename) |
| `projects pause` + `projects status` | **0 / 300** | **0 / 300** | **267 / 300** (status still writes views) |
| two `projects pause` | **84 / 300** | **84 / 300** | 238 / 300 |
| heavier: pause + two readers, 25 trials | **0 / 25** | **0 / 25** | not counted |

Earlier numbers (220/300, 60/300, 152→0, 24 of 25) were on the first lock-up fix, not this tip. On today’s merged tip, pause+status no longer left the project unopenable in 300 trials, but it still failed a command 267 times. Two writers still duplicated `n` and locked the project. The heavier 25-trial loop did not lock on this tip; that loop is short and can miss the window.

Windows was not tried on the old tip.

## After this lock, same Linux pairs

| Pair | Lock-up | Duplicate `n` | Busy reject (exit 7) | Both exit 0 | Other fail |
| --- | --- | --- | --- | --- | --- |
| pause + message, 300 | 0 | 0 | 300 | 0 | 0 |
| pause + status, 300 | 0 | 0 | 300 | 0 | 0 |
| pause + pause, 300 | 0 | 0 | 300 | 0 | 0 |
| heavier 25 | 0 | 0 | — | — | — |

## Done / why

| Item | Status | Why |
| --- | --- | --- |
| Apply, check, authorize one command | **Done** | Lock in `Store::open` before any view write. |
| Two real `ws` processes, many times | **Done on Linux** | `two_real_ws_processes_one_project_many_times`: 80/80 overlaps rejected; project opened; no repeated `n`; rejected command left the log and `refusals.jsonl` unchanged. Same test **fails on d0196fa8** (trial 0: `meta.json.tmp` rename / command error). |
| Rejected means rejected | **Done** | Exit 7, JSON `busy`, message names the project and says run it again. Holder test: reject in under 2 seconds, no wait, no retry. |
| Kill / crash does not leave the project held | **Done on Linux** | Forced stop of the lock holder, then `projects status` enters. 20 kill-during-`ws` trials: next command enters, verify opens, no duplicate `n`. |
| Different projects | **Done** | Hold project A; project B `projects status` succeeds. |
| Session waiting for typing | **Done** | After sign-in, session sits at `workstation>`; another `ws projects status` succeeds. |
| Nested command / launched worker | **Done, with one named race** | Session `check` starts another `ws` and is not told busy. Sleeping launched worker: `projects status` succeeds. After launch returns, a worker that runs `ws projects status` succeeds. |
| Linux full `cargo test` | **Done** | `WORKSTATION_ROOT` unset; `cargo test -q` exit 0. |
| Checklist checker | **Done** | `requirements_matrix_check.py --self-test` and check: **199** rows, PASS. Matrix not edited. |
| Windows | **Not run here** | Tests use `File::try_lock`, `Child::kill`, and `cmd` worker scripts so they can run on Windows. Prima starts that run on the tip. Gap: this agent has no Windows host. |

## Not done / why

| Item | Status | Why |
| --- | --- | --- |
| Windows proof | **Open** | Same tests should run there. If `try_lock` or session pipes behave differently, that is a finding. |
| Pull request | **Not opened** | Prima delivery change after Matthew’s email complaint. |
| Matrix rows marked built | **Not written** | Proposed below. Card: do not mark built in the matrix without the Checker. |
| Page `.wf-lock` | **Report only** | Still a create-new file, 5 second wait, and “if none is running, remove that file.” Out of this gate job. |
| Network / NFS folders | **Cannot be made certain** | OS locks on some network mounts are advisory or missing. Disposable local projects only. |
| Worker that calls `ws` *during* `workers launch` | **Cannot be made certain** | Launch still holds the project until it records the pid. A worker that starts `ws` in that window can get busy and must run again. After launch returns, the worker is not locked out. |
| Two commands that do not overlap | **By design** | If the first has already finished, the second is authorized. “First wins” applies when both apply at the same moment. |
| Core text “No locks…” (Workstation v3.2, t813u) | **Report only** | Matthew’s Dec 24 ruling for this job is the apply/check/authorize lock. Core wording was not edited. |

## Proposed checklist rows (not written into the matrix)

| ID | Text | Proof on this branch |
| --- | --- | --- |
| **Q-CMD-1** | Two overlapping gate commands on one project: first authorized, second rejected; project opens; no duplicate event `n` | `cargo test --test one_command_at_a_time two_real_ws_processes_one_project_many_times` |
| **Q-CMD-2** | Busy reject: exit 7, JSON `code` `busy`, plain “run it again”, no wait, no retry, nothing saved | `busy_is_immediate_and_has_its_own_json_code` |
| **Q-CMD-3** | Kill or crash of the holder frees the project with no hand-cleared file | `killed_holder_does_not_leave_project_held` · `killed_ws_command_does_not_leave_project_held` |
| **Q-CMD-4** | Different projects do not block; idle session does not hold; nested `ws` / launched worker does not lock itself out after the parent command ends | `different_projects_do_not_block_each_other` · `session_waiting_for_typing_does_not_hold_project` · `session_command_that_starts_ws_does_not_lock_itself_out` · `launched_worker_still_running_does_not_lock_project` · `launched_worker_can_run_ws_on_the_same_project` |
| **Q-CMD-5** | `projects status` applies, because open rewrites views | `projects_status_applies_for_the_project` |

Do not mark these built until the Checker runs them, including Windows.

## Matthew choices (if he wants a different shape)

1. **Exit code.** Now: new exit **7** and JSON `busy`, so a worker can tell “busy, run it again” from refused (3) or a real error (1). Why it matters: scripts that only know 0–6 will see an unknown failure code. Options: keep 7; or exit 3 with JSON `busy`; or exit 1 with JSON `busy`. Recommendation: keep **7** and `busy`.
2. **Worker during launch.** Now: a worker that calls `ws` before launch returns can be rejected. Options: leave it (worker runs `ws` again); or let a child of the holder inherit authorization. Recommendation: leave it. Inheritance is a second lock design, and launch is short.
3. **Wait instead of reject.** Matthew already said reject the other. Current code does that.

## Checker card (forward unchanged)

Checker: you must not have built this. Work from branch `practice/2026-12-24-one-command-at-a-time` at the tip Prima names. Do not open a pull request.

1. Confirm the tip is not `d0196fa8e7b1b449b22d3eb3e6a003fe803068cf`. Confirm `work/cursor` was not pushed.
2. On Linux, `WORKSTATION_ROOT` unset: `cargo test --test one_command_at_a_time -- --nocapture`. All tests in that file must pass. Expect `ONECMD_TRIALS=80` with rejected overlaps, project opens, no duplicate `n`.
3. On a clean worktree of `d0196fa8`, copy only `tests/one_command_at_a_time.rs` and run `cargo test --test one_command_at_a_time two_real_ws_processes_one_project_many_times -- --exact`. It must **fail**.
4. Linux: `cargo test -q` and `python3 scripts/requirements_matrix_check.py`. Both must pass. Matrix stays 199 rows.
5. Windows: same `one_command_at_a_time` tests. If a test cannot run, name the gap and the reason. Do not mark Windows done from a Linux run.
6. Pair trial on the tip: copy a small project, start `projects pause` and `workers message` together, then `gate verify`. Repeat for `projects pause` with `projects status`. Project opens; no duplicate event numbers; one command may exit 7 with JSON `busy`.
7. Forced stop: hold or kill a command; next `projects status` must enter without deleting `command.lock` by hand.
8. Report pass or fail per DONE WHEN line. Do not mark proposed rows built in the matrix.

## Unprompted

- On d0196fa8, pause+status failed a command 267/300 times even when verify still opened. Status is not read-only.
- Fail-on-old cargo test failed on the first trial with a `meta.json.tmp` rename error, which is the same race as the baseline.
- Guided session asks “You are … Right? (yes / no)” before `workstation>`. A test that waits only for `workstation>` without answering yes hangs, because the read never times out.
- `command.lock` may remain on disk after a crash. The 9.13 stale-`.lock` debris test still passes: leftover files without an OS lock do not block.
