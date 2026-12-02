# DRAFT — SeqQL: a SeqAddr query language on top of SQL (rev 3)

**DRAFT. Proposal, not seated. Design only, no code (t724u).** Nothing here is built.
Designer: Claude. Asked for by Matthew on 2026-12-02 ("Can you simulate and check if it would be possible to turn Seqaddr into a new form of SQL?", then "Yes, write it up").
Rev 1: `d4aa54b1`. Rev 2 (`4ecc932a`) answers Codex's review of rev 1, which Matthew passed on (Prima unavailable). **Rev 3** (2026-12-02) folds in Matthew's answers to rev 2 as SQ-1 to SQ-5 (§0.1). The source is Matthew in chat with Claude, 2026-12-02; the message id and EST time are unconfirmed.
Base: `prima/build` at `6f1986bad837a9d2447895250e00b5b8a94870fe`.
Companion: `TRIAL-1.md` (the fixture, the expected answers, and what was already run).

Cite keys:
- **SEQ**: `docs/spec/seqAddr.md`
- **CD-Dn**: Workshop Core Design v17 rulings
- **R-n**: `docs/spec/DIRECTOR-RULINGS.md`

A guess or an unruled authority choice is marked **UNKNOWN**.

---

## 0. What changed from rev 1

| Codex point | Rev 1 | Rev 2 |
|---|---|---|
| 1. Authority before lookup | scope was "added before running", but title resolution, link hops and inheritance weren't covered | the grant decides the candidate set **before** any title, menu, count, history or link step. An unauthorized book can't change a worker's answer (§3) |
| 2. Stored records versus effective rules | FIND followed inheritance | **FIND returns stored records only. RESOLVE returns the effective rule and its source.** COUNT counts stored records (§4) |
| 3. Wildcard grammar | `*` meant "everything from this axis on", which conflicted with `*.*.*.*.05.*` | `*` is one whole axis, `?` is one digit, and a shorter pattern means "this container and everything under it". Which forms use a leading-prefix lookup is listed. The speed claim is removed (§5) |
| 4. AS OF | treated as shop-wide | **single-page only**: line *n* of that page's own face 09 log. Cross-page AS OF is pending a ruling on a shop-wide order and a snapshot rule (§7) |
| 5. Repeatable trial | the fixture lived only in a scratch script | the fixture and expected answers are in `TRIAL-1.md`. What already ran is separated from what the checker must verify (§9) |

### 0.1 Matthew's rulings on rev 2 (rev 3)

| # | His words | Ruling | Changes |
|---|---|---|---|
| SQ-1 (was M1) | "yes I agree, the model is linked to a book it works in. So it can't escape the book and get lost. When a model is signed it, it should sign in and have it's authority tied to a book. Especial workers. Higher authority models like prime might control a desk or more likely a shelf." | A model's authority is tied to a location **when it signs in**. A worker is tied to one book. Higher-level models, such as Prime, may hold a shelf or, less likely, a desk. The narrow inheritance read for RESOLVE (§3.4) is approved | §3.4, §3.5 |
| SQ-2 | "Authority is given from a desk > shelf > book > page. So when the id is being checked against a model's authorized location. If the first 3 axis's don't match it doesn't have authority. So first axis is the strongest." | A grant is a location in the hierarchy: desk, then shelf, then book, then page. Checking compares an address with the grant **from the first axis**, and the first mismatch ends it. If desk, shelf and book don't all match a book-level grant, there is no authority | §3.1 |
| SQ-3 (was M2) | "It should state if a record exists, but if authority isn't available it should request that, currently that can exist in the packs/returns of wf." | A link out of the grant **says whether its target exists**. It doesn't show the target, and it offers to **request access**. During construction that request goes through wf packs and returns | §3.3; TRIAL-1 T5, T9 |
| SQ-4 (was M3) | "Yes I agree" | Before any cross-page AS OF or historical board: one rising sequence number on every write, recorded on each face 09 line, committed in order, with a multi-page write as one unit | §7.2 |
| SQ-5 | (point 2 left blank) | FIND, RESOLVE and COUNT stay as in rev 2. Matthew commented on everything else and didn't object to this | none |

