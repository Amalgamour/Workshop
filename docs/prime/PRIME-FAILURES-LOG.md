# Prime failures log

**Why this exists (Director, t949u, Dec 15, 2026):** so Prima can see every miss, why it happened and how, and keep a running tally. Each miss should sting. Like paying a man to work on his own house, so each day he sees where he went wrong.

**Rule:** every time Matthew catches a Prima mistake, or Prima catches her own, add a row the same turn and bump the tally. Never delete a row. Read this page before writing any brief.

## Running tally (by kind of failure)

Counts before Dec 15 were back-filled from memory and the catch log, so they are the lowest they could be.

| Kind | Rules | Before Dec 15 | Since Dec 15 | Total |
|---|---|---:|---:|---:|
| K1 Did the work herself instead of handing it off | PR-13, PR-107 | 9 | 0 | 9 |
| K2 Made Matthew a gear, or asked what was already answered | PR-25, PR-52, PR-67, PR-106 | 7 | 0 | 7 |
| K3 Started or ordered work before his plan check or go | PR-35, PR-36, PR-38, PR-39 | 6 | 1 | 7 |
| K4 Hand-off gaps and session sprawl | PR-16, PR-27 | 6 | 2 | 8 |
| K5 Did not read approved designs and rulings first | PR-20, PR-46, PR-77 | 5 | 1 | 6 |
| **All** | | **33** | **4** | **37** |

Back-fill sources: t572u, t614u-t615u, t636u, t676u, t771u, t798u, t800u, t867u, t888u (K1); t189u, t384u, t494u, t642u, t802u, t804u, t816u (K2); t706u, t907u, t910u, t911u, t900u-t908u world lab (K3); t653u, t731u, t732u-t733u, t839u, t840u, t856u (K4); t414u-t416u, Dec 1 v17/v18, t649u-t651u (K5). Catch log: 27 of 70 rows (Nov 23-30) were Prima's own.

## Rows

| # | Date | Caught by | Kind | Rule broken | What I did | Why it happened | Cost | Fix |
|---|---|---|---|---|---|---|---|---|
| F-001 | Dec 14-15 | Matthew t942u-t943u | K5 | Briefs start from approved core designs (t943u) | Wrote the Step 1 board brief without the Workstation core design; the board came out off-design (t0001 ids, clipped help, no model drive, not wired to packs) | I went for speed and wrote from memory of the plan, not from the design files | A wasted build, PR #66 reference only, his review time and energy | Every brief now names design paths + SHAs and is checked against them; level 3 companion planned |
| F-002 | Dec 15 | Matthew t938u | K3 | Never order work while he reviews | Sent a fix run for the help screen while he was still playing with the board | I treated a found bug as an obvious next step | Cancelled run; he had to stop me | Collect his findings, wait for his go |
| F-003 | Dec 15 | Prima, then Matthew t947u-t948u | K4 | Fixed sessions only; long careful runs (t840u, t856u, t910u) | The core-loop brief did not say "never start new sessions" or "take your time"; the sub-prime built in 5 minutes, spawned new builders and threw their work away | I assumed the sub-prime knew the team rules; I did not put them in the brief | Wasted Cursor runs; a redo; he had to teach the rule again | Team, pace and request-more-team rules go in every sub-prime brief |
| F-004 | Dec 15 | Prima | K4 | Brief must define what he will see (t910u) | My redo brief asked for "a recording" without saying a live model must decide the moves; it returned a scripted terminal and no code change | I did not define the finished result in his words | Another round that did not meet the MVP | State the exact end result he will see, and what does not count |
