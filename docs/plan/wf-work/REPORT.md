# wf work / wf show — build report

Branch: `cursor/wf-work-session-2026-12-09`  
Base pin context: `workflow` at `f8ae3863`  
Design: `claude-build/cores-2026-12-09` (wf Core Design v5, Pack Design v5)

## What was built

| Piece | Description |
|-------|-------------|
| `wf work` | Interactive worker session: sign-in, page, next issued pack (or resume), claim, lockout 05, branch, jobs (old + structured shape), note in return, pack questions, checks, return build, `cmd::ret` filing |
| `wf show <page> <NN>` | Read-only summary; `--full` prints return text |
| Session save | `.workshop/work-sessions/<page>.05.NN.json` on `stop` (not in page log) |
| Tests | `tests/work_session.rs` (piped stdin) |
| Docs | `HOWTO.md`, `setup-practice.sh`, `setup-practice.ps1` |

Not built (per scope): `wf build`, keys/auth, punch clock, web UI.

## Test results

| Suite | Result |
|-------|--------|
| `cargo test --test work_session` | **5 passed** |
| `cargo test --test wf` | **160 passed** |
| Baseline at f8ae3863 | `cargo test --test lab_0423 old_override_survives_succession_and_failed_build_does_not` **still fails** (NotFound on setup; pre-existing) |

## Piped run — old-shape pack (excerpt)

From `work_old_shape_claim_return_and_show` (`templates: 4`, `w01: Write docs/practice.md line`):

```text
Take it? (yes / no) > yes
You have 05.01. I made your branch. I hold the page until you finish.
JOB 1 of 2 w01
Write docs/practice.md line
Why does this job exist? > ...
Type your words for this document item (blank line ends).
> ...
DONE. 05.01 is now "return".
To see it: wf show 10.10.10.9091 05.01
```

Logged: `claim` then `return`; `wf verify` ok; face `06.md` unchanged.

## Piped run — new-shape pack (excerpt)

Pass with `w01: kind: build | ... | file: docs/new.md` and v5 template:

```text
JOB 1 of 2 build
Practice doc
...
Type your words for this document item (blank line ends).
> hello new shape
...
DONE. 05.01 is now "return".
```

Return uses v5 why-blocks; note answers stay on the return, not face 06.

## Gaps / follow-ups

- Resume UX: saved `job_index` is stored; resume re-asks pack-wide questions (could skip when already filled).
- `setup-practice.sh` must release lockouts before Matthew runs `wf work` (script ends with issued pack and released 05).
- No separate flag mode (by design); piped stdin is the test harness.
- `wf build` Prime session is a later pass; this branch only adds worker path without changing existing commands.

## Decisions honored

- W1 typed words in return; document append only for doc paths; code uses `ready`
- W2 `stop` + session file
- t823u note in return; pass cycle unchanged; both pack shapes
- C1 name/role sign-in; Q3 multi-file list; Q4 show summary; Q5 same prompts for models/people