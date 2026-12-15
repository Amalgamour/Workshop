# Sequence Addressing in the Workshop: A Specification Reading

## Abstract

**Document class:** A source-bound synthesis paper on SeqAddr (sequence addressing) for Race 3, built only from the eight files in `SOURCE-LIST.md` at their pinned commits—not a spec change, not post-trial law.

**Draft status:** Trial/draft headers apply to some files (`seqpage.md`, `face00.md`, the lab) and open plan `7` to `SEQ-FILE-PLAN.md`; `seqAddr.md`, `SEQ-GUIDE.md`, `KERNEL-FILE-TITLES.md`, and `Axioms.md` are living specs—not uniformly header-marked `9`. Axiom **9 (Trial)** is cite discipline inside `Axioms.md`, not a file-status label.

Sequence addressing (SeqAddr) names multi-face pages across desks, shelves, books, and bands. Axioms are shape; SeqAddr is geometry. This paper synthesizes the eight pinned sources only; where a source marks draft or trial material, this paper says so.

## 1. Introduction

In the Workshop model, a *page* is not a single document. It is one logical unit that may expose many *faces*, each tailored to a different reader: agents, compute, or people. SeqAddr names those faces and their place in a hierarchy of environments. The introduction to `seqAddr.md` separates concerns cleanly: axioms in `Axioms.md` are the *shape* of lawful work; SeqAddr is the *geometry* of where material lives and how it is found.

That split matters in practice. Axiom chains attach through an `axioms:` field on a card or stamp; they cite concepts such as authority, missing, and connection (`1.7.8` before a write). They are not themselves addresses. SeqAddr, by contrast, fixes digit widths, reserved zeros and nines, and the upward finding chain from book to kernel. Mixing the two grammars—treating a one-digit axiom number as an axis, or writing a full address where an axiom cite belongs—violates the rules both documents state.

Several companion files are explicitly **draft** or **trial** (`9` in their headers or status lines—see `seqpage.md`, `face00.md`, the lab report). **Axiom 9 (Trial)** in `Axioms.md` is different: it is the ninth axiom’s warning that material has not yet faced a hostile pass; it is cite discipline, not a label on the axioms file itself. This paper describes what the eight pinned sources *currently* say, not what is guaranteed after review.

Readers approaching SeqAddr for the first time should keep two mental models in parallel. First, **containers** (desk, shelf, book) are themselves pages at `0000`, which makes the hierarchy self-similar—axiom 2’s fractal shape shows up directly in the address grammar. Second, **faces** split one page into parallel views of the same underlying work: compact law for agents, executable schema for compute, long-form why for people, counted passes for builders, and link maps for discovery. SeqAddr does not define the *content* of those faces; it defines how to name them, how to find them, and which tails mean a pass is packed versus open versus returned.

## 2. Five axes and the owner rule

SeqAddr defines five axes, highest on the left, dot-separated, with exact widths: desk `DD`, shelf `SS`, book `BB`, page `PPPP`, and face `FF`. A partial address like `4442.1` is invalid because face numbers are always two digits.

A counter `NN` (01–98) may follow a face. Counters are *not* a sixth axis; they attach only to faces. The board for a counted face is `FF.00`, listing every counter and its current tail. Counter **tails** include `draft` as well as the pack lifecycle tails (`pack`, `open`, `return`, `review`); bare counter means closed. Workflow state still lives only on counters, not on page- or face-level tails alone.

Reserved values repeat at every level:

| Value | Role |
| ----- | ---- |
| `00` / `0000` | The owner of the level above, itself |
| `01`–`09` / `0001`–`0099` | Reserved |
| `99` / `9999` | Pointer: look for the next location |

The **owner rule** makes `00` mean “this container’s own identity container.” Examples from the spec: `DD.00.00` is a desk’s own book; `DD.SS.00` is a shelf’s own book; `DD.SS.BB.0000` is a book’s identity page; `PPPP.00` is a page’s identity face; `FF.00` is a counted face’s board.

**Desks** partition namespaces. Desk `00` is the kernel (its book is `00.00.00`). Desks `01`–`09` are kernel branches materialized in a repository as needed. Desks `10`–`98` are user environments. Each repository is its own namespace with its own kernel.

