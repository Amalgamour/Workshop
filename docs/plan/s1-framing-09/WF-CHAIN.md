# WF-CHAIN — pass **05.09** (report branch only)

Sub-lead run for **CURSOR-S1-FRAMING-09**. Checker compares this table to `pages/90.50.10.0498/log.jsonl`.

| # | log seq | Command | Prior stdout `Next:` (or deviation) | Followed by |
| ---: | ---: | --- | --- | --- |
| 1 | **171** | `wf lockout 90.50.10.0498 04 --reason draft --as Prima` | (board: draft 05.09) | #2 |
| 2 | — | `wf try-out 90.50.10.0498 --as Prima` | **Next:** try-out (from #1) | #3 |
| 3 | **172** | `wf face-write 90.50.10.0498 06 --section note --text … --as Prima` | *Deviation:* try-out prints no Next line; face 06 note required before draft per board | #4 |
| 4 | **173** | `wf draft 90.50.10.0498 --file /tmp/pack-0498-05.09-draft.txt --as Prima` | (face 06 note done) | #5 |
| 5 | — | `wf release 90.50.10.0498 --as Prima` | *Deviation:* drafted **Next:** `wf pack … 9` — released face **04** first (pack face needs lockout **05**) | #6 |
| 6 | **175** | `wf lockout 90.50.10.0498 05 --reason pack --as Prima` | (release cleared holder) | #7 |
| 7 | — | `wf try-out 90.50.10.0498 --as Prima` | **Next:** try-out (from #6) | #8 |
| 8 | **176** | `wf pack 90.50.10.0498 9 --as Prima` | pack after try-out on face **05** | #9 |
| 9 | **177** | `wf issue 90.50.10.0498 9 --as Prima` | pack job: claim | #10 |
| 10 | **178** | `wf release 90.50.10.0498 --as Prima` | *Deviation:* issued **Next:** claim — released face **05** before publish/claim | #11 |
| 11 | — | `wf publish-pack 90.50.10.0498 9 --as Prima` | *Deviation:* publish to `packs` (no page-log seq; packs commit `61409e89`) before builder claim | #12 |
| 12 | **179** | `wf lockout 90.50.10.0498 05 --reason build --as Cursor-Builder-1` | (issue Next was claim; lockout required before claim) | #13 |
| 13 | — | `wf try-out 90.50.10.0498 --as Cursor-Builder-1` | **Next:** try-out (from #12) | #14 |
| 14 | **180** | `wf claim 90.50.10.0498 9 --as Cursor-Builder-1` | issue **Next:** claim | (work + push) |
| 15 | **181** | `wf return 90.50.10.0498 9 --branch pass/90.50.10.0498.05.09 --commit adba000e… --file .workshop/returns/90.50.10.0498.05.09.md --as Cursor-Builder-1` | open pass: push then return | #16 |
| 16 | **182** | `wf release 90.50.10.0498 --as Cursor-Builder-1` | builder release after return (pack job) | — |

`try-out` rows have no log seq (read-only; not appended to page log).

Model: Cursor (sub-lead/planner/checker)