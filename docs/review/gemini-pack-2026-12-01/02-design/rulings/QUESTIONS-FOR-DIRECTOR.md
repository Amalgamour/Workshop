# Questions for the Director

state: draft. made: 2026-11-11, lane DECISIONS (Prima build), under ruling R22 ("keep moving forward, save questions").
what: every open question from the build, saved in one place. Each one appears once. Repeats are folded together.

## How to read this

- One question per section. One idea per line.
- Hard words are in brackets, for the builders. You can skip them.
- **Order:** the question that holds up the most work comes first.
- **Now:** what the builders are doing until you answer. It is marked `7` (not settled).
- **Raised:** where the question was first asked. Links are to files in this repo.
- **Log:** the matching rows in [DECISIONS-LOG.md](../../../../design/DECISIONS-LOG.md).
- Prima asks you one at a time. Nothing here needs an answer today.
- Questions you already answered are listed at the end, so nothing is asked twice.
- **New, Nov 30 2026:** the core design proposal (`WORKSHOP-CORE-DESIGN-2026-11-30.md`) brings its own questions for you. Still open: where the slot pages live; N1, N3-N13, and N15. Decided and recorded: N2 refined by D8; N14 (t746u); N16-N18 as D8-D10 (t750u). **v6 file pending from Matthew.** Prima's notes and views are in the design's "Prima notes" and in `docs/plan/DOC-ALIGNMENT-2026-11-30.md`. They have no QD-number yet.
- **Dec 1 2026, 1:03 PM EST (12:03 PM CST), widget t765s3441:** Claude's v16 was reviewed (`docs/plan/CORE-DESIGN-v16-REVIEW-2026-12-01.md`). You ruled on the eight conflicts. These are rulings on that review, not a seat of the design, and they have no QD-number yet. v16 stays a proposal, not seated. In short: a worker sees only its assigned book (lead access later); during construction the lead (Prima) may register, later an automated compute process; drop Claude's page 0010 registry, face 00 stays the registry; one read-only secret check before the clerk's first write; key store later, close and publish-pack stay Prime-only, key hashes never in an export; keep the GitHub mirror (Q6 stands); some fields lock, some can be edited, every change tracked like Google Docs; cloud Groks must be able to sign in, first server test on your PC when it is on. Still waiting: S1 and S2, and what a lead may see of addresses. A v17 ask to Claude carries the rest.
- **Dec 1 2026, 1:58 PM EST (12:58 PM CST), widget t766s3450:** Claude's v17 was reviewed (`docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md`). You answered N-1 and N-2. These are rulings on that review, not a seat of the design, and they have no QD-number yet. v17 stays a proposal, not seated. In short: move the tunnel to its own proposal (S3); you pick the tool, free only, and no account is made without your yes. Build a thin per-builder key first (only a hash is kept, never exported); cloud sign-in stays off until it exists. This adjusts "key store later" for the cloud test only. N-4 uses Prima's wording (you did not ask for a single list). A v18 ask to Claude carries the rest.


Counts: 66 open, 1 held (do not re-ask), 40 answered or closed. (CONFLICTS D11, D12, D13, D14 and D16 are still open, as QD25, QD10, QD13, QD26 and QD24.) Updated 2026-11-11 evening (Designer): R23-R25 recorded; QD05 answered by R25; QD66 and QD67 saved. Updated 2026-11-11 7:15 PM EST (Prima): QD02 has a Tester working path (D319), still open, pending Director review. Updated 2026-11-11 7:20 PM EST (Prima): QD01 has a Tester working path on reseating (D320–D325), still open; see WORKING-PATH-LINEAGE.md. Updated 2026-11-11 7:25 PM EST (Prima): QD03 has a Tester working path (D326), still open, pending Director review. Updated 2026-11-11 7:30 PM EST (Prima): QD13 / Q30 has a Tester working path (D327), still open, pending Director review. Updated 2026-11-11 7:35 PM EST (Prima): QD09 has a Tester working path (D332), still open, pending Director review. Updated 2026-11-11 7:40 PM EST (Prima): QD10 has a Tester working path (D333), still open, pending Director review. Updated 2026-11-11 7:45 PM EST (Prima): QD01 leftover Q35 has a Tester working path (D337), still open; kernel Q42 has a Tester working path (D338 / WORKING-PATH-Q42.md), pending Director review. Updated 2026-11-11 7:30 PM EST (Prima): six-test results and R24/Q67 confirms recorded as D344–D348, still working path, not rulings. See WORKING-PATH-SIX-TESTS.md. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 7:40 PM EST (Prima): Tester evaluation of three Designer drafts recorded as D351–D353, still working path, not rulings. See WORKING-PATH-DRAFT-EVAL.md. QD10, QD13 and QD27 stay open and marked `7`. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 7:45 PM EST (Prima): Tester evaluation of the two 00-counter updates recorded as D357–D358, still working path, not rulings. See WORKING-PATH-00-COUNTER-EVAL.md. The one addition: do not make face 00 a counted face. QD66 and QD67 stay open and marked `7`. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 7:50 PM EST (Prima): Tester evaluated Designer's D359 update of 00-counter.md and agrees; recorded as D360, still working path, not a ruling. No further improvements. QD66 and QD67 stay open and marked `7`. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 8:05 PM EST (Prima): Tester working paths recorded as D362-D370, still open, still `7`, not rulings. See WORKING-PATH-CHECK-CORE.md (D362), WORKING-PATH-OPEN-QUESTIONS.md (D363-D369), and WORKING-PATH-SIX-TESTS-ANSWER.md (D370). QD16, QD08, QD11, QD26, QD28, QD23 and QD59 stay open. QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 8:08 PM EST (Prima): Tester evaluated Designer's D371 update of six-tests-answer.md and agrees; recorded as D372, still working path, not a ruling. No further improvements. QD66 and QD67 stay open and marked `7`. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 9:00 PM EST (Prima): Tester working paths recorded as D374-D376 (QD22, QD54, QD62), still open, still `7`, not rulings. See WORKING-PATH-WORKFLOW.md. QD61 (who may confirm) and QD12 (F02-F10) stay `7` and were not answered. QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 9:03 PM EST (Prima): Tester evaluated Designer's D373 fold-in of D363-D369 and agrees; recorded as D377, still working path, not a ruling. No further improvements. QD16, QD08, QD11, QD26, QD28, QD23 and QD59 stay open and marked `7`. QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 10:12 PM EST (Prima): Tester working paths recorded as D379-D383 (QD04, QD06, QD07, QD14, QD15), still open, still `7`, not rulings. See WORKING-PATH-QD04-QD15.md. Tester evaluated Designer's D378 fold-in of D374-D376 and agrees, with one small improvement; recorded as D384. See WORKING-PATH-D378-EVAL.md. QD61, QD12, QD66 and QD67 stay for Matthew. Kernel Q40 has no QD home and was not given one. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 10:17 PM EST (Prima): Tester evaluated Designer's D385 fill-in of the D384 improvement and agrees; recorded as D386, still working path, not a ruling. No further substance is missing. One further improvement: use semicolons between the may-not groups so they stay distinct. See WORKING-PATH-D385-EVAL.md. The Designer draft was not rewritten here. QD61, QD12, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 10:20 PM EST (Prima): Tester evaluated Designer's D387 fill-in of the D386 semicolon grouping and agrees; recorded as D388, still working path, not a ruling. No further improvements. See WORKING-PATH-D387-EVAL.md. The Designer draft was not rewritten again. QD61, QD12, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 11:05 PM EST (Prima): Tester working paths recorded as D389-D393 (QD17, QD18, QD19, QD20, QD21), still open, still `7`, not rulings. See WORKING-PATH-QD17-QD21.md. Offers stay offers. Findings were not implemented. The Tester file was not rewritten. QD61, QD12, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-11 11:12 PM EST (Prima): Tester evaluated Designer's D394 fold-in of D389-D393 and agrees; recorded as D395, still working path, not a ruling. No further substance is missing. No further improvements. See WORKING-PATH-D394-EVAL.md. The Designer draft was not rewritten again. QD61, QD12, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 12:14 AM EST (Prima): Tester working paths recorded as D396-D400 (QD29, QD30, QD31, QD32, QD33), still open, still `7`, not rulings. See WORKING-PATH-QD29-QD33.md. F8 and F10 were not answered. QD34, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 12:26 AM EST (Prima): Tester evaluated Designer's D401 fold-in of D396-D400 and agrees; recorded as D402, still working path, not a ruling. No further substance is missing. No further improvements. See WORKING-PATH-D401-EVAL.md. The Designer draft was not rewritten again. F8, F10, QD34, QD41, QD43, QD12, QD50, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 1:20 AM EST (Prima): Tester working paths recorded as D403-D407 (QD35, QD36, QD37, QD39, QD40), still open, still `7`, not rulings. See WORKING-PATH-QD35-QD40.md. Offers stay offers. Findings were not implemented. The Tester file was not rewritten. QD38 was not answered. F8 and F10 were not answered. QD34, QD41, QD43, QD12, QD50, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 1:29 AM EST (Prima): Tester evaluation of Designer's D408 fold-in recorded as D409, still open, still `7`, not a ruling. Adopt D408 as a faithful fold-in; no further substance is missing. No further improvements. See WORKING-PATH-D408-EVAL.md. The Designer draft was not rewritten again. QD38 was not answered. F8, F10, QD34, QD41, QD43, QD12, QD50, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 2:15 AM EST (Prima): Tester working paths recorded as D410-D414 (QD24, QD25, QD44, QD45, QD46), still open, still `7`, not rulings. See WORKING-PATH-QD24-QD46.md. Offers stay offers. Findings were not implemented. The Tester file was not rewritten. QD38 was not answered. F8 and F10 were not answered. QD34, QD41, QD43, QD12, QD50, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 2:26 AM EST (Prima): Tester evaluation of Designer's D415 fold-in recorded as D416, still open, still `7`, not a ruling. Adopt D415 as a faithful fold-in; no further substance is missing. No further improvements. See WORKING-PATH-D415-EVAL.md. The Designer draft was not rewritten again. QD38 was not answered. F8, F10, QD34, QD41, QD43, QD12, QD50, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 3:20 AM EST (Prima): Tester working paths recorded as D417-D421 (QD47, QD48, QD49, QD51, QD52), still open, still `7`, not rulings. See WORKING-PATH-QD47-QD52.md. Offers stay offers. Findings were not implemented. The Tester file was not rewritten. QD50, QD53, QD38, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 3:35 AM EST (Prima): Tester evaluation of Designer's D422 fold-in recorded as D423, still open, still `7`, not a ruling. Adopt D422 as a faithful fold-in; no further substance is missing. No further improvements. See WORKING-PATH-D422-EVAL.md. The Designer draft was not rewritten again. QD50, QD53, QD38, F8, F10, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 4:08 AM EST (Prima): Tester working paths recorded as D424-D427 (QD53, QD55, QD56, QD57), still open, still `7`, not rulings. See WORKING-PATH-QD53-QD57.md. Offers stay offers. Findings were not implemented. The Tester file was not rewritten. QD54 was not reopened. QD58, QD60, and QD63-QD65 were not answered. QD50, QD38, F8, F10, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 4:22 AM EST (Prima): Tester evaluation of Designer's D428 fold-in recorded as D429, still open, still `7`, not a ruling. Adopt D428 as a faithful fold-in; no further substance is missing. No further improvements. See WORKING-PATH-D428-EVAL.md. The Designer draft was not rewritten again. QD58, QD60, and QD63-QD65 were not answered. QD50, QD38, F8, F10, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 5:06 AM EST (Prima): Tester working paths recorded as D430-D433 (QD58, QD60, QD63, QD64), still open, still `7`, not rulings. See WORKING-PATH-QD58-QD64.md. Offers stay offers. Findings were not implemented. The Tester file was not rewritten. QD65 stays with Matthew; no path was given. QD59, QD61, QD62, QD54, QD52, QD40, QD53 and D418 were not reopened. R4 was not reopened. QD50, QD38, F8, F10, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 5:20 AM EST (Prima): Tester evaluation of Designer's D434 fold-in recorded as D435, still open, still `7`, not a ruling. Adopt D434 as a faithful fold-in; no further substance is missing. No further improvements. See WORKING-PATH-D434-EVAL.md. The Designer draft was not rewritten again. The Tester file was not rewritten. QD58, QD60, QD63 and QD64 stay 7. QD65 stays with Matthew. QD50, QD38, F8, F10, QD41, QD43, QD12, QD61, QD66 and QD67 stay for Matthew. Q41, Q43 and Q34 were not marked. Updated 2026-11-12 6:10 AM EST (Prima): Tester morning review sheet recorded as D436, still open, still `7`, not a ruling. See WORKING-PATH-REVIEW-DIGEST.md. The Tester file was not rewritten. QUESTIONS Now lines were not changed. Counts stay 66 open, 1 held, 40 answered or closed. QD65 stays with Matthew. QD12, QD34, QD38, QD42, QD61, QD66, QD67, QD41, QD43, QD50, F8 and F10 stay for Matthew. Q41, Q43 and Q34 were not marked.