**Identity** is always a page `0000` whose face-00 stamp carries the container’s title. A shelf is known through `10.11.00.0000`; a book through `10.11.21.0000`. Individual pages are identified by face `00`, which holds the page stamp (address, title, state). Other faces do not carry stamps.

## 3. Reading and finding addresses

### 3.1 Inference from the page anchor

The four-digit page number is the anchor for reading. Any address that includes it can be parsed by position:

```
[DD.][SS.][BB.] PPPP [.FF][.NN] [.title][.tail]
```

Groups to the right of the page are either `FF` or `FF.NN`. Groups to the left, read right to left, are `BB`, `SS`, and `DD`. Missing ancestors are taken from the *active book*. Thus in book `10.11.21`, the short form `4442.01` expands to `10.11.21.4442.01`, and `12.2523.04` becomes `10.11.12.2523.04`—book `12` comes from the address, not book `21` from the active context.

When no page appears, the address names a container from the desk: `21` is desk 21; `10.11` a shelf; `10.11.21` a book. A sibling book in short form goes through its identity page: `21.0000`.

A **leading dot** addresses the active page: `.04` is face 04 of whatever page is active; `.05.03` is counter 03 on face 05. If several pages are active, a leading-dot address is elevated to the user rather than guessed.

### 3.2 Short form versus full form

Users may write short form. Models must always write the full address and, when the user wrote short form, state it back—including **where it was found if inherited** from the active book, not only the expanded segments (`seqAddr.md` §2.4).

**Finding** is separate from reading. To resolve an address to stored material, search in order:

```
book → shelf's own book → desk's own book → kernel 00.00.00
```

The first match wins. Books follow the kernel live: anything not overridden locally is found in the kernel. If nothing matches, elevate to the user; never guess.

This discipline exists because the same short string can mean different full addresses in different active books. A model that silently picks one book when several are open would violate authority and connection axioms: the live record is wherever the finding chain lands, not wherever is convenient. That is why seqAddr assigns models the burden of full expansion and explicit inherited ancestors, while still allowing people the convenience of `4442.01` inside a known book.

### 3.3 Containers without titles in the path

Container addresses omit the page axis entirely until you need the identity page. That is why a shelf is `10.11` but the shelf’s titled identity stamp lives at `10.11.00.0000`. Kernel mirrors in `KERNEL-FILE-TITLES.md` extend the same idea to filenames: human-readable titles come from stamps, yet page `0000` files never embed a title segment in the name, preserving the special role of identity pages called out in A2.8.

## 4. Titles, tails, and cards

A **title** is a lowercase label (letters, digits, hyphens; must start with a letter) that may follow `DD`, `SS`, `BB`, or `PPPP`. Faces never have titles in the address grammar; a face is always `PPPP.FF` or `PPPP.FF.NN`. A word after a face is a **card key**, not a title—`10.10.11.1014.01.ham` names card `ham` on face 01.

Titles are labels, not identity. `4442` and `4442.timer` are the same page; several pages may share a title, which is why links and authority use addresses. In the **address grammar**, page `0000` has no title word after `PPPP` (A2.8), and kernel or `.seq` filenames omit a title segment on `0000` even when the stamp carries one. **Identity stamps** may still hold a container title in face 00—for example on book `10.11.21.0000` (`face00.md`: `title` on page 0000 names the container). Pages `1000` and up must have a title in the stamp; pages `0001`–`0999` may. The title in the stamp is truth; a title written in an address must match or the mismatch is elevated.

**Tails** encode state. On pages and faces: `draft`, `retired`. On counters: `draft`, `pack`, `open`, `return`, `review`; bare counter means closed. Workflow state lives only on counters. Desk, shelf, and book retirement show on the identity page, e.g. `10.11.21.0000.retired`.

**Cards** are `##` headings on faces, with keys in title form, unique per face (same key on two faces is the same card). Field lines follow the heading, then a blank line, then the body. Each card has a type—defaulting by face (`rule` on 01, `schema` on 02, and so on)—defined in the kernel. Cards and the page stamp may carry `axioms:` chains; citing axioms runs nothing and permits nothing.

