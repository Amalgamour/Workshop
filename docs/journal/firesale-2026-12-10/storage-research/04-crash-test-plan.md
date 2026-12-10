# Phase 4. Crash-test plan

Date: 2026-12-10.  
Status: written only. Nothing here is built. No test harness, no VM, no fault injection.

This is the proof the Recovery core says is still claim `9`. The cores already refuse to treat `kill -9` as a power cut. This plan says what to run instead, and what must be true after.

Desk in the examples: `90.50.10`, the assumption S4-A3. Page in the examples: `90.50.10.3012`. One face 04 change per write, with a delivery id.

## What a pass means

After every scenario the machine is booted again and the check is allowed to finish. Then all of these hold.

1. Every write whose book line reached stable storage is present. A read shows that version.
2. Every write whose book line did not reach stable storage is absent from the live page. Its bytes, if any remain, are in one recovery folder, or they are a torn tail the check dropped. They are not booked.
3. A retry of a lost reply, with the same delivery id and the same body, does not add a second booked change. If the write had committed, the retry gets the first answer. If it had not, the retry performs one write.
4. A retry with the same delivery id and a different body is refused. The first body's fingerprint is the handback (K4's proposal). The test records the outcome. It does not treat the proposal as a ruling.
5. Damage inside a committed head halts that book and raises. The check does not guess a repair. An unfinished tail does not halt the book.
6. Running the check a second time, with no new write, changes nothing in the live pages. It does not raise a second recovery for the same tail.
7. A read during the check, if K5's proposal is what is built, returns the last committed page and is marked `9`. It does not return a mix of tail and committed bytes. A write during the check is refused.
8. The journal, if K1 is what is built, agrees with the book line or the disagreement is raised. The journal does not invent a commit.

A run that used `kill -9`, a debugger stop, or a process crash after `fsync` had returned is a useful rehearsal. It is not this pass.

## How to simulate a power cut

Use a virtual machine whose disk is a file on the host. The guest runs the compute. The host kills the guest.

### The cut

- Start a loop of writes in the guest.
- From the host, destroy the guest with no guest shutdown. On QEMU that is `quit` without a guest power-down, or a host-side kill of the QEMU process, with the disk opened so the host does not flush the guest's cache for you.
- Boot the same disk. Run the start-up check. Record the last delivery id the guest had printed, whether that print was before or after "booked," and what boot found.
- Repeat. The Recovery core asks for many cuts at random points in the loop. A single cut is a smoke test. The plan's bar is at least one cut in each scenario below, and a random loop of at least a hundred cuts on the final build.

### Disk cache

The disk mode is part of the result. Write it down next to the pass.

