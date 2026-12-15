# LOOP 2 — truth of today's wf

SCAFFOLDING. Tester notes. Not a wf page.

- Run: CURSOR-WF-TEST-01, round 1, loop 2
- Start (CST): 2026-12-08 13:43:57 CST
- End (CST): 2026-12-08 13:47:08 CST
- Fetch at loop start: designer tip moved
- Designer tip tested: `f190dfb234215ee76c87a73000614269a442ffc6`
- Designer tip subject: CURSOR-WF-REWRITE-01 Phase C: REPORT done-when 1-7 close
- Designer tip time: 2026-12-08 13:42:35 CST (19:42:35 UTC)
- Previous tip (loop 1): `837b28c7`
- Pin opened: `1034432b` in worktree `/tmp/wf-pin` (detached). Not committed. Not pushed.
- What this loop did not do: it did not re-score the new packs, TEST-LIST, or WALKTHROUGH. Those landed between the two tips. Loops 4 and 5 judge them.

## Files opened

Pin source (read, and three unit tests plus `wf help` run):

- `/tmp/wf-pin/src/lib.rs`
- `/tmp/wf-pin/src/cmd.rs`
- `/tmp/wf-pin/src/page.rs`
- `/tmp/wf-pin/src/status.rs`
- `/tmp/wf-pin/src/board.rs`
- `/tmp/wf-pin/src/pack_delegate.rs`
- `/tmp/wf-pin/src/render.rs`
- `/tmp/wf-pin/templates/pack.txt`
- `/tmp/wf-pin/Cargo.toml`

Design claims (newest tip, read-only):

- `git grep` on `f190dfb2:docs/plan/cursor-wf-rewrite-0445-0449/DESIGN.md`
- `git grep` on `f190dfb2:.../PAGE-0447.md`
- Working-tree PAGE-0446.md line 24 (HELP range), which matches the pin

## What was run

Built `wf` at the pin (`cargo build --bin wf`). Then:

- `cargo test --lib pack_templates_defaults_to_4` — passed
- `cargo test --lib override_decline_is_refused` — passed
- `cargo test --lib done_when_lines_reads_face_01` — passed
- `/tmp/wf-pin/target/debug/wf help` — printed. Close line does not say prime. Publish line does.

Log: `/opt/cursor/artifacts/wf-pin-unit-tests.log`

## Cite table

Each row is one claim about today's wf. "True" means the pin source matches the claim.

