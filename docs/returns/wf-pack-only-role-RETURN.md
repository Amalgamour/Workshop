# Return: wf-pack-only-role

## 1. Header

Pack id: wf-pack-only-role-2026-11-29
Branch: grok4/wf-pack-only-role-2026-11-29
Start SHA: b382c7c5debf274502d1d1f9371815f37915eb96
Role commit: 4884d832bfd402eda9176d9728237512a99f5b50
Return commit: 6fac4bfd7aae04f25b2a14f7efdb4fcf08ed01b6
Tip: the follow-up commit whose parent is 6fac4bfd7aae04f25b2a14f7efdb4fcf08ed01b6. This commit lists the return SHA. Its own SHA is git rev-parse HEAD on this branch. No third stamp.
Finished: 2026-11-29 14:29 EST
cargo --version: cargo 1.99.1 (5f94df478 2026-08-27)
rustc --version: rustc 1.99.1 (58cf8f9c3 2026-10-13)

SETUP
Local folder: C:\Users\misg\workshop\grok4
Clone remote: origin https://github.com/Amalgamour/Workshop (fetch and push)
core.autocrlf on this clone: false
Start commit cat-file: commit
Branch was free before create (git ls-remote printed no line).
Branch created at the start SHA and pushed. No force.
cargo build at the start commit: Finished dev profile in 5.37s, exit 0.
CARGO_TARGET_DIR: C:\Users\misg\AppData\Local\Temp\target-grok4-2026-11-29

Files on this branch:
https://github.com/Amalgamour/Workshop/blob/grok4/wf-pack-only-role-2026-11-29/src/pack_delegate.rs
https://github.com/Amalgamour/Workshop/blob/grok4/wf-pack-only-role-2026-11-29/src/lib.rs
https://github.com/Amalgamour/Workshop/blob/grok4/wf-pack-only-role-2026-11-29/src/page.rs
https://github.com/Amalgamour/Workshop/blob/grok4/wf-pack-only-role-2026-11-29/tests/page_pack_delegate.rs
https://github.com/Amalgamour/Workshop/blob/grok4/wf-pack-only-role-2026-11-29/docs/returns/wf-pack-only-role-CMD-HOOK.md
https://github.com/Amalgamour/Workshop/blob/grok4/wf-pack-only-role-2026-11-29/docs/returns/wf-pack-only-role-DRAFT.txt
https://github.com/Amalgamour/Workshop/blob/grok4/wf-pack-only-role-2026-11-29/docs/returns/wf-pack-only-role-RETURN.md

## 2. MVP result

Met.
The live `wf pack` path for a delegate waits on the hook. The tests use `may_pack`. That is the allowed stand-in.

Done when: may_pack is true for the Prime or a live pack-delegate, and false for anyone else.
Proof: src/pack_delegate.rs:12 may_pack. cargo test --lib, test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s.
Named tests: prime_may_pack_and_a_stranger_may_not, grant_lets_the_delegate_pack_and_prime_stays_prime, page_0701_prima_stays_prime_codex_may_pack_and_cannot_close.

Done when: a pack-delegate cannot signoff, close, set-prime, withdraw, grant, or publish-pack. Prime stays Prime.
Proof: help at src/lib.rs:26 and src/lib.rs:30. Guard at src/lib.rs:243 and src/lib.rs:219.
cargo test --test page_pack_delegate, test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.15s.
Prime stays prima in page_0701_prima_stays_prime_codex_may_pack_and_cannot_close. The log has no kind prime.

Done when: cargo test --lib, cargo test --test page_pack_delegate, and cargo test --test page_0408 pass.
Proof: --lib 60 passed, finished in 0.27s. page_pack_delegate 6 passed, finished in 1.15s. page_0408 9 passed, finished in 8.08s. All exit 0.

Done when: the pack() hook is written, and this return is pushed.
Proof: docs/returns/wf-pack-only-role-CMD-HOOK.md. Old line and new line are quoted in task 7.
Push: this branch only, after this follow-up commit. No force.

