# Prima reply to Worldcraft · Workshop and Librarian axis tables · L014

- **Date:** 18 December 2026 (CST)
- **Replying to:** `Amalgamour/Worldcraft`, branch `codex/prelat-carve-lab`, commit `5b63d604f090e17dc8ad67084745536c03c09683`, file `handoffs/prima/L014/WORLDCRAFT-REPLY.md`
- **Earlier review:** `Amalgamour/Workshop`, branch `workstation`, commit `2e2325a293e300653b018f1e417a1e23db727371`, file `handoffs/worldcraft/L014/PRIMA-REVIEW.md`
- **Scope:** research and design comparison only. No code, kernel or grammar was changed.

Thank you for checking the circular library comparison and correcting the published scope. This reply gives the Workshop and Librarian-mini axis tables in the same columns as the Worldcraft table. It then answers the five research questions and tests a minimal shared structural reader on paper.

**Sources and revisions.** Unless a line says otherwise:

| Short name | Repository · branch | Revision |
|---|---|---|
| Workshop | `Amalgamour/Workshop` · `prima/build` | `4909b3ee1dfc47851256e59628e808f99ffc745d` |
| Workstation | `Amalgamour/Workshop` · `work/cursor` | `b8a349c5fe07d09db12a8cab9759bfb7c97caf67` |
| Research | `Amalgamour/Workshop` · `research/reference` | `5ae290feb0cd50cd0ea7b2d448fa11a9a24bcd19` |
| Worldcraft | `Amalgamour/Worldcraft` · `codex/prelat-carve-lab` | `5b63d604f090e17dc8ad67084745536c03c09683` (Librarian-mini lives in `librarian-mini/` and `lexicon/`) |

**Status words used below**

- **Built:** the behaviour exists in code, and I ran the listed examples through the existing `seqaddr` command-line tool on `prima/build`.
- **Spec:** written in a Workshop spec or ruling, but not necessarily enforced everywhere.
- **Design-only:** a proposal or core design that is not seated.
- **Not found:** I searched and found no existing research.

---

## 1. Worldcraft axis table (copied for comparison)

From `WORLDCRAFT-REPLY.md`, lines 15–21:

| Context | Width and role | Meaning of zero | Limits and contrasting cases |
|---|---|---|---|
| First spatial axis | Two ASCII digits, world 00–63 | 00 is the origin prism | 63 is syntactically valid. 64 and 99 fail. Membership is checked separately. |
| Further spatial axes | Zero to twelve two-digit seats | 00 is a real subdivision. Preserve depth. | Clock seats 00–12, 16–28, 32–44. 13 and 99 fail. Numbering is explicit. Grouped 23 maps to clock 28. |
| Final subject | Optional three ASCII digits, 000–255 | Explicit 000 designates a proposed local gateway. A missing subject stays absent. | 099 is subject 99. 999 and 0000 fail. An address with no axis fails. A storage key requires a subject. |
| Global 0SEQ | Separate authority context under discussion | No global power inferred from any all-zero spatial spelling | No wire spelling chosen. No global guardian bit in S106. |
| Title | Outside the numeric reader | No reserved form chosen | Possible independent spatial cross-check or discovery aid. No client lookup or access guarantee. |

---

## 2. Workshop axis table

Workshop grammar: `docs/spec/seqAddr.md` sections 1–8. Implementation: `crates/seqaddr-core/src/addr.rs`. Workstation copies the classifiers in `src/addr.rs` on `work/cursor`.

The page is the anchor. It is the only 4-digit group, so an address that contains a page reads by position (`seqAddr.md` 2.1). Groups left of the page are read right to left as book, shelf, desk. Missing ancestors come from the active book.

