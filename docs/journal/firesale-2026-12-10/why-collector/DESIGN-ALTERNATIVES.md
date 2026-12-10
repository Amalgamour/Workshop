# Why collector: three ways to keep the why

State: design, not a ruling. By Prima's fire-sale worker, Thu Dec 10 2026.
Base: `prima/build` at `97c6309`. Reading notes: `READ-NOTES.md` in this folder.
Nothing here seats a page, edits wf, or closes an open question.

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

## Hardening ideas (not built)

t813u: report these. Do not build locks or guards.

- The derived file starts with a line that says it is derived and that the pages win.
- There is no function that writes a suggestion onto a page.
- A non-ASCII byte is reported and that file is skipped. It is not repaired.
- A one-way link is reported. The back-link is not added.
- A missing why is reported. A sentence is not filled in.
- A later pass could refuse to copy a line that looks like a secret into the index. Not in this spike.
- No sign-in, no token, no network. Index D139 says make the design work first. Index D142 parks keys.