**Brands** attach as three-digit numbers after card keys (`ham.002`). The dictionary at page `0012`, face `03`, counted, uses a fixed layout of sections (`seqAddr.md` §6). The addressing rule—that a three-digit group after a card key is a brand—is fixed in section 3.

Tail words are reserved and cannot be titles. That separation is what lets parsers distinguish `1523.05.open` (counter 05 in state open) from a page titled `open`. Workflow state on face 05 counters is therefore visible directly in addresses agents use when handing work between builders and reviewers.

## 5. The face model

Face numbers are standardized:

| Face | Role | Primary audience |
| ---- | ---- | ---------------- |
| 00 | Identity | Page stamp and registry |
| 01 | Law | Agents (compact cards) |
| 02 | Schema | Model or compute (formats, processes) |
| 03 | Operate | Compute (menus, authority hooks; mainly kernel and desk books) |
| 04 | User | People (why, long form) |
| 05 | Tasks | Working agents (passes as counters) |
| 06 | Notes | Models (one counter per session) |
| 08 | Map | Links and lineage |
| 07, 10–98, 99 | Reserved |
| 09 | Reserved in seqAddr | Listed “reserved, unassigned” in `seqAddr.md` §5.1 |

**Face 09 tension:** `SEQ-FILE-PLAN.md` (draft plan `7`, not seated law) proposes face 09 as the **page log**, with face 00 holding no log—Director answers folded into that plan’s plain summary and Step 8. `seqAddr.md` still reserves face 09 as unassigned. Until spec and plan converge, treat log-on-09 as design intent, not geometry settled in seqAddr.

Every page needs face `00` and at least one content face among 01–06 or 08. Draft faces count; a new page may start entirely as drafts. Retiring the last content face retires the page; the compute updates derived paths.

Face **04** pairs with every 01 or 02 card of the same key, explaining the law or schema to a person. Hard validation requires a `why:` line and body on 04 when 01 or 02 exists; softer findings flag copied bodies or missing keywords from brands. User-facing pages are mostly face 04; a 04 section may still host a brief 01 card for models and a 02 card when a concrete process is specified.

Stamp **`type`** values include `system`, `general`, `code`, `workflow`, `band`, and `pointer`. Types are defined in the kernel (`owner: kernel-only`) and inherited live. A type constrains which faces are required or forbidden, which page ranges apply, who may write, and whether drafting applies. Resolution order is stamp type, then the band head’s default, then `general`. Changing type is not a casual rename—it goes through drafting and review—so addresses stay stable while semantic role evolves in the stamp.

Face **03** is operational: menus and authority hooks used heavily in kernel and desk books. In a normal user book it is limited to reserved slots such as page `0012` (dictionary), keeping compute menus near system pages without sprinkling them across arbitrary user bands.

**Counted faces** require `FF.00` as a board. Face 05 is special: passes live at `05.01`–`05.98`, the board stays at `05.00`, and plain `05` (no counter) is a *seat*—a reviewer-built pass that can be run again without rewriting closed counters. Face 06 is always counted and never seated. Non-counted faces are “seated” at `PPPP.FF`; `FF.draft` is unseated work; `FF.retired` awaits removal.

## 6. Book layout, bands, and pointers

Within each book, page numbers follow a kernel template for `0000`–`0999`:

- `0000`: book identity  
- `0001`–`0009`: special reserved pages  
- `0010`–`0019`: contents, dictionary, concordance  
- `0020`–`0049`: localized behaviour (local or inherited)  
- `0050`–`0099`: structural pages  
- `0100`–`0999`: standard bands modelled by the kernel  
- `1000`–`9998`: user space for custom bands  
- `9999`: book continuation  

A page in `0001`–`0099` that exists locally overrides inherited kernel pages for that slot.

**Bands** interpret page numbers as `NDNN`: second digit `D` is the band index; each band spans exactly 100 pages `PP00`–`PP99`. Every page at or above `0100` ending in `00` is a band head with the band definition. `PP99` continues the band. Pages sharing `N` and `NN` across bands form a *set* (e.g. dev `0423` and build `0523`); titles should align.