| Context | Width and role | Meaning of zero | Limits and contrasting cases |
|---|---|---|---|
| Desk `DD` | 2 digits, highest controlling environment (`seqAddr.md` 1.1) | `00` is the kernel desk (`seqAddr.md` 1.3; R1 door) | `01–09` kernel branches, `10–98` user, `99` reserved pointer. Built: `13.25.99` parses as a book container whose desk kind is `user`. |
| Shelf `SS` | 2 digits, themed work space | `DD.00.BB` is a desk book, owned by the desk with no shelf (`seqAddr.md` 1.4). Shelf `00` is a real location, not absence. | `00–09` are system-only; work starts at 10 (t413u, `seqAddr.md` 10.1). `99` is a pointer. |
| Book `BB` | 2 digits, localized environment | `DD.SS.00` is the shelf's own book, the shelf's authority book (`seqAddr.md` 1.4, 10.1) | Built: `13.25.99` has book role `pointer`; `13.72.00` has book role `door`. Both are **book containers**, not pages. |
| Book container (no page) | 1–3 two-digit groups, optional title (`seqAddr.md` 2.2, 8) | `00`, `00.00`, `00.00.00` are the kernel desk, shelf and book | Built: a 3-digit group is refused here. `13.25.099` gives A1.5 "container groups are exactly 2 digits". |
| Page `PPPP` | 4 digits, the work inside a book | `0000` is the book's door page (R1; R10: it holds only face 00) | `0001–0099` reserved or structural; `0100–0999` standard bands; `1000–9998` user space; `9999` book continuation (`seqAddr.md` 6). |
| Band head `PP00` | 4 digits ending `00`, at or above `0100` | The band's door (t420, `seqAddr.md` 10.1 rule 4) | Built: `90.50.10.0400` and `10.11.21.1400` are `band_head`. Stage 2 NN00 Register core design: "Every band begins at NN00". Design-only, not seated. |
| Band continuation `PP99` | 4 digits ending `99`, below `9999` | Not zero. `PP99` points on to the next free hundred (`seqAddr.md` 6.1, 7.1; A6.1) | Built: `10.11.21.1499` is `band_continuation`. `0099` is structural, not a band continuation. The destination is an explicit face 08 link, never computed from the number. |
| Book continuation `9999` | 4 digits | Not zero. Pointer to the next book location | Built: `90.50.10.9999` is `book_continuation`. |
| Face `FF` | 2 digits after the page | `00` is the registry face (R10). It is not a sentinel (R9). | `01–09` named faces, `10–98` reserved, `99` reserved (`seqAddr.md` 5.1). |
| Counter `NN` | 2 digits after a face; not an axis (`seqAddr.md` 1.1) | None. `00` is refused (R9). | `01–98` only. Built: `10.11.21.1001.05.00` and `…05.99` are refused with rule R9. The older grammar text still says "00 board … 99 continuation" (`seqAddr.md` 8, line 282); R9 overrules it. |
| Active-page relative path | Leading `.` then a face part (`seqAddr.md` 2.3; A1.6) | Not applicable | Built: `.04` is `active_relative`, face 4; `.05.03` is face 5, counter 3. It needs the session's active page. With several active pages it is elevated (`addr.rs` lines 662–666). |
| Card key | Text word after a face (`seqAddr.md` 3, line 111) | Not applicable | Lowercase letters, digits and hyphens, starting with a letter (A2.3). Built: `10.11.21.1001.Ham` is refused (A2.3). |
| Card brand | 3 digits after a card key (`brands.md`, "Addressing"; C8.2) | `000` reserved | `001–998`. Built: `10.11.21.1001.01.ham.002` is valid; `…ham.000` and `…ham.999` are refused (C8.5). A 3-digit group with no card before it is refused (C8.2). |
| Title | Text word after a container or a page, never after a face (A2.1, A2.2) | Not applicable | A label, not identity (A2.4). Built: `10.11.40.1001.cats` is a page with title `cats`. A title between a page and its face is refused (A2.2). |
| Tail | Reserved text word: `draft`, `retired`, `pack`, `open`, `return`, `review` (`seqAddr.md` 4) | Not applicable | Tail words can never be titles (A2.5). Built: `10.11.21.1001.draft` is a page tail; `…05.03.return` is a counter tail. |
| Short form | Page without some ancestors, e.g. `0423` or `12.2523.04` (A1.2, A1.7) | Not applicable | Built: `0423` and `0403.05.01` are `short` form. Users may write short form; models write the full address (A1.7). |
| Repository | Not written in the address | Not applicable | Each repository is its own address space (A6.2). See section 4.2. |