---

## Open, most work blocked first

### QD01. Is face 05 a seated face now, or does it stay a task list?
- You said (R22): each page gets a seated face 05, its MVP work pack.
- The spec says face 05 is a task list, and a task list is never seated (seqAddr.md:199, decisions.md:198).
- Option A: face 05 becomes a normal face. It is seated. Its tasks are cards on it.
- Option B: face 05 stays a task list. One summary card is seated, and the tasks stay numbered (05.01 to 05.98).
- Also: may notes (06) and dictionary sections be seated? (part of kernel Q35)
- Blocks: the work pack on every page, plus 5 held faces.
- Now: `7`. R23 and R24 go further: we climb 05.01 through 05.06, then seat 05 as the best pack. If the page's work grows, we start 05.07 from that seated pack, and later reseat an update. The older seated 05 stays in the line. This is close to option B's numbered counters, with face 05 itself seated (option A). Working path (Tester, 2026-11-11 evening), not a ruling: the update is a new counter (05.07 beside 05.02); the builder should not silently replace the same address. See [WORKING-PATH-LINEAGE.md](../../../../design/WORKING-PATH-LINEAGE.md). Leftover Q35, working path (Tester), not a ruling: do not seat notes (06); do seat dictionary sections after a hostile trial, like lasting content faces, not like a 05 pack. This agrees with the design sketch in [notes-and-dictionary-seating.md](../../../../design/notes-and-dictionary-seating.md) and sharpens the reason. Full write-up: [WORKING-PATH-Q35.md](../../../../design/WORKING-PATH-Q35.md). Pending Director review. The builder has not been changed.
- Raised: [kernel Q35](../../../../../kernel/QUESTIONS.md) line 181; [R22](../spec/DIRECTOR-RULINGS.md) line 86; [R23](../spec/DIRECTOR-RULINGS.md) line 90; [R24](../spec/DIRECTOR-RULINGS.md) line 94; [OPEN O44](OPEN.md) line 250 (tasks and tickets); [notes-and-dictionary-seating.md](../../../../design/notes-and-dictionary-seating.md).
- Log: D53, D183, D225, D320, D330, D331, D337.

### QD02. Which page types are there?
- You said (R19): each page type can have its own registry fields.
- The kernel lists six types: system, general, code, workflow, band, pointer.
- None of them fits: the door page 0000, an override page, the common questions page, or the axioms.
- Option A: add new types, like door, override, questions.
- Option B: keep six types, and put the role in a registry field.
- Also: do continuation pages (99, 9999, PP99) count as pointer, or get their own type?
- Blocks: 17 held faces (every face 00), and the face 00 checker.
- Now: `7`. Working path (Tester, 2026-11-11 evening), not a ruling: add a new type only when the page lives under different laws; when pages share the same laws and only differ in details, use a registry field (`kind`). Add `door` (page 0000), `override` (0001-0009), and `axioms` (desk-level, R6). Do not add a type for the common questions page yet (`system` plus `kind: questions`). Continuation pages use `pointer` with `kind: continuation`. Full write-up: [WORKING-PATH-QD02.md](../../../../design/WORKING-PATH-QD02.md). Pending Director review. Designer draft in [page-types.md](../../../../design/page-types.md) agrees with that path and adds how the field sets attach and how existing stamps change. It also notes the sample questions page is already `general`, not `system`, and proposes keeping `general` with `kind: questions`. Not law.
- Raised: [kernel Q33](../../../../../kernel/QUESTIONS.md) line 169; [face00.md F10](../../../../spec/face00.md) line 474; face00.md gaps line 150; [OPEN O35](OPEN.md) line 241; [page-types.md](../../../../design/page-types.md).
- Log: D37, D152, D156, D319, D328, D329.

