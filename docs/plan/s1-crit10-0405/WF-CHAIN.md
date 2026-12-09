# WF-CHAIN — pass **05.01** (report branch only)

Sub-lead run **CURSOR-S1-CRIT10-01** on **90.50.10.0405**. Checker matches seqs to `pages/90.50.10.0405/log.jsonl` on **packs**.

| # | log seq | Command | Prior stdout `Next:` (or deviation) | Followed by |
| ---: | ---: | --- | --- | --- |
| 1 | **1** | (prior) `init` by mat | page created grant `docs/plan/s1-crit10-0405/` | #2 |
| 2 | **2–4** | lockout **01**, `face-write 01` goal/why/done-when, release | board: face **01** | #3 |
| 3 | **5–7** | lockout **04**, face **04** goals, release | face **01** done | #4 |
| 4 | **14–16** | lockout **05**, face **06** note (CURSOR-S1-CRIT10-01), release | *Deviation:* duplicate face **01**/**04** writes **8–13** from first aborted lockout batch — log entries kept; pins use latest* | #5 |
| 5 | **17–18** | lockout **04**, try-out, `wf draft … 1` | face **06** note | #6 |
| 6 | **19** | `wf release` **04** | draft **Next:** pack | #7 |
| 7 | **20–21** | lockout **05**, try-out, `wf pack 1` | pack face **05** | #8 |
| 8 | — | `wf publish-pack 90.50.10.0405 1` | pack **Next:** issue path; *Deviation:* wf push failed (no git creds with isolated config); operator pushed packs commit **e553ee1e*** | #9 |
| 9 | **22** | `wf issue 1` | issued **Next:** claim | #10 |
| 10 | **23** | `wf release` | issue Next before claim | #11 |
| 11 | **24–25** | builder lockout **05**, `wf claim 1` | issue **Next:** claim | #12 |
| 12 | **26** | `wf return 1 --branch pass/…05.01 --commit e9faa46f…` | push @ origin | #13 |
| 13 | **27** | `wf verify … --fix` then builder `wf release` | *First run: release not on origin `packs` (CHECK PR #36 blocked); handoff fix pushed seq **27** (lockout **24**) on packs **`9c345b7b`* | — |

`try-out` rows omitted when stdout only confirms lock.

Model: Cursor (sub-lead/planner/checker)