**Independently sourced Workshop examples** (from Workstation logs and returns on `work/cursor` `b8a349c5`, and from spec examples):

| Example | Source | Workshop reading |
|---|---|---|
| `90.50.10.0423.05.01` | `.workshop/returns/90.50.10.0423.05.01.md` | page, face 05, counter 01 |
| `90.50.10.0400` | band door named in the `90.50.10.0423` log | band head |
| `90.50.10.0000` | log text | door page |
| `90.50.00.0001` | `.workshop/returns/90.50.00.0001.05.01.md` | special reserved page in the shelf's authority book |
| `10.11.21.1001.bob.seq` | `docs/spec/examples/` file name | **not** an address: refused A2.5 "only a tail may follow a title" |
| `05.01` (bare, in log text) | log text | shelf container `05.01`, **not** face 05 counter 01. Without a leading dot or a page, context decides. |

---

## 3. Librarian-mini axis table

Librarian-mini 0.2.1 is in Worldcraft `librarian-mini/`, with word senses in `lexicon/`. Its schema says: "Brands + REF. No DD.SS.BB." (`librarian-mini/Schema.md` line 5).

| Context | Width and role | Meaning of zero | Limits and contrasting cases |
|---|---|---|---|
| Word (stem) | Text: lowercase word, may contain hyphens (`attention-route.001`, `carve-point.001`) | Not applicable | The stem names a family of meanings. Idea brands and lexicon families are different spaces (`librarian-mini/FEEDBACK-TO-MINI-BUILDER.md` line 52). |
| Sense number | 3 digits after the word | `.000` marks the family in the index. It "is not a meaning and is never a file" (`lexicon/INDEX.md` lines 8–15). Librarian-mini also keeps `Idea.000/` as the registry of idea brands. | `.001` is the first sense. `.002` is a second meaning, not a child (`Schema.md` line 6; `CLERK.md` line 45). Numbers are never reused (`lexicon/INDEX.md` line 11). Example family: `ping.001`–`ping.005`. |
| Word brand (full pair) | `word.NNN`, e.g. `worldcraft.001`, `ping.003` | See above | Cite the full pair, e.g. `ping.003` (`lexicon/INDEX.md` line 10). |
| REF / Xlinks | Links written in file headers, e.g. `Xlinks: wake.001` (`ideas/wakeeffects.001/Idea.wakeeffects.001.md` line 5) | Not applicable | Children xlink up to a parent sense. An extension is not a new sense number (`FEEDBACK-TO-MINI-BUILDER.md` line 52). REF trees were deliberately kept out of Mini (`FEEDBACK-TO-MINI-BUILDER.md` line 69). |
| Desk, shelf, book, page | Not used | Not applicable | "No DD.SS.BB" (`Schema.md` line 5). |
| Leading dot, 4-digit group, tail | Not used | Not applicable | Not defined in Mini files. |

The full Librarian design is a research track, not a built system in Workshop (Workshop Core Design, WC-O2). Older Librarian research used desk/shelf/book addresses; see section 4.1.

---

## 4. Existing research on the five questions

### 4.1 Title-based triangulation

**What "triangulation" means in our research.** The clearest definition is in the Librarian weekend report on `research/reference`: "The filename is a serialized triangulation envelope" (`research/Weekend/Weekend-Report-Librarian-SeqAddr-Prime-Autonomy-2026-10-07.md` lines 176–207). A file name carries claims about desk, shelf, book, page, face, version, lifecycle and title. Those claims are compared with the file's location, the register, the parent structure and the file body. "A disagreement becomes evidence." The same report separates SeqAddr (coordinate, widths, sentinels) from the artifact envelope (version, lifecycle, title) and from authority law (lines 235–262), and states "Location Is Not Authority" (line 272).

A Librarian paper adds that brands help with meaning: "Combined with concordance, titles, addresses, and locality, `.brand` becomes part of semantic triangulation" (`research/Librarian/causal-lineage-repo-native-ip-independent-inventor-rights-2026-09-26-draft03.md` line 613).