**Pointer 99** at any axis lists valid onward paths; face 08 records targets and link kinds. Back-links are mandatory—one-way links are invalid. Ancestor summaries of deeper chains are derived by walking links, not edited by hand. Overflow rules: when counters reach `98`, `99` on the face points to the same face on the next free page in the band; full bands continue via `PP99` to the next free hundred.

The formal BNF in section 8 of `seqAddr.md` captures containers, page addresses, active-relative forms, cards, brands, titles, and tails, with prose rules the grammar cannot express (for example, retired only without counters; pack/open/return/review only with counters).

## 7. Versioned placement rules for work and labs

Section 10 of `seqAddr.md` (versioned note, 2026-11-19) adds placement rules without altering earlier lines; where the note conflicts, the note is the later step (axiom 6 lineage).

In plain terms:

1. Desk, shelf, and book numbers `00`–`09` are system-only; **work starts at 10** on each axis.  
2. `DD.SS.00` is the shelf authority book—system writes only.  
3. Pages `0000`–`0099` are reserved; `0020`–`0099` are system-only, not job work.  
4. **Current work starts in band `0400`**, whose head (`…0400`) is the band door; job pages use `NN01`–`NN98`; `99` addresses are pointers, not jobs.  
5. Job packs live on the job page’s face `05` as counters.  
6. Pointers and continuations (`99`, `PP99`, `9999`) are not work pages.

Section 11 adds **lab band `0700`–`0799`**: second digit 7; head `0700` is the door; labs sit on `0701`–`0798`; `0799` continues the band. Labs are reusable across **stage bands** `0400`, `1400`, `2400`, … `9400` (one per thousand, second digit 4). Labs join to work pages only through mutual face-08 links—not by matching page suffixes across bands.

## 8. The `.seq` page file

`seqpage.md` defines the `.seq` file type: **one page, all faces**, plain ASCII (Director ruling R4), readable top to bottom. Status is draft `9`; open choices are marked `7` in the spec.

Core properties:

- **The book is the real copy** (R3). A `.seq` file is a view—exported from a book, importable back. The lab’s reading of storage (`LAB-0702-SEQ-GRAMMAR.md` §1) records that **R26** updates R3’s wording: the **stored form** is small per-face files, and a whole-book `.seq` is an export built from them; a page `.seq` remains a view of that store (while `seqpage.md` §1 still carries the older R3 sentence as stale text the lab flags).  
- **Import is a proposal** only; it never writes the book directly.  
- **Lossless round-trip**: book → `.seq` → book preserves every field, body, and entry number.  
- **Append-friendly export** when the book grows; derived lines (`key := value`) may change in place but are not imported.

File names mirror kernel pages: `DD.SS.BB.PPPP.title.seq`, with no title segment on page `0000` (A2.8). Title mismatch with face 00 is elevated, never silently fixed; address mismatch is an error (axiom 8).

The file begins with magic `seqpage 1`, then face sections (`= FF …`), counter sections (`==`), block headers (`---`), field lines (`key:` inside blocks), derived lines (`key :=` under headers), body lines prefixed with `|`, and history between `~ history` and `~ end`. Any other line shape is refused. **R4 (plain ASCII)** refuses the first non-allowed byte and reports line, column, and code point—for example a tab where spaces are required (`seqpage.md` §3 table lists tabs, carriage returns, accented letters, smart punctuation, and the like); export also refuses entries in the book that would violate R4 until the book is repaired.

Face 00 comes first (R10). The checker treats face-00 problems as *findings*, not hard errors (`face00.md` section 5), reflecting the registry draft status. A draft registry may include `why-draft :=` explaining why face 00 is not yet seated. Example stamp lines in `SEQ-GUIDE.md` (`10.11.40.1001.cats.seq`) show `lineage :=` walking from page up through shelf and desk books to `00.00.00`, making the finding chain visible in the export itself.

`SEQ-GUIDE.md` is explicitly a reader’s guide for the Director: it runs real `seqpage` commands with real output and states that if guide and spec disagree, the spec wins. That hierarchy matters when teaching import-as-proposal: sending a `.seq` file back enqueues work for compute; it is not a direct book write (R3).

`LAB-0702-SEQ-GRAMMAR.md` (page `90.50.10.0702`, status `9`) stress-tests seqpage grammar against code mirrors and records stale/conflicting text (including R26 vs R3, above) without changing in-repo specs.

