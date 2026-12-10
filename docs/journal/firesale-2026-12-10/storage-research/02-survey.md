# Phase 2. How real systems survive a crash

Date: 2026-12-10.  
This is a survey with sources. It does not change the Stage 4 cores. It does not add a lock or a guard. Framing stays first (t813u).

The question for every system is the same. What is the commit point? What is left behind if the power dies before that point? What does the next start do with it?

## The short map

| System | Commit point | Bytes written before the commit | What a crash before the commit leaves | What start-up does |
|--------|----------------|----------------------------------|----------------------------------------|--------------------|
| Git | A ref that names a commit object | Blobs and trees, named by their hash | Objects with no ref. They are garbage. | The ref still names the last commit that landed. Unreachable objects can be deleted later. |
| Fossil | One SQLite transaction that stores the new artifacts and the manifest | Artifact bytes inside that transaction | An open transaction | SQLite rolls the transaction back. The repository is unchanged. |
| SQLite rollback journal | Deleting the journal file | Original pages saved in the journal, then new pages written to the database | A hot journal | Play the journal back. The database looks as it did before the transaction. |
| SQLite WAL | A commit frame appended to the log | Page frames in the WAL file | A torn frame, or frames with no commit mark | Ignore frames after the last valid commit frame. |
| LMDB | The newer of two meta pages, written after the data pages are flushed | Copied pages. Live pages are not overwritten. | Data past the old meta page | Open the meta page with the higher transaction id. Ignore the rest. |

Stage 4's book line is the same kind of object as a Git ref, a Fossil manifest commit, a SQLite commit frame, and an LMDB meta page. The face pieces and the 09 line are the same kind of object as Git blobs, WAL frames, and LMDB copied pages. They are real bytes. They are not the booked state until the commit point covers them.

## Git: objects first, then a ref

A Git object store is content-addressed. A blob is the file bytes. A tree names blobs. A commit names a tree and a parent. The name of each object is a hash of its contents. Change one byte and the name changes. The [Pro Git object chapter](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects) is the plain description.

The live branch is a ref: a small file that stores the commit's hash. `git update-ref` updates that file safely. With an expected old value, the update happens only when the ref still has that value. Each single ref is updated or deleted atomically. A reader can still see a subset of a multi-ref transaction. Source: [git-update-ref](https://git-scm.com/docs/git-update-ref).

The durable order is: write the objects, then move the ref. A crash in the middle leaves objects nobody points at. The last ref still points at a complete commit. That is the same idea as "the book line is the commit."

Git learned, the hard way, that a rename is not a flush.