### QD03. Is the face list in face 00 written by hand, or worked out by the computer?
- You said (R10): face 00 lists the page's faces.
- An older rule says such lists are never written by hand (decisions.md:301, format.md:102).
- Option A: the computer writes the list and checks it. A mismatch is flagged.
- Option B: nobody writes it. It is always worked out from the faces that exist.
- Blocks: every face 00, the kernel builder, the .seq checker and the core.
- Now: `7`. Working path (Tester, 2026-11-11 evening), not a ruling: nobody writes a `faces:` list into face 00. The computer works the list out from the faces that exist (the files, and the book), and still checks it against seat lines, `why-NN` reasons, and book entries. A leftover written `faces:` line is a finding if it disagrees, and is not the source of truth. This is Option B for where the list lives, plus the check from Option A. Writing the list into 00 would change 00's fingerprint every time a face is added (F7), the same reason R25 moved the fingerprint list off 00. Full write-up: [WORKING-PATH-QD03.md](../../../../design/WORKING-PATH-QD03.md). Pending Director review. The builder has not been changed.
- Raised: [kernel Q27](../../../../../kernel/QUESTIONS.md) line 136; [face00.md F2](../../../../spec/face00.md) line 466; [CONFLICTS D5](../../../../../kernel/CONFLICTS.md) line 152; [seqpage S8](../../../../spec/seqpage-QUESTIONS.md) line 34.
- Log: D83, D158, D159, D160, D326.

### QD04. Is face 00 itself in its own face list?
- The face list leaves out face 00 itself.
- Face 00 can be a draft while another face is seated (R14).
- Option A: the stamp `state:` is the page's state. Face 00's own state comes from its file.
- Option B: face 00 is listed like any other face.
- Blocks: every face 00.
- Now: `7`. Option A is used. Working path (Tester, D379), not a ruling: Option A, sharpened. Face 00 is the list, so it is not in it. The stamp `state:` is the page's state, worked out from the content faces and checked (R12, D364). Face 00's own standing is a separate registry value, never in `state:` (D322). Option B would put face 00 back among the seatable faces, which R25 moved away from. Kernel Q40 has no QD home and stays open. See [WORKING-PATH-QD04-QD15.md](../../../../design/WORKING-PATH-QD04-QD15.md). Still for Matthew.
- Raised: [kernel Q38](../../../../../kernel/QUESTIONS.md) line 196.
- Log: D158.

### QD66. Are 00.counter faces seated the normal way?
- You said (R25): face 00 is not seated the same way. A 00.counter lists 00's fingerprint before each change.
- If we seat a 00.counter the normal way, that seat is written onto face 00 (R25: seat records may still go there). That is another change to 00, so we would need another 00.counter snapshot, and if we seat that one too, the same thing happens again.
- Option A: no. A 00.counter is write-once evidence. It is not seated the same way as other faces. (The design draft recommends this.)
- Option B: yes. A 00.counter is seated after a trial, like any other face. Then we need a rule that stops the cascade.
- Blocks: building the 00.counter, and any future seat of face 00.
- Now: `7`. Draft proposal in [00-counter.md](../../../../design/00-counter.md). Working path fill-in (Tester, D357), not a ruling: do not write a 00.counter until the A4.4 hole is agreed with the core; when that agreement is implemented, do not make face 00 a counted face. Designer recorded this in [00-counter.md](../../../../design/00-counter.md) as D359. Tester agrees (D360); no further improvements. See [WORKING-PATH-00-COUNTER-EVAL.md](../../../../design/WORKING-PATH-00-COUNTER-EVAL.md). QD66 itself (whether those faces are seated) stays for Matthew.
- Raised: [R25](../spec/DIRECTOR-RULINGS.md) line 99 (held 7); [kernel Q51](../../../../../kernel/QUESTIONS.md) line 266.
- Log: D318, D357, D359, D360.

### QD67. How does the 00.counter list climb when a new fingerprint is added?
- You said (R25): the list lives on its own face, not inside 00.
- Option A: each snapshot is a new counter, 00.01 then 00.02 and so on. Once written, that face is not edited. The list is the series of faces. This matches how 05 climbs (R24) and axiom 6 (the past is not rewritten). (The design draft recommends this.)
- Option B: one 00.counter face holds the whole list, and a new line is added to it each time. That would change that face's fingerprint each time.
- Also: after counter 98, what happens is the same open question as QD16.
- Blocks: building the 00.counter.
- Now: `7`. Draft proposal in [00-counter.md](../../../../design/00-counter.md) (option A). Working path fill-ins (Tester, D357-D358), not a ruling: adopt the Designer sections 10 and 11 (D349, D350); do not make face 00 a counted face (D357); the fingerprint is a blob at the parent commit, never a commit id, and the before-check is only half of R25 (D358). Designer recorded this in [00-counter.md](../../../../design/00-counter.md) as D359. Tester agrees (D360); no further improvements. The climb options themselves are unchanged and stay for Matthew. See [WORKING-PATH-00-COUNTER-EVAL.md](../../../../design/WORKING-PATH-00-COUNTER-EVAL.md).
- Raised: [R25](../spec/DIRECTOR-RULINGS.md) line 99 (held 7).
- Log: D317, D357, D358, D359, D360.

### QD06. Is the sign-in design right?
- Today every write needs a personal token (a secret key).
- The token says who you are. Only your token can approve as Director.
- The name "compute" can't be used from outside.
- Tokens sit in one file on the computer (books/.identities), never in git.
- Also open: the user levels 02, 03 and 05-09 (who may do what).
- Blocks: every write path, the app's sign-in, and the kernel write rule (QD07).
- Now: `7`. Built and tested this way. Working path (Tester, D380), not a ruling: keep the token sign-in as built for this build stage; it knows who you are, not what you may do. Offer for Matthew, do not build it now: split the secret from the grant, and keep who holds a level as a granted record in the live record. What levels 02, 03 and 05-09 grant is still for Matthew (C5.2). D286 is out of date: GET `/whoami` exists. See [WORKING-PATH-QD04-QD15.md](../../../../design/WORKING-PATH-QD04-QD15.md). Still for Matthew.
- Raised: [compute trial finding 1](../../../../trial/compute-trial.md) line 22; [CONTRACT addendum](../../../../CONTRACT.md) line 38; [BUILD-LOG](../../../../BUILD-LOG.md) line 140; [OPEN O15](OPEN.md) line 113.
- Log: D97, D255, D256, D286.

### QD07. Who may change the kernel book?
- Option A: only an admin at level 00.
- Option B: anyone, through a proposal you or R2 approve (today).
- Blocks: the kernel's safety; links to QD06.
- Now: `7`. Option B. Only "kernel-only" cards are locked. Working path (Tester, D381), not a ruling: new option C. Only level 00 may change what is live in the kernel (C5.2 already says so). Anyone may propose a draft. Retiring needs the same approval as seating. The kernel book should have one way in (the builder). Reject plain B. Plain A cannot be enforced until QD06 carries levels. See [WORKING-PATH-QD04-QD15.md](../../../../design/WORKING-PATH-QD04-QD15.md). Still for Matthew.
- Raised: [kernel Q17](../../../../../kernel/QUESTIONS.md) line 96; [core trial finding 8](../../../../trial/core-trial.md) line 58.
- Log: D171, D266.

### QD08. Where does a page keep its state?
- You said (R12): in the stamp in face 00.
- An older rule also puts it in the page's name ending (like 1001.draft).
- Option A: the stamp only. Drop the name ending.
- Option B: both, and they must agree.
- Option C: the name ending decides; the stamp copies it.
- Also: when the written state and the real state differ, which wins?
- Blocks: kernel page 0053, every face 00, the core and the .seq file.
- Now: `7`. Both are written. A mismatch is flagged, never refused. Working path (Tester, D364), not a ruling: the stamp is the only source of truth (R12, Option A); a file-name ending, if kept, is derived; a leftover disagreement is a finding, same shape as QD03. See [WORKING-PATH-OPEN-QUESTIONS.md](../../../../design/WORKING-PATH-OPEN-QUESTIONS.md). Still for Matthew.
- Raised: [kernel Q31](../../../../../kernel/QUESTIONS.md) line 157; [OPEN O5](OPEN.md) line 48; [BUILD-LOG](../../../../BUILD-LOG.md) line 121.
- Log: D44, D154, D364.

### QD09. What is the exact address of the axioms?
- You said (R6): the axioms sit on the desk as 00.axioms.
- The working address is 00.00.axioms.
- The address rules can't read that form yet.
- Option A: a new form, two numbers plus a title.
- Option B: a short name for a fixed page in the kernel book.
- Blocks: 7 held axiom faces.
- Now: `7`. Working path (Tester, 2026-11-11 evening), not a ruling: the exact address is `00.axioms` (desk 00, titled axioms), Option A. Keep `00.00.axioms` as a findable prior name during the move; do not silently rewrite the old address (axiom 6 and 8). Full write-up: [WORKING-PATH-QD09.md](../../../../design/WORKING-PATH-QD09.md). Pending Director review. Nothing has been renamed.
- Raised: [kernel Q28](../../../../../kernel/QUESTIONS.md) line 140; [CONFLICTS D3](../../../../../kernel/CONFLICTS.md) line 150.
- Log: D124, D144, D332.

