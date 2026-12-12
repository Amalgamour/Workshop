# Decisions index

state: draft. made: 2026-11-11, lane DESIGN.
why: each decision appears here once, with every place it is written, so repeats fold into one line.

**Status words**
- **spec**: settled by the spec. The spec's own "settled" marks, and S01-S12 as approved directions [decisions.md:621].
- **ruling**: settled by a Director ruling, R1-R4 [DIRECTOR-RULINGS.md].
- **open**: not settled. This covers proposed items, items the spec marks open, and settled items that are now in a clash or conflict. The O-number is the question in `OPEN.md`.

`rv#` is the number in Prima's 58-decision list [prima-review:24-97]. Citation keys are the same as in `DESIGN.md`.

## Rulings

| # | Decision | Sources | Status |
|---|---|---|---|
| D01 | The full-zero sequence on any axis (`00`, `0000`) is the door. Older words (owner, identity, sentinel, board) mean the same spot. | [R1]; replaces seqAddr.md:29,44,64, decisions.md:160,175; K01 | ruling |
| D02 | At this build stage, a face may be seated without the Director's eyes after a hostile trial from another view, recorded as `approved-by: build-stage (R2)`. Open questions stay with him. | [R2] | ruling (who counts as another view: O1) |
| D03 | The book is the real copy. A `.seq` file holds one page as a view, exported and imported, and import goes through the queue. The round trip loses nothing. | [R3] | ruling (layout: O22) |
| D04 | Stored files use printable ASCII plus newline only. Anything else is rejected on write, and a book holding it is reported damaged. | [R4]; answers core-trial 1 | ruling |

## Address

| # | Decision | Sources | Status |
|---|---|---|---|
| D05 | Seqaddr is a new file type: one page with many faces. | v2:5-7, seqAddr.md:7, format.md:12, AGENTS.md:33-34 | spec |
| D06 | Five axes, `2.2.2.4.2`: desk, shelf, book, page, face. Highest on the left. | v2:12-19, seqAddr.md:14-22; rv1 | spec |
| D07 | Widths are exact, never padded. | seqAddr.md:14, decisions.md:39; rv5 | spec |
| D08 | A counter `NN` follows a face only, runs 01-98, and is not an axis. | v2:33,37,40, seqAddr.md:24, decisions.md:36; rv4 | spec |
| D09 | The 4-digit page is the anchor, and groups read by position. Missing ancestors come from the active book. | seqAddr.md:71-86, decisions.md:14-30; rv2 | spec |
| D10 | No 4-digit group means a container address read from the desk. A sibling book is written `21.0000`. | seqAddr.md:89, decisions.md:33; rv3 | spec |
| D11 | A leading dot means the active page. If several pages are active, it goes to the user. | seqAddr.md:92, decisions.md:41-48; rv6 | spec |
| D12 | Users may use short form. Models write the full address and say it back, with where it was found. | seqAddr.md:95, decisions.md:51; rv7 | spec |
| D13 | One address space per repository, and each repository holds its own kernel. | seqAddr.md:41, decisions.md:253,265, format.md:15; rv32 | spec |
| D14 | Desk 00 is the kernel, 01-09 are kernel branches, 10-98 are users, and 99 is a pointer. | seqAddr.md:36-39, decisions.md:256-260; rv33 | spec |
| D15 | 01-09 (and 0001-0099) are reserved on every axis. | seqAddr.md:30 | open (O32; v2 clash 7 [prima-review:136]) |
| D16 | The address grammar. | seqAddr.md:264-291 | spec (title placement: O34) |
| D17 | A one-digit mark is an axiom, never an address part. | seqAddr.md:293, decisions.md:561, Axioms.md:5 | spec |

## Titles

| # | Decision | Sources | Status |
|---|---|---|---|
| D18 | A title starts at the first dot group that isn't strictly digits. | v2:22-29, seqAddr.md:110, decisions.md:69 | open (O34, held) |
| D19 | Title characters are lowercase letters, digits and hyphens, starting with a letter. | seqAddr.md:112, decisions.md:75; rv10 | spec |
| D20 | A title is a label, not identity, and pages may share one. | seqAddr.md:114, decisions.md:78; rv11 | spec |
| D21 | The stamp's title is the truth. A title in an address is checked against it, and a mismatch goes to the user. (Folds A2.4, A2.8 and A3.2.) | seqAddr.md:116, decisions.md:133,152; rv15 | open (O34, held: v2 clash 1) |
| D22 | Pages 1000 and up must have a title, 0001-0999 may, and 0000 has none. | seqAddr.md:115, decisions.md:131-132, v2:104; rv14 | open (K17 folded into O34; the 9999 exemption is O28) |
| D23 | Tail words are reserved and never titles or card keys. | seqAddr.md:113, decisions.md:88, seqAddr.md:280 | spec |

## Faces and cards

