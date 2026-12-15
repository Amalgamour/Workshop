# Research notes — SeqAddr paper (draft 01)

Sources per `SOURCE-LIST.md` only. Commit for `prima/build` files: `97c6309af4b7995376455df3591ea1a86e78a019`. Commit for lab file: `24751760306928b9ca3c59aafe54c8a0fd0e266d`.

## Source log

| # | Path | Read scope |
| --- | --- | --- |
| 1 | `docs/spec/seqAddr.md` | Full (369 lines) |
| 2 | `docs/spec/SEQ-GUIDE.md` | Full guide structure; examples sections 1–11, derived lines, blocks |
| 3 | `docs/spec/seqpage.md` | Full (263 lines) |
| 4 | `docs/spec/face00.md` | Sections 0–1 stamp/registry; skim types section |
| 5 | `docs/spec/KERNEL-FILE-TITLES.md` | Full |
| 6 | `docs/spec/Axioms.md` | Full |
| 7 | `docs/design/SEQ-FILE-PLAN.md` | Plain summary + Steps 1–2 framing (lines 1–80); marked draft plan `7`, not law |
| 8 | `labs/0702/LAB-0702-SEQ-GRAMMAR.md` | Sections 0–2.1; confirms book-as-store vs page `.seq` as view |

---

## Claims mapped to path + SHA

### Nature of SeqAddr

| Claim | Source |
| --- | --- |
| SeqAddr is a file type where a page has several **faces** for different readers (agents, compute, users). | `docs/spec/seqAddr.md` @ `97c6309a`, §“What it is” |
| Axioms give shape; seqAddr is the **geometry**. | `docs/spec/seqAddr.md` @ `97c6309a`, header |
| A cite (`axioms:`) runs nothing and permits nothing. | `docs/spec/Axioms.md` @ `97c6309a`; `seqAddr.md` §5.3 |

### Five axes and owner rule

| Claim | Source |
| --- | --- |
| Axes `DD.SS.BB.PPPP.FF`; widths fixed; counter `NN` attaches to faces only. | `seqAddr.md` §1.1–1.2 @ `97c6309a` |
| `00` = owner of level above; `99` = pointer; desks `10–98` user env. | `seqAddr.md` §1.2–1.3 @ `97c6309a` |
| Identity: every container has page `0000` with title in stamp. | `seqAddr.md` §1.5 @ `97c6309a` |
| Page identity face is `PPPP.00` (stamp); faces carry no stamp. | `seqAddr.md` §1.5 @ `97c6309a` |

### Reading, short form, finding

| Claim | Source |
| --- | --- |
| Page is 4-digit anchor; infer missing ancestors from active book. | `seqAddr.md` §2.1 @ `97c6309a` |
| Leading dot = active page relative address. | `seqAddr.md` §2.3 @ `97c6309a` |
| Users may use short form; models write full address and echo inheritance. | `seqAddr.md` §2.4 @ `97c6309a` |
| Finding walks `book → shelf.00 → desk.00.00 → kernel`; first match wins; never guess. | `seqAddr.md` §2.5 @ `97c6309a` |

### Titles and tails

| Claim | Source |
| --- | --- |
| Title is label not identity; stamp title is truth; mismatch elevated. | `seqAddr.md` §3 @ `97c6309a` |
| Workflow tails (`pack`, `open`, `return`, `review`) on counters only. | `seqAddr.md` §4 @ `97c6309a` |

### Faces and cards

| Claim | Source |
| --- | --- |
| Face 00 identity; 01 law; 02 schema; 03 operate; 04 user; 05 tasks; 06 notes; 08 map. | `seqAddr.md` §5.1 @ `97c6309a` |
| Page needs 00 + ≥1 of 01–06 or 08; 04 pairs with 01/02 for humans. | `seqAddr.md` §5.2–5.4 @ `97c6309a` |
| Cards are `##` headings with keys; types per face default. | `seqAddr.md` §5.3 @ `97c6309a` |
| Face 05 counted passes + separate **seat** address without counter. | `seqAddr.md` §5.7 @ `97c6309a` |