## 3. Tasks

### 1. SETUP

(1) Why: This task exists so the pack starts on one shared kit line, the P1 tip, on its own named branch that is pushed before any code changes. That gives a clean lineage other packs can share, and it proves the builder has the granted branch and a working build before touching the role. It serves axiom 6 Lineage (one start commit, history not rewritten, branch created from that commit) and axiom 1 Authority (push only the granted branch, never prima/build or main). It also serves axiom 5 Frame (the folder, remote, SHA, and cargo version are the frame the rest of the pack sits in).

(2) Did: done. On grok4/wf-pack-only-role-2026-11-29 at b382c7c5debf274502d1d1f9371815f37915eb96. Branch pushed. cargo 1.99.1 (5f94df478 2026-08-27). cargo build finished in 5.37s. Done when met.

(3) Issues: none

### 2. Read

(1) Why: This task exists so the pack-only role is built from the real gap, not from a guess. Reading the pyramid, the Codex sub-lead section, the 0701 frame, and the live set-prime and pack checks shows that Codex was about to be made Prime just to pack. That would break axiom 9 Trial (the builder does not sign off or close its own work) and axiom 3 Leads (Prima stays the page Prime; a sub-lead packs its track and does not become the lead). It also serves axiom 4 Why (the before-note records why set-prime is the wrong fix) and axiom 1 Authority (who may pack stays distinct from who may close).

(2) Did: done. Read-only on origin/prima/build and the start commit. Done when met.

Spots:
docs/spec/WF-SUBLEAD-PYRAMID.md §2 to §5. Pack is only the Prime. close has no must_be. publish-pack has no actor gate. §3 says the sub-lead packs as Prime of a child and never closes its own page. §5 says Codex may pack and may not publish-pack.
docs/plan/SUB-LEADS.md Codex section. t623u: Codex may pack its track and may not close or sign off.
docs/plan/WF-SUBLEAD-BUILD-FRAME.md. Six pyramid passes plus close requires Prime. This pack does not build those passes.
docs/plan/CODEX-SUBLEAD-FRAME-0701-LAB-0408.md. Codex packs the 0701 lab and never closes or signs off.
src/cmd.rs:214-218 set_prime. Person or current Prime, with --ref.
src/cmd.rs:363 pack. src/cmd.rs:365 must_be(p, who, "prime").
src/cmd.rs:1026 signoff is Prime. src/cmd.rs:462 withdraw is Prime. src/cmd.rs:221 grant is the person.
src/cmd.rs:1071 close has no must_be. src/cmd.rs:810 publish_pack has no actor check.
src/page.rs:199-200 KINDS was 20 kinds. src/page.rs:203 PASS_KINDS is 10 kinds.
src/page.rs:533-536 at the start was the withdraw replay. It is now src/page.rs:539-542. The arm was not edited.
src/lib.rs:5-13 mods. src/lib.rs:21-51 help. Dispatch was src/lib.rs:240-256.

0701 gap: 0701's Prime is still prima. Codex may pack its track and must not close. wf pack allows only the Prime. set-prime would make Codex Prime, and then Codex could sign off. That is the wrong fix. A pack-only delegate lets Codex pack. prima stays Prime.

(3) Issues: none

### 3. Baseline

(1) Why: This task exists so the pack has a before-picture of the kit. The lib tests and the 0701 withdraw test (page_0408) must already pass at the P1 tip, or a later green run would hide a break I caused. It serves axiom 6 Lineage (the start commit is the known-good parent) and axiom 9 Trial (the old withdraw behavior is the predecessor this pack must not break). It also serves axiom 5 Frame (the baseline is the edge: do not weaken P1).

(2) Did: done. At the start commit, before any src edit. Done when met.
cargo test --lib: test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
cargo test --test page_0408: test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.45s

(3) Issues: none

### 4. may_pack

