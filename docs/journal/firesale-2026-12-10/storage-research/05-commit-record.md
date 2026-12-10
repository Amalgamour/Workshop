# Phase 5 extra. What the book line has to be

Date: 2026-12-10.  
Chosen because the survey kept landing on one object: the small record that makes earlier bytes live. The cores name that record (the book line) and do not list its fields. This note lists the fields the other systems put in that record, and the boot table the recovery rule still leaves open.

This is a hardening idea (t813u). It is not a lock, and it is not a ruling. Where a choice is still Matthew's, the report asks it in four parts.

## One record, four systems

| | Git | Fossil | SQLite WAL | LMDB | Stage 4 book line, as drawn |
|--|-----|--------|------------|------|------------------------------|
| What is published | A ref file holding a commit hash | One SQLite transaction that contains the manifest | One frame with a non-zero database size | The meta page with the higher transaction id | The book line |
| What it names | The root tree, which names every blob | Every artifact id in the check-in | The frames of that transaction, via the log prefix | The root page of the new tree | Each band line, and through it each page's latest 09 head (spec B6) |
| How a tear fails | The ref is empty or not a hash, so it is unusable. Git had to add a flush because an empty ref did get published. | The transaction rolls back. A manifest whose checksum fails is not committed. | The frame checksum fails. Recovery stops at the last good commit frame. | The transaction id is last, so a tear leaves the old meta page in force. | A torn line must fail its chain. The previous line stays the head. |
| Old version | The previous ref target. Objects stay. | The previous committed transaction. | The database file plus the log prefix. | The other meta page. Live pages were not overwritten. | The previous book line. Pieces it covers stay. |

Sources are in `02-survey.md`.

## Fields a book line needs in order to do that job

The spec already requires some of these. The rest are the shape those systems use so a torn line cannot look committed. A later builder can treat this as a checklist. Matthew has not been asked to seat the wording.

Already in the spec or the file plan:

- The chain: SHA-256 of the previous book-line chain plus this line's bytes. A line is accepted only when that hash matches. The hash covers the whole line.
- The head of each band line this commit includes, and through those the 09 chain head of each page the commit touches.
- The page 09 line already carries length, fingerprint, and (in the K4 proposal) the delivery id. The book line does not need a second copy of the delivery id if it covers that 09 head.
- Time, not earlier than the line above (R33 item 3).

Added by the survey, as a hardening idea:

- The hash sits where a torn write fails the line. SQLite checksums the frame. LMDB puts the transaction id last because a sector write is linear: a tear that dies early leaves the id unchanged, and the new meta page is ignored. A book line whose first bytes already parse as a finished record, with the hash optional, would book a tear. The line should be one record, length included, hash over every byte of the payload, checked before the line counts.
- Append the line. Do not rewrite a single "current head" file in place. A tear of that file can destroy the only pointer to the last good commit. Two copies of a head file (LMDB's pair) are the other safe shape. The cores already say "book line," which is a line in a log. Keep that, unless a later ruling picks the pair.
- Flush the line and its directory entry. Re-read the last accepted line. Say booked only when the re-read matches. The five-step core already says the re-read. The directory flush is spec B3's NEW proposal.

## What has to be durable before the book line is written

ALICE's ordering result: a later call can reach disk before an earlier call, unless the program flushes. So "I wrote the piece, then I wrote the book line" is not "the piece is safe and then the book line is safe."

Before the book line write starts, these have to be flushed, file and directory:

- The face piece.
- The face 09 line that names it.
- The new face 04 view, if this write has one.
- The page and band signpost lines this book line will name.
- For a write that touches several pages, every one of those pages' 09 lines.

Then the book line is written and flushed. Then the re-read. Then the journal line, if the journal exists. Then the caller hears booked.

A book line that reaches disk while a piece it names does not is the bad halt: boot sees a committed head whose piece is missing, and the rule says damage. The missing piece was only a flush that lost the race. The fence above is how that halt is avoided. It is the same fence Git needed between objects and the ref, and the same fence SQLite needs between the journal pages and the journal header.

## Several pages in one write

The file plan says a write across pages needs a compute-only book journal so it lands all or nothing, and it leaves the journal open (SEQ-FILE-PLAN Step 1). Git does this with one commit that names one tree for the whole snapshot. SQLite's multi-file commit uses a super-journal: the commit is the moment that one file is deleted, after every database has been prepared.

The book line can be that one record, if it is written only after every touched page is flushed, and if it names every touched page's new 09 head. A book line written after the first page and before the second publishes a half write. Boot would then keep page A and set aside page B. The caller was not told booked, so a retry might book page A again.

The report asks Matthew which way he wants this. The suggested default is one book line at the end, not a second journal format.

## Boot table

The recovery core defines two outcomes. Unfinished: past the book line's head, and the piece matches its 09 line, or there is no 09 line yet. Damage: a mismatch inside the committed head, or a gap in the chain.

Real crashes also leave a third shape. Past the head, and the piece is torn, missing, or the wrong hash. That shape is not in either sentence. The survey's systems treat it as "not committed." They do not refuse to open.

This table is the proposed reading. It is not a ruling. Question 1 in the report asks Matthew to confirm it.

| Last book line covers this record? | What is on disk past or under it | Boot |
|------------------------------------|----------------------------------|------|
| No. No 09 line. | A face piece, or nothing. | Unfinished. Move leftover bytes aside. Page stays at the last commit. |
| No. | 09 line, and the piece matches length and fingerprint. | Unfinished. Move both aside. |
| No. | 09 line, and the piece is missing, short, or the wrong hash. | Unfinished. Move the 09 line and any leftover piece aside. Do not halt. |
| No. | Signpost lines only. | Drop those lines as a tail. |
| Yes. | Piece matches the 09 line the head names. | Committed. Keep. |
| Yes. | Piece missing or hash mismatch under that head. | Damage. Halt and raise. Do not guess. |
| Yes. | Face 04 view file does not match the last committed 04 change, and the previous view can be rebuilt. | Rebuild the view. Move the stray view aside. |
| Yes. | Face 04 view does not match, and the previous view's bytes are gone. | Damage. Halt. The rebuild has nothing to rebuild from. |
| Yes. | Chain gap, or a middle line whose hash does not follow. | Damage. Halt. |
| The journal says booked. | No book line covers it. | Do not book it. Raise the disagreement. The book line wins. |

The row "previous view's bytes are gone" is how an in-place replace of face 04 or face 00 fails this table. Question 2 asks whether those files may be replaced in place.

## Second boot

SQLite flushes the restored database before it deletes the journal, so a power cut during recovery still has the journal. The same rule here: finish the move-aside, flush the recovery folder's directory and the live files, then treat the tail as handled. A cut in the middle of that move is still the unfinished row, not a new commit. The second boot ends on the same live page and does not raise a second booking.

## What this extra phase does not do

It does not pick the hash in C7. It does not add a secret to the chain. It does not build the fence. It does not edit a core page.
