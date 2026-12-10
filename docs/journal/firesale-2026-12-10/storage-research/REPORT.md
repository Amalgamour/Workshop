# Stage 4 storage research

Fire sale, 2026-12-10. Prima.  
Branch: `firesale/storage-research-2026-12-10`.  
Base: `cursor/stage2-cores-2026-12-09`.  
Core pages were read and not edited.

## Summary

Stage 4 is drawn and not researched until this pass. The drawing already has the shape that Git, Fossil, SQLite, and LMDB use: write the new bytes first, and publish them with one small record at the end. Here that record is the book line. A power cut before the book line leaves a tail. A power cut after it keeps the write.

The survey agrees with that shape. It also names the holes a power cut still opens. The biggest one is a torn or missing piece that sits past the book line. The recovery page's rule does not say whether that is unfinished or damage. Real systems treat it as not committed, and they still open. A halt there would refuse to boot after an ordinary crash.

The second hole is replacing the live face 04 view, or face 00, in place. If those bytes are the only copy, a crash during the replace can destroy the last committed page. LMDB never overwrites a live page. The new bytes go in a new place. The commit record swings the name.

Nothing was built. No lock, no fsync call, no test harness. t813u still stands: this is framing. The crash-test plan is a written list of cuts and of what must be true after boot.

### Commits

| Commit | What it adds |
|--------|----------------|
| `b6c7bcd8` | Phase 1. What the Stage 4 cores and the spec already say. |
| `16459360` | Phase 2. The survey, with links. |
| `4e5ed901` | Phase 3. Each core page: confirms, warns, failures. |
| `e7bb0849` | Phase 4. The crash-test plan. Written, not built. |
| `4fef0093` | Extra. What the book line has to contain, and the boot table. |
| `REPORT` | This report, the questions, and the summary. The hash is filled in after this file is committed. |

### Checks

No storage test was run. The plan says not to build one. A document check was run on the notes:

- 12 of 12 core pages are named in this report and in `03-page-map.md`.
- 6 of 6 questions have all four parts.
- 21 of 21 scenarios, S0 through S20, are in the crash-test plan.
- Assumptions S4-A1 through S4-A10 are cited across the notes.
- 0 core HTML files differ from `cursor/stage2-cores-2026-12-09`.
- 0 lines look like a copied token, password, or key.
- 23 distinct outside links are in the notes.

### Findings

1. The book line is the right commit point. Git's ref, Fossil's manifest transaction, SQLite's commit frame, and LMDB's meta page are the same idea.
2. Roll the tail back. Do not finish it at boot. That matches those systems, and it matches the spec's K9 proposal. The file plan's older "rebuild forward" would book a write the caller never heard about.
3. A torn piece, a missing piece, or a bad hash past the book line is unfinished. It is not a reason to halt. The drawn rule does not say this yet. Question 1.
4. Do not overwrite the only copy of a committed face 04 or face 00. Write a new file. Question 2.
5. Flush the file and flush the directory. `fsync` of the file does not persist the name. Git shipped empty refs after hard resets for this reason. ALICE found the same class of hole in LevelDB and Git.
6. `kill -9` is not a power cut. A VM kill counts only when the disk mode honours flush. The cache flag belongs in the result.
7. The chain catches a bad byte and a copied page. It does not catch a forger who can rewrite the file, and it does not catch a second copy of the whole book at the same address. The spec already says both.
8. The journal is a diary. It is not the commit. A journal line that says booked, with no book line, must not book the write.
9. Writes of several pages need one book line at the end, after every page is flushed. The file plan leaves a separate book journal open. Question 6.
10. The NN00 drawing prints doors 2099, 2499, and 2799. The decided card on that page says 3000, 3400, and 3700. The page was not edited.
11. Decisions index row D03 still has the old "the book is the real copy" wording. R26 is later and is what the cores follow. This pass does not reopen R26.
12. K1, K2, K5, K9, and C28 are still proposals. D130–D161 on `prima/build` do not seat them. D136 says function first and speed later, so a slow correct flush is acceptable.

### Questions for Matthew

Six, each in four parts, in the last section. Short form:

1. A torn tail past the book line: set it aside, or halt?
2. May face 04 and face 00 be replaced in place?
3. After a crash, set the unfinished write aside, or finish it?
4. During the start-up check, what may a read return?
5. Which operating system is the first power-cut proof?
6. One book line for a write that touches several pages, or a second journal?

## What was asked

