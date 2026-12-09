# WF-CHAIN — pass **05.11** (report branch only)

Sub-lead run **CURSOR-S1-FRAMING-11**. Checker matches seqs to `pages/90.50.10.0498/log.jsonl` and `pages/90.50.10.0413/log.jsonl` on **packs**.

| # | log seq | Command | Prior `Next:` (or deviation) | Followed by |
| ---: | ---: | --- | --- | --- |
| 1 | **234** | (prior) 05.10 failed close | board: face **06** then draft | #2 |
| 2 | **235–236** | lockout **05**, face **06** brief note (05.11), release | verify reprinted **05.10** WO | #3 |
| 3 | **238–239** | lockout **04**, try-out, `wf draft … 11` | face **06** note | #4 |
| 4 | — | *Deviation:* duplicate face **06** brief (**242**) after failed pack on stale pin **06** | — | #5 |
| 5 | **251** | `wf draft … --pass 11` (redraft) | stale pin fixed | #6 |
| 6 | **254** | `wf pack 90.50.10.0498 11` | redraft **Next:** pack (release **04**, lockout **05**, try-out) | #7 |
| 7 | **255** | `wf issue … 11` | pack **Next:** claim | #8 |
| 8 | **257–258** | builder lockout **05**, try-out, `wf claim … 11` | issue **Next:** claim | #9 |
| 9 | **259–260** | builder `wf release` (claim stays open) | claim Next: push/return later | #10 |
| 10 | **70–71** | Prima lockout **0413** **05**, try-out, **one** face **06** note | parallel while **258** open | #11 |
| 11 | **261–262** | Parallel-1 lockout **0498** **05**, `wf claim … 11` → **refused** (no log seq) | stderr only | #12 |
| 12 | **262–263** | Prima lockout **05**, face **06** refusal record (verbatim line), release | durable record for crit 9 | #13 |
| 13 | **265–266** | `wf return … 11 --commit 0f96a80f…` | push @ origin | #14 |
| 14 | **267** | builder `wf release` | return **Next:** checker | — |

Refusal stderr (not logged by wf): `wf: refused: 05.11 is already claimed by Cursor-Builder-1 (first claim wins)`

Model: Cursor (sub-lead/planner/checker)