### QD10. Is the dictionary's 03.00 a door?
- You said "door" (R16).
- You also said faces have no doors (R9).
- Option A: the dictionary is the one exception.
- Option B: no 03.00. The dictionary menu becomes a card on face 03.
- Blocks: 5 held faces (kernel 0055 and the dictionary).
- Now: `7`. Working path (Tester, 2026-11-11 evening), not a ruling: there is no `03.00` file. The dictionary still has a way in — a menu of its sections — but that menu is worked out from the sections that exist, not written as a face-00 counter. A card on face 03 may explain this to a person, but the list itself is derived (same shape as QD03). This is option B, plus derive-the-list. Full write-up: [WORKING-PATH-QD10.md](../../../../design/WORKING-PATH-QD10.md). Pending Director review. Nothing was renamed. The C8.6 and brands.md tables have not been rewritten. Designer draft in [dictionary-menu.md](../../../../design/dictionary-menu.md) proposes how that appears: the menu is a derived view (only sections that exist, with letter range and state); an optional explanation card must not be the source of truth for the list. Working path fill-in (Tester, D351), not a ruling: that explanation does not live at `PPPP.03`; it belongs on face 01 or face 04, because the core already uses plain `0012.03` as the derived menu and refuses a bare put there (A4.4, the other direction). See [WORKING-PATH-DRAFT-EVAL.md](../../../../design/WORKING-PATH-DRAFT-EVAL.md). Not law.
- Raised: [kernel Q29](../../../../../kernel/QUESTIONS.md) line 144; [face00.md F4](../../../../spec/face00.md) line 468; [CONFLICTS K03](../../../../../kernel/CONFLICTS.md) line 28, D12 line 159; [dictionary-menu.md](../../../../design/dictionary-menu.md).
- Log: D64, D181, D182, D333, D339, D340, D351.

### QD11. Which faces are task lists, on which page types?
- Option A: each page type says which of its faces are task lists.
- Option B: keep a fixed list: 05, 06 and the dictionary 0012.03.
- Blocks: 2 held faces, and the core rule.
- Now: `7`. Option B. Working path (Tester, D365), not a ruling: counted-ness is law (05, 06, and dictionary 0012.03), not a switch a page type can flip; a new counted face is a Director question, because it changes what plain FF means (D351). See [WORKING-PATH-OPEN-QUESTIONS.md](../../../../design/WORKING-PATH-OPEN-QUESTIONS.md). Still for Matthew.
- Raised: [kernel Q22](../../../../../kernel/QUESTIONS.md) line 116; [OPEN O29](OPEN.md) line 199.
- Log: D52, D172, D365.

### QD12. Is workflow loop .003 the law for this build? Where are F02-F10?
- .003 cites decisions F02 to F10. They are not in the repo.
- Also waiting from you: the `axioms/` folder and `.003-notes`.
- Blocks: kernel page 0057 and the work loop.
- Now: `7`. .003 is copied as a draft.
- Raised: [OPEN O7](OPEN.md) line 62; [CONFLICTS K15](../../../../../kernel/CONFLICTS.md) line 98.
- Log: D98, D112, D113.

### QD13. What are the four sections below page 0100?
- You said (R17): four sections. 0000-0019 static, 0020-0099 working.
- The spec lists five rows.
- Option A: 0000-0009, 0010-0019, 0020-0049, 0050-0099.
- Option B: another split.
- Blocks: kernel 0051.
- Now: `7`. Working path (Tester, 2026-11-11 evening), not a ruling: four sections, each with its own laws. `0000` the door; `0001-0009` overrides; `0010-0019` required static pages; `0020-0099` working pages, with two kinds inside (`0020-0049` behavior, `0050-0099` structure). "0000-0019 are static" is a property of the first three sections together, not a single section. This is Q30 option C, not option A (option A bundles the door with overrides, which have opposite laws). Full write-up: [WORKING-PATH-Q30.md](../../../../design/WORKING-PATH-Q30.md). Pending Director review. The Book Layout card and seqAddr table have not been rewritten. Designer draft in [book-layout.md](../../../../design/book-layout.md) proposes how that cut would appear on the 0051 Book Layout card: four section rows below 0100, with behavior and structure named inside the working-pages row, not as two extra sections. A matching seqAddr change is noted only; those files were not edited. Working path fill-in (Tester, D353), not a ruling: after a ruling, merge that text into the draft cards `0051.01` and `0051.04`, not into the seated `0051.05.02`. QD27 stays `7`: 0013 is a sample, not a ruling that every book must have 0013. See [WORKING-PATH-DRAFT-EVAL.md](../../../../design/WORKING-PATH-DRAFT-EVAL.md). Not law.
- Raised: [kernel Q30](../../../../../kernel/QUESTIONS.md) line 151; [CONFLICTS D13](../../../../../kernel/CONFLICTS.md) line 160; [book-layout.md](../../../../design/book-layout.md).
- Log: D60, D132, D327, D343, D353.

