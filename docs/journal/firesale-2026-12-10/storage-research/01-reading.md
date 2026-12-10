# Phase 1. What Stage 4 already says

Date: 2026-12-10.  
Reader: Prima.  
Base: `cursor/stage2-cores-2026-12-09`.  
Core pages were read and left unchanged.

This note records the drawing. Later notes compare it with real systems. Nothing here is a new ruling.

## What this stage is

Stage 4 is Safe storage. The roadmap line is: small files, and a power cut loses nothing that was booked.

Page space is 3000–3999. The cores are a proposal. They are not seated. Passes stay parked (assumption S4-A2).

The stack, in the order the overview names:

1. Small files.
2. Five-step write.
3. Recovery and the power-cut test.
4. Page index and chain hash.
5. Start-up check.
6. Journal, outside every book.

Locked face 00 sits on each page. Band pages (NN00, NN01, Band Open, Labs) say where the work will live. They do not change the storage rule.

## What is already ruled

These are Director words or roadmap text the cores quote. Newer rows in `docs/design/DECISIONS-INDEX.md` on `prima/build` were checked. None of D130–D161 seats K1, K2, K5, K9, or C28. D136 says function comes first and speed comes later. That matters when a safe write is slow.

| Id | What stands | Where |
|----|-------------|--------|
| R26 / S4-D2 | Small files are the stored copy. A whole book is an export made later. | DIRECTOR-RULINGS.md R26, t171u |
| R27 / S4-D3 | Face 04 stays plain text. Other faces may be code. | R27, t171u |
| R31 item 7 | One folder per page. One file per face. Face 00 names the type that orders them. | R31 |
| R32 item 3 / S4-D4 | Face 00 holds type and the face list. Places live in the page index, so face 00 does not change on every write. | R32 |
| R36 / S4-D6 | Face 00 splits into locked fields and open fields. Address, title, and page type lock. Others may change. | R36, t200u |
| R37 item 1 | One append-only log is the source a fresh process can rebuild from. | R37 |
| R37 item 2 / S4-D5 | A delivery id cannot change its content. | R37 |
| R37 item 6 | "Could not look" stays different from "is not there". | R37 |
| R37 item 9 / S4-D9 | The journal has a minimum and a maximum. The amount of logging can move. Where the journal lives is still open. | R37 |
| S4-D1 / S4-D8 | Stage 4 builds the recovery rule, the power-cut test, small files, the index and chain, the five-step write, locked face 00, and the start-up check. | ROADMAP-2026-11-18.md §3 |
| S4-D10 | Stage 4 unlocks "the storage Matthew ruled for, on a proven base; Part F re-run on it." | same roadmap |
| t813u | Framing comes first. Locks and guards come later. This research names hardening ideas. It does not build them. | docs/review/DIRECTOR-WORDS-t813u.md |

One index row is older than R26. D03 still says the book is the real copy and a `.seq` file holds one page. R26, later, says small files are stored and a whole book is an export. The Stage 4 cores follow R26. This note does not reopen that ruling.

## What is drawn, and still a proposal

Matthew has not ruled these. The cores draw the spec's proposed answers.

| Id | Drawn answer | Assumption |
|----|----------------|------------|
| B6 steps | Tester's working order. Step 0 lock and memory check. Step 1 face piece, fsynced. Step 2 face 09 line, fsynced. Step 3 face 04 current view. Step 4 signpost, band line, book line. The book line is the commit. Then re-read length and chain, then say "booked". | Not a ruling. Five-Step core says so on the drawing. |
| K9 / S4-A5 | A write exists only if the last book line covers it. Bytes after that line are moved aside, journaled, and raised once. They are never booked at boot. | S4-A5. Spec marks this `9` until a real power-cut test. |
| K4 | Same delivery id and same body returns the first answer and writes nothing. The id sits in the face 09 line under the chain. | Proposal on the Five-Step core. |
| K5 / S4-A4 | During the start-up check, reads are answered and marked `9`. Every write is refused until the check ends. | S4-A4 |
| K1 / S4-A9 | System journal outside every book. Small chained files. A line points at a face 09 entry. It does not copy the page log. | S4-A9 |
| K2 / S4-A9 | The floor always keeps writes and outcomes, refusals, elevations, start-up results, and level changes. | S4-A9 |
| C28 / S4-A10 | More locked fields than the three Matthew named. Open fields change only as a logged compute step. | S4-A10 |
| Q-A | Tester's proposed truth is the book's chained lines, with each page's 09 lines tied in. The journal and the index are views. | Not answered. |

The file plan and the spec disagree on one recovery point, and the spec says so. The file plan (SEQ-FILE-PLAN.md Step 11) would rebuild signposts from face 09 lines that sit after the last book line, which would book a write the caller was never told about. The spec's newer proposal (B6, K9) rolls that tail back. The cores draw the roll-back. K9 is still open.

## The five steps, in the words of the core

From Five-Step Write Core Design, matching CORE-AND-TOOLS-SPEC.md §B6:

- Step 0. Hold the OS lock. Check each on-disk file against memory. Refuse if they disagree.
- Step 1. Write the face piece. Fsync it.
- Step 2. Append the face 09 line that books that piece (length, fingerprint, and, in the spec, the delivery id). Fsync it.
- Step 3. Update the face 04 current-view file after the 09 line.
- Step 4. Page signpost, band line, book line. The book line is the commit.
- After that, re-read length and chain. Only then tell the caller "booked".