| # | Claim | Result | Evidence at 1034432b | Tip |
|---|---|---|---|---|
| 1 | HELP publish line says prime | true | `lib.rs:48`. `wf help` printed the same sentence. | f190dfb2 |
| 2 | HELP close line does not say prime | true | `lib.rs:36` is `close <page> <NN> writes the close record`. `wf help` matches. | f190dfb2 |
| 3 | HELP string is `lib.rs:22–65` | false | HELP starts at line 22 and the string ends at line 53. Line 55 is `pub struct Args`. PAGE-0446:24 already says 22–53. DESIGN.md:307 still says 22–65. See T11. | f190dfb2 |
| 4 | publish-pack refuses a pack-delegate, and the body does not require Prime | true | `lib.rs:218–220` calls `refuse_if_delegate` then `publish_pack`. `cmd.rs:857–873` checks the branch name `packs` and pushes. No `must_be`. | f190dfb2 |
| 5 | publish-pack writes no log entry | true | `lib.rs:121–122` lists `publish-pack` as not a log write. `publish_pack` only runs git. | f190dfb2 |
| 6 | `must_be` compares the actor to prime or person | true | `cmd.rs:69–71` | f190dfb2 |
| 7 | init-page: `--as` must match `--person` | true | `cmd.rs:199`. Function is `cmd.rs:190–219`. | f190dfb2 |
| 8 | set-prime: person or current prime | true | `cmd.rs:223`. The log role on that line's `add` is always `"person"` (`cmd.rs:226`), even when Prime calls it. The gate claim is still true. | f190dfb2 |
| 9 | grant is person only | true | `cmd.rs:230` `must_be(..., "person")` | f190dfb2 |
| 10 | draft is Prime only; function starts at 274 | true | `cmd.rs:274` starts `draft`. `cmd.rs:276` is `must_be(..., "prime")`. | f190dfb2 |
| 11 | A plain draft's template version is `"4"`; `"5"` only if named | true | `cmd.rs:376–378`. Unit test `pack_templates_defaults_to_4_and_refuses_an_unknown_value` passed. | f190dfb2 |
| 12 | pack calls `must_may_pack`, not `must_be` | true | `cmd.rs:392`. Comment at `pack_delegate.rs:16–17` still says pack calls `must_be`. That comment is stale. The design's F4 note is right. | f190dfb2 |
| 13 | Every may-touch path must sit inside the grant | true | `cmd.rs:404–405` | f190dfb2 |
| 14 | Printed done-when comes from face 01, not the pack field | true | `cmd.rs:425` `done_when_lines(&f01.text)`. Unit test `done_when_lines_reads_face_01` passed. The label itself is already stripped once. See T15. | f190dfb2 |
| 15 | Pack log role is always `"prime"`, even for a delegate | true | `cmd.rs:465` `p.add(who, "prime", "pack", d)`. Newest DESIGN.md:228 says "always". That word is right. | f190dfb2 |
| 16 | Claim needs tail pack, first claim wins, no issue gate | true | `cmd.rs:475–478` and `cmd.rs:482`. KINDS has no `issue` (`page.rs:203–204`). `wf help` says "first claim wins". | f190dfb2 |
| 17 | Withdraw is Prime, tail pack, no claim | true | `cmd.rs:490–494`. Function ends at line 499. | f190dfb2 |
| 18 | Lockout is faces 01, 04, 05, and one holder | true | `cmd.rs:607` and `cmd.rs:609–611`. `wf help` says the same faces. | f190dfb2 |
| 19 | try-out only prints; it does not change the lock | true | `cmd.rs:618–636` returns `Ok(())` after prints. | f190dfb2 |
| 20 | release ends at 658; line 660 is not release | true | `cmd.rs:638–658` is `release`. `cmd.rs:660` is `ret_change_paths`. | f190dfb2 |
| 21 | Why-first return law runs only when template version is `"5"` | true | `cmd.rs:697` `let why_first = ver == "5"`. Versions 4 and 5 also require a design-review line (`cmd.rs:687–689`). That extra rule is real and is not the why-block. | f190dfb2 |
| 22 | At return, the official return file is exempt from may-touch | true | `cmd.rs:742` `ch.path != file && !inside(...)` | f190dfb2 |
| 23 | Only the claim holder may return | true | `cmd.rs:723` | f190dfb2 |
| 24 | The builder may not check, including a recheck after the suite | true | `cmd.rs:1010` and `cmd.rs:1058` | f190dfb2 |
| 25 | A second failed check elevates | true | `cmd.rs:1064–1066` counts fail verdicts and appends elevate when `fails >= 2`. | f190dfb2 |
| 26 | Signoff is Prime only | true | `cmd.rs:1074` `must_be(..., "prime")` | f190dfb2 |
| 27 | Close has no Prime `must_be`; role logged is `"tool"` | true | `cmd.rs:1130` starts close with `lock_block` only. `cmd.rs:1155` is `p.add(who, "tool", "close", ...)`. It does require a prior signoff (`cmd.rs:1135–1136`). | f190dfb2 |
| 28 | override-decline exists and its kind is not seated | true | `cmd.rs:1160–1174`. KINDS (`page.rs:203–204`) has no `override-decline`. Unit test `override_decline_is_refused_until_the_kind_is_seated` passed. | f190dfb2 |
| 29 | KINDS has 21 names and ends at pack-delegate; no issue, no page-set | true | `page.rs:203–204` | f190dfb2 |
| 30 | Pack tail's next text is "a builder claims it" | true | `status.rs:33`. Board column says the same: `board.rs:27` `"any builder: wf claim"`. | f190dfb2 |
| 31 | Withdrawn next is a new draft, and the cite is `status.rs:144` | partly | The next text is `status.rs:36`. Line 144 is inside `observe`, a drift sentence, not the withdrawn arm. PAGE-0447:62 and :134 still cite 144. See T10. | f190dfb2 |
| 32 | Book board still says bare `holder` | true | `board.rs:510` `holder {}` | f190dfb2 |
| 33 | Status active line says "held by" | true | `status.rs:46` | f190dfb2 |
| 34 | `render.rs` TEMPLATE_VER is `"5"` and is not the pack default | true | `render.rs:37` plus the comment above it. Pack default proved by row 11. | f190dfb2 |
| 35 | A failed check does not put the tail back to open | true | `page.rs:551–554` sets tail `review`. Nothing in `check` sets tail `open`. | f190dfb2 |
| 36 | "Claim is already gone after return" | false | `page.rs:546–549` sets tail `return` and does not clear `p.claim`. The name stays, and check uses it (`cmd.rs:1010`). See T12. | f190dfb2 |
| 37 | Today's lock has an idle timeout to keep | false | No lock expiry in `lockout` / `release`. Stall hours only label the board and the observer (`board.rs:181`, `status.rs:137`). They do not release the lock. See T13. | f190dfb2 |
| 38 | Intake is enforced as Prime-only | false | HELP and the comment say prime (`lib.rs:50`, `cmd.rs:876`). `intake` takes no actor (`cmd.rs:879`). Dispatch returns before any prime check (`lib.rs:151–152`). See T14. | f190dfb2 |
| 39 | One open claim blocks another | true | `page.rs:294–301` | f190dfb2 |
| 40 | If `--branch` is omitted, pack prints `pass/<name>` | true | `cmd.rs:416–419`. This is the live shape catch 43 complains about. | f190dfb2 |

