# Why collector: what I read first

State: notes, not a ruling. By Prima's fire-sale worker, Thu Dec 10 2026.
Base: `prima/build` at `97c6309af4b7995376455df3591ea1a86e78a019`. That tip matches `origin/prima/build` after a fetch.
Newer rows in `docs/design/DECISIONS-INDEX.md` win over older docs when they clash.

These notes are phase 1. They pin what the later design has to obey. They do not choose a store.

## The job, in the repo's own words

`docs/spec/AGENTS.md` asks for a store of whys. A why is the reason to do something. A finished spec is a recipe, and a recipe can rot. If the why is kept, a rebuild is possible. A person must be able to check the store. The same file says to give storage options, and to record why each choice was made.

Matthew's ask for this run matches that file. The Librarian knowledge base should keep reasons, not recipes. The store should be searchable. A background compute should look up important words as he types and build a connect web. The plain pages stay readable. The language is Rust, which he can build and change. Python is out. Design the ideas and the modules before building. The smallest idea is then spiked, not wired into wf.

## Pins

| What | Where | What it fixes for this job |
|---|---|---|
| Nine axioms | `docs/spec/Axioms.md` | The comparison table in phase 3 |
| Face jobs | `docs/spec/seqAddr.md` section 5.1; index D24 | 01 law, 02 schema, 03 operate, 04 why, 05 tasks, 06 notes, 08 map |
| 04 is the why | seqAddr 5.4; index D32, D34, D121 | A 01 card is the packed form of its 04. The why line and the body are for a person |
| 08 is the map | seqAddr 5.1 and section 7; index D40, D54, D55, D56 | Written links, both ways. Direct links are the truth. Lists walked from them are derived |
| How 08 is stored | decisions C4; index D40, D128; `docs/design/OPEN.md` O36 | Open. Do not invent link kinds |
| Derived, never drafted | `docs/spec/format.md` section 3.3; index D78, D83 | An index or a web built from pages is a view. It is not a face to seat |
| Dictionary is only an index | index D64; `docs/spec/brands.md` | Page 0012 points at brand cards. It does not hold the meaning |
| Concordance | index D126; OPEN O18 option B | Word-to-page is a proposal. It is not seated |
| Important words | index is silent; ruling R11 in `docs/spec/DIRECTOR-RULINGS.md`; `crates/ask/src/lib.rs` | A few key words, plus small linking words. Filler is dropped |
| Word screen | `app/app/words/page.tsx`; `app/components/WordBox.tsx` | As he types, brand words light up. The screen then asks for `/links`, which is the written map |
| Language | index D90; `docs/spec/format.md` section 5 | Core and compute are Rust. The app is TypeScript. The old Librarian tools were Python (`docs/review/CODEX-LIBRARIAN-TOOLS-REVIEW.md`) |
| Plain bytes | index D04 | Printable ASCII plus newline. Anything else is damage, reported, not repaired |
| Speed | index D136 | Under 10 ms is a later target. Functional first |
| One compute writes | index D85 | Reads are open. This spike must not write a book |
| Brand cards and 04 | R15 says a brand card needs no 04. Index D32 still says every 01 or 02 card has a 04. OPEN O17 still asks | Not resolved here. See the clash note below |

## Faces, for this job only

- **01 law.** Short cards a model can use. Not the store of the reason.
- **02 schema.** Templates and exact steps. This is the recipe. It rots if the why is lost.
- **03 operate.** The menu the compute runs. The dictionary lives here, and it is only an index.
- **04 why.** Long form, for a person to read. The `why:` line is the sentence the collector must return. User pages may be mostly 04 (D34).
- **05 tasks.** Passes and what was learned. Useful to search. It is not a substitute for a 04 line.
- **06 notes.** A model's session notes. Same: searchable, not the why of the page.
- **08 map.** The connect web that is lawful: a written link and its back-link. A word match is not this (axiom 8).

## Axioms the designs will be scored against

1. **Authority.** The live page is the record. A derived index does not outrank it. The spike does not write.
2. **Fractal.** Same shape at every size: pages in, a view out. Do not copy a parent rule into a second law. The ask word lists are a reading, not a new list to seat.
3. **Leads.** The person decides what a link means. The model may suggest. The compute may index and refuse a bad byte. A lead is not authority.
4. **Why.** Return the written `why:` line. If it is missing, say so. Do not invent one.
5. **Frame.** This run designs and spikes a reader. It does not seat a page, edit wf, or close O36.
6. **Lineage.** The pages are the line. The index is not a new step. Travel by written links, not by what matches.
7. **Missing.** A page with no 04, a one-way link, and an unknown word stay missing. Absence does not start a repair.
8. **Connection.** A lawful link is written, both ways, or inherited by the address. Two pages that share a word are not connected by that match.
9. **Trial.** The spike is untrusted until another view tries to break it. It is marked as a spike.

Cold set before a write is `1.7.8`. This run writes only notes and a scratch tool. It does not write a book, so it does not take a seat.

## What already looks up words

R11 (`docs/spec/DIRECTOR-RULINGS.md`): most people use a few important words. The compute pulls those words out, matches them, and hands back 1 to 3 pieces, or asks for more.

`crates/ask` does that for common questions and brand cards. It is pure Rust. The word lists and the weights are marked provisional. Filler words drop. Key words count more than linking words and question words.

`WordBox` waits a short beat, then looks each typed word up as a brand. If a brand hits, it loads that page's links. That is a connect web of written links, not a web of shared whys. It does not show a 04 `why:` line.

So the hole is: typed words should find pages by what those pages are about, and the answer should be the page's why, which a person can open and read. The web drawn from shared words must stay a suggestion. The written 08 map stays the map.

## Clash I will not close

R15 (Director, "No") says a brand card on face 01 does not need a 04 card. Index D32 still says every 01 or 02 card has a 04 with a `why:` line and a body. OPEN O17 still lists both. The index does not mention R15. I will not pick a winner. The spike can report a missing 04 as a hole. It will not refuse the page, and it will not write a why into it.

O36 (how the compute stores face 08) and D126 (a concordance page) stay open. None of the three designs seats either one.

## Framing (t813u)

Hardening stays as ideas in the design report. This run does not build locks, guards, or sign-in. Index D139 and D142 already park keys until the design works. The spike has no network and no token.