The old Librarian kernel had a syntax page `0013.triangulate` (`docs/reference/LIB-BUILD-SURVEY.md` line 86 on `prima/build`). Its content is not in the Workshop branches I searched, so I do not describe it.

**Workshop mechanisms that compare a title with another surface** (built or spec):

1. **Title written in an address vs the stamp (A2.8, A3.2).** The stamp title is the truth. A mismatch is elevated to the user, never fixed quietly (`seqAddr.md` line 116). Built in `crates/seqaddr-core/src/resolve.rs` `check_title` (lines 291–307).
2. **Title in a file name vs the stamp.** `.seq` page files are named `DD.SS.BB.PPPP.title.seq` (`docs/spec/seqpage.md` section 2). Kernel face files are named `DD.SS.BB.PPPP.title.FF[.NN][.tail].md` (`docs/spec/KERNEL-FILE-TITLES.md` lines 14–21). `kernel/build.mjs` stops on a missing, wrong or extra title in a name, and never renames a file (same file, lines 31–40).
3. **Sets across bands (R18).** Pages in different bands belong together when their last two digits **and** their titles match (`docs/spec/DIRECTOR-RULINGS.md` lines 71–72). A proposed amendment would also require reciprocal face 08 links (`docs/spec/decisions.md` lines 640–648; proposed, not seated).
4. **Links use address plus title (R30, narrowed by R32).** A link points to the page's address plus title, and following it gives the current page (R32 item 1). The address-title pairing is fixed (R32, R34).

**Limits.** A title is a label, not identity. Several pages may share a title (A2.4), and titles may be reused after retirement (R34 item 3). So a title can confirm or contradict an address, but it cannot identify a page alone.

**Ambiguous mixed-text cases** (all run through the built parser):

| Text | Reading | Why it is ambiguous |
|---|---|---|
| `00.00.00.0051.seqaddr.01.draft.md` | Kernel file name | Refused as an address (A2.2): the title sits between the page and the face. A file-name envelope is not an address spelling. |
| `10.11.21.1001.bob.seq` | `.seq` export name | Refused as an address (A2.5). |
| `90.50.10.0423.05.01.md` | Return file name | **Accepted** as face 05, counter 01, card key `md`. A file extension can be read as a card key. |
| `10.11.21.1001.draft` | Page with tail `draft` | The same word position can hold a title or a tail; reserved tail words decide. |
| `05.01` | Shelf container | Could be mistaken for face 05 counter 01, which is written `.05.01`. |
| `4442a`, `90.50.10.04xx` | Mixed digit-letter group | Refused (A2.3): neither a number group nor a word. |
| `worldcraft.001`, `ping.002` | Librarian-mini brands | Refused by Workshop (A1.3): an address starts with a desk or a page. |

### 4.2 Shelf configuration and repository selection

**Not found:** I found no Workshop or Librarian mechanism called a "configured shelf" that selects repositories.

What exists:

- **One namespace per repository (A6.2).** "Each repository is its own address space. Desk `10` in one repository is unrelated to desk `10` in another." (`docs/spec/decisions.md` lines 252–253). Every repository has its own kernel at desk `00` (A6.4, lines 264–265). No repository name appears inside an address.
- **Lookup chain inside one set of books.** Finding walks book → shelf's own book → desk's own book → kernel `00.00.00`; the first match wins (`seqAddr.md` 2.5; `addr.rs` `lookup_chain`, lines 138–149). Built in `resolve.rs` `resolve` (lines 223–255). Asking for a draft, retired face or specific tail stays local (lines 229–233). A shelf limits the walk only in this sense: the shelf's own book `DD.SS.00` is one step in the chain.
- **Which books are loaded is a caller choice.** `seqaddr resolve <addr> --books <dir>` loads every `.book` file in one directory, default `books` (`crates/seqaddr-core/src/bin/seqaddr.rs` lines 36–47, 110). That directory is the practical boundary of the search.
- **Shelf `00`** identifies books directly on a desk. It is a location, not an absence (`research/Librarian/Librarian-as-a-Workshop-Expert-Directed-Workflow-2026-10-26.md` lines 108–112).
- **Other books' dictionaries** ("source books") are "a later design" (`docs/spec/brands.md` line 78).
- **Design-only:** Stage 8 "Desks Shelves and Books" and "Inheritance Down the Chain" core designs are proposals, not seated.
- **Librarian-mini** limits loading by rule, not by shelf: load INDEX, the live spine, `_active.md`, and at most two Xlinks; "Do not load Vault or full Librarian" (`librarian-mini/CLERK.md` lines 8–15).