---

## 1. The answer

1. Yes, with one condition: SeqQL is a **query language on top of an ordinary SQL store** (SQLite now), not a new database engine. Codex's review agrees with this shape.
2. The clerk takes a SeqQL statement and:
   1. applies the asker's grant
   2. resolves titles inside that grant
   3. turns it into SQL
   4. returns content or menus
3. Its only write verb, `PROPOSE`, goes through the existing hand-in path. There is no UPDATE or DELETE (axiom 6).
4. **The first step is a read-only trial** (§9) using `MENU`, `FIND`, `COUNT BY tail` and single-page `HISTORY`. Everything else waits for that trial and for the clerk's critical path (CD-D23 treatment).

---

## 2. Why SeqAddr suits a query language

| Property | What it gives | Source |
|---|---|---|
| Fixed-width, ordered axes | address patterns map onto an ordered index (§5) | SEQ §1, §8 |
| Append-only, chained page log | history and single-page AS OF read the past without changing it | axiom 6; R28 |
| Settled counter tails | state filters with a closed list of values | SEQ §4; CD-D32, CD-D36 |
| Face 08 links | a graph walk, hop by hop | SEQ §7 |
| Face 02 fields with checks | typed, named fields: a schema with no second schema file | CD-D7, CD-D38 |
| Face 03 menus | menus first, then only the sections needed | R35 |
| Inheritance | one rule for "what applies here" | SEQ §2.5 |

---

## 3. Authority before lookup (Codex point 1)

### 3.1 The rule

A **grant** is a location in the hierarchy (desk, then shelf, then book, then page) that a model is tied to **when it signs in** (SQ-1, SQ-2). For a worker, it's the one book it's assigned to (CD-D51). For other levels, see §3.5.

**How a grant is checked (SQ-2):**
- Compare the address with the grant **axis by axis, starting at the first**.
- The first mismatch ends the check: no authority.
- The first axis is the strongest: a different desk fails before anything else is looked at.
- A book-level grant needs desk, shelf and book all to match. A shelf grant needs desk and shelf. A desk grant needs the desk.
- A page-level grant sits inside its book, so desk, shelf and book must still match first.

Every statement runs in this order. Nothing reads outside the grant before step 1 has set its limits.

1. **Bound the candidate set** to the grant's prefixes. In SQL terms, the grant is the first condition on the address index.
2. **Resolve titles and page numbers inside that set only** (CD-D42). A title held by two books resolves to the one in the grant. If neither book is granted, the answer is "not found in your scope".
3. **Run the verb** on the bounded set:
   - `MENU` searches keywords only in granted pages' face 03 menus.
   - `COUNT` counts only bounded records.
   - `HISTORY` reads only a granted page's log.
   - `LINKS` checks every hop against the grant, as below.
4. **Return** content and menus, with page number and title only. Models never see full addresses (CD-D40).

**The test:** a worker's answer must be **byte-identical** whether an unauthorized book exists or not. **The one exception is a link stored on the worker's own page**, which by SQ-3 says whether its target exists (§3.3). `TRIAL-1.md` runs every case twice, with and without book `90.99.02`, which has a page with the same title.

### 3.2 Not found and not permitted look the same

To an asker, "outside your grant" and "doesn't exist" give the same reply: "not found in your scope". Otherwise the difference between the two replies would reveal that the unauthorized book exists.

### 3.3 Links that cross the grant

- A link record stored on a granted page is part of that page, so it's shown.
- **If its target is outside the grant (SQ-3), the answer:**
  - says whether the target **exists** ("link: the target exists, outside your grant" or "link: the target was not found")
  - shows nothing of the target: no title, no address and no content
  - offers to **request access**. During construction the request goes through wf packs and returns: a lead grants it in a pack. Later it would be a grant request to the clerk, filed like any other grant (CD-D3, CD-D52)
