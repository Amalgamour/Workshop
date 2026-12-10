# Why collector: three ways to keep the why

State: design, not a ruling. By Prima's fire-sale worker, Thu Dec 10 2026.
Base: `prima/build` at `97c6309`. Reading notes: `READ-NOTES.md` in this folder.
Nothing here seats a page, edits wf, or closes an open question.

## Summary

What I did: Read the design pins, wrote three store designs, scored them against the nine axioms, and spiked the plain-file one in Rust. An extra pass shows the connect web growing as each word is typed, and times a rebuild on a few hundred pages.

Commits on `firesale/why-collector-2026-12-10`, off `prima/build` at `97c6309`:

| Commit | What |
|---|---|
| `f8c925a6` | Reading notes. Axioms, faces, and the open clashes. |
| `31da8222` | Three stores: plain text, SQLite, memory. |
| `8770e6a9` | The three stores scored against the axioms. |
| `ca281392` | The Rust spike. Plain-file index. Not wired into wf. |
| `131a0cbd` | Spike result, and questions Q1-Q6. |
| `79764439` | Extra: the web grows as each word is typed. |
| `f9556a90` | Summary, rebuild timings, and Q7. |

Tests: `cargo test` in `scratch/why-collector-spike/`. 8 unit tests and 18 integration tests. 26 passed, 0 failed.

Findings:

- The pages stay the source. Two renders of the same pages match byte for byte. Change the why line, and the old sentence is gone.
- `what is my name` returns `10.11.21.0013` with the real sample line: `This is how we let the compute solve.`
- A brand card with no face 04 comes back as a hole. No why is invented.
- A one-way `target:` stays one-way.
- A shared word is labeled `shared-word`. It is not written onto a page.
- Release build, reread every time: 400 pages in about 0.004 seconds, 2000 pages in 0.017 seconds. Suggest of one word in the 2000 found the right why line. SQLite is not needed at this size.
- A why-word on 30 pages drew 435 pair lines. The full web gets noisy. The typing view only draws edges among the pages just suggested. See Q7.

Questions for Matthew: Q1 store, Q2 shared words as links, Q3 concordance page, Q4 brand cards with no why, Q5 whose word list, Q6 where typing runs, Q7 cap on a common why-word. Suggested defaults are in each question. None is a ruling.

A why is the reason. A recipe is the steps. The recipe rots when the reason is gone. The collector stores the reason, in a place a person can open, and can find it again from the words Matthew types.

The plain pages stay the source. Every design below can be thrown away and built again from those pages.

## What every design shares

The same seven modules. Only the store in the middle changes.

| Module | Job |
|---|---|
| Read | Walk a folder of markdown face files. One file is one face. The file name carries the page address and the face number, as `kernel/samples` already does. |
| Parse | A card is a `##` heading. Field lines come first, then a blank line, then the body (index D31). From face 04, keep the `why:` line. From face 08, keep each `target:` line. |
| Words | Split text the way ruling R11 describes. Keep key words, small linking words, and question words. Drop filler. Drop all-digit tokens so an address does not become a word. Reject a file that is not printable ASCII plus newline (index D04) and report it. Do not strip the byte and continue. |
| Index | Map each kept word to the posts that contain it. A post is a page, a face, a card, and the `why:` line when that card has one. |
| Suggest | Take the words typed so far. Rank pages by how many of those words they share. Return the page address and the face 04 `why:` lines, copied, not rewritten. |
| Web | Build the connect web in two layers. Written edges come from face 08. Suggested edges come from shared key words inside `why:` lines. |
| Rebuild | Drop the derived view and run Read through Web again. The pages do not change. |

Data flow, same for all three:

```
markdown face files
  -> Read
  -> Parse
  -> Words
  -> Index (the store; this is the only part that differs)
  -> Suggest, on each pause while he types
  -> Web, printed as a view
```

Rules that do not change with the store:

- The tool reads. It does not write a book (index D85).
- A missing `why:` line is a hole. The tool says the hole is there. It does not invent a sentence (axioms 4 and 7).
- A shared word is not a face 08 link (axiom 8). The web prints it on its own line, with the label `shared-word`.
- A `target:` with no back-link is printed as `one-way`. The tool does not add the missing side (index D55, axiom 7).
- The index is derived. Derived content is not drafted and not seated (index D78, D83).
- Face 01 stays the short card. Face 02 stays the recipe. Face 04 stays the reason a person reads. Face 05 and face 06 may be searched, but a hit there still returns the page's 04 lines, or a hole if it has none.

