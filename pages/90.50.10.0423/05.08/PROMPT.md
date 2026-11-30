=== WORKSHOP JOB 90.50.10.0423.05.08 ===
Pack hash: f184f623521ac3cb54c51c55a15ab34af397e11003a15ea0f976602d5361c350 (log entry 93, 2026-11-30T22:28:41Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0423 08 --as <your-name>
Repo: work   Branch: grok4/0423-close-who-2026-11-30   Start: bc8308b8b398e001b561abf1fc4179d0ca8923a0
Read first: pages/90.50.10.0423/05.08/AGENTS.md (sha256 8513aa4291b3), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal (Matthew's ruling at 6:05 PM EST Nov 29 that only Prime closes and runs publish-pack; t734u, t737u and t738u, 5:26 PM EST Nov 30): a non-prime close after a prime signoff is refused, and a non-prime publish-pack is refused. The test is in its own file, tests/page_close_who.rs. The live pin does not move.
Builder: Grok-4. Pack drafted by Checker-1 (0707.05.05, docs/checks/ at f367bf2a); start retargeted to the closed 0424.05.02 tip bc8308b8 and issued by Prima (t734u, t738u). Branch: grok4/0423-close-who-2026-11-30, from bc8308b8.
Done when: fn non_prime_close_is_refused in tests/page_close_who.rs refuses a stranger closing after a prime signoff and refuses a non-prime publish-pack, and it can still fail.
Done when: if publish-pack needs a file outside src/cmd.rs and src/lib.rs, the job stays need and Matthew decides.
Done when: the Windows and Linux failure names are no newer than the start list, and the official return is on grok4/0423-close-who-2026-11-30.
Jobs:
  w01: SETUP. Create the branch Prima names with --branch from bc8308b8b398e001b561abf1fc4179d0ca8923a0 and push it. Record the folder, the OS, git --version, cargo --version, and the clock time you start (EST). Use a CARGO_TARGET_DIR only this branch uses.
  w02: Read close, signoff, publish_pack, and the lib.rs publish-pack call at the lines named above. Write your own why for the prime check. Paste the function signatures you found. If a line has moved, say the new line and keep going.
  w03: Run the check at this start and paste the exit code. Checker-1 recorded exit 1. The name is absent.
  w04: After lock_block in close, refuse a who who is not prime, using the same refusal shape must_be already uses for signoff. Do not remove the check that the signoff signer was prime at that entry.
  w05: Make publish-pack refuse a non-prime. who is in scope in lib.rs before the call. If passing it into publish_pack stays inside src/cmd.rs and src/lib.rs, do that. If it does not, stop. This job is need. Matthew decides. Do not add a parameter in a file this pack does not name.
  w06: Add tests/page_close_who.rs. fn non_prime_close_is_refused covers both refusals. Use Env the way tests/page_0408.rs does, including lockout. Do not edit tests/wf.rs.
  w07: Show the new test can still fail. Run it once with the refusal taken out, on a throwaway copy, and paste the failure. Restore the refusal. The absent name at the start is the other half of that proof.
  w08: cargo test --offline --no-fail-fast at the tip. Paste every failure name beside the pin list in the 0707.05.05 notes. A new name makes this job need. Do not require the suite to exit 0.
  w09: Linux, if you can run it. Set a git identity only on that one cargo command. Do not export it (catch 62, catch 63). If you cannot, this job is need and Prima runs it. Do not invent a Linux result.
  w10: If you claim, wf lockout first, then the claim, then wf release. If you cannot run wf, skip claim and return and say so.
  w11: The return is its own commit. Each job has your own why, then did, then issues. A line starting Time spent gives the clock times (EST). Trailer: Builder: Grok-4. Commit by path. Push only the granted branch. No force.
May touch: src/cmd.rs, src/lib.rs, tests/page_close_who.rs, .workshop/returns/90.50.10.0423.05.08.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: git grep -q -F -e "fn non_prime_close_is_refused" -- tests/page_close_who.rs
Done when (face 01): fn non_prime_close_is_refused in tests/page_close_who.rs refuses a stranger closing after a prime signoff and refuses a non-prime publish-pack, and it can still fail.
if publish-pack needs a file outside src/cmd.rs and src/lib.rs, the job stays need and Matthew decides.
the Windows and Linux failure names are no newer than the start list, and the official return is on grok4/0423-close-who-2026-11-30.
Stop if: publish-pack needs a file outside may touch; you edit tests/wf.rs or src/board.rs; a failure name is not on the start list; you move the pin; you run wf check, signoff, close, grant, or publish-pack (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.0423/05.08/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0423.05.08.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0423 08 --branch grok4/0423-close-who-2026-11-30 --commit <sha> --file .workshop/returns/90.50.10.0423.05.08.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
