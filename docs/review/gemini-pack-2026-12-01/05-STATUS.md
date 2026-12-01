# Status: what is built and tested, and what is open

Written by Prima, Tue Dec 1, 2026, 4:04 PM CST (5:04 PM EST). Branch `prima/build` at `f01eff6f`. I re-ran the tests on a fresh clone for this pack. Where a number comes from a document instead, I say so.

## 1. Tested right now

| What | Result | How I got it |
|---|---|---|
| **Workshop stack** (`cargo test --workspace` on a fresh clone of `prima/build` @ `f01eff6f`; crates `ask`, `compute`, `seqaddr-core`, `seqpage`, `trial-compute`, `trial-core`) | **431 tests passed, 0 failed.** | Run Dec 1, 2026, about 4:00 PM CST. Log is on the box; not committed. |
| **wf at pin `3a88c649`** (`cargo test`, wf source) | **Not cleanly confirmed.** One clean build gave 273 passed, 4 failed. With a git identity set, the same 4 tests passed except one that hit a leftover `/tmp` folder from my earlier run. Two later runs showed 222 passed, 55 failed on the same source, and I did not find the cause. wf's own docs warn about a stale-binary trap when a build folder is reused (`04-workflow-sources/wf-tool-at-pin-3a88c649/wf-README.md`, step 6). | Treat the wf test count as **unverified** until someone re-runs it in a clean folder with a git identity set. Earlier counts I have seen in notes (for example 67 kernel tests and 26 seats at one pass) are **not** re-verified here and are not used. |
| **Kernel seats** | Of the 50 files in `kernel/00.00.00/`, 14 have names without `.draft`, which is how a seated face is named (`kernel/MAP.md`). I did not re-verify each seat's trial. | `ls kernel/00.00.00` |

## 2. Built (code exists on `prima/build` or in wf)

- **wf**: the full pack to close loop, board, lockouts, why-first returns, pack-delegate, intake and publish-pack. See `04-HOW-WORKFLOW-ACTUALLY-WORKS.md`.
- **seqaddr-core** (about 3,660 lines of Rust in `crates/seqaddr-core/src`): address grammar, book log, replay, tail rules, axioms loader.
- **compute** (about 1,990 lines): the one process that owns the books. Open reads, queued proposals, delivery ids that survive restart, provisional token identity (`crates/compute/src/identity.rs`, marked "7 until the Director confirms it").
- **seqpage** (about 1,780 lines): page parser, face 00 handling, rulings.
- **app**: a Next.js reader that shows books and changes nothing (`app/README.md`). It has a token sign-in helper (`app/lib/auth.ts`).
- **kernel** and **books**: seed kernel book `00.00.00`, axioms book `00.00.axioms`, and sample books.

## 3. Designed, not built

- The v17 core design: guardian module, clerk (the one writer), template book `00.00.02`, 7 pack states, registry on face 00 and band NN00, punch clock, the shop board. Status: **adopted as the design overview (t767u), not seated.** No guardian, clerk or sign-in service code exists on `prima/build` (I searched `crates` and `app`; only the token helper above matched).
- The thin per-builder key (hash only, never exported), then cloud sign-in. Matthew's 12:58 PM CST ruling sets that order.
- The sign-in tunnel as its own proposal (S3): Matthew picks the tool, free only, no account without his yes.

## 4. Where the build stood when the repo's last board was written

From `05-status/BUILDER-BOARD.md` (Nov 30, 2026, 5:32 PM EST). **It is a day old.** The repo does not hold a newer board.

- P3 (0424.05.02, Grok-5) closed passed after Matthew's override, typed by Prima as proxy.
- Three packs were issued but not claimed: 0404.05.06 (Grok-3), 0423.05.08 (Grok-4: only Prime may close or publish-pack), 0408.05.05 (Grok-5: withdrawn column on the board).
- Sign-in 0427.05.01 was queued, waiting on Checker-1's draft (`05-status/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md`).
- Since then (Dec 1) the work has been design rulings and the v17 adoption, not code. Commits `1593ad08`, `98c1b320`, `6560a1bc`, `f01eff6f`.

## 5. Open questions and where they live

- `02-design/rulings/OPEN.md`: 34 ranked questions (O1 to O34). Its header is dated Nov 11 with later notes, so its "answered" markers are **not reliable counts**.
- `02-design/rulings/QUESTIONS-FOR-DIRECTOR.md`: its own header says "66 open, 1 held, 40 answered or closed" (dated Nov 11 evening, with later notes added above it). Treat as **stale**. Nov 30 notes say N1, N3 to N13 and N15 are still open, and S1 and S2 (v17) are pending.
- Open from Matthew's Dec 1 rulings and the v17 leftover list: Prima's S1 (refuse an unregistered or revoked name), S2 (where the backup copy goes), and nine leftover wordings in v17 (`02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`).
- CD-D11 to CD-D50 in v17 are marked "unconfirmed" (no message id or time recorded for Matthew's words). They are Claude's rulings text, not Matthew's recorded ones.
- Not on file anywhere I searched: the **<10 ms retrieval** goal and the **dozens of retrievals a second** goal. They come from Matthew, via Prima. They are not in a repo doc.