Set aside, for every design: Python, a new crate inside wf, a seated concordance page (index D126 is still open), and any lock or guard (t813u; index D139, D142).

## A. Plain-file inverted index

The simplest store. After the pages are read, the tool writes one plain text file. A person can open it. The spike in `scratch/why-collector-spike/` builds this one.

### Modules

The seven shared modules. One extra module, Plain, turns the in-memory index into text. Suggest does not need the file. It runs on the memory just built. The file is the copy a person can diff.

The file has two parts, so a why line is stored once:

1. Pages. For each page: the address, then each face 04 card and its `why:` line.
2. Words. For each word, in order: the word, then the page addresses where it was found.

The web can be a third part of the same file, or a second file. Same rule either way: it is output, not input.

### Data flow

```
pages -> Read -> Parse -> Words -> memory map
  -> Plain writes why-index.txt
  -> Suggest ranks from the memory map
  -> Web writes the two kinds of edge into the same text
```

The next run ignores the old file. It reads the pages again. If the text matches the previous text, nothing in the pages changed.

### How the connect web (face 08) is derived

Face 08 in the pages is the only lawful map (index D40, axiom 8).

1. Parse reads `target:` lines on face 08. Those addresses are the written edges.
2. If both directions are present, the line is `written`.
3. If only one direction is present, the line is `one-way`. It stays that way.
4. Then the tool looks at key words that sit inside a `why:` line. If two pages share one of those words, it adds a `shared-word` line, with the word named. That line is a finder. It is not written back into any 08 file.
5. Ancestor lists are not stored. They can be walked from the written edges when needed (index D56). This design does not walk them yet.

A page with no face 08 and no shared why-word simply does not appear in the web. That is a valid empty, not a hole to fill (axiom 7).

### How it stays rebuildable

Delete `why-index.txt`. Run the tool. The new file is the same bytes, because every list is sorted (word, then address, then card key) and the why line is copied. The pages are the only input. A hand edit to the text file cannot survive the next run, and the tool never reads the text file as a source.

### Cost

- Code: Rust, standard library only. No C library and no extra crate. Matthew can read every line and change the word list in one module.
- Disk: one text file. The why line is stored once, in the page section. The word section stores addresses, not a second copy of the body.
- Time: one read of the folder, then map lookups. For a personal library this is a short pause. It is not aimed at the later speed goal (index D136). Functional first.
- Check: open the text file and the page side by side.

### Risk

- A person, or a later tool, may trust a stale text file. The header must say "derived, delete me, rebuild from the pages." The command rebuilds every time so the file he just wrote is the one he reads.
- The word list lives in this tool. `crates/ask` already has a list. Two lists can drift (axiom 2). That is a question, not a second law.
- `shared-word` lines can be mistaken for links. The label is the guard we are willing to write in prose. The tool has no path that writes them onto a page.
- A huge library makes the full rebuild slower. That is when alternative B earns a look. Not before the pages are too many to reread.

## B. SQLite FTS index, rebuilt from the pages

The same reader and the same word rules. The store is a SQLite file with full-text search. The file is still derived. The pages are still the source.

### Modules

Read, Parse, and Words stay. Index is replaced by a Fill module that writes rows inside one transaction:

| Table | Holds |
|---|---|
| page | address, title |
| why_line | page, card key, the `why:` line verbatim |
| post | the words, as rows we insert ourselves, or an FTS table fed those same words |
| written_link | from address, to address, taken only from `target:` |
| shared_word | the two pages and the why-word they share |

Suggest is a query plus a join back to `why_line`. Web is a query on the two link tables. Rebuild drops the database file and fills it again.

### Data flow

```
pages -> Read -> Parse -> Words
  -> delete the old database
  -> one transaction fills every table
  -> Suggest queries
  -> Web queries
```

If the transaction fails, the old file is already gone, so the tool reports the failure and leaves no half-filled store. The pages are untouched, so a retry is safe.

### How the connect web is derived

Same two layers as A.

- `written_link` is filled only from `target:` lines. A pair with both directions is `written`. A single direction is `one-way`.
- `shared_word` is filled by a query after the word rows exist: a key word that appears on a `why:` line of two pages.
- No module writes markdown. Printing the web is a select, not an update of face 08.