| # | Decision | Sources | Status |
|---|---|---|---|
| D24 | The face jobs: 01 law, 02 schema, 03 operate, 04 user why, 05 tasks, 06 notes, 07 reserved, 08 map. | v2:66-94, seqAddr.md:147-160, kernel-design.md:96-103; rv58 | spec |
| D25 | Face ranges: 09 is unassigned, 10-98 are for later, and 99 is reserved. | seqAddr.md:158-160, decisions.md:182-184; rv24 | spec |
| D26 | Face 00 holds the page stamp (address, title, state), and faces carry no stamp of their own. | seqAddr.md:64, decisions.md:176; rv23 | open (O2: v2:58 puts a stamp on every face) |
| D27 | A page needs face 00 plus one of 01-06 or 08. Face 07 doesn't count. | seqAddr.md:163, decisions.md:274; rv34 | open for door pages (O9) |
| D28 | Draft faces count, and a new page may start with only drafts. | seqAddr.md:164, decisions.md:277; rv35 | spec |
| D29 | Retiring the last content face retires the page, and derived paths update. | seqAddr.md:165, decisions.md:280; rv36 | spec |
| D30 | A card is a `##` heading. Its key is the heading in title form, the same key on two faces is the same card, and a face's contents are derived. | v2:60-61, seqAddr.md:168-170, decisions.md:298-301; rv38 | spec |
| D31 | Field lines come first, then a blank line, then the body. | seqAddr.md:169, decisions.md:508 | spec |
| D32 | Every 01 or 02 card has a 04 card with `why:` and a body (hard). A 04 that copies 01, or is missing its keywords, is a finding. | v2:75-76, seqAddr.md:175-185, decisions.md:339-357; rv39 | spec (across inheritance: O8) |
| D33 | When a 01 card and its 04 card disagree, it goes to the user, and neither governs. | decisions.md:357, decisions.md:575 | spec |
| D34 | User pages are mostly 04, which may hold user ideas with no 01 or 02. | v2:75-77, seqAddr.md:186, decisions.md:405 | spec |
| D35 | Face 03 is allowed in the kernel and desk books anywhere, and in normal books only on 0001-0099. | v2:71, seqAddr.md:189, decisions.md:404; rv43 | spec |
| D36 | Card types: each face has a default, and the types are defined in the kernel as kernel-only. | seqAddr.md:171, decisions.md:505-522; rv52 | spec (brand row: O17) |
| D37 | Page types live in the stamp and are defined in the kernel. The default is stamp, then band head, then `general`. | seqAddr.md:192-194, decisions.md:282-290; rv37 | spec (pointer split: O35) |
| D38 | Any card, and the stamp, may carry `axioms:`, and a cite permits nothing. | seqAddr.md:172, decisions.md:552-554, Axioms.md:5 | spec |
| D39 | Face 06 holds one note counter per session, recording the model, what it refers to, and why. | v2:83-87, seqAddr.md:155 | spec (fields: O37) |
| D40 | Face 08 holds the links: authority, dependencies, and what is needed to find and use the page. | v2:91-94, seqAddr.md:157, decisions.md:368; rv41 | open (how they are held: O36) |

## Tails and state

| # | Decision | Sources | Status |
|---|---|---|---|
| D41 | Counter tails: draft, pack, open, return, review. Bare means closed. | v2:44-51, seqAddr.md:128, decisions.md:96; rv12 | spec |
| D42 | Face tails: `FF.draft` is unseated, and `FF.retired` waits for removal. | v2:52-54, seqAddr.md:127, seqAddr.md:201; rv12 | spec |
| D43 | A seated face is bare `DD.SS.BB.PPPP.FF`, with no tail or counter. | v2:38-39, seqAddr.md:201, decisions.md:198 | spec (counted faces: O6) |
| D44 | Page tails are `draft` and `retired`. Containers take state from their door page. | seqAddr.md:126,129, decisions.md:99,172; rv13 | open (O5: stamp or tail) |
| D45 | Workflow state lives only on counters. | seqAddr.md:140, decisions.md:99; rv13 | spec |
| D46 | `draft` means "not active". | seqAddr.md:133 | open (O3: is a draft found?) |
| D47 | `retired` refuses `pack`, `open`, `return` and `review` without a counter. | seqAddr.md:287 | spec |

## Door, sentinels, counted faces, links

| # | Decision | Sources | Status |
|---|---|---|---|
| D48 | Every axis has two sentinels, all-0 and all-9, which are special spots and never normal pages. | v2:97-101, seqAddr.md:26-31 | spec + ruling (D01) |
| D49 | Page 0000 must exist for a book to be legal. | v2:102, seqAddr.md:290, decisions.md:143; rv21 | spec |
| D50 | Desk door `DD.00` and shelf door `DD.SS.00`, written as nested pages `DD.00.00.0000` and `DD.SS.00.0000`. | v2:105,108, seqAddr.md:58-62, decisions.md:145-149; rv21-22 | open (O14: v2 clash 4) |
| D51 | `DD.00.BB` is a desk book with no shelf. | v2:27, seqAddr.md:49, decisions.md:166 | spec |
| D52 | A face is counted only if `FF.00` exists. 05 and 06 are always counted, and others by page type. | seqAddr.md:197-200, decisions.md:196-199; rv25 | open (O6, O29) |
| D53 | A counted face is never seated, and plain `FF` means `FF.00`. | seqAddr.md:199, decisions.md:198; rv26 | open (O6: v2 clash 3) |
| D54 | `99` at every level is a pointer, never content. It lists every path onward in face 08, and many targets are allowed. | v2:106,109, seqAddr.md:249-250, decisions.md:213-227; rv28 | spec |
| D55 | Every target links back, and a one-way link is invalid. | v2:106, seqAddr.md:251, decisions.md:230; rv28 | spec |
| D56 | Direct links are the truth. Ancestor lists are derived and never hand-edited. | seqAddr.md:252, decisions.md:237; rv29 | spec |
| D57 | Missing is a valid state. | seqAddr.md:254, decisions.md:205; rv27 | spec |
| D58 | Overflow: `FF.99` goes to the next free page in the band, and `PP99` goes to the next free hundred. Bands never grow in place. | seqAddr.md:257-258, decisions.md:246-250; rv30-31 | spec (exact allocation: O47) |

## Book layout and bands

