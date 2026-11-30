# Round 3: Prima's full review of Checker-1's checks

Written by Prima, Sun Nov 29, 2026, about 8:40 PM EST, for Matthew (t680u-t682u). Proxy wf steps are under construction (t641u). Nothing is signed off or closed. This is held for Matthew.

## 1. What Checker-1 did

- **Commit:** `6636ec7243375fabe89d86d5a02b335d61c34d9e` on `checker1/check-and-draft-2026-11-29`, 8:27 PM EST commit time (git shows 19:27 -0600). The reports say they were checked 8:17-8:25 PM EST, which fits. Trailer: `Builder: Checker-1`. The commit adds five files under `docs/checks/` and nothing else:
  - `0707.05.03-RETURNS-FOUND.md`
  - `90.50.10.0404.05.05-CHECK.md`: PASS
  - `90.50.10.0423.05.06-CHECK.md`: PASS
  - `90.50.10.0408.05.04-CHECK.md`: PASS WITH FIXES
  - `90.50.10.0706.05.04-CHECK.md`: PASS, first pass
- **Its lane:** in the page logs it ran no `wf check`, signoff, close, grant, publish-pack or pack. No claim or return was logged for the Grok passes. Prima ran them as proxy:
  - 0404: 06 note 50, claim 51, return 52
  - 0423: 63, 64, 65
  - 0408: 39, 40, 41
  - 0706.05.04 was already claimed and returned at entries 30-31.
- **Branch:** it pushed onto the branch of 0707.05.03, a pass that was already returned and checked. No wf pass covers this round of checking (catch 57).

## 2. Prima's independent check (Linux box)

For each tip I ran the full `cargo test --offline --no-fail-fast` and compared it with the same run at the pack's start commit. I ran every pack check on the tip. I read the diff against each job, ran mutation tests on the new tests, and scanned the diffs for secrets.

| Pass | Builder | Tip | Full suite vs start | Pack checks | Mutation | Prima verdict | Checker-1 verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0404.05.05 | Grok-3 | `9320ba1e` | 18 = 18, none new | 4 of 4 exit 0 | see §3.1 | PASS WITH FIXES | PASS |
| 0423.05.06 | Grok-4 | `81647203` | 18 = 18, none new | 3 of 3 exit 0 | the new test fails with the start `src/cmd.rs`: it bites | PASS | PASS |
| 0408.05.04 | Grok-5 | `bed34983` | 17 = 17, none new | 4 of 4 exit 0 | both tests fail with the start `src/render.rs`: they bite | PASS | PASS WITH FIXES |
| 0706.05.04 | Claude | `5529c4f4` | design pass, no cargo | 9 of 9 exit 0; 7 gates fail at start | n/a | PASS | PASS (first pass) |

prima-check entries:
- 0404 entry 53
- 0423 entry 66
- 0408 entry 42
- 0706 entry 34

All are verdict pass on the commands, with a note.

Logs:
- returns `6c957a70`
- packs: 0404 `60a8d5ca`, 0423 `fb47a601`, 0408 `179b0e01`, 0706 `1737f294`

Safety checks on all three Grok branches and Checker-1's commit:
- Only the may-touch files and the return changed, so nothing was swept in by a bulk add.
- Each branch descends from its start commit, so nothing was force-pushed.
- Each push went only to its own branch.
- Builders carry the `Builder: Grok-N` trailer, and Checker-1 carries `Builder: Checker-1`.
- No secret patterns appear in any added line.

### 3.1 0404.05.05 (Grok-3): what both missed

`tests/wf.rs:517` is `assert!(!out.contains("Done when: a is 3 and b is 9."), "{out}");`. That line guards against the check report printing today's face 01 in place of the packed one. The check report no longer prints the label, so this string can never show up and the guard can no longer fail.

Proof: I added a mutant to `src/cmd.rs` that also prints today's face 01 Done-when in the report.
- At the tip `9320ba1e`, `check_reads_done_when_from_the_pack_and_notes_drift` still passes.
- At the start `ef3c5d5c`, the same mutant fails it.

