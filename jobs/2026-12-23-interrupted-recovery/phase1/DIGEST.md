# Phase 1 raw case digest

| Point | Case | verify | rebuild | verify2 | retry | last_line |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | p1_after_pull | 0 | 0 | 0 | 0 | ok |
| | counts: `pack.pull_count=2` | | | | | |
| 2 | p2_during_impl | 0 | 0 | 0 | None | ok |
| 3 | p3_written_no_commit | 0 | 0 | 0 | 3 | ok |
| 4 | p4_committed_no_return | 0 | 0 | 0 | 6 | ok |
| | counts: `return.submit_count=1` | | | | | |
| 5a | p5a_sigkill_large | 1 | 1 | 1 | 1 | TRUNCATED |
| | kill: `before_bytes=5615 after_bytes=2097152 killed=1 landed_in_write_window=1` | | | | | |
| | counts: `return.submit=0` | | | | | |
| 5b | p5b_sigkill_tiny | 0 | 0 | 0 | 6 | ok |
| | kill: `before_bytes=5615 after_bytes=6832 killed=1 landed_in_write_window=1` | | | | | |
| 5c | p5c_truncated_log | 1 | 1 | 1 | 1 | TRUNCATED |
| 5d | p5d_leftover_tmp_lock | 0 | 0 | 0 | 0 | ok |
| 6 | p6_during_check | 0 | 0 | 0 | None | ok |
| | counts: `check.submit=1` | | | | | |
| 7a | p7a_checked_pre_closeout | 0 | 0 | 0 | None | ok |
| 7b | p7b_sigkill_accept | 0 | 0 | 0 | 6 | ok |
| | kill: `landed_in_write_window=1 before=7518 after=8380` | | | | | |
| | counts: `pack.accept=1` | | | | | |
| 7c | p7c_truncated_after_check | 1 | 1 | 1 | 1 | TRUNCATED |