## Count

- 40 claims checked (more than the 25 asked).
- True: 34
- Partly: 1 (row 31, right behavior, wrong line)
- False: 5 (rows 3, 36, 37, 38, and the "idle timeout exists" half of the design). Row 14's source claim is true; the once-label half is a separate note (T15).

The big behavior claims in the cite index hold: close is not Prime-gated, publish is not Prime-gated, claim does not wait for issue, done-when comes from face 01, template default is 4, why-first is opt-in, second fail elevates, override-decline is unseated. The misses are a bad line, a wrong picture of the claim field, a timeout that does not exist, and an intake gate that is only in the help text.

## Findings

### T10 — major

Withdrawn "next" is cited at the wrong line, and the re-verify did not catch it.

What is wrong: PAGE-0447:62 and PAGE-0447:134 say the next step after withdraw is a new draft at `status.rs:144`. At the pin, that sentence is `status.rs:36`. Line 144 is inside `observe` and talks about face drift. The behavior words ("next is a new draft") are true. The line is not. DESIGN.md section 18 does not list this cite, so the loop 2 cite pass never opened it. Phase C item 2 said every code cite was re-verified.

Evidence: `/tmp/wf-pin/src/status.rs:36` and `:144`. PAGE-0447 on `f190dfb2` lines 62 and 134.

Tip: f190dfb2.

Fix: Change both PAGE-0447 cites to `status.rs:36`. Add PAGE-0446 and PAGE-0447 cites to the same re-verify list as DESIGN.md.

### T11 — minor

The re-verified HELP range is still too wide.

What is wrong: DESIGN.md:307 says the HELP string is `lib.rs:22–65`. The string ends at line 53. Lines 55–65 are the Args parser. PAGE-0446:24 already has the right range. `wf help` ends at the "Root folder" line, which is source line 53.