- Loose refs are written to a lock file and then renamed into place. For years Git did not fsync that lock file before the rename.
- After a hard reset, GitLab saw refs that had been renamed and were empty. The name had reached disk. The bytes had not.
- ext4's `auto_da_alloc` tries to notice the "write a new file and rename it over the old one" pattern, and to force the new data out before the rename is committed. The ext4 developers describe this as a safety net for broken applications. It is not a promise an application should rely on. Git's own commit says so, and points at Ted Ts'o's note and the ext4 docs. Source: [Git commit bc22d84](https://github.com/git/git/commit/bc22d845c4328f5bd896d019b3729f776ad4be4c), [Don't fear the fsync](https://thunk.org/tytso/blog/2009/03/15/dont-fear-the-fsync/).

Since Git 2.36, `core.fsync` chooses which parts are flushed. The usual default is roughly `committed` without loose objects: a commit's reachable packed data is hardened, and some recent loose objects can still vanish on a power cut. `core.fsync=reference` flushes refs before the rename. Source: [Git `core.fsync`](https://git-scm.com/docs/git-config#Documentation/git-config.txt-corefsync) (the setting is documented in the config manual; the raw text also lives in `Documentation/config/core.adoc`).

ALICE (below) found a related Git hole: if appended data is not persisted before a later rename, later commits in that repository fail. Whether that ordering holds depends on the file system, including two modes of the same file system. Source: Pillai and others, OSDI 2014, Figure 1. [Paper](https://www.usenix.org/system/files/conference/osdi14/osdi14-paper-pillai.pdf).

Lesson for Stage 4. Content-addressed pieces plus one small commit record is a proven shape. The commit record must be flushed after the pieces, and the pieces must be flushed before it. A rename without an fsync can publish an empty name.

## Fossil: artifacts, a manifest, and one database transaction

Fossil stores a repository as an unordered set of artifacts. An artifact's name is the SHA-1 or SHA3-256 hash of its bytes. Artifacts are immutable. A check-in is a manifest: the list of artifact ids, plus a comment, a time, a user, parent links, and checksums. The manifest's own hash is the check-in id. Source: [Fossil concepts](https://fossil-scm.org/home/doc/tip/www/concepts.wiki).

The repository file is a SQLite database. A check-in makes many changes, and all of them sit in one transaction. A crash or a power cut rolls that transaction back the next time the database is opened. Fossil also re-reads every changed file and checks its hash before it commits. If the hash does not match, it rolls back. The manifest carries a second checksum (MD5, on purpose a different algorithm) over itself and over the files, so one hash bug does not hide another. Source: [Fossil self-checks](https://fossil-scm.org/home/doc/trunk/www/selfcheck.wiki), [technical overview](https://fossil-scm.org/home/doc/trunk/www/tech_overview.wiki).

Lesson for Stage 4. Two hashes are a real practice, not a quirk. Fossil's manifest is the book line: it names the pieces, and the pieces are not the check-in until the manifest transaction commits. The re-read-before-commit matches Stage 4's "re-read length and chain, then say booked."

## SQLite: two commit tricks, one idea

SQLite's [atomic commit](https://sqlite.org/atomiccommit.html) document is the clearest public write-up of a power-cut commit. The [how to corrupt](https://www.sqlite.org/howtocorrupt.html) page is the list of ways that commit still fails.

### Rollback journal

The steps, shortened from the atomic-commit document:

1. Take a lock. Only one writer. The lock lives in the operating system. A power cut drops it.
2. Write the old pages into a rollback journal. A new file often exists only in the operating system's cache until a flush.
3. Flush the journal. Then write the journal header that says how many pages it holds. Then flush again. The header is written after the pages so a torn journal is not treated as complete.
4. Write the new pages into the database file. Flush those.
5. Delete the journal. That delete is the commit. If the journal is still there at the next open, the transaction is rolled back. If it is gone, the transaction is kept.

A crash while the new pages are being written leaves a half-changed database and a complete journal. The next open copies the old pages back. Readers never have to accept the half-changed file as booked.

SQLite also syncs the directory that holds a multi-file super-journal, on Unix, so the journal file is still in the directory after a power cut. Source: atomic commit, section on the super-journal.

### WAL

WAL turns the order around. The database file keeps the old pages. New pages are appended to a log. A commit is a special frame appended to that log. Readers can keep using the old database while the log grows. A checkpoint copies committed frames back later. Source: [WAL](https://sqlite.org/wal.html).

A commit frame is a frame whose header says the database size is not zero. Frames carry a checksum. A half-written frame fails the checksum, so recovery treats it as absent. The `-shm` index is a cache and a lock table. It is not flushed, and it is not needed to recover. Source: [WAL-mode file format](https://www.sqlite.org/walformat.html), and the file-format description of frames linked from there.

WAL needs every process on the same computer. It does not work over a network file system, because the clients share memory. Source: WAL page, disadvantage 1.

### What still corrupts SQLite

From the atomic-commit and how-to-corrupt pages, the failures that match Stage 4:

- `fsync` on Unix and `FlushFileBuffers` on Windows are assumed to wait until the data is on stable storage. SQLite has reports that both calls are broken on some systems, and that a drive can say the data is safe while it is still in a volatile cache. SQLite cannot detect that lie. Turning sync off (`PRAGMA synchronous=OFF`) keeps atomicity hopes and drops durability: a power cut can roll back a transaction the caller was told had committed.
- A hot journal must stay beside the database, under the expected name. Move it, delete it, or pair it with the wrong database, and recovery cannot run. The database can then be corrupt.
- A second process that writes the same file, a second link to the same file, or a backup tool that copies the database and forgets the hot journal, breaks the commit.
- SQLite assumes a sector write is linear: the drive writes from one end of the sector toward the other. It does not assume a sector write is atomic. A checksum at the end of a record is what makes a torn sector fail closed.
- File locks vanish when the process dies. The lock is not the commit.

Lesson for Stage 4. The book line should be a checksummed record whose absence means "not booked," the way a missing commit frame or a still-present journal means "not booked." Recovery files must stay findable under a stable name. A lock is not a commit. A flush that the disk ignores is outside what the file layout can fix. The file plan already says this (D431). The survey agrees.

## LMDB: copy the pages, then swing a meta page

LMDB is a memory-mapped B+ tree with a single writer. It uses copy-on-write. A live page is not overwritten. An update copies the path from the leaf up to the root, and the root is written last. Readers keep a snapshot of the meta page they started with, so a writer does not block them. Source: Howard Chu, [BuildStuff 2014 slides](http://www.lmdb.tech/media/20141120-BuildStuff-Lightning.pdf).

There are two meta pages. The current one is the one with the higher transaction id. On commit, the data pages are written and flushed, then the meta page is written and flushed. If the power dies before the meta page, the new pages are irrelevant. The old meta page still names a complete tree.

The transaction id sits at the end of the meta page on purpose. A torn write that dies before the id is stored leaves a meta page the next open ignores. Source: Howard Chu, [OpenLDAP list, October 2014](https://www.openldap.org/lists/openldap-devel/201410/msg00004.html), answering the ALICE finding.

ALICE still found one LMDB crash hole: a torn overwrite of that header could make a later write assert, and a partial field update could drop the previous transaction. Chu's reply is that a 512-byte sector write was treated as atomic by the drives of that time, and the id-last layout covers a linear tear. Later LMDB added a way to open the previous meta page and a per-page checksum. Source: [OpenLDAP ITS 7668](https://bugs.openldap.org/show_bug.cgi?id=7668).

Lesson for Stage 4. The safe way to publish a new face 04 view, or a new face 00, is LMDB's way. Write a new file. Leave the committed file in place. Let the book line name the new file. Overwriting the only copy of a committed page is the hole LMDB was built to avoid. A two-slot head is a second pattern, useful when the commit record itself is updated in place. An append-only book line does not need two slots if a torn last line fails its checksum and the previous line remains the head.

## Write, fsync, rename

The usual recipe for replacing one file on Unix:

1. Write the new bytes to a temporary file in the same directory.
2. `fsync` that file.
3. `rename` it over the target. On POSIX, a rename inside one directory replaces the name as one act for other processes.
4. `fsync` the directory, so the new name itself survives a power cut.

`fsync` of the file flushes the file's data and the inode. It does not flush the directory entry. The Linux manual says an explicit `fsync` of the directory is needed for that. Source: [fsync(2)](https://man7.org/linux/man-pages/man2/fsync.2.html).

Skip step 2 and a crash can leave the new name pointing at an empty file. That is the ext4 delayed-allocation failure Ted Ts'o wrote about, and the empty-ref failure Git hit. ext4's `auto_da_alloc` papers over the common pattern. Other file systems, and other patterns (a rename of a different file, an append, a second directory), do not get the same help. ALICE measured this: appends followed by a rename of another file stay ordered on ext3 ordered mode, and do not stay ordered on ext4 ordered mode unless an extra option is on.

Stage 4 already proposes the directory flush in spec B3, as a NEW note: fsync the parent directory when a folder or face file is created, and again after every rename. The five-step drawing says "fsync between steps" and does not yet say "fsync the directory too."

## Append-only logs

An append-only log stores the new record at the end and leaves the old records alone. SQLite's WAL is one. A page log (face 09) and a book line log are the same shape.

The rules that make an append-only log recoverable:

- Each record has a length and a checksum that covers the whole record.
- Recovery reads until a record fails the checksum or the length, and stops. The torn tail is absent.
- The last valid commit record is the head. A valid older prefix is a valid older state. Losing the tail is the power-cut outcome the caller must expect when the reply was never sent.
- Rewriting a byte in the middle breaks the chain from there on. That is damage, if the checksum or the chain says so.
- Deleting a middle record also breaks the chain. Truncating back to an older valid record looks like a clean older commit. That is why the commit record has to move forward only by a new record, and why a second file (the book line) has to agree with the page log. Two files that can shrink independently are how a tail becomes "unfinished" or "damage."

Bitcask is the small key-value version of the same idea: append the new value, keep a map of the latest offset in memory, rebuild the map by replaying the log after a crash. The intro note is [bitcask-intro.pdf](https://github.com/basho/bitcask/blob/develop/doc/bitcask-intro.pdf). Stage 4's page index is that map. It is derived. The log is the authority. R37 item 1 already says this.

A checksum that sits in the middle of a record can pass on a torn write if the torn bytes happen to be the part after the checksum. SQLite puts the commit mark and the checksum where a linear tear fails the record. LMDB puts the transaction id last for the same reason. Stage 4's chain hash has to cover the whole line, and the line has to be accepted only when that hash matches. A line that parses as JSON before the hash is checked would be a hole.

## Hash chains and Merkle trees

A hash chain puts the previous record's hash inside the next record. Cut out a middle record, reorder two records, or change a byte, and every hash after that point fails. Stage 4's `SHA-256(previous chain + new bytes)` is this. The page seed (`SHA-256("page" + birth id + address)`) binds the chain to one page in one book. A folder copied to a new page number fails the seed. The cores already say this.

A Merkle tree groups hashes in a tree, so a person can check one leaf without reading every leaf. Git's trees are a Merkle tree: the commit hash covers the root tree, which covers the blobs. Certificate Transparency uses a Merkle tree so a log can prove one certificate is included ([RFC 6962](https://www.rfc-editor.org/rfc/rfc6962)).

Stage 4 does not need a Merkle tree to detect a torn book. The chain plus a replay of the signposts is enough, and the spec already says why both are needed: a forged signpost can carry a right-looking chain and wrong rows. Only the replay catches that (SEQ-FILE-PLAN Step 10). A tree would matter later if a reader must check one page without walking the whole book. D136 says speed is later. The chain is the functional tool.

What a chain does not do:

- It has no secret. Anyone who can rewrite the file can recompute the hashes. The cores and the spec already say the chain catches damage, not a forger. The forger is stopped by who may write the folder (Stage 2), not by the hash.
- SHA-1, Git's historical blob hash, has known collisions. Stage 4 uses SHA-256 for the chain and a git blob id for the file fingerprint. Those are different jobs. C7 is still the open choice of which git blob form. This survey does not pick it.
- A chain cannot tell "we truncated back to yesterday's valid head" from "yesterday's write was the last one." That is acceptable when the caller was not told "booked." It is a silent loss when the caller was told "booked" and the disk then dropped the commit. That is the lying-fsync case.

## Content-addressed stores

Git and Fossil are the two content-addressed stores that match this design.

The pattern is:

- The bytes of a piece are stored under a name derived from those bytes.
- A partial write has the wrong name, or it fails the hash when it is read back.
- A piece with no commit record pointing at it is garbage, kept for recovery or deleted later. It is not the live page.
- The commit record stores the hash, the length, and the place. Stage 4's face 09 line already stores length and fingerprint. The book line is what makes that 09 line live.

This is why step 2 can happen before the book line without booking the write. It is also why a 09 line whose piece is missing or torn cannot be "fixed" by trusting the 09 line. The bytes have to match. If they do not, and the book line does not cover them, they are an unfinished tail. If the book line does cover them and they do not match, that is damage.

## Windows and Linux

Matthew's later rulings put a local server on his PC (D145). They do not name the file system. The five-step write has to be honest about both families.

Linux, from the sources above:

- `rename` in one directory is atomic for other processes.
- `fsync` of the file does not persist the directory entry. `fsync` the directory.
- ext4 ordered mode and `auto_da_alloc` hide some mistakes and not others.
- Directory operations on different directories can be reordered (ALICE, on ext2 and btrfs).

Windows, from SQLite and from Microsoft:

- SQLite flushes with `FlushFileBuffers`. The atomic-commit document says this call, like `fsync`, has been reported broken or disabled on some systems. A drive can still acknowledge early. Source: [atomic commit, incomplete disk flushes](https://sqlite.org/atomiccommit.html), [how to corrupt, section 3](https://www.sqlite.org/howtocorrupt.html).
- `MoveFileEx` can replace a file. `MOVEFILE_WRITE_THROUGH` tells the call not to return until the file has been moved on disk. A move onto another volume becomes a copy and a delete, which is a different and weaker operation. Source: [MoveFileExW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw).
- `ReplaceFileW` is the Windows replace-with-backup call. It is a different primitive from POSIX `rename`. Source: [ReplaceFileW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew).
- SQLite's Unix VFS syncs the parent directory when a journal is created and when it is deleted. Its Windows VFS has historically not done the matching directory flush. A 2026 SQLite forum post documents that gap and points at the Unix calls. Source: [SQLite forum 72c5e863](https://sqlite.org/bugs/forumpost/72c5e8631e733aea). Treat the forum post as a bug report, not as a fix that has shipped.

A single code path that only calls `rename` and `fsync` will not mean the same thing on both systems. The crash-test plan has to name the OS and the flush call it used. A pass on one OS is not a pass on the other.

## ALICE, and what it measured

Pillai, Chidambaram, Alagappan, Al-Kiswany, Arpaci-Dusseau, and Arpaci-Dusseau, "All File Systems Are Not Created Equal," OSDI 2014. [USENIX](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai). [PDF](https://www.usenix.org/system/files/conference/osdi14/osdi14-paper-pillai.pdf).

They separate two properties of a file-system call:

- Atomicity. Does the call land all at once, or can a crash leave a prefix, a hole, or a size that moved before the bytes?
- Ordering. Can this call reach disk after a later call?

They built BOB to reorder the blocks under a file system, and ALICE to replay an application's system calls under a pessimistic model of those properties. They looked at ext2, ext3, ext4, reiserfs, btrfs, and xfs, in 16 configurations. Persistence properties differ across file systems and across two settings of the same file system.

They then ran ALICE on eleven programs, including LevelDB, LMDB, SQLite, PostgreSQL, Git, and Mercurial. They report 60 static vulnerabilities (156 dynamic), and applications failing in more than 4000 crash states. By consequence: 5 silent failures, 12 losses of durability, 25 cases where the application would not open, 17 errors while reading some data.

The findings that map onto Stage 4:

- Git's update can fail later if appends are not persisted before a rename (Figure 1).
- LevelDB can lose a new file because it did not flush the directory entry. The next open then cannot find a file the log names.
- LMDB's single finding is the meta-page overwrite described above.
- SQLite's several journal modes are different protocols. A protocol that is safe on one mode is not automatically safe on another.
- Many of the holes are "the program needed an fsync of the parent directory, or needed two calls to stay in order," and the file system did not promise that order.

The paper's warning for us is direct. A five-step write that assumes "the disk will keep my writes in the order I issued them" is depending on a property ALICE showed is not common. The steps need their own flushes. The flushes have to include the directory. The test has to crash between the steps, on more than one file system, or it will pass for the wrong reason.

`kill -9` does not do this. It stops the process. The kernel can still write the dirty pages. A power cut drops the pages the kernel had not flushed, and it drops whatever the drive was holding after a lying flush. The cores already say `kill -9` is not the proof. ALICE says why a real proof has to consider partial sector writes, reordered calls, and missing directory entries, not only "the process died."

## What the survey confirms in one paragraph

Real systems that survive a power cut all use a late, small commit record. They write the new bytes first, in a form that can be ignored. They flush. They publish one record that says the new bytes are live. They treat a torn record as absent. They leave the previous live version readable. They do not trust a lock, a rename, or a file-system mode to do that work for them.
