# DRAFT — SeqQL: a SeqAddr query language on top of SQL

**DRAFT. Proposal, not seated. Design only, no code (t724u).** Nothing here is built.
Designer: Claude. Asked for by Matthew on 2026-12-02: "Can you simulate and check if it would be possible to turn Seqaddr into a new form of SQL? If so how would you do it?" He then said "Yes, write it up".
Base: `prima/build` at `6f1986bad837a9d2447895250e00b5b8a94870fe`.
Cite keys:
- **SEQ**: `docs/spec/seqAddr.md`
- **CD-Dn**: Workshop Core Design v17 rulings
- **R-n**: `docs/spec/DIRECTOR-RULINGS.md`

A guess is marked **UNKNOWN**.

---

## 0. The answer in five lines

1. Yes, with one condition: SeqQL is a **query language on top of an ordinary SQL store** (SQLite now), not a new database engine.
2. SeqAddr already has what a query language needs: a fixed, ordered address (SEQ §1, §8), an append-only log (axiom 6; R28), typed fields (CD-D7) and links (face 08).
3. Its verbs read the record, follow links, count, show history and serve face 03 menus. Its only write verb **proposes** through the clerk. There is no UPDATE or DELETE.
4. The clerk translates SeqQL into SQL and adds the asker's authority scope first. Models never send SQL and never see addresses (CD-D40, CD-D51).
5. It comes after the clerk's critical path works, like budgets (CD-D23).

---

## 1. Why this file exists

- **Axiom 9 (trial).** A claim that "SeqAddr can be a query language" needs a test, not just an opinion. §2 is that test.
- **Axiom 2 (fractal).** We take SQL's storage and indexing as they are and add only what SeqAddr needs, so we aren't building a second database.
- **Axiom 4 (why).** Every part below says why it is shaped that way.

---

## 2. What the simulation showed

A throwaway script (Python and SQLite, about 150 lines) ran on Matthew's PC on 2026-12-02. It is **not** Workshop code and is **not** in the repo. It stored every write as one hash-chained, append-only entry, worked out "current state" from that log, and translated six SeqQL statements into SQL. All data was made up.

| SeqQL | Checks | Result |
|---|---|---|
| `FIND 90.99.01.14??.05.* WHERE tail = 'open'` | an address pattern as a prefix lookup | the 2 open passes in dev band 14 |
| the same, scoped to a worker's book `90.99.01` | CD-D51 enforced by the translator, not by the model | the other book's open pass is hidden |
| `HISTORY 90.99.01.1403.05.01` | the full life of one counter | `pack → open → return →` bare, 4 entries with hashes |
| `FIND 90.99.01.1403.05.* AS OF 6` | the record as it stood at an earlier entry | `return`, before the close |
| `COUNT 90.99.01.14??.05.* BY tail` | a board summary | 1 closed, 2 open |
| `LINKS FROM 90.99.01.1403 DEPTH 2` | following face 08 links as a chain | page, then a template page in `00.00.02`, then `00.00.02.0000` |
| `UPDATE ...` | no overwrite path | refused: "a change is a new entry through the clerk" |

The hash chain checked out from first entry to last.

**What it did not test:**
- finding through inheritance (§4.3)
- the `MENU` verb (§4.4)
- per-page face 09 logs (it used one shop-wide log)
- card fields as columns (§6)
- anything at real size

Those are the first things a builder's test must cover (§10).

---

## 3. Why SeqAddr suits a query language