## 9. Face 00, kernel file names, and the book plan

`face00.md` (DRAFT) elaborates R10/R19: face 00 is the registry location holding (1) the stamp, (2) the page `type`, and (3) type-dependent registry fields. The stamp is front matter between `---` lines; registry fields live under `## Registry`. Layout details remain open (`7`) until the kernel lane settles them.

`KERNEL-FILE-TITLES.md` states the kernel naming rule: one file per face, name

`DD.SS.BB.PPPP.title.FF[.NN][.tail].md`

with the title copied from the face-00 stamp (stamp is truth). Page `0000` never carries a title in the filename even if the stamp has one. **Exception:** the axioms page at working address `00.00.axioms` (R6) keeps filenames `00.00.axioms.FF[.NN][.tail].md` without repeating `axioms` as a separate title segment—the last word of the path already is their title (`KERNEL-FILE-TITLES.md` §4). Builder `kernel/build.mjs` elevates mismatches to the Director—names are never silently renamed.

`SEQ-FILE-PLAN.md` is an open design plan (`7`), not law. Its **plain-words summary** (Matthew’s phrase, relayed there: a whole-book `.seq` should “work like a **pyramid**”) describes that pyramid as the **shape of the exported** whole-book file, while **stored truth** stays in small per-face files with signposts derived over them—never the real copy. The same summary assigns face 09 as the page log; links name pages (not faces); face-00 locked fields once complete; system pages locking faces 00–04 when linked while general pages stay editable in a Google-Docs style. Many choices remain explicitly open in that plan; SeqAddr section 9 lists complementary gaps (continuation page types, face-08 tracing, authority precedence, drafting mechanism, and Director proposals on face-05 splits and concordance).

## 10. Axioms and addresses together

`Axioms.md` supplies the nine axioms and cite grammar: dot orders pieces in one chain, comma splits separate chains; only axiom 3 takes an `M/P/C` modifier. Trial marks (`9`) warn that promoted truth requires hostile review.

SeqAddr closes the loop: addresses are backend; people see titles. Lineage in stamps and face 08 follows written connections (axiom 8), encoded as address ancestry and mutual links. Before a write, the cold set `1.7.8`—authority, missing, connection—applies across both geometries.

## 11. What remains open

Hosts implementing SeqAddr should expect partial enforcement during trial. `seqAddr.md` versioned note §10 states that code in `crates/seqaddr-core/src/addr.rs` (`axis_role`, `page_kind`) already marks work-placement kinds but **does not yet refuse** work at forbidden addresses; tightening refusal is named for wf job `90.50.10.0403` in that same §10 code-mirror paragraph—not in the grammar lab page `0702`. Similarly, face-08 link kinds for labs remain manual per section 11 until wf writes links automatically.

`seqAddr.md` section 9 enumerates design not yet closed: pointer typing for continuations, compute-side face-08 tracing, authority precedence, notes metadata, brand failure handling, drafting and claims, and several Director proposals (face-05 task/ticket split, face-08 link kinds, concordance page). Versioned notes 10–11 deliberately leave questions such as who wf records as page starter unanswered.

**Trial and draft vary by file:** `seqpage.md` and the lab report are header-marked trial/draft `9`; `face00.md` is an explicit DRAFT; `SEQ-FILE-PLAN.md` is an open plan (`7`). `seqAddr.md`, `SEQ-GUIDE.md`, `KERNEL-FILE-TITLES.md`, and `Axioms.md` are living references at the pinned commits—each with open sections or versioned notes, but not uniformly labeled draft `9`. Readers should treat this paper as an accurate map at those commits, not as post-trial law.

## Sources (pinned)

| Path | Commit |
| ---- | ------ |
| `docs/spec/seqAddr.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `docs/spec/SEQ-GUIDE.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `docs/spec/seqpage.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `docs/spec/face00.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `docs/spec/KERNEL-FILE-TITLES.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `docs/spec/Axioms.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `docs/design/SEQ-FILE-PLAN.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| `labs/0702/LAB-0702-SEQ-GRAMMAR.md` | `24751760306928b9ca3c59aafe54c8a0fd0e266d` |