Evidence: `/tmp/wf-pin/src/lib.rs:53` then `:55`. DESIGN.md on `f190dfb2` line 307. `wf help` output.

Tip: f190dfb2.

Fix: Change the cite index to `lib.rs:22–53`.

### T12 — major

The claim is not gone after return.

What is wrong: DESIGN.md:63 and PAGE-0447:63 say the claim is already gone after return, so a failed check cannot reopen Working. The tail does leave `open` (`page.rs:548`) and a failed check sets `review` (`page.rs:553`). The claim name is not cleared (`page.rs:546–549`). Check refuses the builder by comparing `--as` to that stored name (`cmd.rs:1010`). A builder who "clears the claim" because the design said it was gone would break that test.

Evidence: `/tmp/wf-pin/src/page.rs:546–554`. `/tmp/wf-pin/src/cmd.rs:1010`. DESIGN.md:63 on `f190dfb2`.

Tip: f190dfb2.

Fix: Say "tail leaves open; the claim name stays so the builder still cannot check." Do not tell the close/check pass to delete the claim field.

### T13 — major

There is no lock idle timeout to keep.

What is wrong: DESIGN.md:199 and Q7 (DESIGN.md:295) say keep today's lock idle rule until a number is set. PAGE-0447:70 says the same. The pin never drops a lockout because time passed. `lockout` (`cmd.rs:605–615`) stores a face and a reason. Release is only the holder or an override (`cmd.rs:638–657`). Stall hours are a board and observer label (`board.rs:181`, `status.rs:137`). The observer comment says it stops nothing. A builder who implements "today's idle rule" will either invent a timeout or search and find nothing.

Evidence: no `idle` match under `/tmp/wf-pin/src` except stall-hours labels. DESIGN.md:199 and :295 on `f190dfb2`.

Tip: f190dfb2.

Fix: Change Q7's default to: locks do not expire today; stall is a label only. If Matthew wants an expiry, that is a new rule, not a keep. Flag it. Do not invent the number.

### T14 — minor

Intake is called Prime-only, and the code does not check.

What is wrong: DESIGN.md section 4.1 lists intake as "prime fetch returns" and leaves it unchanged. HELP (`lib.rs:50`) and the comment (`cmd.rs:876`) say prime. `intake` has no `who` argument (`cmd.rs:879`). `lib.rs:151–152` returns before `need_who`. Anyone who can run wf in the run folder can intake. This is a smaller hole than publish, and the design does not plan to close it.

Evidence: `/tmp/wf-pin/src/lib.rs:50` and `:151–152`. `/tmp/wf-pin/src/cmd.rs:879`.

Tip: f190dfb2.

Fix: Say in the "today" column: HELP says prime; the function does not check. Decide in the change plan whether C02-style enforcement includes intake. If it stays out, say why.

### T15 — minor

The double "Done when" label is already stripped.

What is wrong: PAGE-0448 tells the new template to strip a leading "Done when:" so the label prints once (catch 38). `done_when_lines` already drops that label and one space (`page.rs:117–128`). `templates/pack.txt:20` prints `done when:` once in front of `{{done_when}}`. The unit test `done_when_lines_reads_face_01` passed and shows the label removed. The live bug is the source (face 01, not the pack field), not a second label.

Evidence: `/tmp/wf-pin/src/page.rs:633–642` (test). `/tmp/wf-pin/templates/pack.txt:20`. Test run passed.

Tip: f190dfb2.

Fix: Keep C04 as "print the pack field." Do not spend a job on stripping a label the pin already strips. Say that in the pack overview so the builder does not redo it.

## Not a finding

These design notes matched the pin and the tests: close is not Prime-gated; publish refuses only a delegate; claim does not wait for an issue entry; template default is 4; why-first is version 5 only; override-decline append is refused; second fail elevates; pack next-text says claim; board says holder; release's line range was fixed correctly in the cite index.

Model: Cursor (tester)
