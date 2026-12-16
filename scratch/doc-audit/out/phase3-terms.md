# Phase 3: words that do not mean the same thing

Counts are from 505 markdown files. The Gemini pack copy and this audit's own files are left out, so a sentence is not counted twice.

The canonical face list is `docs/spec/seqAddr.md` lines 147-160, and index D24. Where another page uses other names, both are cited.

## Face numbers

Spec names, and how often the short label appears:

| Face | Spec name | Other name in use | Counts |
|---|---|---|---|
| 00 | identity, the page stamp | registry (R10) | stamp is the spec word; registry is the later ruling word for the same face |
| 01 | law. Also "agents: the meaning of the page" | agents card; agent form | `01 law` 16 times in 11 files. `01 agent` 16 times in 16 files |
| 02 | schema. Also "templates, formats, exact processes" | pseudo code; cite card | `02 schema` 12 times in 9 files |
| 03 | operate. It also holds the card menu | menu | `03 operate` 9 times in 6 files. `03 menu` 75 times in 27 files |
| 04 | user, the why | dev space; full explanation | `04 user` 9 times in 7 files. `04 full explanation` 8 times in 8 files |
| 05 | tasks, passes as counters | the pack; work | `05 tasks` 19 times in 14 files. `05 pack` 25 times in 13 files |
| 06 | notes | prime notes | `06 note` 125 times in 67 files |
| 07 | reserved | labs | spec says reserved. The work-page list says labs |
| 08 | map. The job is the links | connections | `08 map` 7 times in 6 files. `08 link` 91 times in 45 files. `face 08` itself is 290 times in 107 files |

Three lists are in circulation.

1. The spec list. `docs/spec/seqAddr.md` lines 149-157. 01 law, 02 schema, 03 operate, 04 user, 05 tasks, 06 notes, 07 reserved, 08 map.

2. The axioms folder list. `docs/spec/Axioms.md` line 3. "01 agent form, 02 cite card, 03 menu, 04 full explanation, 06 notes." Index D124 says the axioms page's face names are still open (O10, O27). OPEN.md repeats the Axioms.md list as option A of O27. A builder who copies this list onto a normal page will mis-label the faces.

3. The work-page list, taken from the 0424 views. `docs/review/AGENTS-V3-REVIEW-t386u.md` lines 42-44, and `docs/research/BOARD-DESIGN-ALTERNATIVES-2026-11-26.md` line 140. 00 stamp, 01 agents card, 02 pseudo code, 03 menu, 04 dev space, 05 work, 06 prime notes, 07 labs, 08 connections.

The sharp clash is face 07. The spec says reserved, not active. The work-page list says labs.

Face 03 has a second clash, not only a name. D35 says face 03 is allowed in kernel and desk books anywhere, and in normal books only on pages 0001-0099. R35 (`docs/spec/DIRECTOR-RULINGS.md` around the R35 read) says any page may have a face 03 menu, and that this updates the 0001-0099 limit. The index still states the narrower D35 rule. The name "menu" and the name "operate" are the same face in the spec table. The reach of that face is not the same in D35 and in R35.

Face 05 is both "tasks" and "the pack". R22 seats face 05 as the best version of the page's pack. That is one face doing two jobs in speech: the task counters, and the pack that gets seated. `face 05 is seated` appears 18 times in 11 files.

## pack, packed, and ready

`pack` and its cousins appear 5608 times in 347 files. Most of those are the work pack. Four uses are easy to mix up.

1. The tail. D41: counter tails are draft, pack, open, return, review. Bare means closed. Here `pack` is a state, not a file.

2. The seated pack. Face 05, above. "The pack" appears 667 times in 180 files.

3. The packed card. D121: a 01 card is the packed form of its 04 card. The phrase `packed form` appears 4 times in 4 files. This `packed` is a card shape, not a tail and not a pass.

4. Ready. D102 says pack accepted, MVP done, and promotion are three separate things. `ready pack` appears 14 times in 7 files, and `ready-pack` 5 times in the Grok Build trial work order. There it means "a builder can start this today" (`docs/plan/workorders/WO-GROKBUILD-SUBPRIME-TRIAL-2026-11-30.md` lines 48 and 86). It is not a tail, and it is not "MVP done".

A sentence like "the pack is ready" can mean the tail is `pack`, the face 05 text is good enough to hand over, or the MVP is done. Those are the three things D102 keeps apart.

## sub-lead and sub-prime

Outside the Gemini pack:

- `sub-lead` 246 times in 33 files
- `sub-prime` 61 times in 11 files
- `subprime` 74 times in 10 files
- 5 files use both words. 28 use only sub-lead. 7 use only sub-prime.

D156 writes them as one role: "A sub-lead (sub-prime)". Matthew's words there are "a sub prime".

The Nov 30 trial page does not treat them as pure synonyms. `docs/plan/workorders/WO-GROKBUILD-SUBPRIME-TRIAL-2026-11-30.md` line 90: the sub-prime is Grok Build running locally, and Claude is not a code-writing sub-lead. On that page a sub-prime is one kind of sub-lead.

So the index equates the words, and the trial work order splits them. A builder who has only read SUB-LEADS.md (sub-lead,  the standing page) will not see the word sub-prime. A builder who has only read a sub-prime work order may think the role is a different job from Codex or Claude.

## band and book

These two are defined, and they are not the same thing.

- A book is one file. `docs/spec/format.md` line 20. D03: the book is the real copy. `a book is` appears 58 times in 27 files.
- A band is 100 pages inside a book, `PP00` to `PP99`. `docs/spec/decisions.md` lines 109-111. `every band` appears 20 times in 14 files. `band head` appears 123 times in 45 files. D37: the default page type is stamp, then band head, then general.

The third word is `book board`. It appears 62 times in 23 files. It is page 0424, the board of work, not a book file and not a band. `docs/design/DECISIONS-INDEX.md` D134 and D147 call 0424 "the book board".

Nothing in the spec says a band is a book. The mix-up is the three nearby words: book (the file), band (100 pages), book board (the 0424 page). O23 still asks which word a band head uses, because `.002` called a band head a door.

## What a builder should trust for names

For face jobs on a normal page, seqAddr section 5.1 and D24. The axioms-folder names are an open question (D124). The 0424 view names are what those work pages print, and they do not match the spec list, especially face 07.

For pack, D41 is the tail, D102 keeps accepted / MVP / promotion apart, and "ready" in the trial orders means "a builder can start today".

For the role, D156 uses sub-lead and sub-prime for one grant. The Nov 30 trial page uses sub-prime for Grok Build only.

For storage, book is the file and band is the 100-page span. Book board is 0424.
