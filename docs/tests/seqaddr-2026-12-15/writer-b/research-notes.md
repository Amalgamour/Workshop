# Research notes — SeqAddr paper (draft 01)

Sources read via `git show` at pinned commits only (`SOURCE-LIST.md`).

| # | Path | Commit |
| --- | --- | --- |
| 1 | `docs/spec/seqAddr.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| 2 | `docs/spec/SEQ-GUIDE.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| 3 | `docs/spec/seqpage.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| 4 | `docs/spec/face00.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| 5 | `docs/spec/KERNEL-FILE-TITLES.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| 6 | `docs/spec/Axioms.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| 7 | `docs/design/SEQ-FILE-PLAN.md` | `97c6309af4b7995376455df3591ea1a86e78a019` |
| 8 | `labs/0702/LAB-0702-SEQ-GRAMMAR.md` | `24751760306928b9ca3c59aafe54c8a0fd0e266d` |

## Claims mapped to sources

| Claim | Source |
| --- | --- |
| SeqAddr: a page has several faces for different readers (agents, compute, users). | seqAddr.md §What it is |
| Axioms are shape; seqAddr is geometry. | seqAddr.md intro |
| Five axes: DD, SS, BB, PPPP, FF; counter NN not an axis. | seqAddr.md §1.1 |
| 00/0000 = owner; 99/9999 = pointer; desks 00 kernel, 10–98 user. | seqAddr.md §1.2–1.3 |
| Identity pages 0000; page identified by face 00 stamp. | seqAddr.md §1.4–1.5 |
| Page anchor inference; finding chain to kernel; never guess. | seqAddr.md §2 |
| Titles are labels; stamp is truth; tails on pages/faces/counters. | seqAddr.md §3–4 |
| Face table 00–08; cards; 04 explains 01/02; face 05 seat vs counters. | seqAddr.md §5 |
| Book ranges 0000–9999; bands NDNN; continuation 99. | seqAddr.md §6–7 |
| BNF grammar §8; axiom chains not addresses. | seqAddr.md §8 |
| Work starts desk/shelf/book ≥10; band 0400 door; labs 0700–0799. | seqAddr.md §10–11 |
| .seq = one page view; book is real; import is proposal; R4 ASCII. | seqpage.md, SEQ-GUIDE.md |
| Face 00 = registry + stamp + type (draft). | face00.md |
| Kernel filenames embed title from stamp; mismatch elevated. | KERNEL-FILE-TITLES.md |
| Nine axioms; axioms: field cites; 1.7.8 cold set; trial `9`. | Axioms.md |
| Stored small files; book .seq export; face 00 registry (plan, open). | SEQ-FILE-PLAN.md summary |
| Lab 0702 ties grammar to seqpage/seqAddr; import proposal; R26 store. | LAB-0702-SEQ-GRAMMAR.md §1 |