### QD14. In R14, which "door" did you mean?
- R14: a face may be seated while its page's door is a draft.
- Option A: the page's own face 00.
- Option B: the book's door page 0000.
- Option C: both.
- Now: `7`. Both are allowed. Working path (Tester, D382), not a ruling: Option A as the meaning of R14 (the page's own face 00), with today's behaviour unchanged (both remain allowed). Reject B as a misread. The wording fix on 0052.01 must go through a new draft and a new seat (D344, D369): 0052.01 is already seated. See [WORKING-PATH-QD04-QD15.md](../../../../design/WORKING-PATH-QD04-QD15.md). Still for Matthew.
- Raised: [kernel Q32](../../../../../kernel/QUESTIONS.md) line 163.
- Log: D187.

### QD15. May a task start straight at "pack"?
- One spec line says only the computer moves a task to pack.
- An example in another file starts a task at pack.
- Now: `7`. Allowed. Working path (Tester, D383), not a ruling: no. A task starts at draft, and only the computer moves it to pack, after the pack lint (.002 and .003, S09). Today anyone can create a counter straight at pack and skip that lint. The `format.md` example that starts at pack is a finding. Build a minimal lint before switching the gate. Does not need F02-F10. See [WORKING-PATH-QD04-QD15.md](../../../../design/WORKING-PATH-QD04-QD15.md). Still for Matthew.
- Raised: [kernel Q21](../../../../../kernel/QUESTIONS.md) line 112; [OPEN O19](OPEN.md) line 138.
- Log: D211.

### QD16. What happens after task 98?
- Faces have no slot 99 now (R9).
- Option A: the face is full; new work goes on a next page.
- Option B: closed tasks are archived.
- Now: `7`. Task 99 is refused. Working path (Tester, D363), not a ruling: after 98, do not reuse a number and do not invent slot 99; counter 98 writes a connection (`pointer`) to a continuation page that starts a new 01-98 series. See [WORKING-PATH-OPEN-QUESTIONS.md](../../../../design/WORKING-PATH-OPEN-QUESTIONS.md). Still for Matthew.
- Raised: [kernel Q25](../../../../../kernel/QUESTIONS.md) line 128.
- Log: D58, D174, D363.

### QD17. Does a book see the kernel's tasks and notes?
- Option A: yes, like any face (today).
- Option B: no. Tasks belong to their own book.
- Now: `7`. Option A. Working path (Tester, D389), not a ruling: Option B, sharpened. A book's tasks and notes are its own. The kernel's are found at the kernel address (A2.9). Today's Option A has a mixed board and counter view. Offer: a separate labelled "inherited, kernel-owned" list. See [WORKING-PATH-QD17-QD21.md](../../../../design/WORKING-PATH-QD17-QD21.md). Still for Matthew.
- Raised: [kernel Q15](../../../../../kernel/QUESTIONS.md) line 88; [core trial finding 6](../../../../trial/core-trial.md) line 48.
- Log: D224, D389.

### QD18. When a book retires its own copy of a page, does lookup go on to the parent?
- Option A: yes, the parent's copy is found (today).
- Option B: no. Retired means "not here", so it comes back missing.
- Now: `7`. Option A. Working path (Tester, D390), not a ruling: Option A, sharpened. Retiring an override means "I no longer have my own copy"; lookup walks on to the parent. The door is different: it must never fall through to the shelf's door (R1). Today it does, and a retired book still takes writes — findings to fix. See [WORKING-PATH-QD17-QD21.md](../../../../design/WORKING-PATH-QD17-QD21.md). Still for Matthew.
- Raised: [kernel Q16](../../../../../kernel/QUESTIONS.md) line 92; [OPEN O21](OPEN.md) line 151.
- Log: D94, D141, D390.

### QD19. Can a draft be the return link for a pointer?
- Option A: yes, drafts count (R5).
- Option B: no, the return link must be seated.
- Now: `7`. Option A. Working path (Tester, D391), not a ruling: new option C. A draft may hold a return link while the pointer is also a draft. A seated pointer needs a seated return link (they go live together). When a seated link already exists, check the seated body (R5: seated wins). For a door, a written line on face 00 counts (D368, D322). Did not answer QD66 or QD67. See [WORKING-PATH-QD17-QD21.md](../../../../design/WORKING-PATH-QD17-QD21.md). Still for Matthew.
- Raised: [kernel Q19](../../../../../kernel/QUESTIONS.md) line 104.
- Log: D143, D391.

### QD20. Does the "every 01/02 card needs a 04 card" rule apply to task lists?
- Now: `7`. Skipped for task lists. Working path (Tester, D392), not a ruling: no. The 04 rule does not apply to task lists (faces 05 and 06; C3.2 is only about 01 and 02). Kernel Q20 (counted 01/02) is moot under D365. The skip is dead code; leave deleting it to the builder. Offer: follow the card type. See [WORKING-PATH-QD17-QD21.md](../../../../design/WORKING-PATH-QD17-QD21.md). Still for Matthew.
- Raised: [kernel Q20](../../../../../kernel/QUESTIONS.md) line 108; [OPEN O28](OPEN.md) line 193.
- Log: D169, D392.

### QD21. Does the computer's own write need a seat approval?
- It writes doors and worked-out pages.
- Now: `7`. Exempt, except when it promotes a draft. Working path (Tester, D393), not a ruling: new option C. Remove the exemption. Every seat carries approved-by, including the computer's (axiom 1; D381). Promote stays gated. Compute-only steps are not seats and stay exempt. Derived listings are never entries. Offer: a door may be written as part of an already-approved proposal. QD61 stays `7`. See [WORKING-PATH-QD17-QD21.md](../../../../design/WORKING-PATH-QD17-QD21.md). Still for Matthew.
- Raised: [kernel Q23](../../../../../kernel/QUESTIONS.md) line 120.
- Log: D201, D393.

### QD22. What record lets the computer take back someone's abandoned task?
- Option A: a written "abandoned" decision with an approval.
- Option B: a time-out rule.
- Now: `7`. Refused until you decide. Working path (Tester, D374), not a ruling: Option A, a written "abandoned" decision with an approval. Reject a time-out that takes the task back on its own (S11: silence alone leaves the claim unresolved). "Who may confirm" stays `7` on QD61. See [WORKING-PATH-WORKFLOW.md](../../../../design/WORKING-PATH-WORKFLOW.md). Still for Matthew.
- Raised: [kernel Q18](../../../../../kernel/QUESTIONS.md) line 100.
- Log: D109, D219, D374.

### QD23. Where does a door page keep its return link?
- A door page holds only face 00 (R10), so it has no face 08.
- Option A: a line in face 00.
- Option B: pointers never aim at a door page.
- Now: `7`. Option A. Working path (Tester, D368), not a ruling: the return link is a line on the door's face 00; do not add face 08 to a door (R10). See [WORKING-PATH-OPEN-QUESTIONS.md](../../../../design/WORKING-PATH-OPEN-QUESTIONS.md). Still for Matthew.
- Raised: [kernel Q26](../../../../../kernel/QUESTIONS.md) line 132.
- Log: D142, D368.

### QD24. Same CC, different title: do you want to be told?
- R18 matches pages by CC and title.
- An older rule raised a title mismatch to you, in case it is a typo.
- Option A: not a set, nothing raised.
- Option B: not a set, but you are told.
- Now: `7`. Nothing is raised. Working path (Tester, D410), not a ruling: Option A, sharpened. A page with the same CC and a different title is not a set, and nothing is raised just because the numbers match. If two such pages are joined by a written link and their titles differ, that is raised. Offers stay offers. See [WORKING-PATH-QD24-QD46.md](../../../../design/WORKING-PATH-QD24-QD46.md). Still for Matthew.
- Raised: [kernel Q37](../../../../../kernel/QUESTIONS.md) line 191; [CONFLICTS D16](../../../../../kernel/CONFLICTS.md) line 163.
- Log: D63, D135, D410.

### QD25. May titles have capital letters?
- Your R18 example is IDE-design.
- The title rule allows only lowercase letters, digits and hyphens.
- Now: `7`. Capitals are refused. Working path (Tester, D411), not a ruling: Option A. Titles stay lowercase (A2.3). "IDE-design" is quoted as said and used as `ide-design`. This covers page titles only, not work-card title fields. Offers stay offers. See [WORKING-PATH-QD24-QD46.md](../../../../design/WORKING-PATH-QD24-QD46.md). Still for Matthew.
- Raised: [CONFLICTS D11](../../../../../kernel/CONFLICTS.md) line 158; [BUILD-LOG](../../../../BUILD-LOG.md) line 124.
- Log: D134, D411.

### QD26. Add a "question" card type to the kernel?
- The common questions cards use type "question".
- The kernel's card type table has no such type.
- Now: `7`. Accepted anyway. Working path (Tester, D366), not a ruling: yes, add `question` as a named card type with the fields already in use. QD27 stays `7`. See [WORKING-PATH-OPEN-QUESTIONS.md](../../../../design/WORKING-PATH-OPEN-QUESTIONS.md). Still for Matthew.
- Raised: [CONFLICTS D14](../../../../../kernel/CONFLICTS.md) line 161.
- Log: D36, D180, D366.

### QD27. Is page 0013 the right home for the common questions list?
- It sits next to the dictionary on 0012.
- Now: `7`. 0013 is used. Working path caution (Tester, D353), not a ruling: on the Q30 path, 0013 is a sample, not a ruling that every book must have 0013. See [WORKING-PATH-DRAFT-EVAL.md](../../../../design/WORKING-PATH-DRAFT-EVAL.md).
- Raised: [BUILD-LOG](../../../../BUILD-LOG.md) lines 128, 139; [kernel trial 2](../../../../trial/kernel-trial-2.md) line 255.
- Log: D147, D290, D353.

### QD28. Which face 00 problems should stop a write, not just be flagged?
- Now: `7`. All are flagged only. Working path (Tester, D367), not a ruling: halt when the book would be unreadable to the core, when two live claims disagree, when a fingerprint mismatches, or when a seat names a blob that is not a real past seat; flag leftover derived fields. See [WORKING-PATH-OPEN-QUESTIONS.md](../../../../design/WORKING-PATH-OPEN-QUESTIONS.md) and [WORKING-PATH-CHECK-CORE.md](../../../../design/WORKING-PATH-CHECK-CORE.md). Still for Matthew.
- Raised: [face00.md F3](../../../../spec/face00.md) line 467.
- Log: D161, D367.

### QD29. What is the exact layout of face 00?
- Now: `7`. A stamp at the top, then a Registry card. Working path (Tester, D396), not a ruling: Option A, made exact. Face 00 is a stamp, then exactly one Registry card. Derived values are shown as `:=`, not stored. One field grammar, and it must accept face-spot keys that include a counter. Today's core and seqpage disagree with the builder and the app on dotted keys — a finding. Offer: move `why-NN` off 00 onto the entry's `reason`. See [WORKING-PATH-QD29-QD33.md](../../../../design/WORKING-PATH-QD29-QD33.md). Still for Matthew.
- Raised: [face00.md F9](../../../../spec/face00.md) line 473.
- Log: D160, D289, D396.

### QD30. What should the lineage line show?
- Option A: the chain up (page, book, shelf, desk, kernel).
- Option B: the trail of who allowed it.
- Option C: both. Should face 08 links be in it?
- Now: `7`. The chain up only. Working path (Tester, D397), not a ruling: new option D. The face 00 line is the chain up only, and it is derived, never stored. Face 08 links stay on face 08. The trail of who allowed it is walked from records that already exist, not copied into face 00 (R25). Offer: a derived trail view. See [WORKING-PATH-QD29-QD33.md](../../../../design/WORKING-PATH-QD29-QD33.md). Still for Matthew.
- Raised: [face00.md F5](../../../../spec/face00.md) line 469; [seqpage S3](../../../../spec/seqpage-QUESTIONS.md) line 14.
- Log: D155, D241, D397.

### QD31. What does a workflow page's approval record look like?
- Now: `7`. Not built. Working path (Tester, D398), not a ruling: new option B. A write-once approval note on the N4 page's face 06, under the approver's identity, closed bare (D337). The pack's `authorized:` cites that address plus the approved N4 blob. Face 00 shows only a derived `approval :=`. Who may approve stays QD61; what written permission is stays QD43. Offers: a new `approve` operation, or a dedicated page. Kernel Q45 was not given a QD home. See [WORKING-PATH-QD29-QD33.md](../../../../design/WORKING-PATH-QD29-QD33.md). Still for Matthew.
- Raised: [face00.md F6](../../../../spec/face00.md) line 470.
- Log: D156, D398.

### QD32. What owner kinds can a system page have?
- Proposed: kernel-only, desk-local, book-local.
- Now: `7`. Working path (Tester, D399), not a ruling: new option B. Owner class lives on law cards (C1.4, C8.9), not on the system page's face 00. E9's three names stay, meaning the lowest level that may hold its own version. Offer: add `shelf-local`. A finding: no kernel card carries `owner:` today. See [WORKING-PATH-QD29-QD33.md](../../../../design/WORKING-PATH-QD29-QD33.md). Still for Matthew.
- Raised: [face00.md F7](../../../../spec/face00.md) line 471.
- Log: D156, D399.

### QD33. What does the "code" page type mean?
- Now: `7`. "A page whose faces describe code." Working path (Tester, D400), not a ruling: new option B. `code` means the section 3.1 laws Matthew already decided. N3 build pages stay `workflow` and follow 3.1 by band role; `code` is for code pages outside the workflow map. Offer: pin file links by blob as well as commit. A finding: no kernel page uses `type: code`. See [WORKING-PATH-QD29-QD33.md](../../../../design/WORKING-PATH-QD29-QD33.md). Still for Matthew.
- Raised: [face00.md F11](../../../../spec/face00.md) line 475.
- Log: D156, D400.

### QD34. Is the .seq file layout OK, including lines that change?
- Lines with `:=` (worked-out lines) can change. All other lines only grow.
- Now: `7`. Built this way. See [SEQ-GUIDE.md](../../../../spec/SEQ-GUIDE.md).
- Raised: [seqpage S1](../../../../spec/seqpage-QUESTIONS.md) line 5; [OPEN O22](OPEN.md) line 157.
- Log: D03, D238.

### QD35. Should a .seq file list where borrowed faces come from?
- Borrowed faces (from shelf, desk or kernel) are not in the file.
- Now: `7`. Not listed. Working path (Tester, D403), not a ruling: Option C, sharpened. Yes, as a derived `inherits :=` line only, never stored or imported. It lists content faces only (not 05, 06, or 00, per D389). A stale line is a finding, not a refusal. Offers stay offers. See [WORKING-PATH-QD35-QD40.md](../../../../design/WORKING-PATH-QD35-QD40.md). Still for Matthew.
- Raised: [seqpage S2](../../../../spec/seqpage-QUESTIONS.md) line 10.
- Log: D241, D403.

### QD36. Should spaces at the end of a line be made visible in a .seq file?
- Now: `7`. Kept as they are, not shown. Working path (Tester, D404), not a ruling: new option C. Keep the bytes exactly (D245, R3, D323), and report body lines that end in spaces as findings, with no format change. Offers stay offers. Offer E (extend R4) is Matthew's alone. See [WORKING-PATH-QD35-QD40.md](../../../../design/WORKING-PATH-QD35-QD40.md). Still for Matthew.
- Raised: [seqpage S4](../../../../spec/seqpage-QUESTIONS.md) line 18.
- Log: D245, D404.

### QD37. Can you write a .seq file by hand to ask for a new page?
- Now: `7`. Yes, it becomes a proposal. Working path (Tester, D405), not a ruling: Option A, sharpened. Yes, a hand-written file is a proposal like any other, for a page the lookup does not already find. A page the lookup already finds stays under D310, R7, and R21; that shadow case is not decided here. Offers stay offers. See [WORKING-PATH-QD35-QD40.md](../../../../design/WORKING-PATH-QD35-QD40.md). Still for Matthew.
- Raised: [seqpage S5](../../../../spec/seqpage-QUESTIONS.md) line 22.
- Log: D246, D405.

### QD38. Is the right place for "why it is a draft" a reason field on the write?
- Now: `7`. Yes, with a why-NN line in face 00 too.
- Raised: [seqpage S7](../../../../spec/seqpage-QUESTIONS.md) line 30.
- Log: D157, D206, D207.

### QD39. Can a card's name go in an address, like ...1014.01.ham?
- Now: `7`. Working path (Tester, D406), not a ruling: Option A, sharpened. Yes, as a read address, never a write target and never a title. C8 is already settled on this, except C8.7 and C8.10. Offers stay offers. See [WORKING-PATH-QD35-QD40.md](../../../../design/WORKING-PATH-QD35-QD40.md). Still for Matthew.
- Raised: [OPEN O12](OPEN.md) line 94.
- Log: D66, D406.

### QD40. Which band number is "build"?
- One file says 05, the proposed band map says 03.
- Now: `7`. Working path (Tester, D407), not a ruling: band 3 (0300-0399, N3) is build; band 5 (0500-0599, N5) is jobs. The A2.6 "0523.timer (build)" wording is stale example text, relabelled through its own drafting path, not by a silent edit. The F.2 map stays proposed until Matthew seats it. Offers stay offers. See [WORKING-PATH-QD35-QD40.md](../../../../design/WORKING-PATH-QD35-QD40.md). Still for Matthew.
- Raised: [OPEN O13](OPEN.md) line 100; [CONFLICTS K08](../../../../../kernel/CONFLICTS.md) line 60.
- Log: D114, D407.

### QD41. Is a desk's door written DD.00, or as a page DD.00.00.0000? Same for a shelf.
- Raised: [OPEN O14](OPEN.md) line 107.
- Log: D50.

### QD42. Should the drafting steps (copy, note, merge, promote) become law?
- Also: all-or-nothing proposals.
- Now: `7`. Built and on by default.
- Raised: [OPEN O20](OPEN.md) line 145.
- Log: D77, D88, D196.

### QD43. What is "written permission"?
- Raised: [OPEN O25](OPEN.md) line 175; [CONFLICTS K14](../../../../../kernel/CONFLICTS.md) line 93.
- Log: D116.

### QD44. Does a return live on its own task number?
- Now: `7`. Working path (Tester, D412), not a ruling: Option A, said plainly. A return lives on the same counter as its pack, in one log entry with the tail move, not on a new number. A new counter is used only for rework after a failed review or replacement after an abandonment, with a written link to the earlier one. Offers stay offers. See [WORKING-PATH-QD24-QD46.md](../../../../design/WORKING-PATH-QD24-QD46.md). Still for Matthew.
- Raised: [OPEN O26](OPEN.md) line 181; [CONFLICTS K12](../../../../../kernel/CONFLICTS.md) line 84.
- Log: D115, D412.

### QD45. What are the axioms' faces called?
- Now: `7`. Working path (Tester, D413), not a ruling: combine A and B. The axioms' faces use the inherited face names: 00 registry, 01 law, 02 schema, 03 operate (worked out, never written), 04 user, 05 tasks, 06 notes. Axioms.md:3's phrases describe what those faces hold; they are not names. The missing axioms/ folder stays 7.8 for Matthew. Offers stay offers. See [WORKING-PATH-QD24-QD46.md](../../../../design/WORKING-PATH-QD24-QD46.md). Still for Matthew.
- Raised: [OPEN O27](OPEN.md) line 187; [CONFLICTS K09](../../../../../kernel/CONFLICTS.md) line 65.
- Log: D124, D413.

### QD46. How far is a snapshot trusted, and when is one taken?
- Now: `7`. Every snapshot is checked against the log. Working path (Tester, D414), not a ruling: Option A, made exact, and only for snapshots inside a book's log (not R25's fingerprints, and not git trees; this does not answer QD66 or QD67). A snapshot is never trusted over the log and is checked on every open. A snapshot whose earlier entries are not in the file is 7.8 and is not used as the start. Only the compute takes one; none is needed now; no entries are archived until an archive can still be opened. Offers stay offers. See [WORKING-PATH-QD24-QD46.md](../../../../design/WORKING-PATH-QD24-QD46.md). Still for Matthew.
- Raised: [OPEN O30](OPEN.md) line 205.
- Log: D84, D230, D414.