Survey how real systems solve Stage 4's problems, and map the lessons onto the drawing. The problems are small files, the page index and the chain hash, the five-step write, recovery and the power cut, the start-up check, and the journal.

The work is in five notes beside this report:

- `01-reading.md` — the cores, the assumptions, the rulings.
- `02-survey.md` — the systems and the links.
- `03-page-map.md` — one section per core page.
- `04-crash-test-plan.md` — the cuts and the pass rules.
- `05-commit-record.md` — the book line and the boot table.

## What Stage 4 already says

Safe storage. Small files. A power cut loses nothing that was booked. Page space 3000–3999. The cores are a proposal. Passes are parked (S4-A2).

Ruled, and used as given: R26 small files and a later export. R27 face 04 plain, other faces may be code. R32 face list in face 00, places in the index. R36 address, title, and page type lock. R37 a delivery id does not change its content, one append-only log can rebuild the state, and the journal has a min and a max. The roadmap's Stage 4 list is S4-D1. The unlock line is S4-D10.

Drawn, and still open: the five steps (Tester's order, not a ruling). K9 roll-back of anything the last book line does not cover (S4-A5, claim `9`). K4 same delivery id returns the first answer. K5 reads during the check are marked `9`, writes wait (S4-A4). K1 journal outside the books (S4-A9). K2 the floor (S4-A9). C28 the longer locked list (S4-A10).

The five steps. Lock and memory check. Face piece, flushed. Face 09 line, flushed. Face 04 current view. Signpost, band line, book line. The book line is the commit. Re-read length and chain. Then say booked.

Boot uses the book line's chain head, not file order. Readers see the last committed page. `kill -9` is not the power-cut proof. The disk has to honour fsync.

## What the survey found

Full write-up and links: `02-survey.md`. The sources are listed again at the end of this report.

Git writes blobs and trees, named by their hash, and then moves a ref. Objects with no ref are garbage. The ref is the commit. For years Git did not flush the ref file before the rename. After a hard reset the ref could be empty. `core.fsync` is how that is turned on now.

Fossil names artifacts by a hash. A check-in is a manifest in one SQLite transaction. A crash rolls the transaction back. Fossil re-reads the files and checks the hash before it commits. The manifest carries a second checksum on a different algorithm.

SQLite's rollback journal commits when the journal file is deleted. If the journal is still there, the next open puts the old pages back. WAL commits when a commit frame is appended. A torn frame fails its checksum and counts as absent. Both depend on a flush that really reaches the disk. SQLite documents that `fsync` and `FlushFileBuffers` have been reported broken, and that a drive can acknowledge early.

LMDB copies pages and writes a meta page last. Two meta pages. The higher transaction id wins. The id is last so a torn meta page is ignored. Live pages are not overwritten.

The Linux manual says `fsync` of a file does not persist the directory entry. The directory needs its own `fsync`. Windows uses a different flush and a different replace call. A pass on one is not a pass on the other.

ALICE (OSDI 2014) measured this across file systems. Persistence properties differ, including between two settings of one file system. The paper reports 60 vulnerabilities in eleven programs, among them Git, SQLite, and LMDB. Several are "the directory was not flushed" or "these two calls were reordered."

An append-only log recovers when each record has a length and a checksum, and recovery stops at the first bad record. A hash chain catches a changed or deleted middle record. It does not catch a full rewrite by someone who can write the file. A Merkle tree (Git's trees, Certificate Transparency) lets a reader check one leaf. Stage 4's chain is the tool that matches the drawing. A tree is a later speed question. D136 says speed is later.

## Each core page

Detail, including every failure case: `03-page-map.md`. The short form:

| Core page | The survey confirms | The warning |
|------------|---------------------|-------------|
| Stage 4 Overview | Bytes first, one publish record, then recovery. | K1, K2, and K5 are proposals sitting next to ruled items. |
| Small Files | One file per face can be hashed and ignored until the book line names it. | Many files mean many directory entries. Flush the directory. Build an export from the committed view. |
| Five-Step Write | The order matches Git, SQLite, LMDB, and Fossil's re-read. | File flush is not directory flush. Step 3 reads like an overwrite of the live view. |
| Recovery and Power-Cut Test | Roll back to the last book line. Keep the bytes. Do not publish them. | A torn or missing piece past the head is not in the unfinished sentence and not in the damage sentence. |
| Page Index and Chain Hash | Derived index. Chain for accidents. Replay to catch a signpost that hashes and still points wrong. | Append the signpost log. Do not rewrite a single head file in place. |
| Locked Face 00 | Locked identity, open fields as a logged step. | A stored hash of the old face 00 is not the old bytes. |
| Start-up Check | No writes until the check ends. Mark unchecked reads. | A read during the move-aside can see a mix no commit ever had. |
| Journal | Diary outside the page log. Points at 09. Does not copy it. | A "booked" line written too early becomes a second commit record. |
| NN00 Register | Bands 3000, 3400, 3700. Storage crashes do not land here until the band is opened. | The drawing's door numbers are 2099, 2499, 2799. |
| NN01 Master | Masters are goals. The power-cut plan is a design target, not a passed test. | A done-when of "`kill -9` passed" would close the stage on the wrong proof. |
| Band Open | N0 first. A copied plan is not the live store. | Creating 3000 and 3001 is a write. A cut must not leave a titled face 00 with no book line. |
| Stage 4 Labs | Lab A is the right first crash. Lab C is the replay. | The torn tail, the lost reply, the second boot, and the directory flush are not on the labs page yet. They are in the test plan. |

## Crash-test plan

Full list: `04-crash-test-plan.md`. Written only.

A pass, after boot, means all of this.

- A write whose book line reached stable storage is the page a read shows.
- A write whose book line did not is not booked. Leftover bytes sit in one recovery folder, or they are a torn tail that was dropped.
- A retry of the same delivery id and the same body does not book a second copy.
- Damage inside a committed head halts and raises. An unfinished tail does not halt.
- A second boot with no new write changes nothing and does not book the tail.
- A read during the check returns the last committed page, or it waits. It does not return a mix. A write during the check is refused.

The cut is a VM destroyed from the host, with the disk mode written down. A mode that ignores flush does not clear claim `9`. `kill -9` inside the guest is a rehearsal. The plan has twenty-one scenarios, S0 through S20. They run from a clean commit through a torn 09 line, a cut after the book line and before the reply, a flipped byte inside the head, a copied page folder, a second cut during recovery, an outside writer, and a hundred random cuts.

## Extra. The book line and the boot table

Full note: `05-commit-record.md`.

The book line has to name every page this commit touches, by that page's 09 chain head. The line carries the previous chain. It is accepted only when the hash matches the whole line. It is appended. It is flushed, directory included, and re-read before the caller hears booked.

Before that line is written, the piece, the 09 line, the new view, and the signpost lines have to be flushed, file and directory. Otherwise a book line can land while the piece it names is still in a cache, and boot will call a flush race "damage" and halt.

The boot table in that note is the proposed reading of the gap. Past the head, a match is unfinished. Past the head, a tear or a missing file is also unfinished. Under the head, a mismatch is damage. A journal line without a book line does not book the write.

## Questions for Matthew

Each one is open. The suggested default is a recommendation. It is not done.

### 1. Torn tail past the book line

**Question.** If the power dies after a face 09 line is written and the piece is torn, missing, or the wrong hash, and no book line covers that line, should boot set the tail aside and open the book, or halt?

**Why it matters.** The recovery core says unfinished when the piece matches, and damage when a committed head does not match. This crash is neither. A halt means an ordinary power cut refuses to open the book. SQLite, LMDB, and Git still open on a torn uncommitted write. Who gets hurt: anyone who cannot read a page because a tail was torn.

**Options.**

- A. Set it aside. Open on the last book line. Journal it and raise once. Same path as a clean unfinished tail.
- B. Halt and raise, the same as damage inside a committed head.
- C. Finish the write at boot if the 09 line parses, even when the piece does not match.

**Suggested default.** A. Option C books a write the caller was not told about, or it books a piece that does not match its own line. Option B turns a torn tail into an outage.

### 2. Replacing face 04 and face 00 in place

**Question.** When step 3 updates the face 04 current view, and when an open field on face 00 changes, may the compute overwrite the existing file, or does the new version have to be a new file until the book line says it is current?

**Why it matters.** The file plan says old pieces are never overwritten. The five-step drawing says step 3 updates the current-view file. If the overwrite is the only copy, a crash in the middle leaves boot with no bytes to rebuild the last committed view from. LMDB's rule is that live pages are not overwritten. Who gets hurt: a reader whose last booked page is gone, and a halt that looks like damage.

**Options.**

- A. Write a new file. The book line names it. The previous file stays until that line is durable. Recovery can rebuild from the previous file.
- B. Overwrite the file in place. Keep a full copy of the previous bytes somewhere else first, and flush that copy before the overwrite.
- C. Overwrite in place. Rebuild only from the 09 log. Accept that a crash during the overwrite can lose the last view if the log does not hold the bytes.

**Suggested default.** A. It is the same pattern as LMDB and as Git's objects. B also survives if the copy is flushed first. C fails scenario S6 and S19 in the test plan.

### 3. Set aside, or finish

**Question.** If the compute stops after the face piece and the face 09 line, and before the book line, should start-up set that change aside, or finish it?

**Why it matters.** This is K9. The cores draw "set aside" (S4-A5). The file plan's older text rebuilds signposts from those 09 lines and would book a write the caller was never told about. A later retry can then book it again. Who gets hurt: a reader who sees a page that was never confirmed, or a page with the change twice.

**Options.**

- A. Set aside. Move the bytes to a recovery folder. Keep them. Journal them. Raise once. The live page is the last book line. The caller retries with the same delivery id.
- B. Finish at boot. Write the missing book line. The write is booked even though the caller heard nothing.
- C. Leave the tail in place as a draft a person can accept. Do not book it. Do not move it.

**Suggested default.** A. It matches the cores, the spec's proposed answer, and the four systems in the survey. C is Tester's unlisted option, already noted in the spec. It needs a person for every crash. B fights the book line being the commit.

### 4. Reads while the check is moving files

**Question.** K5's proposal answers reads during the start-up check and marks them `9`, and it refuses writes. While that check is moving a tail aside, what may the read return?

**Why it matters.** The recovery core says readers see the last committed page. A read of the files mid-move can return a mix of the tail and the committed view. The `9` mark tells the reader not to trust it. It does not stop someone from acting on a mix that never existed. SQLite and LMDB serve a stable snapshot through recovery. Who gets hurt: a person who edits from a view the book never had.

**Options.**

- A. The read returns the last committed page, marked `9`. It never returns a file the check is in the middle of moving. Writes stay refused.
- B. The read waits until the check ends. Then it returns the committed page with no `9`.
- C. The read returns whatever is on disk, marked `9`.

**Suggested default.** A. It keeps K5's "you can read during a long check" and the recovery core's "you see the last commit." B is safer and slower, and it matches today's compute, which serves nothing until boot ends. C can show a mix. The file plan's 1.3 seconds per 183 MB is the reason A or B matters. D136 says the wait is acceptable either way.

### 5. Which disk is the first power-cut proof

**Question.** The first VM hard-reset that is allowed to speak to claim `9`: Linux, Windows, or both before either counts?

**Why it matters.** D145 puts a local server on your PC and does not name the file system. On Linux, `rename` in one directory is atomic for other processes, and the directory still needs its own `fsync`. On Windows the flush is `FlushFileBuffers`, and the replace call is `MoveFileEx` or `ReplaceFile`, which are different calls. SQLite documents both flushes as things a system can break or ignore. A pass on ext4 does not clear NTFS. Who gets hurt: a Stage 4 "passed" mark that is about the other operating system.

**Options.**

- A. The proof is both. A pass is recorded per OS. Claim `9` stays until the OS the compute will run on has passed.
- B. Linux first. Windows when the compute actually runs there.
- C. Windows first, because the PC server is the one you start.

**Suggested default.** A. The plan already has a row for each. B or C is fine once you say which machine the compute will write to. This question does not pick the language or the library.

### 6. A write that touches more than one page

**Question.** The file plan says a multi-page write needs a compute-only book journal so it lands all or nothing, and it leaves that journal open. Should that journal be a second file, or is the book line enough if it is written last and names every page in the write?

**Why it matters.** A book line written after page A and before page B publishes A only. Boot keeps A and sets B aside. The caller heard nothing, retries, and can book A again. Git uses one commit for the whole snapshot. SQLite's multi-file commit uses one super-journal file as the single moment of commit. Who gets hurt: a person whose two-page change exists on one page only, then exists twice on that page after a retry.

**Options.**

- A. One book line, written only after every touched page's piece and 09 line are flushed. The line names every touched page's new 09 head. No second journal format.
- B. A separate book journal file whose delete or commit record is the only commit point. The book line is derived after that.
- C. Each page commits on its own. A multi-page write is several booked writes. The caller is told which pages landed.

**Suggested default.** A. It uses the commit record the cores already draw. B adds a file the crash test must then cover. C can show a half change as booked, which fights "the write landed all or nothing."

## Still open, and not re-asked

These already have proposed answers. The survey does not change the proposal. They wait for you.

- K1. Journal outside the books, small chained files, pointing at face 09.
- K2. Floor: writes and outcomes, refusals, elevations, start-up results, level changes.
- K4. Same delivery id and same body returns the first answer. The id lives in the committed 09 line.
- C28. Which face 00 fields lock, past address, title, and type.
- C7. Which git blob form is the file fingerprint. The chain stays SHA-256 in the plan.
- Q-A. Tester's proposed truth is the book chain. The journal and the index are views. The survey agrees. Question 1 and the journal failure case assume that.

## Drawing catch, page not edited

`NN00 Register Core Design.html` prints N0 as 3000–2099 with door 2099, N4 as 3400–2499 with door 2499, and N7 as 3700–2799 with door 2799. The decided card on that page says 3000, 3400, and 3700 inside 3000–3999. The overview drawing says 3000–3099. Left for a later drawing pass.

## What this pass did not do

- Did not edit a core page, the spec, the decisions index, or a test.
- Did not build a VM cut, a fault injector, or a lock.
- Did not seat K1, K2, K4, K5, K9, or C28.
- Did not pick a library.
- Did not run the Workshop test suite. There is no code change to run it on.

## Sources

Stage 4, in this repo:

- `docs/design/cores/stage4/` — the twelve cores, `STAGE4-ASSUMPTIONS.md`, `STAGE4-CORE-LIST.md`.
- `docs/design/CORE-AND-TOOLS-SPEC.md` — B3, B5, B6, B7, B11, B14, K1, K2, K4, K5, K9.
- `docs/design/SEQ-FILE-PLAN.md` — Steps 1, 9, 10, 11.
- `docs/spec/DIRECTOR-RULINGS.md` — R26, R27, R31, R32, R33, R36, R37.
- `docs/design/ROADMAP-2026-11-18.md` — Stage 4.
- `docs/design/DECISIONS-INDEX.md` on `prima/build` — D03 (older than R26), D136, D145. D130–D161 do not seat the Stage 4 proposals.
- `docs/review/DIRECTOR-WORDS-t813u.md` — framing first.

Outside:

- Git objects. <https://git-scm.com/book/en/v2/Git-Internals-Git-Objects>
- Git ref update. <https://git-scm.com/docs/git-update-ref>
- Git `core.fsync`. <https://git-scm.com/docs/git-config>
- Git empty refs after a hard reset, and why the flush was added. <https://github.com/git/git/commit/bc22d845c4328f5bd896d019b3729f776ad4be4c>
- Ted Ts'o, don't fear the fsync. <https://thunk.org/tytso/blog/2009/03/15/dont-fear-the-fsync/>
- Fossil concepts. <https://fossil-scm.org/home/doc/tip/www/concepts.wiki>
- Fossil self-checks. <https://fossil-scm.org/home/doc/trunk/www/selfcheck.wiki>
- Fossil technical overview. <https://fossil-scm.org/home/doc/trunk/www/tech_overview.wiki>
- SQLite atomic commit. <https://sqlite.org/atomiccommit.html>
- SQLite WAL. <https://sqlite.org/wal.html>
- SQLite WAL-mode file format. <https://www.sqlite.org/walformat.html>
- SQLite, how to corrupt. <https://www.sqlite.org/howtocorrupt.html>
- LMDB copy-on-write and meta pages. Howard Chu, BuildStuff 2014. <http://www.lmdb.tech/media/20141120-BuildStuff-Lightning.pdf>
- LMDB and the ALICE meta-page finding. <https://www.openldap.org/lists/openldap-devel/201410/msg00004.html>
- LMDB previous snapshot and checksums. <https://bugs.openldap.org/show_bug.cgi?id=7668>
- `fsync(2)`, including the directory. <https://man7.org/linux/man-pages/man2/fsync.2.html>
- `MoveFileExW`. <https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw>
- `ReplaceFileW`. <https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew>
- SQLite forum, Windows parent-directory flush. <https://sqlite.org/bugs/forumpost/72c5e8631e733aea>
- ALICE, OSDI 2014. <https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai> and <https://www.usenix.org/system/files/conference/osdi14/osdi14-paper-pillai.pdf>
- Bitcask, append-only log. <https://github.com/basho/bitcask/blob/develop/doc/bitcask-intro.pdf>
- Certificate Transparency, Merkle tree. RFC 6962. <https://www.rfc-editor.org/rfc/rfc6962>