- A walk never continues past such a hop until access is granted.
- Existence is revealed **only** through a link already stored in the worker's own book. Title search, MENU, COUNT and FIND still see only the grant (§3.1). A model can't name another book's address, because it never sees one (CD-D40).

### 3.4 Inherited rules

- A book inherits from its shelf, then its desk, then the kernel (SEQ §2.5). A worker needs those rules to do its work, but the grant to its book doesn't cover browsing the shelf.
- So **`RESOLVE` carries a narrow inheritance read:** for the one address being resolved, the clerk may read the same address up the book's own inheritance chain, and only there.
- The answer is the effective rule plus its **source level** ("inherited from: shelf"). The source's address is never shown to a worker (CD-D40).
- `FIND`, `MENU`, `COUNT` and `HISTORY` don't use this read. They see only the grant.
- This narrow read is **approved** (SQ-1).
- **UNKNOWN:** whether a worker may see the source rule's title, as well as its level. Until that's ruled, it sees the level only.

### 3.5 Grants by level

| Level | Grant | Status |
|---|---|---|
| worker | one book, tied at sign-in, plus the narrow inheritance read for RESOLVE (§3.4) | CD-D51; SQ-1 |
| checker, sub-lead | UNKNOWN | decided later (CD-D51) |
| lead (Prime) | a shelf, or less likely a desk, tied at sign-in. Whether it ever sees full addresses, or this becomes a compute or guardian layer that is never exposed, is still UNKNOWN | SQ-1; CD-D51 |
| power user, director | can inspect addresses; scope set by their own grant | CD-D43, CD-D46 |

Under the honor system (CD-D44), the grant relies on the declared name. When keys exist (CD-D55), it relies on the key. The order in §3.1 doesn't change.

---

## 4. Stored records versus effective rules (Codex point 2)

### 4.1 FIND returns stored records

`FIND <pattern>` returns the **current entry stored at each matching address**: the newest entry for that address in its page log. It never follows inheritance.

### 4.2 RESOLVE returns the effective rule

`RESOLVE <one address>` returns what **applies** at that address after inheritance (SEQ §2.5), plus its source level. If nothing is found at any level, the answer is "not found; elevated", and the clerk never guesses (SEQ §2.5).

### 4.3 What COUNT counts

`COUNT <pattern> BY <tail | face | actor>` counts **stored records**, the same set `FIND` would return, grouped as asked. It never counts inherited rules. Counting effective rules isn't in this proposal. If it's wanted later, it would be a separate verb so the two meanings can't mix.

### 4.4 Example: one shelf rule, 20 pages

Shelf `90.99` stores a rule at `90.99.00.0056.01`. Twenty books, `90.99.01` to `90.99.20`, have no `0056` page, so all twenty inherit it.

| Statement | Answer | Why |
|---|---|---|
| `FIND 90.99.01.0056.01` | no records | nothing is stored there |
| `RESOLVE 90.99.01.0056.01` | the `drafting` rule, inherited from the shelf | the effective rule |
| `COUNT 90.99.*.0056.01 BY face`, asked by someone granted the whole shelf | `01`: 1 | one stored record, the shelf's own, at `90.99.00` |
| how many books the rule applies in | **not a COUNT.** It would take 20 RESOLVE calls, or a future "count effective" verb | keeps "stored" and "applies" apart |

Trial 1 case T7 tests the first row as a worker.

### 4.5 Writing

There's one write verb, `PROPOSE`, and it isn't part of trial 1. It goes to the inbox, then the checks (the basic checker until the guardian exists, CD-D33), then the read-only secret check (CD-D54), then the writer. A changed field keeps its tracked history, and a locked field never changes (CD-D57). One proposal writes one book, because writes across books are still open (`docs/BUILD-LOG.md:40`).