### QD47. Is the computer's fixed start-up (bootstrap) law? Does the kernel also steer task routing?
- Now: `7`. Working path (Tester, D417), not a ruling: split. (a) Making the start-up law needs Matthew; until then, keep kernel-design proposed and follow the built start-up as provisional 7. (b) The kernel holds the agreements and the compute chooses and runs the work. Offers stay offers. See [WORKING-PATH-QD47-QD52.md](../../../../design/WORKING-PATH-QD47-QD52.md). Still for Matthew.
- Raised: [OPEN O31](OPEN.md) line 211.
- Log: D91, D129, D250, D417.

### QD48. Do the reserved numbers 01-09 apply to tasks and dictionary sections?
- Now: `7`. Working path (Tester, D418), not a ruling: take A and B together. Reserved 01-09 applies to axes, not counters, so tasks, notes, and dictionary sections all count from 01. Separately, the dictionary's own layout sets 03.01-03.09 aside for words that start with digits or symbols. Offers stay offers. See [WORKING-PATH-QD47-QD52.md](../../../../design/WORKING-PATH-QD47-QD52.md). Still for Matthew.
- Raised: [OPEN O32](OPEN.md) line 217; [CONFLICTS K05](../../../../../kernel/CONFLICTS.md) line 38.
- Log: D15, D418.