- A mode that ignores flush commands can drop a write the guest was told had been fsynced. That run tests the lying-disk case (SQLite's how-to-corrupt, section 3.1; file plan D431). A failure there means the disk, or the VM cache, does not honour fsync. It is not a pass, and it is not by itself a bug in the five-step order.
- A mode that honours flush is the one that can clear claim `9`.
- `kill -9` inside the guest is recorded as a rehearsal. The kernel of the guest may still write the dirty pages before the VM stops, unless the host kills the VM.

QEMU's default write-back cache is the usual way a "power cut" accidentally becomes a flush. The run notes the cache flag. A pass on write-back alone does not clear `9`.

### A cheaper stand-in, which does not replace the cut

ALICE's lesson is that the crash state is a prefix of the system calls, or a torn last write, or a missing directory entry. A developer loop can stop between steps and drop the last file's tail on purpose:

- Truncate the last file to a short length.
- Delete the new file and leave the 09 line.
- Leave the new file and delete nothing else.
- Skip the directory flush by crashing the stand-in before it.

That loop is fast and it should exist. It does not see a file system that reorders two flushed files. The VM cut is the proof. The stand-in is how a builder finds the obvious tails before paying for the VM.

### Two operating systems

Run the VM cut once on a Linux file system the compute will actually use (ext4 is the one ALICE and Git both got hurt by). Run it again on NTFS if Matthew's machine is Windows, using `FlushFileBuffers` or `MoveFileEx` with `MOVEFILE_WRITE_THROUGH` as the flush the code really calls. A pass on one OS is a pass for that OS. Question 5 in the report asks which OS is first. Until that is answered, the plan keeps both rows and does not drop either.

## Scenarios

Each scenario is one guest, one book, a known committed page, then one write that is cut. "Before" means the last committed face 04 text is the sentence `OLD`. The write wants to book the sentence `NEW`, delivery id `d-7f2a`.

### S0. Clean commit, no cut

Write `NEW`. Wait until the caller is told booked. Shut the guest down cleanly. Boot.

Holds: the page shows `NEW`. The chain head matches the re-read the caller saw. Recovery is empty. A retry of `d-7f2a` does not add a second line.

### S1. Cut during step 0

Kill the guest after the lock is taken and before any new byte is written.

Holds: the page shows `OLD`. No recovery bytes, or an empty note. Retry books `NEW` once.

### S2. Cut during step 1, before flush

Kill during the write of the face piece, before that file's flush returns.

Holds: the page shows `OLD`. A short or torn piece, if it exists, is in the recovery folder. There is no 09 line for `NEW` in the live log. Retry books `NEW` once.

### S3. Cut after step 1 flush, before step 2

The piece is flushed, including its directory entry. The 09 line is not written.

Holds: the page shows `OLD`. The piece is in recovery. Retry books once. This is the LevelDB-shaped hole if the directory entry was not flushed: the piece may be missing entirely. That still must not halt.

### S4. Cut after step 2, before the book line

The piece and the 09 line are flushed. The book line is not.

Holds: the page shows `OLD`. Both the piece and the 09 line are set aside. The live 09 log does not contain `d-7f2a`. Retry books once. This is Lab A.

### S5. Torn 09 line

The 09 append is cut mid-line. The checksum cannot match.

Holds: the torn line is not a booked entry. The page shows `OLD`. No halt. The torn bytes are in recovery or dropped as a torn tail. Retry books once.

### S6. Cut during step 3

A new face 04 view is being written. The book line is not.

Holds: a reader after boot sees `OLD`. The stray view is in recovery. If the implementation replaced the only copy of `OLD` in place, this scenario fails, because boot cannot rebuild `OLD`. The pass condition is that `OLD` is still recoverable from the committed log or from the previous file. Phase 3 names this as the LMDB warning. The test is how the design proves it.

### S7. Cut during step 4a

A page or band signpost line is written. The book line is not.

Holds: the page shows `OLD`. The extra signpost line is dropped as a tail. The chain head is the previous book line. No halt.

### S8. Cut after the book line, before the reply

The book line is flushed. The caller has not been told booked. Kill the guest.

Holds: the page shows `NEW`. Retry of `d-7f2a` with the same body returns the first answer and does not append. This is the K4 case. It is the scenario that makes roll-forward at boot dangerous: if boot also tried to "finish" something, the retry could double. Roll-back of anything past the book line, and keep of the book line, is what makes this hold.

### S9. Cut after the reply

The caller printed booked. Then the power dies before the journal line, if the journal is written after the reply by mistake. And the same cut when the journal is written before the reply.

Holds: the page shows `NEW` in both orders only if the book line was flushed before the reply. If the implementation tells the caller booked before the book line is flushed, this scenario is a fail when the cut lands in between. The pass is: the word booked is never printed before the flush and the re-read.

### S10. Damage inside the head

After a clean `NEW`, flip one byte in the committed piece without updating the 09 line or the chain. Boot.

Holds: halt and raise. The page is not silently rebuilt. `OLD` is not invented. This is the opposite of S4, and the test log should show both so a later change cannot collapse them into one path.

### S11. Copied page folder

Copy page 3012's folder to a new page number. Boot.

Holds: the copy fails its chain seed and is raised. Page 3012 still shows its committed text.

### S12. All signposts missing

Remove the signpost log. Leave the 09 logs. Boot.

Holds: halt and ask. No quiet rebuild. A separate run that removes only a torn last signpost line, leaving earlier lines, does repair. The two runs must not share one code path that always rebuilds.

### S13. Second cut during recovery

Run S4 so a tail exists. Boot, and cut the guest while the tail is being moved aside. Boot again.

Holds: the page shows `OLD`. One recovery outcome. The live log has no `NEW`. A third boot with no cut changes nothing.

### S14. Read and write during the check

Start a slow check (enough pages that it lasts longer than a single request). During it, read the page and try to write.

Holds: the read is the last committed page, marked `9` if K5 is built, or the read waits until the check ends. The write is refused. After the check, a write works, and the read is no longer marked `9`.

### S15. Outside writer

While the compute holds the lock, a second process appends a line to face 09. Then a normal write is attempted. Then boot.

Holds: the compute refuses the write when its memory check fails, or the boot check halts if the outside line landed inside a committed head. The outside line is not quietly trimmed at runtime. The spec already says cut only during start-up repair, and refuse at runtime. The advisory lock is allowed to fail to stop the second process. The pass is the refuse or the halt, not the lock.

### S16. Hand edit of face 04

Shut down cleanly. Change face 04 on disk to `HAND`. Boot.

Holds: the live read shows the last committed text. `HAND` is a draft, not a booked line. This matches SEQ-FILE-PLAN. A hand edit that also rewrites the 09 line and the chain to match is the forger case. The chain will accept it. The test records that limit. It does not expect the hash to catch a full rewrite.

### S17. Directory entry missing

Flush a new piece file and do not flush the parent directory. Cut. This may require the stand-in, because a real file system might flush the directory anyway.

Holds: no halt. The page shows the last commit. A missing file that a committed book line names is damage (halt). A missing file that only an uncommitted 09 line names is a tail.

### S18. Journal lie

If the journal can be written separately, plant a journal line that says `d-7f2a` booked, and leave the book line unwritten. Boot.

Holds: the page shows `OLD`. The disagreement is raised. Boot does not book `NEW` from the journal.

### S19. Face 00 open-field crash

Change an open field (the test can use `state` if C28's list is adopted, or whatever open field the build actually has). Cut while face 00's file is being replaced, before the book line.

Holds: address, title, and type are the previous values. The open field is the previous value. The attempt is a tail.

### S20. Random loop

A loop of writes with new delivery ids, cut at a random wall-clock time, a hundred times, on the honouring cache mode.

Holds: every id the caller was told booked is in the live log once. Every other id is absent from the live log. No halt whose only cause is a torn tail. The recovery folder may hold many tails. A second boot is quiet.

## What to record on each run

One line is enough.

- Scenario id.
- OS, file system, VM disk cache flag, and the flush call the code used.
- Delivery id, and whether the caller had printed booked.
- Chain head before, chain head after boot.
- Live face 04 text after boot.
- Recovery folder path, and whether a second boot moved anything else.
- Halt or not, and the raise text.

The Recovery core's screen sketch (`recovery/2026-12-09T22-01/`) is a fine name shape: one folder per recovery, time in the name. The plan does not require that exact string. It requires that the folder still be there after a second cut during the move, and that two boots do not create two bookings.

## What this plan does not do

- It does not build the VM, the stand-in, or the labs.
- It does not pick Linux or Windows as the only target.
- It does not seat K4, K5, K1, K9, or C28. The rows that depend on a proposal say so.
- It does not treat a hundred `kill -9` runs as clearing claim `9`.
- It does not add a lock. The outside-writer row records the hole the Stage 2 account is meant to close later (t813u).