---

## 5. Wildcard grammar (Codex point 3)

### 5.1 Legal forms

A pattern is SEQ §8's address with these marks:

```
pattern  = axis *( "." axis )            ; 1 to 6 axes, in order:
                                         ; desk . shelf . book . page . face . counter
axis     = exact / digit-pat / "*"
exact    = the axis's own width of digits (2, or 4 for page)
digit-pat= the axis's width of DIGIT or "?" ; "?" = exactly one digit
"*"      = any value of that one whole axis
```

- **A shorter pattern means "this container and everything under it".** For example, `90.99.01.1403` matches the page, every face, and every counter.
- **`*` stands for one axis, never more.** So `*.*.*.*.05` means "face 05 of any page in any book" (any counter under it), and `*.*.*.*.05.*` means "every counter on face 05".
- **Not legal:**
  - `*` mixed with digits in one axis (`1*`)
  - the wrong number of digits or `?`s for an axis
  - an empty axis
  - more than six axes
  - uppercase (CD-D25)
  - tail or card words in an axis position (use `WHERE tail = ...` or `WHERE card = ...`)
- **Models don't write patterns.** They give a page number and title, or keywords. The clerk builds the pattern inside the grant (§3). Patterns are for the clerk and for people whose level allows addresses (CD-D43).

### 5.2 Which forms can use a leading-prefix lookup

The index is ordered by desk, shelf, book, page, face, counter.

| Form | Lookup |
|---|---|
| exact axes, then anything | exact prefix up to the last exact axis |
| exact axes, then one axis whose `?` marks are all at its end (`14??`) | exact prefix, plus a range on that axis (`1400`–`1499`) |
| a `*`, or a `?` that isn't at the end of its axis | prefix only up to the axis before it. Later axes are filters within that range |
| `*` in the first axis | no prefix from the pattern. **But the grant supplies one**: for a worker, `*.*.*.*.05` becomes "book `90.99.01`, face `05`" |

No speed claims are made. Times are measured in the trial and recorded as information only (TRIAL-1 §3).

---

## 6. Verbs

| Verb | In trial 1 | Returns |
|---|---|---|
| `MENU <keywords>` | yes | face 03 menus of granted pages that match, not their data (R35) |
| `FIND <pattern or page+title> [WHERE ...]` | yes | stored current records (§4.1) |
| `COUNT <pattern> BY tail` | yes | counts of stored records (§4.3) |
| `HISTORY <page>` and `HISTORY <page> AS OF n` | yes, single page | that page's own log, lines 1..n (§7.1) |
| `RESOLVE <address>` | no, next trial | the effective rule and its source level (§4.2) |
| `LINKS FROM <page> [DEPTH n]` | no, next trial | link hops, with the grant checked at each hop (§3.3) |
| `PROPOSE` | no | a hand-in through the clerk (§4.5) |

`WHERE` filters on tail, face, actor, kind, and on card fields named on face 02 (CD-D7). A field's own check also checks the value given in `WHERE`.

---

## 7. AS OF (Codex point 4)

### 7.1 Single page: decided by the design

- Each page keeps its own chained log on face 09 (R28). Line *n* is the page's *n*-th entry.
- **`HISTORY <page> AS OF 6` means the page as it stood after line 6 of its own log, and nothing else.**
- Each entry's state is its newest entry at or before line 6.
- This needs nothing outside that page's log.
- Trial 1 case T6 tests it.

### 7.2 Across pages: pending

A historical board ("the whole shop as of N") is only honest if N is one consistent point across every page. Per-page line numbers can't give that. **Matthew ruled yes to all four of these (SQ-4).** They must be built before any cross-page AS OF or historical board:

1. **A shop-wide order.** The clerk, as the one writer (CD-D1), stamps every write with a sequence number that rises across the whole shop. It is recorded on each face 09 line and survives restarts and restores.
2. **Commit in order.** An entry with sequence N is never committed after one with N+1, so "everything ≤ N" never has gaps that fill in later.
3. **A snapshot rule.** A write that touches several pages (for example, a return plus a release) gets one sequence number, or a range committed as one unit. A snapshot at N then never shows half of it.
4. **Time isn't the order.** The server clock can't stand in for the sequence, because two writes can share a time and a restore can repeat times.

Until those are built and tested, any historical view says "single page only".

---

## 8. Storage underneath

| Layer | Now | Later |
|---|---|---|
| record | SQLite in WAL mode on Matthew's PC (CD-D11) | the `.seq` per-page files: face 09 logs plus signposts (per the `.seq` prototype) |
| current state | worked out from page logs | a current-state table kept by the writer |
| history | each page's log | the same |

The same statement must give the same answer on both layers. This is a later trial, after trial 1.

**Not a new database engine.** Storage, transactions and indexes stay SQLite's. **Not general SQL.** **Not a way around the clerk.**

---

## 9. The trial (Codex point 5)

### 9.1 Trial 1: read-only, first

- **Verbs:** `MENU`, `FIND`, `COUNT BY tail`, single-page `HISTORY` (with `AS OF`).
- **Fixture** (in `TRIAL-1.md` §1):
  - two books with the **same page title**
  - one **inherited shelf rule**
  - one **link crossing the grant**
  - a variant with the unauthorized book removed
- **Cases:** T1–T10, each with an expected answer and the rule it comes from (`TRIAL-1.md` §2).
- **Run by** an independent checker: the basic checker until the guardian exists (CD-D33). Never Claude (axiom 9).

### 9.2 What has run, and what hasn't

| | Status |
|---|---|
| the Dec 2 simulation, under rev 1's rules (one shop-wide log; scope filtered after reading; links not checked against the grant) | **ran** on WHITE01, throwaway. Its fixture and output are kept verbatim in `TRIAL-1.md` §4. It doesn't prove rev 2 |
| trial 1's expected answers | **derived by hand by Claude** from §3–§7. **Not run** |
| trial 1 run | **not run.** It needs a builder's implementation and an independent checker |
| RESOLVE, LINKS, PROPOSE, cross-page AS OF, the `.seq` comparison | later trials, after trial 1 passes and the critical path works |

---

## 10. Fit

| Item | Fit |
|---|---|
| face 09 is the page's log (R28) | single-page AS OF uses it directly |
| inheritance (SEQ §2.5) | RESOLVE only, through the narrow read (§3.4) |
| face 03 menus (R35) | MENU, inside the grant |
| models don't see addresses (CD-D40, CD-D51) | patterns are built by the clerk; answers show page number and title |
| writes across books | still open (`BUILD-LOG.md:40`). PROPOSE writes one book |
| wf during construction | SeqQL reads only the clerk's store. wf stays the authority until the clerk takes over (CD-D4) |

---

## 11. Rulings and what's still open

M1–M3 are ruled. They're SQ-1, SQ-3 and SQ-4 in §0.1.

**Still UNKNOWN** (decided later under CD-D51):
- the grants for checkers and sub-leads
- whether a lead ever sees full addresses
- whether a worker may see an inherited rule's title

**Outside this file:** SQ-1 ties a model's authority to a location at sign-in. The sign-in drafts (`claude-build/signin-core-2026-11-30`) and the core design should take that up when they're next revised.

---

## 12. Axiom check

- **1:** grants are Matthew's (SQ-1 to SQ-4). Unruled authority is marked UNKNOWN.
- **2:** reuses SQL storage and SeqAddr's grammar, tails, faces and inheritance.
- **4:** each part carries its why.
- **6:** no overwrite verb. History reads the past without changing it.
- **7:** what isn't decided or tested is named (§7.2, §9.2, M1–M3).
- **8:** RESOLVE answers say where the rule came from.
- **9:** a simulation and hand-derived answers, not proof. An independent checker runs trial 1.