### QD49. Page 0117 (pack-lint) sits in a band the workflow doesn't use. Keep it there?
- Now: `7`. Working path (Tester, D419), not a ruling: neither keep nor move. There is no page 0117 in Workshop. "0117.pack-lint" names the predecessor in the old system. Keep the sentence as history, mark the link 7.8, and create no 0117 page. Offers stay offers. See [WORKING-PATH-QD47-QD52.md](../../../../design/WORKING-PATH-QD47-QD52.md). Still for Matthew.
- Raised: [OPEN O33](OPEN.md) line 223; [CONFLICTS K13](../../../../../kernel/CONFLICTS.md) line 89.
- Log: D419.

### QD50. How are face 08 links stored and traced?
- Raised: [OPEN O36](OPEN.md) line 242.
- Log: D40, D261.

### QD51. What fields does a note carry?
- Now: `7`. Working path (Tester, D420), not a ruling: a face 06 note carries `by`, `date`, `refs`, `why`, and `unresolved`, and drops `state`. Offers stay offers. See [WORKING-PATH-QD47-QD52.md](../../../../design/WORKING-PATH-QD47-QD52.md). Still for Matthew.
- Raised: [OPEN O37](OPEN.md) line 243.
- Log: D39, D128, D420.

### QD52. Does a failure count only against a word meaning (brand) that was guessed?
- Now: `7`. Working path (Tester, D421), not a ruling: yes, as the spec proposes, made exact, using "assumed". Record every outcome. Count a failure only against a brand assumed at C8.8 step 2 or 3, stated back. This does not answer QD53. Offers stay offers. See [WORKING-PATH-QD47-QD52.md](../../../../design/WORKING-PATH-QD47-QD52.md). Still for Matthew.
- Raised: [OPEN O38](OPEN.md) line 244.
- Log: D73, D421.

### QD53. Where does a new word meaning (brand card) go?
- Now: `7`. Working path (Tester, D424), not a ruling: a new meaning goes on face 01 of the page that explains it. If that page is not known, the computer asks the person which page and never picks one itself. The person may name an existing page or a new one. The card stays in the book, not the kernel. It starts as a draft; the person confirming the meaning is its review. Whether that also seats it is left open. A default terms page is not the path. Offers stay offers. See [WORKING-PATH-QD53-QD57.md](../../../../design/WORKING-PATH-QD53-QD57.md). Still for Matthew.
- Raised: [OPEN O39](OPEN.md) line 245.
- Log: D74, D424.

### QD54. What happens when review rejects a draft?
- Now: `7`. Working path (Tester, D375), not a ruling: a rejection is, by default, the reviewer's notes on the draft (already blocks promote until struck), then a fresh review from a different view; or a logged withdraw if the draft should not be seated. Today's promote-only end is not the answer. See [WORKING-PATH-WORKFLOW.md](../../../../design/WORKING-PATH-WORKFLOW.md). Still for Matthew.
- Raised: [OPEN O40](OPEN.md) line 246.
- Log: D79, D375.

### QD55. May a page type turn drafting off, for scratch pages?
- Now: `7`. Working path (Tester, D425), not a ruling: yes, but only for a new scratch page type, and nothing on it is ever seated. Every write is still a new line in the book. Scratch pages are not found through inheritance and cannot be cited as a reason or an authority. To make scratch work real, it is copied into a normal page through drafting. Existing types keep drafting on. Offers stay offers. See [WORKING-PATH-QD53-QD57.md](../../../../design/WORKING-PATH-QD53-QD57.md). Still for Matthew.
- Raised: [OPEN O41](OPEN.md) line 247.
- Log: D425.

### QD56. Should clients talk to the computer by web calls (HTTP), MCP, or both?
- Now: `7`. Working path (Tester, D426), not a ruling: the Now line is right for today. HTTP is the one way in. If MCP is wanted, it is a thin adapter outside the computer that makes the same HTTP calls, so it is not a second door. "Web calls only" is a build choice, not Matthew's words. Offers stay offers. See [WORKING-PATH-QD53-QD57.md](../../../../design/WORKING-PATH-QD53-QD57.md). Still for Matthew.
- Raised: [OPEN O42](OPEN.md) line 248.
- Log: D93, D264, D426.

### QD57. How are two copies of a book that changed apart merged?
- Now: `7`. Working path (Tester, D427), not a ruling: two copies are never merged by mixing their lines. The computer keeps the shared start and re-plays the other copy's later writes as new proposals, one at a time, through the normal checks, on top of the live copy. Until this is built, a copy that changed apart is held as its own book. Who may approve bringing a fork back in, and whether a kernel fork may be merged, are for Matthew. Offers stay offers. See [WORKING-PATH-QD53-QD57.md](../../../../design/WORKING-PATH-QD53-QD57.md). Still for Matthew.
- Raised: [OPEN O43](OPEN.md) line 249.
- Log: D93, D427.

### QD58. Should face 05 split into tasks (01-49) and tickets (50-99)?
- Linked to QD01.
- Now: `7`. Working path (Tester, D430), not a ruling: no. Do not split face 05 by number. Keep one climbing 05 line, 01-98, as R24 describes. The proposed 50-99 cannot be built: R9 makes 05.99 invalid. Single jobs are work cards w01, w02 inside the pack. "Ticket" is never defined in the Workshop spec. Offers stay offers. See [WORKING-PATH-QD58-QD64.md](../../../../design/WORKING-PATH-QD58-QD64.md). Still for Matthew.
- Raised: [OPEN O44](OPEN.md) line 250.
- Log: D127, D430.

### QD59. Should small "patch and strike" edits be allowed on a seated face?
- Now: `7`. Working path (Tester, D369), not a ruling: no. A fix is a new draft and a new seat, or a new 05 counter (R24), not a patch on the seated body (axiom 6, D344). See [WORKING-PATH-OPEN-QUESTIONS.md](../../../../design/WORKING-PATH-OPEN-QUESTIONS.md). Still for Matthew.
- Raised: [OPEN O45](OPEN.md) line 251.
- Log: D127, D369.

### QD60. What hardware?
- Now: `7`. Working path (Tester, D431), not a ruling: treat hardware as a build choice the brief already hands to the builders, recorded with its why, not as a ruling to wait for. The choice is what is already built: one ordinary computer, plain text books on a local disk that honours fsync, loopback only, models as HTTP clients, no special device. This stays 7 until Matthew rules. One point left for him: whether it must be reached from more than one machine (needs TLS first). Offers stay offers. See [WORKING-PATH-QD58-QD64.md](../../../../design/WORKING-PATH-QD58-QD64.md). Still for Matthew.
- Raised: [OPEN O46](OPEN.md) line 252.
- Log: D93, D431.

### QD61. The later workflow details.
- Risk list, claim time-outs, who confirms abandonment, writes across books, and more.
- Now: `7`. A proposal writes one book only.
- Raised: [OPEN O47](OPEN.md) line 253.
- Log: D109, D233.

