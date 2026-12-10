# Phase 3. What the survey says about each Stage 4 core

Date: 2026-12-10.  
Read with `01-reading.md` and `02-survey.md`.  
The cores were not edited. These are findings for a later drawing pass, not rulings.

Each page has three parts. Confirms: the drawing matches a system that already works. Warns: a gap the drawing should survive. Failure: a concrete crash the design has to come through with booked work intact and unfinished work unbooked.

## 1. Stage 4 Overview

**Confirms.** The stack order is the right story. Small files are the bytes. The five-step write publishes them. Recovery decides what a crash left. The index and the chain check the published state. Start-up is when that check runs. The journal is a diary beside the books. Git, Fossil, SQLite, and LMDB all separate "bytes written" from "bytes published." The overview's one-line promise matches them: a power cut loses nothing that was booked.

**Warns.** The overview lists K5, K1, K2, and the journal as if they sit in the same stack as the ruled pieces. They are still proposals. A reader of the overview alone can miss that. D136 says a slow correct write is acceptable. The overview does not need a speed claim.

**Failure it must survive.** A crash after the book line of page 90.50.10.3012, and before the caller hears "booked." After boot, a read of that page shows the new committed view. A retry with the same delivery id does not write a second copy. A crash one step earlier shows the previous view, and the new bytes are in the recovery folder.

## 2. Small Files

**Confirms.** One folder per page and one file per face matches a content-addressed store: each piece can be hashed, flushed, and ignored until a commit record names it. R26 matches Fossil and Git. The export is a copy. Fossil's manifest and Git's commit are also copies of a list, built from the stored objects. R27 (face 04 plain, other faces code) does not change the crash rule. A code face still needs a length and a fingerprint on the 09 line, because a torn binary file has no "last line" to drop. The spec already says this in SEQ-FILE-PLAN Step 11.

**Warns.** Many small files mean many directory entries. ALICE's LevelDB hole is a new file whose data was flushed and whose directory entry was not. Spec B3 proposes a parent-directory fsync. The small-files drawing shows the folder and does not say that. An export that is built by reading the live files during a write can capture a mix of committed and tail bytes. The export has to be built from the last book line's view.

**Failures it must survive.**

- The face file is fsynced and the parent directory is not. Power dies. After boot the 09 line, if it was not yet covered by a book line, is unfinished even if the piece file is missing.
- A hand edit lands in `face-04` while the compute is down. Boot does not book it. It stays a draft, as SEQ-FILE-PLAN already says.
- Two copies of book 90.50.10 exist at the same address on two disks. Each boots. The chain does not tell them apart. The spec already names this. The failure to survive is a later merge that interleaves lines. The file plan already forbids mixing lines (D427). Boot of one copy must not invent a join.

## 3. Five-Step Write

**Confirms.** The order is the standard one. Pieces first (step 1 and step 2). Derived views next (step 3 and the signposts). One commit record last (the book line). Then a re-read, then the reply. Fossil re-hashes before commit. SQLite flushes the journal before it touches the live pages, and treats the journal delete or the WAL commit frame as the moment of commit. LMDB flushes data pages before the meta page. Step 0's memory check matches the spec's warning that a file's own last line can be rewritten by someone else and still look valid.