| SeqAddr property | What it gives a query language | Source |
|---|---|---|
| Fixed-width, ordered axes (desk, shelf, book, page, face, counter) | a pattern such as `14??.05.*` becomes a prefix range on one index, which is fast without extra indexing work | SEQ §1, §8 |
| Append-only log, hash-chained | history and "as of" queries for free; ordinary SQL overwrites rows and loses them | axiom 6; R28 (face 09 is the page's log) |
| Settled counter tails | state filters with a closed list of values: `draft`, `pack`, `open`, `return`, `review`, bare | SEQ §4; CD-D32, CD-D36 |
| Face 08 links | a graph you can walk with SQL's recursive queries | SEQ §7 |
| Face 02 fields with checks | typed, named fields: a schema without a separate schema file | CD-D7, CD-D38 |
| Face 03 menus | a model asks for a menu first, then only the sections it needs | R35, R35 note |
| Inheritance (book, then shelf, then desk, then kernel) | one rule for "what applies here" | SEQ §2.5 |

---

## 4. The language

### 4.1 Address patterns

- These follow SEQ §8 exactly, plus two pattern marks:
  - `?` matches one digit.
  - `*` matches everything from that axis on.
- Examples:
  - `90.99.01.14??.05.*` matches every pass in band 14 of book `90.99.01`.
  - `*.*.*.*.05.*` matches every pass anywhere, but only inside the asker's scope (§5).
- Patterns are always lowercase (CD-D25).
- A model doesn't write addresses. It writes **page number and title** (CD-D42), and the clerk resolves them inside its scope (§5).

### 4.2 Read verbs

| Verb | Returns | Why it exists |
|---|---|---|
| `FIND <pattern> [WHERE ...]` | the current entries that match | the basic lookup |
| `FIND ... AS OF <seq>` | what matched at that point in the record | audits and "what did the worker see then" |
| `HISTORY <address>` | every entry for that address, in order, with hashes | axiom 6: the past is readable, not rewritten |
| `LINKS FROM <address> [DEPTH n]` | the face 08 link chain | "how this page connects" in the work-order view (CD-D6) |
| `COUNT <pattern> BY tail` (or `BY face`, `BY actor`) | a summary | the board |
| `MENU <keyword or pattern>` | the face 03 menus of matching pages, not their data | R35: "instead of handing the model all the data in those pages it hands it the menu" |
| `RESOLVE <address>` | which entry actually applies after inheritance, and where it came from | SEQ §2.5 |

`WHERE` filters on tail, face, actor, kind, and on card fields named on face 02 (§6).

### 4.3 Inheritance

- `FIND` and `RESOLVE` follow SEQ §2.5: book, then shelf, then desk, then kernel, and the first match wins.
- Each row says **where it was found** (for example, "found at the kernel, not overridden here"). This is axiom 8: a pointer points, and the source governs.
- If nothing is found, the reply is "not found; elevated". It never guesses (SEQ §2.5).

### 4.4 The menu first

- A general question from a model (R35's "Jim" example) gets `MENU`, not `FIND`. The clerk returns face 03 menus, and the model asks for the sections it needs.
- This keeps the model from "eating everything" (R35) and keeps the amount of data each model sees small.

### 4.5 Writing

- There is **one** write verb: `PROPOSE <address> <content>`.
- It goes to the inbox, then the guardian check (or the basic checker until then; CD-D33), then the read-only secret check (CD-D54), then the writer. That's the same path as every hand-in.
- There is no `UPDATE`, `DELETE`, `DROP` or `ALTER`. A change is a new entry (axiom 6). An editable field changes with a tracked history, and a locked field never changes (CD-D57).
- A proposal writes one book only, because writes across books are still open (`docs/BUILD-LOG.md:40`).

---

## 5. Where it runs, and who may ask what

- **The translator lives inside the clerk.** For each statement it:
  1. parses the SeqQL
  2. resolves titles into addresses, internally
  3. adds the asker's scope
  4. turns it into SQL
  5. runs it
  6. returns content, or menus
- **Models never send SQL**, and never see the SQL or the addresses (CD-D40).
- **Scope is added before anything runs:**

| Level | Scope added | Source |
|---|---|---|
| worker | only the book it's assigned to | CD-D51 |
| checker, sub-lead | the books of the passes they check or run; decided later | CD-D50, CD-D51 |
| lead | decided later; may become a compute or guardian layer that is never exposed | CD-D51 |
| power user, director | can inspect addresses; scope set by their grant | CD-D43, CD-D46 |

- Under the honor system (CD-D44), scope relies on the declared name. When keys exist (CD-D55), the same scope relies on the key instead. The language doesn't change.

---

## 6. Fields come from templates

- Each face 02 field in the template book, with its check beside it (CD-D7), names a field and its kind.
- The clerk can keep an index per field, so a query like `FIND *.*.*.*.05.* WHERE mvp = 'not met'` doesn't scan text.
- A field's check (for example "40 hex") also checks a `WHERE` value before the query runs.
- A new template field brings its index with it. There's no separate schema step, and no second place that can drift (axiom 2).

---

## 7. Storage underneath

| Layer | Now | Later |
|---|---|---|
| record | SQLite in WAL mode on Matthew's PC (CD-D11) | the `.seq` per-page files (face 09 logs and signposts; see the `.seq` prototype results) |
| current state | worked out from the log | a stored current-state table kept by the writer, so `FIND` doesn't rebuild it each time |
| history, `AS OF` | the log itself | the same |

SeqQL sits above either layer. The same statement must give the same answer on both, and that is the main test (§10).

---

## 8. What it is not

- **Not a new database engine.** Storage, transactions and indexes stay SQLite's. Building an engine would be years of work for nothing SQLite doesn't already do.
- **Not general SQL.** Joining arbitrary text across pages is slow until template fields are indexed. A pattern like `*.*.*` reads everything in scope.
- **Not a way around the clerk.** No verb writes except `PROPOSE`, and that goes the clerk's way.

---

## 9. Fit and open points

| Item | Fit |
|---|---|
| face 09 is the page's log (R28) | fits. Each page keeps its own chained log |
| `AS OF` across many pages | needs **one shop-wide order** as well as each page's own log. The clerk already gives every write a sequence number (core design: the writer stamps time and the chain). UNKNOWN whether that shop-wide number should be recorded on each 09 line |
| writes across books | stays open (`BUILD-LOG.md:40`). `PROPOSE` writes one book |
| face 03 menus | `MENU` uses them as R35 describes |
| titles in queries | lowercase (CD-D25; DECISIONS-INDEX D19). A capitalised form is a display name |
| wf during construction | SeqQL reads the clerk's store only. wf stays the authority for claim and return until the clerk takes over (CD-D4) |

---

## 10. Tests for the builder's checker (axiom 9)

| # | Test | Pass |
|---|---|---|
| Q1 | each read verb on a fixed test book | the expected rows, in order |
| Q2 | `FIND` with `?` and `*` at every axis | the same rows as a full scan, filtered by hand |
| Q3 | scope: a worker runs `*.*.*.*.05.*` | only its own book; no address in the reply |
| Q4 | `AS OF` at each sequence number of a test pass | each row matches that pass's history at that point |
| Q5 | inheritance: one field in the kernel, then overridden at the shelf | `RESOLVE` names the shelf; with the override removed, the kernel |
| Q6 | `MENU` for a keyword on four pages | four face 03 menus and no page data |
| Q7 | `UPDATE`, `DELETE`, `DROP` and raw SQL text | all refused, and each refusal recorded |
| Q8 | the same statements on SQLite and on `.seq` | identical answers |
| Q9 | a 10,000-entry test book | time for `FIND`, `HISTORY` and `COUNT` (ESTIMATE target: under 100 ms each on WHITE01) |

---

## 11. When

After the clerk's critical path works: sign-in, assign, punch, return, check, close. This is the same treatment Matthew gave budgets (CD-D23). Until then, this file is a proposal.

---

## 12. Axiom check

- **1:** nothing here is granted. Matthew decides whether, and when.
- **2:** reuses SQL storage and SeqAddr's own grammar, tails, faces and inheritance, with no second schema.
- **4:** each part carries its why.
- **6:** no overwrite verb. History and `AS OF` read the past without changing it.
- **7:** what the simulation didn't test is listed (§2).
- **8:** every result says where it was found.
- **9:** a simulation, not proof. The checker's tests in §10 decide.

## UNKNOWN

1. Whether the shop-wide sequence number goes on each face 09 line (§9).
2. Real performance at size (§10, Q9).
3. What scope checkers and leads get (CD-D51, decided later).