### QD62. When results are mixed, which outcome wins? What may "carry on" do after a halt?
- Now: `7`. Working path (Tester, D376), not a ruling: a default order with every reason recorded; needs-authority wins over blockers, failed is the headline if it also applies, abandoned is only through recovery, passed only if nothing else applies. "Carry on" may grant a further allowance in the same frame, and may not reset gravity, widen scope, or promote. The default count stays `7` until F05 or QD12. See [WORKING-PATH-WORKFLOW.md](../../../../design/WORKING-PATH-WORKFLOW.md). Still for Matthew.
- Raised: [OPEN O48](OPEN.md) line 254.
- Log: D113, D376.

### QD63. Should accented letters come back later?
- R4 is plain characters "for now".
- Now: `7`. Working path (Tester, D432), not a ruling: R4 stands. Accented letters do not come back now. "For now" is Matthew's own phrase; "may widen later" is from the Read, not his words. Widening is his call alone, asked only when a real need appears, and only after five things are trialled. Addresses, titles, card keys, tails, identities and tokens stay ASCII always. Offers stay offers. See [WORKING-PATH-QD58-QD64.md](../../../../design/WORKING-PATH-QD58-QD64.md). Still for Matthew.
- Raised: [OPEN O49](OPEN.md) line 255.
- Log: D04, D432.

### QD64. Which words go in the kernel's base dictionary?
- Now: `7`. Working path (Tester, D433), not a ruling: D179 holds, sharpened. Empty for now because no words are ruled (axiom 7), not "there is no base dictionary" (C8.5 is settled). When given, only Workshop-special words, each pointing to a kernel brand card on the face 01 that explains it. Before the first word is written, lookup must be local first. Offers stay offers. See [WORKING-PATH-QD58-QD64.md](../../../../design/WORKING-PATH-QD58-QD64.md). Still for Matthew. The earlier Now ("None, so page 0012 is not in the kernel") is confirmed and sharpened.
- Raised: [BUILD-LOG](../../../../BUILD-LOG.md) line 20.
- Log: D179, D433.

### QD65. Do you want to check the Ask word lists and scoring?
- The computer picks the key words and weights (key 2, linking 1, question 1, pass mark 0.5).
- Now: `7`. All of it can be changed in one place.
- Raised: [BUILD-LOG](../../../../BUILD-LOG.md) lines 137-138.
- Log: D268, D269.

---

## Held: do not re-ask

### H1. Where a title lives (v2 clash 1), and whether page 0000 has a title.
- You dismissed this card. Wait for you to raise it.
- Folds in: [face00.md F1](../../../../spec/face00.md) line 465; [CONFLICTS K17](../../../../../kernel/CONFLICTS.md) line 108 and D6 line 153; [OPEN O34](OPEN.md) line 229.
- Now: `7`. Page 0000's stamp holds the container title. The address has none.
- Log: D18, D21, D22, D137, D163.

---

## Answered or closed (kept so they are never asked again)

| Question | Answer | Where |
|---|---|---|
| Kernel Q51, QD05 (where is a seat written down?) | R25: seat records may still be written onto 00; the line of 00 itself is kept on a 00.counter face. How that counter climbs, and whether it is seated, are QD66 and QD67. | DIRECTOR-RULINGS.md:99 |
| R22 leftover on how 05 is seated (part of QD01) | R23: the seated 05 is the best pack. R24: climb 05.CC, then seat 05; later climb from the seat and reseat an update. The older 05 stays in the line. QD01 leftover is notes (06) and dictionary sections. | DIRECTOR-RULINGS.md:90, 94 |
| Kernel Q1 (axioms page number) | R6: on the desk as 00.axioms. Exact address is QD09. | DIRECTOR-RULINGS.md:25 |
| Kernel Q2, OPEN O3 (are drafts found?) | R5: yes, and show why. | DIRECTOR-RULINGS.md:18, 28 |
| Kernel Q3, OPEN O8 (override form) | R7: its own page in 0001-0009. Then R21: no override pages for now. | DIRECTOR-RULINGS.md:31, 82 |
| Kernel Q4, OPEN O11, seqpage S6 (draft address) | R8: ...PPPP.FF.draft, only while drafting. | DIRECTOR-RULINGS.md:34 |
| Kernel Q5, OPEN O6 (face door FF.00) | R9: faces have no doors. | DIRECTOR-RULINGS.md:37 |
| Kernel Q6, OPEN O9 (door page content) | R10: page 0000 holds only face 00. | DIRECTOR-RULINGS.md:40 |
| Kernel Q7, OPEN O18 (Bob test, "what is my name") | R11: a common questions list. | DIRECTOR-RULINGS.md:43 |
| Kernel Q8, seqpage S9 (where state and title live) | R12: in face 00. Page tail part is QD08. | DIRECTOR-RULINGS.md:53 |
| Kernel Q9, OPEN O23 (band head word) | R13: "band". | DIRECTOR-RULINGS.md:56 |
| Kernel Q10, OPEN O4 (seat under a draft door) | R14: yes. Which door is QD14. | DIRECTOR-RULINGS.md:59 |
| Kernel Q11, OPEN O17, CONFLICTS D9 (brand needs 04?) | R15: no. | DIRECTOR-RULINGS.md:62 |
| Kernel Q12, OPEN O16 (03.00) | R16: "door", but it clashes with R9. Still open as QD10. | DIRECTOR-RULINGS.md:65 |
| Kernel Q13, OPEN O24 (below 0100) | R17: four sections. Exact split is QD13. | DIRECTOR-RULINGS.md:68 |
| Kernel Q14, OPEN O13 (band sets) | R18: CC plus title. "Build" band is QD40. | DIRECTOR-RULINGS.md:71 |
| Seqpage S8 (what face 00 holds) | R19: stamp, type, registry by type. | DIRECTOR-RULINGS.md:74 |
| OPEN O1 (same model counts as a different view?) | R20: yes, a fresh session counts. | DIRECTOR-RULINGS.md:78 |
| OPEN O2, CONFLICTS D8 (stamp on every face?) | R12: only face 00 has the stamp. | DIRECTOR-RULINGS.md:53 |
| OPEN O5 (where state lives) | R12 in part. The rest is QD08. | DIRECTOR-RULINGS.md:53 |
| OPEN O10 (axioms page number) | R6. | DIRECTOR-RULINGS.md:25 |
| OPEN O22 (what a .seq file looks like) | R3 in part, layout built. Approval is QD34. | DIRECTOR-RULINGS.md:11 |
| Kernel Q24, seqpage S10, face00.md F8 (override page shape) | Parked by R21 (no override pages for now). | DIRECTOR-RULINGS.md:82 |
| Kernel Q36 (does an override change lookup?) | Moot under R21. | DIRECTOR-RULINGS.md:82 |
| CONFLICTS D4 (who approves an override?) | Deferred by R21 until child desks. | DIRECTOR-RULINGS.md:82 |
| CONFLICTS D15 (R21 vs R7) | R21 governs while the app is built. | DIRECTOR-RULINGS.md:82 |
| CONFLICTS D10 (R18 vs axiom 8, F.2 links) | R18 governs; shown for checking only. | DIRECTOR-RULINGS.md:71 |
| Kernel Q35 (seat a task list?) | R22, R23, R24: face 05 is seated as the best pack, after climbing 05.CC. QD01 leftover is notes (06) and dictionary sections. | DIRECTOR-RULINGS.md:86, 90, 94 |
| face00.md F12 (no reason field) | Closed: the core request now has a `reason` field. | BUILD-LOG:118 |
| Workshop clash 1 | Dismissed by you. Held as H1. | OPEN.md:229 |
| CONFLICTS K01 (door word) | R1. | DIRECTOR-RULINGS.md:3 |
| CONFLICTS K02 (boards written?) | R9. | DIRECTOR-RULINGS.md:37 |
| CONFLICTS K04 | R15. | DIRECTOR-RULINGS.md:62 |
| CONFLICTS K06 | R17. | DIRECTOR-RULINGS.md:68 |
| CONFLICTS K07 | R18. | DIRECTOR-RULINGS.md:71 |
| CONFLICTS K10 | R10. | DIRECTOR-RULINGS.md:40 |
| CONFLICTS K16 | R13. | DIRECTOR-RULINGS.md:56 |
| CONFLICTS K18 | R5. | DIRECTOR-RULINGS.md:18 |
| CONFLICTS D1, D2, D3, D5, D6, D7 (ruling vs older text) | Rulings govern; open parts are QD03, QD09, H1. | CONFLICTS.md:148-154 |
| OPEN O19 part (draft task rewrite) | Closed in the core: a draft task is never rewritten. Pack part is QD15. | core-trial.md:177 |
| OPEN O28 part (9999 title) | Closed by the spec: 9999 needs a title (A2.8). 04 part is QD20. | core-trial.md:172 |