**Warns.** "Fsync between steps" is necessary and not sufficient. The directory fsync is part of the flush (fsync(2), ALICE, Git bc22d84). Step 3 "update the current-view file" reads like an overwrite of the live view. LMDB's whole design is a refusal of that overwrite. The file plan says old pieces are never overwritten, and the spec says step 3 replaces the view. Both cannot be the crash story. K4's delivery id has to be stored in the committed 09 line before the reply is sent, which the drawing already says. The id check has to run before the rules, or a retry can be refused as a double write and look like a failure (the spec's "EXISTS TODAY" note).

**Failures it must survive.**

- Crash after step 1's `write` and before the `fsync` returns. The piece file may be the old length, a longer length full of zeros, or a torn tail. Boot does not book it.
- Crash after step 2's 09 line is flushed and before step 4. The 09 line names a real piece. Boot still does not book it. The caller, who heard nothing, retries once. One booked write results.
- Crash after the book line is flushed and before the re-read. Boot keeps the write. The caller heard nothing. The retry returns the first result.
- The re-read sees a length or a chain that does not match memory. The compute says "not booked" and raises. It does not say booked. The spec already asks for this. The survey says the raise must happen even when the book line is on disk, because the disk and the memory copy have diverged. That case is damage, not a quiet success.
- Two writers. The advisory lock does not stop the second one (Tester, 2 of 20). Stage 2's machine account is the real stop. Until that exists, a test with a second writer is a known hole, not a surprise.

## 4. Recovery and Power-Cut Test

**Confirms.** Roll back to the last book line. That is SQLite's hot journal, LMDB's older meta page, and Git's ref that never moved. The cores draw K9's proposed answer, and the survey agrees with that answer. Moving the tail aside, journaling it, and raising once matches "keep the bytes, do not publish them." Readers see the last committed page. That matches LMDB's snapshot and SQLite's rule that a half-written transaction is invisible.

**Warns.** The unfinished test is narrower than the crashes real disks produce. The drawn rule says unfinished means "past the head, and the piece matches the 09 line, or there is no 09 line yet." A torn piece, a missing piece, or a 09 line whose fingerprint does not match, sitting past the head, is not in that sentence. It is also not "a mismatch inside the committed head." Boot can halt on a crash that should have been a tail. That halt is the failure mode ALICE ranks as "application will not open." The file plan's other answer (rebuild forward from the 09 lines) would book a write nobody was told about. The cores correctly refuse that. They need a third sentence for the torn tail: past the head and not a clean match is still unfinished.

Recovery itself can crash. SQLite's journal replay flushes the restored pages before it deletes the journal, so a second power cut during recovery still rolls back. A move-aside that crashes after the copy and before the cut, or before the directory fsync, must be safe to run again. Deleting the recovery folder, or renaming it, is the SQLite "deleted hot journal" failure: the next boot can no longer tell a tail from damage.

`kill -9` leaves the kernel free to finish the writes the process already issued. The cores already say that is not a power cut. ALICE adds that a real cut can also reorder calls the process thought were finished, and can persist a file size before the bytes.

**Failures it must survive.**

- Torn face file, valid-looking 09 line, no book line. Boot moves both aside. The page opens on the previous commit. No halt.
- 09 line past the head, piece file absent because the directory entry never landed. Same outcome. No halt.
- Book line covers entry 14. The bytes of entry 14's piece do not match the fingerprint. Halt and raise. The page is not repaired by guessing.
- Recovery moves the tail, then the power dies before the directory fsync. The next boot finds the same tail or a half-moved copy. It ends in one recovery folder and one journal raise, not two bookings and not a halt.
- A person deletes the recovery folder before anyone looks. The live book is still the last commit. The raise must already have been recorded in the journal, so the loss of the tail bytes is visible. The live page stays the committed page.

## 5. Page Index and Chain Hash

**Confirms.** A derived index plus a hash chain is Git's index plus object hashes, and Bitcask's in-memory map plus its log. The index is never the authority. R32's split (face list in 00, places in the index) keeps face 00 off the hot path. The page seed stops a copied folder from booting as a different page. The survey agrees the chain catches accidents. Replay has to compare the signposts, because a chain alone accepts a rebuilt line that hashes and still points at the wrong row. The spec already says this.

**Warns.** A chain does not stop a forger with write access. Stage 2 is that door. A chain does not notice a whole-book copy at the same address. An in-place rewrite of the "current signpost" file can tear the only head. The safe patterns are an append-only signpost log (SQLite WAL) or two meta pages (LMDB). The drawing says signpost lines. It should stay a log of lines, with the last valid checksummed line as the head. SHA-1 git blobs and SHA-256 chains are different tools. C7 stays open. The chain's lack of a secret is a feature of the design, already written down. It should not be "fixed" by hiding a key in the file.

**Failures it must survive.**

- The last signpost line is torn. Its checksum fails. Boot uses the previous line and treats anything after it as a tail.
- A signpost line in the middle of the committed head has a bad chain. Halt. Do not skip the bad line and keep going.
- Every signpost file is missing and the 09 logs are intact. Halt and ask. Do not rebuild quietly. The spec already requires this, because a forger who deletes the signposts and re-chains a page leaves that shape. A missing tail after a crash is a different shape and is still repaired.
- Page folder 3012 is copied to 3098. The 3098 chain seed fails. Halt that page. Leave 3012 alone.

## 6. Locked Face 00

**Confirms.** R36's split is sound. Locked fields are the identity the links depend on. Open fields change by a logged step. The three-beat change (old fingerprint, new face 00, 09 line) is a history, which matches axiom 6. The gate refusing a locked-field write matches "the commit record cannot rename the object."

**Warns.** A fingerprint of the old face 00 is not the old bytes. If step two of the three-beat change overwrites `face-00` and the power dies before the 09 line and the book line, the old bytes are gone and the hash cannot restore them. LMDB and the Unix rename recipe both keep the old bytes until the commit record swings. The 00 counter has to hold the old bytes, or the new face 00 has to be a new file, until the book line covers the change. C28's longer locked list is still a proposal. The survey does not add fields to it.

**Failures it must survive.**

- Crash while `face-00` is being replaced, book line not written. Boot still has the previous face 00, including address, title, and type. The open-field attempt is a tail.
- A proposal changes `title`. The gate refuses. No file changes. The journal records the refusal if K2's floor is adopted. Until K2 is ruled, the refusal still must not change face 00.
- Crash after a committed open-field change. The new face 00 matches the 09 line the book line covers. The 00 counter still has the previous value, so a person can see what it was.

## 7. Start-up Check

**Confirms.** Check before trust is axiom 9, and it is what SQLite does when it sees a hot journal before it serves the database. Refusing writes until the check ends matches SQLite and LMDB, which will not take a new commit in the middle of recovery. Marking reads as `9` matches the file plan's reason: the bytes may be there, and they have not faced the check. R37 item 6 (could not read is not missing) belongs in the same check. Today's code fails that, and the spec says so.

**Warns.** K5 answers reads while the check runs. Recovery writes during that same window: it copies, cuts, and renames. A read that hits the files mid-repair can return a mix that no commit ever had, even with a `9` on it. A person can act on that mix. SQLite and LMDB serve a stable snapshot during recovery. The `9` mark does not make a torn read safe. It only stops the reader from trusting it. The check can take seconds (1.3 seconds per 183 MB in the file plan). D136 says that wait is acceptable. Skipping the replay to make boot faster would re-open the forged-signpost hole.

**Failures it must survive.**

- A read arrives while a tail is half moved. The read returns the last committed page, marked `9`, or it waits. It does not return a mix of the tail and the committed view.
- A write arrives during the check. It is refused. Nothing is appended.
- A book cannot be read (disk error, permission). Lookups say "could not read." They do not say the page is missing. Writes into it do not create a second book.
- The check crashes halfway through the move-aside. The next boot runs the check again and reaches the same committed state.

## 8. Journal

**Confirms.** A diary outside the page log matches Fossil's separation of the repository from the checkout, and it matches the spec's reason for K1: boot lines, refusals, and level changes are not a page's story. Pointing at a face 09 entry, instead of copying it, matches axiom 2 and R37's "one log is the source." The floor in K2 (writes, refusals, elevations, start-up, level changes) is the set a person needs in order to see whether a commit happened. The per-minute roll-up of unknown callers matches a real disk-fill failure. SQLite and every log have the same worry.

**Warns.** The journal can become a second commit record if a line says "booked" before the book line is durable, or if boot trusts the journal over the book line. Tester's Q-A already says the book's chain is the truth and the journal is a view. The survey agrees. The safe order is: book line flushed, re-read matches, then the journal line, then the reply to the caller. A crash between the book line and the journal line is fine. The next boot can see the commit from the book line and write the journal line then. A journal line that says booked, with no book line, is a bug in the writer. It must not cause boot to book the write.

K1 and K2 are not ruled. The drawing is allowed to show them as proposals. This note does not seat them.

**Failures it must survive.**

- Book line committed, journal line not written, reply not sent. Boot keeps the page. The start-up journal line records the commit it found. The retry gets the first answer from the 09 line (K4).
- Journal line "booked" exists, book line does not. Boot does not book the write. It raises the disagreement.
- The journal file itself is torn. The torn tail is dropped. Older journal lines stay. The page books are unchanged, because they do not depend on the journal.
- The dial moves from min to max. That move is itself a journal line with who and why, as B14 proposes. A crash during the move leaves the old level. It does not drop the floor.

## 9. NN00 Register

**Confirms.** The register page does not store face bytes. It names the bands: N0 at 3000, N4 at 3400, N7 at 3700. That matches S4-D7. Putting the storage rule in a plan band, the build in a dev band, and the trials in a labs band keeps a crash test from being the seated store. That is the right split while passes are parked (S4-A2).

**Warns.** The drawing prints 3000–2099, 3400–2499, and 3700–2799, and doors 2099, 2499, and 2799. The decided card on the same page has the 3000 / 3400 / 3700 addresses. A later reader can open the wrong hundred. This survey does not edit the page.

**Failure it must survive.** None of the storage crashes land on this page until the band is really opened. When 3000 is created, its folder and face 00 have to follow the same five-step rule as any other page. A crash while creating the register must not leave a face 00 with a title and no book line, or the locked identity exists without a commit.

## 10. NN01 Master

**Confirms.** The three masters are goals, not a second log. 3001 names the spec. 3401 names the build. 3701 names the trials, including the power-cut checklist. S4-D10's unlock line (the storage Matthew ruled for, on a proven base, with Part F re-run) is the right done-when. A master that says "power-cut test plan written" is a design target. The plan in phase 4 is that writing. It is not the test itself.

**Warns.** A master done-when that says "kill -9 passed" would close the stage on the wrong proof. The core's own example says "Power-cut test plan written; recovery folder named." Keep that shape until the VM hard-reset exists. N4's job range is still TBD (S4-A7). This survey does not number those jobs.

**Failure it must survive.** The master page is a page. Its own writes use the five-step rule. A crash must not leave 3401's done-when half applied.

## 11. Band Open

**Confirms.** N0 opens before N4 and N7 (S4-A1). The storage draft can be copied into the plan band as framing (S4-A6). No seated page number is invented. That matches "the export is not the live store": a copy of the plan is not the compute's book.

**Warns.** Opening a band creates folders. Those creates need the directory fsync from spec B3, or a power cut during `wf build` can leave 3000's name missing and 3001's name present. The band-open core does not have to draw the flush. The five-step core does. A copy of SEQ-FILE-PLAN into N0 is a write. It goes through the gate when the gate exists. Copying it in by hand would be the outside writer the memory check is meant to catch.

**Failure it must survive.** Power dies after 3000's folder is created and before 3001's book line. Boot shows no half-open band as seated. The next `wf build` can retry. It does not create a second register at a second address.

## 12. Stage 4 Labs

**Confirms.** Lab A (crash after step 2, recovery folder, no double book) is the K9 case the survey most wants to see. Lab C (replay with the 09 log visible) is the signpost replay. The labs band is the right place. S4-A8 marks them as framing.

**Warns.** Lab B (allow and deny lines on face 09) is a gate test more than a crash test. It belongs beside the crash labs, and it does not replace the torn-tail cases. The three labs do not yet name directory fsync, a torn checksum, a second boot during recovery, or a Windows flush. Phase 4 lists those. They can stay framing on the labs core until Matthew unparks the passes (S4-A2). This survey does not add them to the HTML.

**Failures the labs have to be able to name, when they are built.** Lab A as drawn. Plus a torn piece with no book line. Plus a crash after the book line and before the reply. Plus recovery run twice. The pass condition is the same for each: the committed page is unchanged or fully present, the tail is aside or absent, and a retry does not double the write.