### How it stays rebuildable

Delete the database. Run Fill. The query results match the last run. The database file itself may not match byte for byte, because SQLite writes its own header and page layout. The proof is the query output, sorted the same way as A's text. That proof is weaker than a byte compare, so a plain dump of the query (the A file) is the check a person actually reads. At that point B carries A inside it.

### Cost

- Lookup can stay fast when the library is large. This is the store that could later meet index D136 (under 10 ms, many lookups a second) without rereading every page on each keystroke.
- Disk is one file. It is smaller than a sloppy text index, and useless to open in an editor.
- Dependency: the `rusqlite` crate and the SQLite C library. The Rust around it is his. The search engine is not. That cuts against "a language he can build and modify himself" for the part that decides a match.
- A person checks the markdown, or a plain dump. They do not check the database by eye.

### Risk

- Two stores. If a rebuild is skipped, search lies. The thing that rots is the schema and the habit of rebuilding, which is the failure this job is trying to avoid.
- FTS has its own word splitter. If we let it split, the results can disagree with `crates/ask` and with alternative A (axiom 2). If we turn that splitter off and insert our own words, FTS is just a table, and the extra engine is not paying for itself.
- A database is an easy place to "fix" a row. That would be a write the compute did not make (index D85) and a step that is not in the page line (axiom 6).
- Another view cannot rerun the trial without SQLite installed.

## C. In-memory graph, built at start-up

No store on disk. When the tool starts, it reads every page and builds the maps in memory. When it exits, the maps are gone. The pages remain.

### Modules

Read, Parse, Words, Suggest, and Web. Index is a memory map only. An optional Print module writes the same text as alternative A, when a person asks. The tool does not read that printout back.

The graph has page nodes, a word-to-post map, a list of written edges, and a list of shared-word edges.

### Data flow

```
start
  -> Read -> Parse -> Words
  -> maps in memory
  -> each typed word calls Suggest on those maps
  -> Web is already the two edge lists
exit
  -> maps dropped
```

A command that runs once (index, suggest, web) rebuilds on that run and exits. That is the spike's shape, and it is also C. A long-running background process is the same maps kept hot between keystrokes. The first cut does not watch the folder. A page edit is visible on the next run.

### How the connect web is derived

Same rules as A. The written edges are a list built from `target:` lines. The shared-word edges are a list built from key words inside `why:` lines. Both lists are sorted so a printout is stable. Nothing is saved as face 08.

The web he sees while typing is this printout, grown as more words arrive. Adding a word can raise a page or add one. It cannot create a why line that is not on the page.

### How it stays rebuildable

Restart, or run the command again. There is no second file to be stale, unless a printout was saved. A saved printout is labeled derived, and the next run does not read it. This is the design that cannot rot in a store, because it has no store. It can still rot in the word rules, if those rules are copied into a second module.

### Cost

- Startup reads the folder once per session. After that, a keystroke is a map lookup. That is the speed shape index D136 describes, without a database.
- Memory holds the word posts and the why lines. The body can stay on disk. A personal library fits.
- Dependencies: Rust standard library only. Same as A.
- After exit there is nothing beside the pages to inspect, unless he asked for a printout. The printout is then the same cost as A.

### Risk

- No record of yesterday's match unless the printout was kept. Axiom 6 wants a line he can travel back along. The pages are that line. The match itself was never a decision, so it does not need a seat. If he wants the match kept, that is a question.
- A process that stays up across an edit will serve a stale web. The first cut avoids that by rebuilding every run. A watcher is later, and it is not designed here.
- This design looks larger than A. It is A without the file format. The file format is what makes A checkable after the fact.

## How the three sit together

A and C are one pipeline. A writes the text file a person can diff. C is that pipeline with the maps kept for typing. B replaces the map with SQLite.

The spike builds A. Suggest runs on the memory map before the file is written, so the typing behavior of C is visible without a second program. B is drawn and not built. Choosing B, or choosing to keep no file at all, is a question for Matthew. This note does not decide it.

## Scored against the axioms

The axioms are the shape (`docs/spec/Axioms.md`). A cell says how that design sits with the axiom. "Fits" means the design as written does not fight it. "Tension" means a real risk remains, and the design does not remove it. None of these cells is a ruling.