| # | Decision | Sources | Status |
|---|---|---|---|
| D59 | The kernel is the template for 0000-0999. 0100-0999 are standard bands, 1000-9998 are user space, and 9999 is continuation. | seqAddr.md:215-226, decisions.md:115-125; rv19 | spec |
| D60 | Below 0100: one reserved range or four. | decisions.md:120 vs seqAddr.md:220-223 | open (O24) |
| D61 | A page in 0001-0099 is a local override. | seqAddr.md:228, decisions.md:120 | spec |
| D62 | Page numbers read `NDNN`, where D is the band. Bands are 100 pages, and each `xx00` at 0100 and up is a band head. | seqAddr.md:233-242, decisions.md:102-111; rv16-17 | spec |
| D63 | Pages across bands form a set by matching numbers. | seqAddr.md:243, decisions.md:112; rv18 | open (O13: F.2 wants links both ways) |
| D64 | The dictionary is page 0012, face 03, counted, and it is only an index. | seqAddr.md:230, decisions.md:424-432, brands.md:15; rv47 | spec (03.00: O16) |

## Brands

| # | Decision | Sources | Status |
|---|---|---|---|
| D65 | A brand is one meaning of a word, `word.NNN` running 001-998, with a brand card. | brands.md:13-14, decisions.md:418,443; rv45 | spec |
| D66 | A word after a face is a card key, and a 3-digit group after it is a brand. | seqAddr.md:111, decisions.md:421, brands.md:47; rv46 | open (O12: v2 clash 5) |
| D67 | Brand cards hold forms (case-sensitive), meaning and meters. Only the compute writes meters, and they are exempt from drafting. | decisions.md:435-440,484, brands.md:51-61, drafting.md:39; rv48 | spec |
| D68 | Each book keeps its own dictionary, and the kernel gives a small base. | decisions.md:443, brands.md:78; rv49 | spec |
| D69 | The fixed dictionary layout `03.10-03.61` by letter share. Boundaries are estimates until checked. | decisions.md:446-481, brands.md:82-92; rv50 | spec |
| D70 | Resolving a word: meters, then the last used, then the default, then the ordinary meaning, and the assumption is stated back. | decisions.md:496-501, brands.md:65-70; rv51 | spec |
| D71 | A new meaning is asked for, then drafted by the compute, and the user's yes is its review. | decisions.md:503, brands.md:74, drafting.md:41 | spec |
| D72 | Keywords on cards are brands. | decisions.md:360; rv40 | spec |
| D73 | Failures count only against an assumed brand. | decisions.md:493 | open (O38) |
| D74 | Where a new brand card goes. | decisions.md:525 | open (O39) |

## Drafting

| # | Decision | Sources | Status |
|---|---|---|---|
| D75 | Never rewrite a face from memory. The 8 steps run copy, notes, merges, read again, then hand back for review. | drafting.md:7-18, decisions.md:309-318; rv53 | spec |
| D76 | A brand-new face starts as an empty draft and still goes through notes. | drafting.md:20 | spec |
| D77 | The compute enforces drafting with the ops copy, note, merge and promote. `put` only creates. | drafting.md:22-35, decisions.md:320-330, format.md:86-97 | open (O20) |
| D78 | Derived content is never drafted. | drafting.md:40, format.md:102 | spec |
| D79 | How review is recorded, and what happens on a reject. | drafting.md:45 | open (O1, O40) |

## Books and compute

| # | Decision | Sources | Status |
|---|---|---|---|
| D80 | A book is one file. Every container is a book file, and exporting is copying the file. | format.md:20-30; rv54 | spec |
| D81 | A book is an add-only log, and state is a replay. | format.md:60-67, Design.md:26; rv56 | spec |
| D82 | One JSON line per entry, line 1 is the header, and face bodies are Markdown. | format.md:69-81 | spec (draft entry shape: O11) |
| D83 | Boards, contents and ancestor lists are derived, never written. | format.md:102 | open (O6: clashes with format.md:123) |
| D84 | Snapshots let replay start late. | format.md:87,104-105 | open (O30) |
| D85 | One compute per repository owns every book. Reads are open, writes are proposals, and only the compute writes. | format.md:14-18, Design.md:47, AGENTS.md:39-42; rv55 | spec |
| D86 | First claim wins, because the queue approves one at a time. | format.md:42 | spec |
| D87 | Write lifecycle and validation checks. | format.md:109-125 | open (the section is marked proposed, format.md:109) |
| D88 | Proposals can hold several ops, all or nothing. | format.md:100 | open (O20) |
| D89 | Whatever the compute can't resolve goes to the user, never guessed. (Folds A1.6, A1.8, A2.8 and A3.2.) | format.md:131, seqAddr.md:104, decisions.md:56 | spec |
| D90 | The core and compute are in Rust, and the app is TypeScript with Next.js, using the core as WebAssembly. | format.md:137-149, Design.md:44-49, AGENTS.md:53; rv57 | spec |
| D91 | The compute boots from a small fixed contract before the kernel loads. | kernel-design.md:109-122, decisions.md:613 | open (O31) |
| D92 | The kernel defines agreements, the compute enforces them, the model reasons, and the person governs. | kernel-design.md:35, AGENTS.md:42, Axioms.md:13 | spec (kernel-design itself is proposed, :4) |
| D93 | Client transport, fork merging, hardware. | format.md:155-157, Design.md:96-97 | open (O42, O43, O46) |

## Finding

| # | Decision | Sources | Status |
|---|---|---|---|
| D94 | Find looks up book, shelf, desk, then kernel. The first match wins, and books follow the kernel live. (Folds A1.8 and A2.9.) | seqAddr.md:97-104, decisions.md:55,128; rv8, rv20 | spec (drafts: O3, override: O8, retired: O21) |
| D95 | A difference that contradicts the parent needs a named, approved override. | Axioms.md:15, decisions.md:398 | open (O8) |
| D96 | Authority runs desk, shelf, book, and a grant reaches only down. | decisions.md:390 | spec |
| D97 | User levels 00 (admin, kernel), 01 (power), and 04 (basic). | decisions.md:378-387 | spec for 00, 01 and 04; open for 02, 03 and 05-09 (O15) |