### Book layout and bands

| Claim | Source |
| --- | --- |
| Kernel templates pages `0000–0999`; user space `1000–9998`. | `seqAddr.md` §6 @ `97c6309a` |
| Band digit `D` in `NDNN`; band heads at `PP00`; `PP99` continuation. | `seqAddr.md` §6.1 @ `97c6309a` |

### Pointers and links

| Claim | Source |
| --- | --- |
| `99` lists continuations; face 08 records links; back-links required. | `seqAddr.md` §7 @ `97c6309a` |

### Versioned work-placement notes (later step, does not erase earlier lines)

| Claim | Source |
| --- | --- |
| Work starts desk/shelf/book ≥10; pages `0000–0099` reserved; current work band `0400` (versioned note v1). | `seqAddr.md` §10 @ `97c6309a` |
| Lab band `0700–0799`; stage bands `0400, 1400, …`; labs linked via face 08, not matching numbers (v2 note). | `seqAddr.md` §11 @ `97c6309a` |

### `.seq` page file

| Claim | Source |
| --- | --- |
| Book is real copy; `.seq` is one-page view; import is proposal only. | `seqpage.md` §1 @ `97c6309a`; `SEQ-GUIDE.md` §2 @ `97c6309a` |
| Face 00 **registry** first; lossless round trip; plain ASCII (R4). | `seqpage.md` §3–4 @ `97c6309a` |
| Filename `DD.SS.BB.PPPP.title.seq`; title from face 00. | `seqpage.md` §2 @ `97c6309a` |
| Derived `:=` lines checked not imported. | `seqpage.md`; `SEQ-GUIDE.md` §8 @ `97c6309a` |

### Face 00 stamp/registry (draft spec)

| Claim | Source |
| --- | --- |
| Face 00 holds stamp, type, registry (R10, R19). | `face00.md` §0 @ `97c6309a` |
| Stamp fields include address, title, type, state, axioms, lineage (some PROPOSED). | `face00.md` §1 @ `97c6309a` |

### Kernel file names

| Claim | Source |
| --- | --- |
| One kernel `.md` per face; name embeds title from stamp after page; page 0000 has no title in name. | `KERNEL-FILE-TITLES.md` @ `97c6309a` |
| Build elevates title mismatches; never silently fixes. | `KERNEL-FILE-TITLES.md` @ `97c6309a` |

### Storage design plan (open, not seated law)

| Claim | Source |
| --- | --- |
| Plan proposes small files per face; whole-book `.seq` as export; face 00 registry with locked vs open fields. | `SEQ-FILE-PLAN.md` plain summary @ `97c6309a` (state: draft `7`) |

### Lab grammar synthesis

| Claim | Source |
| --- | --- |
| Lab restates: one page per `.seq`; book is authoritative store; R26 updated stored form to small files while page `.seq` remains a view. | `LAB-0702-SEQ-GRAMMAR.md` §1 @ `2475176` |
| Address grammar table aligns with seqAddr axes. | `LAB-0702-SEQ-GRAMMAR.md` §2.1 @ `2475176` |

### Axioms used in paper framing

| Claim | Source |
| --- | --- |
| Authority granted not claimed; lineage add steps don't rewrite past; connection must be written; addresses ranked for stable storage. | `Axioms.md` axioms 1, 6, 8 @ `97c6309a` |

---

## Gaps (not asserted in draft)

- SEQ-FILE-PLAN rulings and many Steps are design proposals (`7`), not spec law.
- `seqAddr.md` §9 “not yet designed” lists open C* items.
- `face00.md` is DRAFT; fields marked `7` or PROPOSED.
- `seqpage.md` status draft `9` (not through hostile trial per header).