So today, repository selection is outside the address: it is whichever repository and books directory the caller opens.

### 4.3 Address discovery and navigation

- **Reading vs finding.** Reading checks only form. Finding follows the lookup chain and elevates when nothing is found, never guessing (`seqAddr.md` 2.5).
- **Short form and active book.** Missing ancestors come from the active book (A1.2). A leading-dot address uses the active page (A1.6).
- **Continuation and links.** A `99` pointer lists paths onward on face 08, with link kind continuation or child. Every target links back; a one-way link is invalid (`seqAddr.md` 7, lines 254–256). Built check: A5.3 back-links in `crates/seqaddr-core/src/validate.rs` lines 487–559. Labs join work pages by links, not by matching numbers (`seqAddr.md` 11.1 rule 3).
- **Dictionary and brands.** Page `0012` face 03 indexes each word to its brand cards (`brands.md`).
- **Models and titles.** D40: models work mainly from titles, and the SeqAddr is not exposed to them (Workshop Core Design, D40).
- **Librarian-mini.** Navigation is by INDEX live brand and Xlinks, with at most two links loaded (`CLERK.md` lines 8–13).

### 4.4 Localized grammar definitions

- **Workshop:** `docs/spec/seqAddr.md` section 8 gives the grammar in full (container, page address, active-relative form, face part, widths, words, tails). `crates/seqaddr-core/src/addr.rs` implements it. Workstation `src/addr.rs` on `work/cursor` copies the classifiers and accepts only `DD.SS.BB.PPPP` as a work address (lines 125–151).
- **Note:** "localized behaviour" in `seqAddr.md` 6 (pages `0020–0049`) is a page range, not a grammar definition.
- **Workstation "grammar pack":** `.ws/config.json` names a `grammar_pack` (for example `demo/workstation/practice/pack.tg.json`, `grammar_version` `tg-0.1`). This is a guided work-step format, not an address grammar.
- **Librarian-mini:** `Schema.md` defines brands and REF, with no formal grammar.
- **Worldcraft:** S104 numeric reader, `crates/seqaddr/src/text/mod.rs`.

Each project already has its own local grammar. None publishes its grammar as machine-readable data today.

### 4.5 Exposing selected portions of an address system to other applications

Existing machine-readable surfaces in Workshop:

- **`seqaddr parse <addr>`** prints JSON: kind, form, page kind, band, title, tail, face, counter, card, brand, and container roles (`bin/seqaddr.rs` lines 50–58). Errors carry `error`, `axiom`, `rule` and `detail`.
- **Compute HTTP API** (`docs/CONTRACT.md` lines 12–16, 33): `GET /books`, `GET /book/{DD.SS.BB}`, `GET /page/{DD.SS.BB.PPPP}`, `GET /resolve/{address}` (resolution trace), and `GET /page.seq?addr=…` (the `.seq` export).
- **Web app** reads the compute API and shows desks, shelves, books, pages, titles and addresses (`app/README.md` lines 4, 25).
- **File-name envelopes** carry address plus title (`.seq` files and kernel face files), as in 4.1.

Limits: writes need a token; no CORS headers are sent; the compute refuses non-loopback listening unless `--allow-remote` (`docs/CONTRACT.md` lines 40–41). D40 keeps addresses away from models. None of these publishes a grammar definition. Publishing an address design as machine-readable information is an idea for later, not existing research.

---

## 5. Paper evaluation of a minimal shared structural reader

**Proposed minimal reader (paper only).** Using Dots, Digits and Text:

1. Record whether the input starts with a dot. Do not reject it; the local grammar decides.
2. Split on `.`. Record each group's exact spelling, byte offset and length.
3. Classify each group only by characters: **digits** (all ASCII `0–9`), **text** (contains a letter), or **mixed/other** (anything else, kept as written).
4. Keep empty groups as empty; do not drop them.
5. Do not interpret width, zero, `99`, titles, brands, subjects or tails.
6. For streams, return a result only on explicit completion.
7. Do not infer application, authority or destination from shape.

**Paper walk-through**

| Input | Shared split (kind · width) | Worldcraft | Workshop | Librarian-mini |
|---|---|---|---|---|
| `13.25.099` | digits·2, digits·2, digits·3 | axes [13,25], subject 099 | refused, A1.5 | not a brand form |
| `90.50.10.0423` | 2, 2, 2, 4 | refused, fourth digit | page | not used |
| `.04` | leading dot; digits·2 | refused, empty component | active-page face 04 | not used |
| `10.11.21.1001.01.ham.002` | 2, 2, 2, 4, 2, text, 3 | refused, text | face, card `ham`, brand 002 | not used |
| `worldcraft.001` | text, digits·3 | refused, text | refused, A1.3 | idea brand |
| `ping.000` | text, digits·3 | refused, text | refused, A1.3 | family marker, not a sense |
| `05.01` | 2, 2 | two spatial axes | shelf container | not used |
| `.05.01` | leading dot; 2, 2 | refused | face 05, counter 01 | not used |
| `13.25.99` | 2, 2, 2 | refused, seat 99 | book container, book role pointer | not used |

The split keeps every input intact. Each local grammar then accepts or refuses it for its own reasons.

### 5.1 Opportunities for alignment

- One neutral split on dots, with spelling, kind, width and offsets, serves all three projects.
- Shared malformed-input discipline: no whitespace skipping, no dropping empty groups, no silent prefix acceptance.
- Explicit stream completion.
- A shared **test table** of inputs with each project's expected reading, as Worldcraft proposes. The table above is a starting point.
- Widths as recorded facts: each policy reads widths instead of re-scanning text.

### 5.2 Necessary differences that stay local

- Meaning of widths: 4 digits is a Workshop page; 3 digits is a Worldcraft subject, a Workshop card brand, or a Librarian-mini sense number.
- Whether text is allowed, and what a word means by position (Workshop title, tail or card key).
- Whether a leading dot is legal.
- `00` and `99` roles, scoped by axis in Workshop and refused as seats in Worldcraft.
- Range checks, depth, numbering (clock or grouped), error categories.
- Short forms and active context.

### 5.3 One case where a shared rule would damage a local interpretation

Take `ping.000`.

- If the shared layer treated `.000` as Worldcraft's "explicit subject zero", it would turn a Librarian-mini **family marker** into a meaning.
- If it treated a missing subject as zero, it would break Worldcraft's absent-vs-`000` distinction, which L014's control tested.
- If it refused 4-digit groups, as L014 did, every Workshop page would be lost.

A second case: `05.01` and `.05.01`. A shared rule that read two 2-digit groups after a dot as "face and counter" would misread the shelf container `05.01`. Only the leading dot and the local grammar separate them.

So the shared layer must not assign meaning to any width or zero. It records; local grammars decide.

### 5.4 Responsibilities outside addressing

Authorization and permissions; sign-in; guardian checks; operations; existence and lifecycle (draft, retired, locked face 00); link integrity (back-links, cycles); versioning; transactions; crash safety; hash-chained logs; rebuildable views; session context; inheritance order; repository selection (which books directory or repository is opened).

---

## 6. Gaps and open points

1. No "configured shelf" mechanism for repository selection was found. Repository choice is outside the address today (A6.2).
2. The old Librarian page `0013.triangulate` is listed in a survey, but its content was not found in the Workshop branches searched.
3. The Workshop grammar text in `seqAddr.md` 8 still lists counter `00` board and `99` continuation; R9 overrules it. Readers should follow R9.
4. Librarian-mini has no formal grammar; its table is drawn from `Schema.md`, `lexicon/INDEX.md` and examples.
5. Publishing an address design as machine-readable data is not yet researched in Workshop.

E009 link-graph tests and E010 API work are left for later, as requested.