| Axiom | What it asks of a why collector | A. Plain file | B. SQLite | C. Memory |
|---|---|---|---|---|
| 1 Authority | The live page outranks a copy. The tool does not write a book. | Fits. The text file is labeled derived, and the next run does not read it as a source. | Tension. A row is easy to edit, and an edited row would outrank nothing lawful but could still be trusted. | Fits. There is no second record after exit. |
| 2 Fractal | One word rule, used at every size. Do not invent a second splitter. | Tension. The list is copied from `crates/ask` until Matthew says otherwise. One module holds it. | Tension. FTS splits words its own way unless we turn that off and insert our words. Then the engine is idle. | Tension. Same copied list as A, still one module. No second engine. |
| 3 Leads | Compute indexes. The person decides what a link means. The model may read the suggestion. | Fits. `shared-word` is a label, not a write. | Tension. A database invites the compute to "correct" a row. That would be a decision. | Fits. Same split as A. The lists die with the process. |
| 4 Why | Return the written `why:` line. If it is missing, say so. Never invent one. | Fits. The line is copied once into the page section. | Fits only if the stored line is the full line, not an FTS snippet. | Fits. The line in memory is the line on the page. |
| 5 Frame | Design and spike a reader. Do not seat a page or close O36. | Fits. The file is a view. | Tension. A new engine is more store than this frame needs. Speed is a later goal (D136). | Fits. Same reader as A, with no file required. |
| 6 Lineage | The pages are the line. A change that is not on the page did not happen. Travel by written links. | Fits. The file is not a step in the line. Delete it and the line is unchanged. | Tension. The database is a step that the page line does not know. | Fits. No extra step. A past suggestion is not kept, because it was not a decision. |
| 7 Missing | A missing why, a one-way link, and an unknown word stay missing. | Fits. Each is printed and left. | Fits, if the filler does not insert a back-link to make the graph neat. | Fits. Same reports. Nothing is stored to "complete" later. |
| 8 Connection | A lawful link is written both ways. A word match is not a link. | Tension. The file holds `shared-word` lines on disk, where a later tool might promote them. | Tension. A `shared_word` table looks like a link store. | Fits. Suggested edges exist only while the process runs, unless a person asks for a printout. |
| 9 Trial | Another view must be able to break it before it is trusted. | Fits. Standard library only. The trial is a byte compare of the text file. | Tension. The trial needs SQLite, and the file bytes are not the proof. | Fits. The trial compares the printout, or the suggestions, across two runs. |

Job constraints that are not axioms, scored the same way:

| Constraint | A. Plain file | B. SQLite | C. Memory |
|---|---|---|---|
| A person can check the store | Fits. Open the text file next to the page. | Tension. The database is not readable as a page. A plain dump is alternative A again. | Tension. After exit, only the pages remain, unless he saved a printout. |
| Rebuild from the plain pages | Fits. Delete the file. The next file matches byte for byte. | Fits, on query output. The database bytes are not stable. | Fits. Restart is the rebuild. |
| Lookup as he types | Fits after one read, if the map stays in memory for the session. The file is not reread per keystroke. | Fits. A query per pause. | Fits. This is the shape it was drawn for. |
| Rust he can read and change | Fits. No extra crate. | Tension. Rust around a C search engine. He can change the modules, not the engine. | Fits. No extra crate. |
| The store itself cannot rot | Tension. A forgotten rebuild leaves a stale file. Every command rebuilds, which cuts this down. | Tension. A skipped rebuild, or a hand-edited row, rots quietly. | Fits. No store to rot. The word rules can still drift if they are copied. |
| Stays out of wf | Fits. Own folder, own Cargo project. | Fits, as a spike. A heavier thing to keep unwired. | Fits. |

Reading of the table, not a choice of store:

- A is the one a person can check, and the one another view can trial with a byte compare.
- C is the one that cannot rot in a file, and the one that matches typing after startup.
- A and C are the same pipeline. The file is the only difference.
- B is the one that pays off when the library is too big to reread. It loses on "he can change the matcher" and on "a person can read the store." Index D136 says that speed is later.

The spike builds A. Suggest uses the memory map, so C's lookup is in the same run. B is not built. Which store to keep, if any, is a question in the last section. It is not decided here.

## Spike