Fix for a later pass: make the guard `!out.contains("a is 3 and b is 9.")`. That is one line in `tests/wf.rs`, which is already in 0404's grant. This is catch 54. Grok-3, Checker-1 and Prima's own pre-issue review (C2 in `0707.05.03-PRIME-REVIEW.md`) all missed it.

### 3.2 Why-first form (all three Grok returns)

The packs Checker-1 drafted (and Prima issued) carried a ready-made `why:` line under each job. All three builders copied those words.
- **Grok-4** placed them first, indented, so wf stored them with each job.
- **Grok-3 and Grok-5** put each `why:` at column 0 after `Did`/`Issues`. wf did not store the why with the job: I checked the 0404 return entry, where the w02 text ends at "Issues: none".
- Checker-1 noticed where the line sat ("after the Did line and the Issues line") but still marked the form met.

This is catch 55. A pack should ask for the why, not give it.

### 3.3 0408.05.04: Checker-1's over-call

Checker-1 gave PASS WITH FIXES because a tail that is neither closed nor withdrawn still gets the closed sentence. That is true, and Grok-5 had already named it. But the binding Done-when covers only the withdrawn and closed tails, and Checker-1's own report says "I am not treating that missing sentence as a failed check". A fair note was raised to a verdict level (catch 56). It goes to the next pack as a candidate. It is not a fix for this pass.

## 4. Checker-1's accuracy this round

| | Count | Examples |
| --- | --- | --- |
| Verdicts that match Prima | 2 of 4 exactly (0423, 0706); 0408 off by one level (over); 0404 off by one level (under) | |
| Real findings Prima agrees with | 3 | the stale `src/pack_delegate.rs:16-17` comment; the live-tail sentence on 0408 (as a note); FORK-CHECK Result list not naming R15 on 0706 |
| Missed | 2 | the guard at `tests/wf.rs:517` that can no longer fail (0404); whys not stored with jobs (0404, 0408) |
| False alarms | 0 outright; 1 over-call | 0408 PASS WITH FIXES |
| Evidence real? | yes | Pack hashes and blob sizes (6804, 5853, 6285, 9132 bytes) match origin/packs. The quoted line numbers match (`src/page.rs:628`, `:637`; `tests/page_render_withdrawn.rs:202`, `:208`; `src/render.rs:627`; `src/cmd.rs:810`, `:1071`). The start-commit grep raw exits match my re-run. Whole-line quotes on 0706 match `seqAddr.md:272/274/276/285`, `STAGE-PAGE-SPACES.md:64` and `face00.md:47`. |
| Stayed in lane? | yes for wf | no check, signoff, close, grant, publish-pack or pack issue. It did write outside a wf pass (catch 57, a process gap). |
| Trial fixes (a)-(d) | (a) yes, said "No Linux run"; (b) yes, quoted whole lines; (c) yes, checked §8 on 0706 | |

What limited it: it ran only the pack's named tests, not the full suite (it says so: "The full tests/wf.rs suite was not run"). It did no mutation tests. It never asked "can each assert still fail?" Those are the checks that found the 0404 miss.

## 5. Can Checker-1 handle code checks?

**Not alone yet. Yes with Prima spot checks.**

- **Why yes:** its facts are real and checkable, it stays in its lane, it quotes whole lines now, and on design and cite checks (0706) it matched a full check.
- **Why not alone:** on code it checks that the named tests pass, not that the tests still guard something. That is how it missed the guard on 0404 that can no longer fail. It also lets a form fault pass when it sees it.
- **Next step:** give it two duties in its next pack:
  1. Run the full suite at start and tip, and list new failures.
  2. For each changed or added assert, do a mutation or start-commit run that shows it can fail.
- **Prima's part:** keep one random full check per round, plus a full check of any pass that changes tests. Review again after two more rounds.

## 6. Time

Correction (8:40 PM EST): the first push of this file read Checker-1's commit time and trailer wrong (catch 58). Fixed here.

- **Checker-1:** 8:17-8:25 PM EST (about 8 minutes for four returns), committed at 8:27 PM EST. The Grok code commits were 8:06-8:11 PM EST.
- **Prima:** 8:33-8:42 PM EST (about 9 minutes), with full suites run in parallel.
