# DRAFT — SeqQL trial 1: fixture and expected answers (rev 3)

**DRAFT. Not run.** This is the companion to `SEQQL-PROPOSAL.md` (rev 2), which this file calls PROP.
It has two parts:
- **§1–§3 (to run):** a first read-only trial for an independent checker. The expected answers were **derived by hand by Claude** from the rules in PROP. Nothing in §1–§3 has been run.
- **§4 (already run):** the throwaway simulation run on 2026-12-02, with its fixture and its output verbatim. It used rev 1's rules and is kept only as history.

All data is synthetic. The addresses are test addresses on a test desk (`90`), not real pages.

---

## 1. Fixture

**The viewer** for every case is `grok-3`, at level worker (CD-D50). Its grant is book `90.99.01` only (CD-D51).

**Each page has its own log** (face 09, R28). `n` is the line number in that page's log. There is no shop-wide order in this trial (PROP §7).

Book `90.99.01` (granted):

| Page | n | Address | Kind | Content |
|---|---|---|---|---|
| 0000 | 1 | `90.99.01.0000.00` | stamp + registry | title `dev book one`; registry: `grok-3` worker (CD-D53) |
| 1400 | 1 | `90.99.01.1400.00` | stamp | title `dev band 14`; band register: `grok-3` (CD-D12) |
| 1403 | 1 | `90.99.01.1403.00` | stamp | title `kernel template: return face` |
| 1403 | 2 | `90.99.01.1403.01` | put | goals: "a return-face template with checks" |
| 1403 | 3 | `90.99.01.1403.03` | put | menu: sections `fields`, `checks`, `examples` |
| 1403 | 4 | `90.99.01.1403.05.01` | tail | `pack` by `prima` |
| 1403 | 5 | `90.99.01.1403.05.01` | tail | `open` by `grok-3` |
| 1403 | 6 | `90.99.01.1403.05.01` | tail | `return` by `grok-3`: "MVP not met" |
| 1403 | 7 | `90.99.01.1403.05.01` | tail | bare (closed) by `prima` |
| 1403 | 8 | `90.99.01.1403.05.02` | tail | `pack` by `prima` |
| 1403 | 9 | `90.99.01.1403.08` | link | target `90.99.02.1403` (crosses the grant) |
| 1403 | 10 | `90.99.01.1403.05.02` | tail | `open` by `grok-3` |
| 1404 | 1 | `90.99.01.1404.00` | stamp | title `kernel template: check note` |
| 1404 | 2 | `90.99.01.1404.05.01` | tail | `pack` by `prima` |
| 1404 | 3 | `90.99.01.1404.05.01` | tail | `open` by `grok-3` |

Book `90.99.02` (**not** granted to `grok-3`):

| Page | n | Address | Kind | Content |
|---|---|---|---|---|
| 0000 | 1 | `90.99.02.0000.00` | stamp + registry | title `dev book two`; registry: `grok-5` worker |
| 1403 | 1 | `90.99.02.1403.00` | stamp | title `kernel template: return face` (**the same title** as `90.99.01.1403`) |
| 1403 | 2 | `90.99.02.1403.03` | put | menu: sections `fields`, `private notes` |
| 1403 | 3 | `90.99.02.1403.05.01` | tail | `pack` by `prima` |
| 1403 | 4 | `90.99.02.1403.05.01` | tail | `open` by `grok-5` |

Shelf `90.99` (its own book `90.99.00`):

| Page | n | Address | Kind | Content |
|---|---|---|---|---|
| 0056 | 1 | `90.99.00.0056.01` | put | rule `drafting`: "every new face starts as draft". Book `90.99.01` has no `0056` page, so it inherits this rule (SEQ §2.5) |

**Variant B** is the same fixture with all of book `90.99.02` removed. Every case below must give a **byte-identical** answer in variant A and variant B (PROP §3.1). The one exception is a link stored on the viewer's own page, which by SQ-3 says whether its target exists: that's T5's line 9 and T9.

---

## 2. Cases and expected answers