A crash before the book line leaves an unfinished tail. A crash after the book line keeps the write, even if the reply was lost.

## The recovery table the cores already draw

From Recovery and Power-Cut Test Core Design, summarizing B6:

| Crash after | On disk | At boot | Caller |
|-------------|---------|---------|--------|
| Step 0 | Nothing new | Nothing to repair | Retry the same delivery id |
| Step 1 | Face piece, no 09 line | Move the piece aside. Journal it. | Retry |
| Step 2 | Piece and 09 line, no book line | Check 09 against the piece. Move both aside. | Retry |
| Step 3 | That, plus a stray 04 view | Rebuild 04 from the last committed change. Move the stray view aside. | Retry |
| Step 4a | Signpost lines after the last book line | Drop the unfinished signpost tail. | Retry |
| Step 4b | Full book line | Keep it. It is booked. | Lost reply is answered by the delivery id (K4) |

Boot does not use write order. Files have no shared order. Boot uses the last book line's chain head.

- Unfinished: records past that head, where each piece matches the length and fingerprint its 09 line names, or where there is no 09 line yet.
- Damage: a mismatch inside what the committed head covers, or a gap in the chain. Halt and raise. Do not guess.

Readers see the last committed page.

The power-cut proof stays claim `9` until a VM hard-reset during a write loop passes. `kill -9` is not that test. The disk must honour fsync (file plan D431).

## The chain

From Page Index and Chain Hash, and spec B5:

- The page index is derived. It can be rebuilt from the logs. It is never the authority.
- Chain = SHA-256(previous chain + new bytes).
- A page log starts from SHA-256("page" + book birth id + page address). A copied page at a new address fails the seed.
- The book chain covers each page's latest 09 line, and through that each face piece.
- A stored file's fingerprint is its git blob id, so a person can check it with git. That is a different hash from the chain. The plan calls this split C7.
- The chain has no secret. It catches damage and accidents. A person who can rewrite the file can write a new matching chain.
- A byte-exact copy of a whole book at the same address is not caught.
- If every signpost is missing, halt and ask. Do not quietly rebuild.

## Start-up, journal, face 00

Start-up walks the chains, rebuilds derived signposts, repairs unfinished tails, and logs the result. Tester measured about 1.3 seconds for 183 MB on one replay pass. The K5 drawing answers reads during that walk and marks them `9`. Writes wait.

The journal drawing keeps the diary outside the books. Minimum floor is writes, refusals, elevations, start-up, and level changes. Normal adds timings and tool versions. Maximum adds reads and menus. Unknown callers are counted per minute so a hostile client cannot fill the disk (spec B14). That roll-up is part of the proposal.

An open field on face 00 changes in three beats: old fingerprint onto the 00 counter, then the new face 00, then a face 09 line. A locked-field change is refused. Which fields lock, past address, title, and type, is C28.

## Other storage facts already in the spec

These are easy to miss on the core pages. They matter for a crash.

- A new page folder or face file fsyncs the parent directory before the face 09 line, and again after every rename (spec B3, marked NEW). Today's code fsyncs a new book file and does not fsync its folder.
- At runtime, readers are served from memory. Memory changes only after the write is booked.
- At boot, the current-view file is trusted only when its fingerprint matches the latest committed face 04 change. Otherwise it is rebuilt from the log.
- A view newer than the log, with no unfinished write to explain it, is a hand edit. It stays a draft until a person takes it in (SEQ-FILE-PLAN).
- At runtime a length change the compute did not make is refused. Cutting a partial tail happens only in the start-up repair.
- The OS lock is advisory. Tester saw a race in 2 of 20 tries. The plan's close for that gap is a machine account that alone may write the folder, plus a re-read before saying booked. Stage 2 is the locked door. t813u says that lock is later than framing.
- A write that touches several pages needs a compute-only book journal so it lands all or nothing. The file plan leaves that open.
- Face 04's current view is replaced at step 3. The file plan also says old pieces are never overwritten. The spec names that tension with axiom 6.

## Band pages, read for completeness

These cores do not add a second storage rule.

- Example desk on the drawings is `90.50.10` (S4-A3).
- NN00 and NN01: N0 at 3000/3001, N4 at 3400/3401, N7 at 3700/3701. N0 opens first (S4-A1). N4's job range is still TBD (S4-A7). Masters name what B5, B6, and the power-cut test must prove. They are design targets while passes are parked.
- Band Open: Prime opens N0, then N4, then N7, inside `wf build`. When 3000 opens, a copy of the safe-storage draft may sit in N0. No seated page number is invented (S4-A6).
- Labs: 3700–3799. Three framing trials. Lab A is a crash after step 2, with a recovery folder and no double book. Lab B is allow and deny lines on face 09. Lab C is one replay with the face 09 log visible. Assumption S4-A8. Nothing is built.

## A drawing slip, left in place

The NN00 register drawing prints the bands as 3000–2099, 3400–2499, and 3700–2799, with doors 2099, 2499, and 2799. The decided card on the same page says N0 3000, N4 3400, N7 3700 inside 3000–3999. The overview drawing says 3000–3099. The core page was not edited.

## What phase 2 has to test against this drawing

The drawing already chooses a commit point (the book line), a roll-back of anything past it, a chain that is not the authority, and a start-up check that refuses writes. The survey should ask whether real systems confirm that shape, and where a power cut still breaks it.