The plain-file design (A) is built at `scratch/why-collector-spike/`. It is its own Cargo project. It is not a member of the Workshop workspace, and it is not wired into wf. Rust standard library only.

What it does: read a folder of markdown face files, rank pages for a typed word list, and print each face 04 `why:` line copied from the page. It also prints the connect web. `written` and `one-way` come from `target:` lines. `shared-word` comes from key words inside why lines. The header of the text says it is derived.

Checked on the fixture pages, which include the real sample sentence from `kernel/samples/10.11.21/10.11.21.0013.common-questions.04.draft.md`:

- `suggest ... what is my name` returns `10.11.21.0013` at score 4/4, with `why what-is-my-name: This is how we let the compute solve.`
- The same query also returns `10.11.21.1300` at score 2/4, with `hole: no face 04 why line`. The page is a brand card and has no 04. The tool does not invent one.
- `suggest ... recipes rot` ranks the page that has both words (4/4) above the page that has only `rot` (2/4).
- A one-way `target:` stays one-way. The back-link is not added.
- A second render of the same pages is the same text. After the why line changes, the old sentence is gone.
- A file with byte `0xE9` is skipped and reported. The other pages in that folder are still indexed.
- A missing directory exits 1. It does not guess.

`cargo test` in that folder, after the extra pass below: 8 unit tests and 18 integration tests, 26 passed, 0 failed. The first spike commit had the 24 tests. The typing pass added two.

## Questions for Matthew

These are not decided. Each one is in four parts.

### Q1. Which store do we keep?

Question: For a real why collector, which store should we build: the plain text index, SQLite, or memory only?

Why it matters: The three disagree on what you can open, what can rot, and what you can change yourself. D136 says the speed goal is later. SQLite adds a C search engine you cannot edit the way you can edit Rust.

Options:

- A. Plain text, rebuilt from the pages on every run. The spike does this.
- B. SQLite, rebuilt from the pages. Faster when the library is large. Harder to read, and harder to change.
- C. Memory only. Starting again is the rebuild. A text file is printed only when you ask.

Suggested default: A for the stored copy, with the memory map kept during the run so typing does not reread the file. That is C's lookup on top of A's file. Look at B only when a full reread is too slow.

### Q2. May a shared word become a face 08 link?

Question: When two pages share a key word in their why lines, may that pair ever be written onto face 08?

Why it matters: Axiom 8 says two pieces that match are not connected by the match. O36, how face 08 is stored, is still open. If a later tool promotes a `shared-word` line, the map is no longer something you wrote.

Options:

- A. Never write them. Show them as suggestions. Face 08 changes only when you write both directions.
- B. You confirm one pair. The compute then writes both directions through the normal proposal path.
- C. The compute writes the pairs on its own.

Suggested default: A. Option C fights axiom 8. Option B can wait until O36 has an answer.

### Q3. Does this become a concordance page?

Question: Does the index become a page in the book, or stay a derived file outside the book?

Why it matters: D126 and O18 option B propose a word-to-page concordance. It is not seated. D64 says the dictionary is only an index. Copying the why text onto a new page would move the reason off face 04.

Options:

- A. A derived file only. Not a page. Not seated.
- B. A concordance page that stores addresses, not the why text, and is rebuilt. The why stays on face 04.
- C. Grow the dictionary (page 0012) so it holds this index.

Suggested default: A, until you seat a concordance. If you want B, the page should store addresses only.

### Q4. What about a brand card with no why?

Question: When a face 01 card has no face 04 card, should the collector show that as a hole, or treat it as allowed silence?

Why it matters: Index D32 says every 01 or 02 card has a 04 with a why line and a body. R15 says a brand card on face 01 does not need a 04. OPEN O17 still lists both. The decisions index does not mention R15. The spike reports the hole and still returns the page. It does not write a why.

Options:

- A. Report the hole for every 01 or 02 card, including brands. Do not invent a why.
- B. Report the hole except where the card says `type: brand`, following R15.
- C. Stay silent. A missing why is not this tool's job.

Suggested default: A, until you close O17. A report is not a refusal, and it is not a write.

### Q5. Whose word list?

Question: Which list decides what counts as an important word?

Why it matters: `crates/ask` already has a list, and it is marked provisional. The spike copied that reading into `src/words.rs`. Two copies will drift (axiom 2). In that list the word `why` is a question word, so it does not tie every page together. Changing that choice changes the web.