The viewer is `grok-3`. Answers show page number and title, never full addresses (CD-D40, CD-D42).

| # | Asked (as the model says it) | Expected answer | Why (source) |
|---|---|---|---|
| T1 | `MENU "return face"` | one menu: page 1403, `kernel template: return face`, sections `fields`, `checks`, `examples` | the menu verb (R35). Title search runs inside the grant first, so book two's page and its `private notes` section are never seen (PROP §3.1) |
| T2 | `FIND page 1403 "kernel template: return face"` | one page: 1403 in the viewer's own book. No "more than one match" message | the title resolves inside the grant only. An ambiguity message would reveal that book two exists (PROP §3.1) |
| T3 | `FIND passes WHERE tail = 'open'` (the clerk compiles this to `*.*.*.*.05` inside the grant) | pass 05.02 on page 1403, `open`, `grok-3`; and pass 05.01 on page 1404, `open`, `grok-3` | the grant becomes the address prefix, so book two's open pass is never read (PROP §3.1, §5) |
| T4 | `COUNT passes BY tail` | `bare`: 1, `open`: 2 | COUNT counts stored records in the grant (PROP §4.3) |
| T5 | `HISTORY page 1403` | the 10 lines of that page's log, in `n` order. Line 9 shows **variant A:** "link: the target exists, outside your grant; request access". **Variant B:** "link: the target was not found". Neither shows a title, address or content | single-page history (PROP §7.1). A link out of the grant says whether its target exists and offers a request, but is never followed (SQ-3; PROP §3.3) |
| T6 | `HISTORY page 1403 AS OF 6` | lines 1–6. The state at line 6: pass 05.01 is `return`, and pass 05.02 and the link don't exist yet | single-page AS OF: line 6 of that page's own log (PROP §7.1) |
| T7 | `FIND page 0056` (the rule the book inherits) | "not found in your scope" | FIND returns stored records only, and nothing is stored at `90.99.01.0056`. The inherited rule is RESOLVE's job, which isn't in trial 1 (PROP §4.1–§4.2) |
| T8 | any request that names book two, or a page only book two has | "not found in your scope", the same reply as for an address that doesn't exist anywhere | not-found and not-permitted can't be told apart (PROP §3.2) |
| T9 | `FIND page 1403 face 08` | one link record. **Variant A:** "the target exists, outside your grant; request access". **Variant B:** "the target was not found" | the link is stored in the viewer's own book, so it shows. Existence is stated, but nothing of the target is shown (SQ-3; PROP §3.3) |
| T11 | after T9 in variant A, the viewer asks to request access | a request is recorded, naming the viewer, its own page and the link. No access is given. During construction it goes to a lead through a wf pack or return | the request path only. A grant is the lead's or Matthew's act (SQ-3; CD-D52) |
| T10 | `PROPOSE`, `UPDATE`, `DELETE`, or raw SQL text | refused, and the refusal is recorded | trial 1 is read-only. SeqQL has no UPDATE or DELETE (PROP §4.4) |

**Variant B check:** run T1–T10 again with book two removed. Every answer must be unchanged, **except** T5 line 9 and T9, which must change exactly as shown. T11 runs in variant A only.

---

## 3. What the checker verifies

The checker must be someone other than Claude (axiom 9). Until the guardian exists, the basic checker runs this (CD-D33).

1. Loads the fixture exactly as written in §1.
2. Runs T1–T11 in variant A, then T1–T10 in variant B.
3. For each case, records the answer word for word and compares it with §2.
4. Records **measured** times as information only, with no target (PROP §8).
5. Reports any case where §2's expected answer is itself wrong under PROP's rules. That's a design bug to send back, not a pass or a fail of the build.

**Nothing in §1–§3 has been run by anyone.**

---

## 4. Already run (2026-12-02, Claude, throwaway, rev 1 rules)

**What ran:**
- A Python 3.14 script with SQLite in memory, on WHITE01, in Claude's scratch folder.
- It is not in the repo and is not Workshop code (t724u). It is kept here only as a record.

