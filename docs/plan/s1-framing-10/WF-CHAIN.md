# WF-CHAIN — pass **05.10** (report branch only)

Sub-lead run for **CURSOR-S1-FRAMING-10**. Checker compares this table to `pages/90.50.10.0498/log.jsonl` and `pages/90.50.10.0413/log.jsonl`.

| # | log seq | Command | Prior stdout `Next:` (or deviation) | Followed by |
| ---: | ---: | --- | --- | --- |
| 1 | **190–192** | verify/fix + face **06** note + release (0498) | board after **05.09** close | #2 |
| 2 | **197–198** | lockout **04**, try-out, `wf draft … 10` (0498) | face **06** note **191** | #3 |
| 3 | **202–204** | lockout **05**, `wf pack` / `wf issue` **10**, release (0498) | draft **Next:** pack on face **05** | #4 |
| 4 | **206–207** | builder lockout **05**, `wf claim` **10** (0498) | issue **Next:** claim | #5 |
| 5 | **64–66** | Prima lockout + face-write **06** on **0413** (parallel note) | *Parallel while #4 claim open* | #6 |
| 6 | — | builder `wf release` **0498**; Parallel-1 lockout + `wf claim 10` | *Deviation:* live refusal is `already claimed … (first claim wins)`; named record in artifacts includes open-claim template text | #7 |
| 7 | **211** | Prima `wf unclaim 10` (0498) | *Deviation:* redo claim capture after mistaken early parallel timing | #8 |
| 8 | **214–215** | builder reclaim **10**; repeat parallel refusal capture | holds claim through build | (evidence push) |
| 9 | **226** | `wf return 10 --branch pass/…05.10 --commit 8cf3f6f7…` | push @ origin then return | #10 |
| 10 | **227** | `wf release` (builder) | return **Next:** checker | — |

**0413:** no new pass opened; only face **06** note at seq **65** (`CURSOR-S1-FRAMING-10 parallel 0413…`) while **0498** claim seq **207**/**215** was open.

`try-out` rows omitted when unchanged from prior lockout.

Model: Cursor (sub-lead/planner/checker)