Options:

- A. One list, in the ask crate. This tool uses that list when the two are later joined. Until then the spike's copy is only a reading.
- B. Seat the list on a kernel page you can edit without a code change.
- C. Each book keeps its own list of words to ignore.

Suggested default: A for the code. Choose B if you want to edit the list yourself. Not C yet. D68 is about meanings, not about words to ignore.

### Q6. Where does lookup-as-you-type run?

Question: The lookup while you type: this spike, a read route on the Rust compute, or the Next.js word screen?

Why it matters: The word screen already lights up brand words and then loads written links (`app/components/WordBox.tsx`). It does not return why lines. D90 puts the compute in Rust and the app in TypeScript. D85 says only the compute writes. A reader may sit beside it. Putting the index in the app would split the word rules again.

Options:

- A. Leave the spike as the reader until you pick a store. Then add a read-only compute route that returns the same suggestions. The app shows them.
- B. Put it inside the compute now.
- C. Put it only in the Next.js screen, and let the screen read the pages.

Suggested default: A. The screen stays a viewer. The Rust reader owns the match.

### Q7. Should a common why-word draw every pair?

Question: When one key word sits in many why lines, should the full web draw a line between every pair of those pages?

Why it matters: The web is for a person to look at. I built 30 small pages that all used the word `rot` in the why line. The tool drew 435 `shared-word` lines, which is every pair. At 100 pages that would be 4,950 lines. The lines are still not lawful links (axiom 8). They just stop being readable.

Options:

- A. Draw every pair. The view is complete, and it is noisy.
- B. Once a word is on more than a few pages, stop drawing its pairs and print that the word is common. A starting number to try is 8. It is not a law.
- C. On the typing view, draw edges only among the pages the words just suggested. Leave a full-library print for later.

Suggested default: C for typing. The spike already does this. The word `timer`, then `recipes`, draws one `shared-word` line and one `one-way` line, only among the pages on screen. Use B only if you want a full-library print. Not A.

## Extra phase: typing, rebuild time, and a noisy web

This pass stays inside the same reader. It does not pick a store, and it does not write a page.

`why-collector type` prints one block per important word. Filler is skipped, so `the timer recipes` has two blocks. After `timer` the only page is `10.11.21.1200`, and the web among the suggestions is empty. After `recipes` the list adds `10.11.21.1100` and `10.11.21.1500`. The web among those pages is:

- `one-way 10.11.21.1200 -> 10.11.21.1100` (already written on face 08)
- `shared-word 10.11.21.1100 ~ 10.11.21.1500`

The why lines in both blocks are the lines on the pages. The second block does not rewrite the first page's why.

Rebuild cost, release build, each command rereads the folder. Pages were generated outside the repo and then deleted. Each why line used its own words, so the web did not explode.

| Pages | Index, two runs | Same bytes | Suggest one word |
|---|---|---|---|
| 400 | 0.0037 s, then 0.0034 s | yes | 0.0031 s, right page and right why line |
| 2000 | 0.017 s | not compared | 0.014 s, right page and right why line |

A second check of the 400 pages was 0.0040 s, then 0.0037 s. The bytes matched again.

A missing word prints `no page matched`. That is the whole answer.

So for a personal library of this size, alternative A (and C, which is the same read) is fast enough that alternative B does not earn its engine. Index D136's later speed goal is about a hot lookup, not about this reread. This reread is already a short pause. I did not measure a lookup against a map kept hot between keystrokes. The `type` command builds the index once per run, then ranks each new word from that map.

The noisy-web trial is the other result, and it is Q7. Thirty pages sharing `rot` produced 435 pair lines. The typing view avoids that by drawing only the pages just suggested. A full dump does not. I did not add a cap. That would be a new rule.

## Hardening ideas (not built)

t813u: report these. Do not build locks or guards.

- The derived file starts with a line that says it is derived and that the pages win.
- There is no function that writes a suggestion onto a page.
- A non-ASCII byte is reported and that file is skipped. It is not repaired.
- A one-way link is reported. The back-link is not added.
- A missing why is reported. A sentence is not filled in.
- A later pass could refuse to copy a line that looks like a secret into the index. Not in this spike.
- No sign-in, no token, no network. Index D139 says make the design work first. Index D142 parks keys.