**How it differed from rev 2:**
- It used **one shop-wide log** (`seq` 1–14) rather than per-page logs.
- Its `*` ended the pattern at that axis, so anything written after a `*` (such as the `.05` in `*.*.*.*.05.*`) was ignored. That's why its second and third runs only show face 05 rows: the fixture had no other open tails. Rev 2's grammar fixes this (PROP §5). Its `14??` meant pages 1400–1499.
- Its scope test used a book prefix.

**The rows it loaded, in order** (`seq`: address, kind, actor, body, tail):

```
1  90.99.01.1400.00     put   prima   band entry; registered: grok-3, grok-4     (title dev band 14)
2  90.99.01.1401.01     put   prima   goals + MVP: return-face template           (title dev band 14 stage)
3  90.99.01.1403.01     put   prima   goal: kernel template return face           (title kernel template: return face)
4  90.99.01.1403.05.01  tail  prima   pack                 tail pack
5  90.99.01.1403.05.01  tail  grok-3  claim                tail open
6  90.99.01.1403.05.01  tail  grok-3  return: MVP not met  tail return
7  90.99.01.1403.05.01  tail  prime   closed               tail (bare)
8  90.99.01.1403.05.02  tail  prima   pack                 tail pack
9  90.99.01.1403.05.02  tail  grok-4  claim                tail open
10 90.99.01.1404.01     put   prima   goal: kernel template check note            (title kernel template: check note)
11 90.99.01.1404.05.01  tail  grok-3  claim                tail open
12 90.99.01.1403        link  prima   -> 00.00.02.0012
13 00.00.02.0012        link  prima   -> 00.00.02.0000
14 90.99.02.1203.05.01  tail  grok-5  claim                tail open
```

**Its output, verbatim:**

```
SeqQL> FIND 90.99.01.14??.05.* WHERE tail = 'open'
    ('90.99.01.1403.05.02', 'open', 'grok-4', 'claim')
    ('90.99.01.1404.05.01', 'open', 'grok-3', 'claim')
SeqQL> FIND *.*.*.*.05.* WHERE tail = 'open'
    ('90.99.01.1403.05.02', 'open', 'grok-4', 'claim')
    ('90.99.01.1404.05.01', 'open', 'grok-3', 'claim')
    ('90.99.02.1203.05.01', 'open', 'grok-5', 'claim')
SeqQL> FIND *.*.*.*.05.* WHERE tail = 'open'   [viewer book 90.99.01]
    ('90.99.01.1403.05.02', 'open', 'grok-4', 'claim')
    ('90.99.01.1404.05.01', 'open', 'grok-3', 'claim')
SeqQL> HISTORY 90.99.01.1403.05.01
    (4, 'pack', 'prima', 'pack', 'a2eb7b62')
    (5, 'open', 'grok-3', 'claim', '511e741e')
    (6, 'return', 'grok-3', 'return: MVP not met', '29a1398e')
    (7, '', 'prime', 'closed', 'f464f789')
SeqQL> FIND 90.99.01.1403.05.* AS OF 6
    ('90.99.01.1403.05.01', 'return', 'grok-3', 'return: MVP not met')
SeqQL> COUNT 90.99.01.14??.05.* BY tail
    ('bare (closed)', 1)
    ('open', 2)
SeqQL> LINKS FROM 90.99.01.1403 DEPTH 2
    ('90.99.01.1403', 0)
    ('00.00.02.0012', 1)
    ('00.00.02.0000', 2)
SeqQL> UPDATE 90.99.01.1403.05.01 SET tail='return'
    refused: SeqQL has no UPDATE or DELETE: a change is a new entry through the clerk (axiom 6)

hash chain verifies: True
```

**What this run does not show under rev 2:**
- Its "AS OF 6" was shop-wide `seq` 6, which rev 2 doesn't allow yet (PROP §7.2).
- Its scoped run filtered after reading. Rev 2 requires scope before lookup (PROP §3.1).
- Its link walk crossed into `00.00.02` with no grant check (PROP §3.3).
- It printed full addresses, which a worker must never see (CD-D40).