## Workflow loop

| # | Decision | Sources | Status |
|---|---|---|---|
| D98 | `.003` as a whole. | workflow-loop.003.md:3 | open (O7) |
| D99 | S01: bind every grant to an approval ID and an exact N4 revision. | decisions.md:627, workflow-loop.003.md:88 | spec |
| D100 | S02: evidence in proportion to risk. | decisions.md:628, workflow-loop.003.md:75,144 | spec |
| D101 | S03: close at the bare counter, and record the outcome (passed, failed, blocked, needs-authority, abandoned). | decisions.md:629, workflow-loop.003.md:166 | spec |
| D102 | S04: pack accepted, MVP done, and promotion are three separate things. | decisions.md:630, workflow-loop.003.md:89,219 | spec |
| D103 | S05: band counterparts are not continuations. | decisions.md:631 | spec |
| D104 | S06: a derived, read-only handoff manifest. | decisions.md:632, workflow-loop.003.md:220 | spec |
| D105 | S07: work-card keys are `w01`, `w02` and onward. | decisions.md:633, workflow-loop.003.md:126 | spec |
| D106 | S08: check targets by intent (depend, modify, create). | decisions.md:634 | spec |
| D107 | S09: count passes per frame, and track repeated blockers. | decisions.md:635, workflow-loop.003.md:260 | spec |
| D108 | S10: independent review, with a mandatory N7 trial for governing changes. | decisions.md:636, workflow-loop.003.md:199-200 | spec |
| D109 | S11: one valid claim, its owner, and recovery terms. | decisions.md:637, workflow-loop.003.md:206 | spec (details: O47) |
| D110 | S12: N4 questions and N5 packs are on separate boards, linked explicitly. | decisions.md:638, workflow-loop.003.md:92 | spec |
| D111 | Code lives in the repo, not in the book. | workflow-loop.003.md:70 | spec (Director, 2026-11-11) |
| D112 | The loop: draft, pack, open, return, review, closed. Lint and close are the compute's. | workflow-loop.003.md:163-177 | open (O7, O19) |
| D113 | Gravity: 1-3 passes is normal, pass 4 asks the why questions, and pass 6 halts. | workflow-loop.003.md:258-267 | open (O7, O48) |
| D114 | The workflow band map: 0300 build, 0400 dev, 0500 jobs, 0700 colab (F.2). | decisions.md:640-648, workflow-loop.003.md:40-49 | open (O13) |
| D115 | A return lives on its counter. | decisions.md:612, workflow-loop.003.md:181 | open (O26) |
| D116 | What written permission is. | decisions.md:594 | open (O25) |
| D130 | Seated-05 template shape (Hemi Wars trial): the seat and fingerprint list lives on face 00 and `00.counter` (R25); the face 05 header is a derived, printed pointer only, printed from the log, with no in-place edit of a seated pack; climb `05.CC` (R24, axiom 6). Commission, receive, and seat are entries on the 05 line, not a new counter type (N17). Cards stay on 05; build-time and fidelity notes are `06.NN` (N16). The template itself remains a proposal, not seated. | Matthew, Dec 3 2026, 10:39 AM CST (11:39 AM EST), widget t770s3475, answering t770u; `docs/plan/HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md` (C1-C4) | ruling (template still a proposal, not seated) |
| D131 | Stage 1 is the seven goals G1-G7 in `docs/plan/STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md`; everything else is later. Matthew, Dec 7 2026, about 1:50 PM CST (2:50 PM EST), card t776s3502. The goals list is adopted. It is not seated. | STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md | ruling |
| D132 | One fast-forward push of `workflow` to the live pin `3a88c649` is granted for that push only. Matthew, same card and time. Done: `workflow` moved from `a00bc535` to `3a88c649`, fast-forward, no force. | STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md | ruling |
| D133 | Confirm all 40 unsourced v17 rulings (CD-D11 to CD-D50) now, theme by theme. Matthew, same card and time ("Let's confirm them all now"). Nothing is marked confirmed until he answers each theme. | V17-RULINGS-TO-CONFIRM-2026-12-07.md | ruling |
| D134 | Codex-2's first track is page 0424, the book board. Codex-2 may draft its own 0424 pack, but hands the draft to Prima before building. No seat, close or publish. Matthew, same card and time. | CODEX-2-0424-PROMPT-2026-12-07.md | ruling |
| D135 | Gemini's tiered ceremony (ceremony scaled to blast radius) is adopted as a direction, even after Prima flagged tension with axiom 9. It is not a rule you can use until the draft is trialled and seated. Never zero check. Matthew, same card and time. | TIERED-CEREMONY-DRAFT-2026-12-07.md | ruling |
| D136 | Speed goal (under 10 ms per retrieval, dozens per second) is written in as a later-stage target. Functional first, speed second. Matthew, same card and time. | SPEED-GOAL-LATER-STAGE-2026-12-07.md | ruling |
| D137 | Push to the `intro` branch is granted to fix the intro pack (workflow pin note, face-freeze wording R32/R34, tiered-ceremony note). Matthew, same card and time. Done in `812b2478`. | intro/02, 03, 04 on branch intro | ruling |
| D138 | Registration: CD-D52 wins over CD-D15. Prima (the lead) may register during construction. Matthew, Dec 8 2026, 9:30 AM CST (10:30 AM EST), card t776s3510. | V17-RULINGS-TO-CONFIRM-2026-12-07.md | ruling |
| D139 | Sign-in is used now but not secured. Make it work first: complete a successful design, then secure it. Securing (thin per-builder key) comes after the design proves out. Settles CD-D44 honor system vs the thin-key ruling for construction. Matthew, Dec 8 2026, 9:30 AM CST (10:30 AM EST), card t776s3510. | V17-RULINGS-TO-CONFIRM-2026-12-07.md | ruling |
| D140 | Template book: we always keep updating it. To become registered and available to any desk, it must be tested and vetted. For now we use a temporary book. Settles CD-D37 vs CD-D6/N9. Matthew, Dec 8 2026, 9:30 AM CST (10:30 AM EST), card t776s3510. | V17-RULINGS-TO-CONFIRM-2026-12-07.md | ruling |
| D141 | CD-D50 wording: "Lead" means Lead/Prime (Prima). Reword to Lead/Prime. Lead/Prime closes; a sub-lead never closes. Matthew, Dec 8 2026, 9:30 AM CST (10:30 AM EST), card t776s3510. | V17-RULINGS-TO-CONFIRM-2026-12-07.md | ruling |
| D142 | Keys in the v17 drawing are marked under construction and parked in a later stage: the "Front door, sign-in, per-builder keys, punch clock" stage in the Stage 1 doc's later-stages list. v17 itself is not edited. Matthew, Dec 8 2026, 9:30 AM CST (10:30 AM EST), card t776s3510. | V17-RULINGS-TO-CONFIRM-2026-12-07.md | ruling |
| D143 | Cloud sign-in: local sign-in works unsecured now. Cloud sign-in waits for the thin per-builder key. Keeps t766s3450 for cloud; refines D139. Matthew, Dec 8 2026, 9:35 AM CST (10:35 AM EST), card t776s3515. | V17-RULINGS-TO-CONFIRM-2026-12-07.md | ruling |
| D144 | The 40 unsourced v17 rulings (CD-D11 to CD-D50) are confirmed, themes 1-7, as presented, with Prima's stated readings: CD-D19 re-checked against CD-D53 (no conflict); CD-D17 and CD-D27 band half only; CD-D12 and CD-D21 leftover examples read as 14NN and next free hundred of the same band type; CD-D40 and CD-D43 as narrowed by CD-D51; CD-D28 leftover re-open wording dropped; CD-D49 refined by CD-D54; CD-D39 checked against D130 (no conflict). Superseded rows stay as history. Matthew, Dec 8 2026, 9:35 AM CST (10:35 AM EST), card t776s3515. | V17-RULINGS-TO-CONFIRM-2026-12-07.md | ruling |
| D145 | Sign-in for now is local only, not cloud. Build a local sign-in / punch-clock server on Matthew's PC; he starts it daily while online. Test and run locally; a hosted server comes later when needed. The punch-clock trial runs two local workers, no cloud worker. Keeps D143. Matthew, Dec 8 2026, 9:43 AM CST (10:43 AM EST), t778u. | WO-PUNCH-CLOCK-01-2026-12-08.md | ruling |
| D146 | A local-only punch clock is in Stage 1 (changes the D131 later-stages list for the local clock only; keys, front door, hosting stay later). It shows who is on the clock: active, either working or in standby for work, so it is easy to check who is working and who isn't, and what is done and isn't. On-clock states: off clock / on clock-standby / on clock-working. Matthew, Dec 8 2026, 9:49 AM CST (10:49 AM EST), card t778s3529 (M1). | WO-PUNCH-CLOCK-01-2026-12-08.md | ruling | Origin: t777u was text from Codex's Hemi Wars session, pasted by mistake (t779u). The punch clock scope stands only as Matthew confirmed it on t778u and t778s3529.
| D147 | D134 stands: Codex-2's first track is 0424, the book board. The punch clock (0427) is Codex-2's next track after 0424; it does not replace it. "We are using book board. I think this is drift." Matthew, same card and time (M2). | WO-PUNCH-CLOCK-01-2026-12-08.md | ruling | Origin: t777u was text from Codex's Hemi Wars session, pasted by mistake (t779u). The punch clock scope stands only as Matthew confirmed it on t778u and t778s3529.
| D148 | Punch clock work page is 90.50.10.0427. The Nov 30 sign-in local-build work order is input only. Matthew, same card and time (M3). | WO-PUNCH-CLOCK-01-2026-12-08.md | ruling | Origin: t777u was text from Codex's Hemi Wars session, pasted by mistake (t779u). The punch clock scope stands only as Matthew confirmed it on t778u and t778s3529.
| D149 | Names on 0427: Grok-3 builds 05.01 and runs T1; Grok-4 runs T2; Grok-5 checks. Matthew, same card and time (M4). | WO-PUNCH-CLOCK-01-2026-12-08.md | ruling | Origin: t777u was text from Codex's Hemi Wars session, pasted by mistake (t779u). The punch clock scope stands only as Matthew confirmed it on t778u and t778s3529.
| D150 | Codex-2 owns the sign-in / punch clock design and drafts the 0427 packs. Prima only reviews and runs the Prime-only steps (wf pack, publish-pack, signoff, close; D141). "The design for signin/punchclock is codex-2 so we don't waste our usage with you running it." Matthew, same card and time (M6). | WO-PUNCH-CLOCK-01-2026-12-08.md | ruling | Origin: t777u was text from Codex's Hemi Wars session, pasted by mistake (t779u). The punch clock scope stands only as Matthew confirmed it on t778u and t778s3529.
| D151 | The workflow pin moves from 3a88c649 to 1034432b (0424.05.02 board work, closed Nov 30, Linux check passed Dec 8 as scaffold). Director yes on Dec 8 2026. | docs/checks/0424.05.02-PRIME-REVIEW.md; packs log 90.50.10.0424 entries 31-39 | ruling |
| D152 | On a returned row the board shows "claimed by" for the claimant, plus "lock held by" when a lock exists; no bare "holder" label. Director ruling on Dec 8 2026, adopting the BOARD-DESIGN-ALTERNATIVES Q5 default, in line with t541u. The current code labels this "holder", so relabelling is a new small pass for Codex-2's track, not an edit to the closed return. | docs/research/BOARD-DESIGN-ALTERNATIVES-2026-11-26.md Q5; docs/plan/MVP-GOAL-PROPOSAL.md G3 (t541u) | ruling |
| D153 | Sub-lead grant is a page set. Matthew, Dec 8 2026, verbatim: "When prime assigns work to a sub-lead, it must give the pages already approved for it to work with. It can give pages already setup as well pre auth'd blanks it can use." Prima's reading: the grant is a page set that Prime assigns. It can hold existing set-up pages and pre-authorized blank pages (reserved addresses the sub-lead may initialize). Inside the set the sub-lead may draft, pack and issue. Anything outside the set is refused. The independent check, Prime signoff, close and publish-pack stay with Prime. Supersedes the Nov 29 "only Prime issues" part for granted page sets. Touches: D150; `docs/plan/SUB-LEADS.md` lines 26-27 and 73 (the "push to `packs`" line; named as line 72 in the task); pyramid spec `docs/spec/WF-SUBLEAD-PYRAMID.md` sections 3-4; Dec 1 ruling C8; frame pass 05.07. Not changed by this row: those texts are not edited. Open tension: pyramid Q4 (Nov 28) lets a sub-lead close its children; D153 keeps close with Prime. Raised, not resolved. | docs/design/WF-SUBLEAD-GRANT-01-2026-12-08.md | ruling |
| D154 | Page block 90.50.10.0430-0439 is reserved for the Grok Build sub-prime test (draft only). Matthew, Dec 8 2026, t791u, verbatim: "pick a block and reserve it." Prima picked 0430-0439 under band door 90.50.10.0400 after checking the door, `packs` and all 79 refs. It is a hand-written page set in the D153 shape, marked under construction. Powers are draft only, because the D153 grant (draft, pack, issue) is not built in wf. Prima packs and issues after Matthew reviews. Nothing is initialized in wf, and the door's face 01 is not edited. Open point for Matthew: 04xx is the Stage 1 band, and this block holds whole-Workshop planning (alternative: a new band such as 0800, which needs a person to start its door). | docs/plan/reservations/BLOCK-90.50.10.0430-0439-GB-SUBPRIME-2026-12-08.md; docs/plan/workorders/WO-GB-SUBPRIME-PLAN-01-2026-12-08.md; docs/checks/GB-SUBPRIME-TEST-01-2026-12-08.md | ruling |
| D155 | Page block 90.50.10.0445-0449 (5 pages) is reserved for the Cursor sub-prime's wf rewrite (draft only). Matthew, Dec 8 2026, t795u, verbatim: "I think 5 pages reserved is enough for this. It can prompt for more if needed." and "keep 5 but allow request for addition loops from you with reasoning and why. Then you record and if you agree you can auth it." Prima's reading: (1) the same agent first rewrites the wf design (phase A, stop for Prima's small check), then writes a change plan from today's wf (pin 1034432b) to the new design (phase B, stop again); no wf code and no change to the live pin. (2) Each phase has 5 loops. At the end of loop 5, if more are needed, the agent writes a request in its report (what is left, why, how many) and ends the run. Prima records the request and approves or refuses; no extra loop runs without her written approval. (3) The agent may also ask for more pages the same way. Same shape and limits as D154 (hand-written page set, draft only, nothing initialized in wf). Block chosen over 0440-0444 only because 0442 appears as an invented example in DEV-WORK-LAB-PAGES.md. Does not change D153, D154 or the Codex-2 0424 relabel work. | docs/plan/reservations/BLOCK-90.50.10.0445-0449-CURSOR-WF-REWRITE-2026-12-08.md; docs/plan/workorders/WO-CURSOR-WF-REWRITE-01-2026-12-08.md; docs/checks/CURSOR-WF-REWRITE-TEST-01-2026-12-08.md | ruling |
| D156 | A sub-lead (sub-prime) holds the working authority for its own page set from the moment Prime assigns it; it does not route steps back through Prima. Matthew, Dec 8 2026, t798u, verbatim: "A sub prime should already have it's authority it needs to do this work. This is what is breaking it. It should be able to complete the work in the pages, check the MPV of the goals. Then it comes back to yoyu. You waste resources when I run everything through grok bots." Prima's reading: (1) Inside its page set the sub-lead drafts, packs and issues (including publish-pack for those pages only), hands workers their prompts, has the work checked by a checker other than the builder, and checks the result against each page's goals and MVP. (2) It comes back to Prima once, when its page set is done (or truly blocked), with the proof; Prima then signs off and closes (axiom 9: no one closes their own build). (3) Until D153 is built into wf, the sub-lead runs the Prime-only wf steps for its own pages as proxy for Prime, writing "proxy for Prime under D156 (under construction)" in the reason or note; outside its page set it has no extra power. (4) Supersedes the "ask Prime to issue" step and the "sub-leads never push to packs / never publish-pack" lines in SUB-LEADS.md for granted page sets. Close and signoff stay with Prime. | docs/plan/SUBLEAD-WORK-LOOP.md; docs/plan/SUBLEAD-WORKER-PROMPTS.md; docs/plan/SUB-LEADS.md; docs/design/WF-SUBLEAD-GRANT-01-2026-12-08.md | ruling |
| D157 | A typo or mistake in a packed pass is judged by whether it blocks the work item. Matthew, Dec 8 2026, answering PAGE-0449 FC4/Q1, verbatim: "It really depends. We aren't going to waste resources, if a builder can do it's work it should note it the work item # so it can return what the typo was. When a typo is found, questions. Does it stop the work item #? If yes return and request a new pass. If no then it should just note it and continue on. mistakes happen, we just need to check if they are critical or not." Prima's reading: (1) the builder asks "does this stop work item N?"; (2) if no, it notes the item number and the typo in its return and keeps working; (3) if yes, it returns that item and requests a new pass; (4) there is no in-place re-pack. Supersedes the "always new pass" default for non-blocking typos. | docs/plan/cursor-wf-rewrite-0445-0449/PAGE-0449.md (branch gbtest/wf-rewrite-2026-12-08, 5f4bbb5b) | ruling |
| D158 | One lock covers the whole issue sequence (not one lock per wf step). Matthew, Dec 8 2026, answering PAGE-0449 FC5/Q2: "yes, one lock covers the whole issue sequence". The command shape is left to the wf change plan (C16). | docs/plan/cursor-wf-rewrite-0445-0449/PAGE-0449.md (branch gbtest/wf-rewrite-2026-12-08, 5f4bbb5b) | ruling |
| D159 | Lighter checks are allowed for small work now. Matthew, Dec 8 2026, answering PAGE-0449 FC6: "allow lighter checks for small work now". Prima's reading: this replaces the "full ceremony until seated" default; what counts as small and what the lighter check is go into the wf change plan for Matthew to see. A check is never skipped entirely (axiom 9). | docs/plan/cursor-wf-rewrite-0445-0449/PAGE-0449.md (branch gbtest/wf-rewrite-2026-12-08, 5f4bbb5b) | ruling |
| D160 | Add a Prime-only `unclaim` command to free a stuck claim, with a logged why. Matthew, Dec 8 2026, t807u, answering PAGE-0449 Q8 card ("Yes, Prime-only with a logged why"): "Yes". Prima's reading: only Prime may run it (no sub-lead proxy, per Matthew's "Prime-only"; corrected same day after the build check); the why goes in the log; pack 0447-05.09 may now be issued. | docs/plan/cursor-wf-rewrite-0445-0449/PAGE-0449.md (branch gbtest/wf-rewrite-2026-12-08, 2a1e0114) | ruling |
| D161 | The workflow pin moves from 1034432b to f8ae3863: the D153-D160 wf rewrite (15 packs, PR #10, branch gbtest/wf-build-2026-12-08), landed by fast-forward of `workflow`. Proof: full cargo test green, independent checker build check, 99/99 scratch rollout steps. Note: the old wf at 1034432b cannot read a page after the new wf has written to it (one-way per page). Director yes on Dec 8 2026 (card t807s3739: "Pin: yes, land PR #10 and move the pin"). | docs/plan/cursor-wf-build/REVIEW.md (workflow, f8ae3863) | ruling |
| D162 | Axiom cites on a (why) use axiom **number** (D17 / Axioms.md). A cite is **optional** and used only when the axiom would change the outcome. Axioms narrow intelligence to solve a problem; they are not a required stamp on every why. Matthew t885u, Dec 12 2026, 12:05 PM CST. | docs/design/DECISION-REVIEW-2026-12-12.md A1; docs/spec/Axioms.md:5 | ruling |
| D163 | On a successful work item, skip the requests line. A request exists only when the worker cannot complete the task, or needs more permission or authority. Matthew t885u, Dec 12 2026, 12:05 PM CST. | docs/design/DECISION-REVIEW-2026-12-12.md A2 | ruling |
| D164 | `gap` means a **known gap**: missing that is outside the task frame and left alone on purpose, with an optional note of which stage should complete it. Matthew t885u, Dec 12 2026, 12:05 PM CST. Open assumption: old “your why missed Y” critique is not a gap (Prima assumes request or note). | docs/design/DECISION-REVIEW-2026-12-12.md A3 | ruling |
| D165 | A **reason** is a plain explanation and needs no axiom. An **issue** is a problem found even on a successful job. Matthew t885u confirmed, Dec 12 2026, 12:05 PM CST. | docs/design/DECISION-REVIEW-2026-12-12.md A5 | ruling |
| D166 | `workstation` is the new branch that carries the new version (t885u: "New branch /workstation"). Keep the existing `workstation` branch cut from wf tip `c5be1ad7`. Prima assumption that this tip reading is right. | docs/design/DECISION-REVIEW-2026-12-12.md A6 | ruling |
| D167 | Workstation is the new version built from wf: a guided CLI for models to follow and complete work. Next build uses the grammar walk (Dec 11 pack-why); no “why are you taking this job”. Matthew t885u, Dec 12 2026, 12:05 PM CST. | docs/design/DECISION-REVIEW-2026-12-12.md A7 | ruling |
| D168 | The product binary and user-facing text say **workstation** now. Matthew t885u ("Now."), Dec 12 2026, 12:05 PM CST. | docs/design/DECISION-REVIEW-2026-12-12.md A8 | ruling |
| D169 | Workstation runs a template; the pack comes from that template. A model gets face 01 only by requesting it. Results return to face 05 via tails and never become a new faced page. No field-line-to-face map. Matthew t885u direction; t886u confirms reading, Dec 12 2026, 12:07 PM CST. | docs/design/DECISION-REVIEW-2026-12-12.md A4 | ruling |

## Axioms

| # | Decision | Sources | Status |
|---|---|---|---|
| D117 | The nine axioms, with their numbers and order. | Axioms.md:13-29, decisions.md:533-548 | spec |
| D118 | Cite grammar: a dot orders, a comma splits, and only 3 takes M, P or C. `7.8` is not `8.7`. | Axioms.md:5-7, decisions.md:558-566 | spec |
| D119 | The cold set before a write is `1.7.8`. | Axioms.md:9, decisions.md:564 | spec |
| D120 | Every piece of work has a lead. | Axioms.md:17, decisions.md:568-570 | spec |
| D121 | A 01 card is the packed form of its 04 card. | decisions.md:575 | spec |
| D122 | Lineage is kept with the page, on faces 00 and 08, by the compute. | decisions.md:577-582, seqAddr.md:157 | spec |
| D123 | Nothing is promoted without a hostile pass from another view. | Axioms.md:29, decisions.md:586-590 | spec (identity of the view: O1) |
| D124 | The axioms' page number and face names. | decisions.md:598, Axioms.md:3 | open (O10, O27) |
| D125 | The axioms are the shape, and seqaddr is the geometry. | AGENTS.md:27, Design.md:53, kernel-design.md:15 | spec |

## Proposals still waiting (E9)

| # | Decision | Sources | Status |
|---|---|---|---|
| D126 | A concordance (word to page). | decisions.md:606 | open (O18) |
| D127 | Face 05 task and ticket split, and patch and strike. | decisions.md:604-605 | open (O44, O45) |
| D128 | Link kinds, owner class, note fields. | decisions.md:609-611 | open (O36, O8, O37) |
| D129 | Does the kernel steer routing, or only hold agreements? | kernel-design.md:153-162 | open (O31) |

> **Not counted, Nov 30 2026 (Prima):** the core design proposal `WORKSHOP-CORE-DESIGN-2026-11-30.md` (one writer, guardian gate, template book, sign-in through the clerk) is waiting for Matthew. It has no D-number yet and is not in the totals below. It would touch the "Books and compute" and "Workflow loop" rows if seated. Since then, Matthew ruled (t743u, 5:45 PM EST) that the template book is a new book separate from the work book; see the design's "Prima notes". Also recorded in those Prima notes, and not given index D-numbers: D2 confirmed (6:34 PM EST); N14 (t746u, checks on face 02); and D8-D10 from N16-N18 (t750u). Status stays proposal, not seated. The design's D8-D10 are not these index D-numbers.
>
> **Dec 1 2026, 1:03 PM EST (12:03 PM CST), widget t765s3441 (Prima):** Claude's v16 was reviewed against our decisions (`docs/plan/CORE-DESIGN-v16-REVIEW-2026-12-01.md`). Matthew ruled on the eight conflicts. These are rulings on that review. They do not seat the design, and they are not given index D-numbers (Claude's CD-D11–CD-D50 would collide with the rows above). v16 stays a proposal, not seated. In short: (C2) a worker sees only its assigned book; lead access is decided later; (C3) during construction the lead (Prima) may register, later an automated compute process; (C4) drop Claude's page 0010 registry, face 00 stays the registry (R19, R25, R36); (C7) build one read-only secret check before the clerk's first write; (C8) key store is later, close and publish-pack stay Prime-only, key hashes never go in an export; (C9) keep the GitHub mirror, Claude's D47 is overruled, sign-in Q6 stands; (C12) some fields lock, some can be edited, every change is tracked like Google Docs (Prima's reading of how this fits R30, R32 and R34 is in the review, not a rewrite of those rulings); (C14) cloud Groks must be able to sign in, first server test runs on Matthew's PC when it is on.
>
> **Dec 1 2026, 1:58 PM EST (12:58 PM CST), widget t766s3450 (Prima):** Claude's v17 was reviewed (`docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md`). Matthew answered N-1 and N-2. These are rulings on that review. They do not seat the design, and they are not given index D-numbers. v17 stays a proposal, not seated. (N-1) Move the tunnel out of CD-D58 into its own proposal (S3). Matthew picks the tool, free only, and no account is made without his yes. (N-2) Build a thin per-builder key first. Only a hash is kept, and it is never exported. Cloud sign-in stays off until that thin key exists. This adjusts the Dec 1 1:03 PM EST ruling 5 / CD-D55 ("key store later") for the cloud test only. The full key store stays later. N-4 uses Prima's wording (he did not ask for a single list): the user list is open fields on face 00 of the book's page 0000; NN00 stays the band's assignment list.
>
> **Dec 3 2026, 10:39 AM CST (11:39 AM EST), widget t770s3475 (Prima):** Matthew approved the four C1-C4 changes to the seated-05 template from the Hemi Wars trial record. That shape is **D130**, in the Workflow loop table. The template itself remains a proposal, not seated. The candidate master is not seated.

> **Dec 8 2026, 9:30 AM CST (10:30 AM EST), card t776s3510 (Prima):** Matthew answered the five clashes in `docs/plan/V17-RULINGS-TO-CONFIRM-2026-12-07.md`. They are D138-D142 in the Workflow loop table. v17 itself is not edited. One open point: D139 says "make it work first". The Dec 1 ruling t766s3450 says cloud sign-in stays off until the thin key exists. Whether D139 also lifts that for cloud is not stated; raise it before any cloud sign-in.

> **Dec 7 2026, about 1:50 PM CST (2:50 PM EST), card t776s3502 (Prima):** Matthew answered seven decisions from `STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md`. They are D131-D137 in the Workflow loop table. None of them seats anything.

## Totals

Counted from the tables above. "spec + ruling" (D48) counts as spec.

- **spec:** 88
- **ruling:** 27
- **open:** 37
- **all:** 152

A spec row with an open part in brackets counts as spec. That part is asked in OPEN.md.