(1) Why: This task exists to put the pack rule in one place before any command uses it. may_pack is true for the Prime or the live delegate, and false for anyone else, so compute enforces the grant (axiom 1) and the delegate is not made Prime (axiom 3: a lead is not authority). The unit tests are the first trial of that rule (axiom 9).

(2) Did: done. src/pack_delegate.rs in 4884d832bfd402eda9176d9728237512a99f5b50. Done when met.
Unit tests:
prime_may_pack_and_a_stranger_may_not
grant_lets_the_delegate_pack_and_prime_stays_prime
revoke_ends_the_delegate_and_keeps_the_grant_line
stranger_cannot_grant_or_revoke
delegate_is_refused_for_signoff_close_set_prime_withdraw_grant_and_publish_pack
cargo test --lib: 60 passed; 0 failed; finished in 0.27s

(3) Issues: none

### 5. Log kind

(1) Why: This task exists so the delegate grant is a log entry, not a memory. A later load must still see who may pack, and an old log with no such entry must still load. That is axiom 6 Lineage (a new step, the past not rewritten) and axiom 8 Connection (the live delegate is the written log, not a side file). Axiom 1 follows: replay is what makes the grant live.

(2) Did: done. src/page.rs KINDS now has pack-delegate (21 kinds). PASS_KINDS was not changed. Replay is src/page.rs:420 and src/page.rs:511. Done when met.
Tests: grant_reloads_and_a_page_with_no_entry_still_loads, a_forged_delegate_by_a_stranger_does_not_load, a_page_with_no_delegate_entry_still_loads.
A revoke writes a new line. The grant line stays. src/pack_delegate.rs revoke_ends_the_delegate_and_keeps_the_grant_line.

(3) Issues: none

### 6. Command

(1) Why: This task exists so a person can grant the pack role through wf, with a --ref, and only the person or the Prime may do it. The same spirit as set-prime, but it does not change who is Prime. It serves axiom 1 Authority (granted, never claimed, with a ref) and axiom 4 Why (the ref is the recorded reason). Help text states the limit so the delegate is not told they may close (axiom 5 Frame, axiom 9 Trial).

(2) Did: done. src/lib.rs help and dispatch call pack_delegate::set_pack_delegate. src/cmd.rs was not edited. --ref is required. A stranger is refused. Done when met.
Help test: help_says_a_pack_delegate_may_pack_and_may_not_close
Command tests: help_names_pack_delegate_and_says_no_close, grant_revoke_and_stranger_refused

(3) Issues: none

### 7. Hook

(1) Why: This task exists because pack() still checks only the Prime, and src/cmd.rs belongs to Grok-3. The hook is the exact one-line swap so a later pass can seat may_pack without this pack editing cmd.rs. It serves axiom 1 (the check that will enforce the grant) and axiom 8 (a written connection from pack() to may_pack). It stays inside the frame: only the pack() prime check (axiom 5).

(2) Did: done. docs/returns/wf-pack-only-role-CMD-HOOK.md in 4884d832bfd402eda9176d9728237512a99f5b50. Done when met.
Old line, src/cmd.rs:365: must_be(p, who, "prime")?;
New line: crate::pack_delegate::must_may_pack(p, who)?;
No other cmd.rs edit is in the hook.

(3) Issues: none

### 8. Tests

(1) Why: This task exists to prove the role on a page, including a 0701-shaped case: prime prima, delegate Codex, Codex may pack, Codex cannot close. A stranger cannot pack. Revoke ends the right. It serves axiom 9 Trial (hostile cases, not only the happy path) and axiom 1 Authority (Prime stays Prime). Windows-safe tests so the proof runs on Matthew's PC (axiom 5).

(2) Did: done. tests/page_pack_delegate.rs. No std::os::unix. Done when met.
Tests:
help_names_pack_delegate_and_says_no_close
prime_still_packs
grant_revoke_and_stranger_refused
delegate_may_pack_and_cannot_signoff_close_set_prime_withdraw_grant_or_publish_pack
page_0701_prima_stays_prime_codex_may_pack_and_cannot_close
a_page_with_no_delegate_entry_still_loads
cargo test --test page_pack_delegate: 6 passed; 0 failed; finished in 1.15s
cargo test --lib: 60 passed; 0 failed; finished in 0.27s
cargo test --test page_0408: 9 passed; 0 failed; finished in 8.08s

(3) Issues: none

### 9. Fail as designed

(1) Why: This task exists to show the new tests fail on the start commit, before the role exists. A green test that also passed at the start would not prove this pack. It serves axiom 9 Trial (the predecessor is opened read-only and the new proof breaks there) and axiom 6 Lineage (the start commit is the parent the tests are measured against).

(2) Did: done. Worktree at b382c7c5debf274502d1d1f9371815f37915eb96. Only tests/page_pack_delegate.rs was added. src/pack_delegate.rs was absent. Worktree removed after. Done when met.
cargo test --test page_pack_delegate exit 101. The test file did not compile. 22 errors. No test ran.
E0433: cannot find pack_delegate in wf. That hits may_pack in prime_still_packs, grant_revoke_and_stranger_refused, delegate_may_pack_and_cannot_signoff_close_set_prime_withdraw_grant_or_publish_pack, page_0701_prima_stays_prime_codex_may_pack_and_cannot_close, and a_page_with_no_delegate_entry_still_loads.
E0609: no field pack_delegate on Page. That hits the same tests where they read the field.
help_names_pack_delegate_and_says_no_close had no error of its own. It did not run, because the file failed to compile. On the start commit, wf help has no set-pack-delegate line, so that assertion would fail if the file compiled.

(3) Issues: none

### 10. cmd.rs still Prime-only

(1) Why: This task exists so nobody thinks wf pack already lets the delegate through. cmd.rs:365 is still the Prime check. End-to-end pack waits on the hook. It serves axiom 7 Missing (the hole is named, not invented as done) and axiom 4 Why (the return says why the full pack path is not live yet). Axiom 9: do not treat an unseated hook as a passed trial.

(2) Did: done. Read-only. src/cmd.rs was not edited. At 4884d832bfd402eda9176d9728237512a99f5b50, git show HEAD:src/cmd.rs lines 363-366 are:
363: pub fn pack
364: p.lock_block(who, Some("05"))?;
365: must_be(p, who, "prime")?;
366: not_halted(p)?;
The hook is not applied. End-to-end wf pack as a delegate waits on a later pass (t643u). Done when met.

(3) Issues: none

### 11. Draft

(1) Why: This task exists to leave a draft a later real pass can pack, with every REQUIRED field, and with src/cmd.rs only as the hook. It serves axiom 5 Frame (outcome, start, may touch, checks, stop if) and axiom 6 Lineage (the candidate commit is named, and Prima confirms it). Axiom 7: start is a candidate until Prima confirms, so it is not invented as the live start.

(2) Did: done. docs/returns/wf-pack-only-role-DRAFT.txt. Every REQUIRED field is filled: outcome, repo, start, may touch, checks, stop if. None are blank. start names 4884d832bfd402eda9176d9728237512a99f5b50 and says Prima confirms it at draft. may touch is this pack's file list plus src/cmd.rs. The draft and this return were committed in 6fac4bfd7aae04f25b2a14f7efdb4fcf08ed01b6. Done when met.

(3) Issues: none

### 12. Return

(1) Why: This task exists so the work is a written return Prima can read, on the granted branch, even if some tasks are only partly done. It serves axiom 4 Why (each task keeps the why written before the work) and axiom 6 Lineage (commit SHAs, start SHA, the tip). Axiom 8 connects the files to the branch. The return itself is never declined.

(2) Did: done. This file. Committed by path with trailer Builder: Grok-4. Pushed only to grok4/wf-pack-only-role-2026-11-29. Done when met when the push lands. The full link is the last line of the run.

(3) Issues: none

## 4. Not done

None. No task was partly done or declined.

wf pack as the delegate is not live. That is named in task 10. It is not a declined task. The tests use may_pack, which this pack allows.

## 5. Issues found

src/cmd.rs:365 still checks only the Prime. The hook file has the one-line swap. This pack did not edit cmd.rs.

src/cmd.rs:1071 close has no must_be. A person who is not the delegate can still close if they hold the lock. This pack refuses the live delegate in src/lib.rs:243. It does not fix close for everyone. That fix is the pyramid pass that adds must_be, and it needs cmd.rs.

src/cmd.rs:810 publish_pack has no actor check. This pack refuses the live delegate in src/lib.rs:219. A stranger can still reach the old packs-branch check.

tests/page_0423.rs:233 withdraw_still_runs_without_a_lockout calls withdraw with no --why. On this tree it failed: missing --why. src/cmd.rs withdraw was not edited. P1 already requires --why. I did not change that test. It is outside this pack's file list.

The withdraw replay arm moved from src/page.rs:533-536 to src/page.rs:539-542 because lines were added above it. The arm body was not changed. cargo test --test page_0408 passed, including old_withdraw_log_without_why_still_replays.

## 6. Noticed beyond the tasks

The pyramid §3 still says the sub-lead packs as Prime of the child. This pack is the thinner stair: a delegate packs, and the Prime stays Prime. Those two designs will fight if both are built. I did not change the pyramid.

set-pack-delegate stores role person, even when the Prime runs it. That matches set-prime at src/cmd.rs:218.

I did not read section 6 of the work page.

## 7. Authority needed next

What: Seat the pack() hook. Replace src/cmd.rs:365 only.
Who: Prima, or whoever Prima assigns to src/cmd.rs (Grok-3 holds that file).
Why: Until that line calls must_may_pack, wf pack still rejects the delegate.

What: Confirm the draft start 4884d832bfd402eda9176d9728237512a99f5b50, or name another SHA.
Who: Prima.
Why: The draft says the candidate is not live until Prima confirms it.

What: Say whether close's missing must_be (src/cmd.rs:1071) is a later pyramid pass.
Who: Prima or Matthew.
Why: This pack blocks the delegate. It does not make close Prime-only for everyone. Doing that needs src/cmd.rs.

What: Say how this delegate and the pyramid "sub-lead is Prime of the child" meet.
Who: Matthew or Prima.
Why: Both are written. Only one should govern pack on 0701.

## 8. Look-back on the whys

Task 1 matched. The branch, the start SHA, and the build were the frame.

Task 2 matched. set-prime is the wrong fix. One part was narrow. I did not expect close to lack a Prime check. The delegate could have closed through that hole. The guard in lib.rs is the fix that stays out of cmd.rs.

Task 3 matched. The baseline was green, and page_0408 stayed green.

Task 4 matched. may_pack is the rule, and the Prime is not replaced.

Task 5 matched. The grant is a log line. Reload sees it. An old page still loads.

Task 6 matched, and was a bit narrow. The why was the grant command. The tests also needed the delegate blocked on close and publish-pack. That guard is in lib.rs, next to the command. The why did not name it. The work showed the why was incomplete, not wrong.

Task 7 matched. The hook is one line, and cmd.rs was not edited.

Task 8 matched. The 0701 case keeps prima as Prime. Codex may_pack is true. Codex cannot close. Full wf pack was not driven. The task text allows that.

Task 9 matched in aim, and the shape was narrower than I pictured. I expected each test to run and fail. The file failed to compile, so no test ran. The compiler errors name the missing module and the missing field. The help test had no error line of its own.

Task 10 matched. The hole is still cmd.rs:365.

Task 11 matched. The start SHA is a candidate. Prima has not confirmed it.

Task 12 matched. The return is the record, including the parts that wait on Prima.

No why was fully wrong. Task 2 and task 6 were too narrow about close. Task 9 was too narrow about a compile failure versus a failed assertion.

## 9. Checker line

Checker: compare each task's Why against the pack's own reason in section 6 of docs/plan/WORK-PAGE-2026-11-29b.md. Mark match, partial or miss, with one line on what differs.
