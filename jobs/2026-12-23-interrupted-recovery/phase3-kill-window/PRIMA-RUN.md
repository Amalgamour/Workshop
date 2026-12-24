# Prima kill-window run (Dec 23 2026 CST)

**Recorded by:** Prima  
**Binary:** Linux debug build of `ws` from source pin `fc3f249568558e8c403736544aa63f9ba15bf794`  
**Harness:** `prep.sh` + `sweep.py` + `more.py` (this folder)  
**Return file size:** ~643 bytes (`RETURN-blocked.json`, no multi-MiB pad)

## Mechanism (code order)

[`append`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs): `writeln!` to `events.jsonl` → `apply_event` in memory → bump `meta.next_event` → [`write_views`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) (pack/worker/knowledge JSON + **`meta.json` last**). Kill between log line durable and `meta.json` updated → [`assert_log_complete_vs_meta`](https://github.com/Amalgamour/Workshop/blob/fc3f249568558e8c403736544aa63f9ba15bf794/src/gate/store.rs) refuses open with *meta deflated* though last line is whole JSON.

## `sweep.py` — random SIGKILL during submit (250 trials)

| Outcome bucket | Count |
| --- | --- |
| Finished before kill | 63 |
| Killed before log grew; retry fine | 122 |
| Killed after log+meta; retry exit 6 | 34 |
| **Locked** (verify/rebuild fail, retry fail) | **31** |
| Torn last line | **0** |

## `sweep.py` — kill on log size change (250 trials)

| Outcome | Count |
| --- | --- |
| Locked | **250** |

## `more.py` — log-to-meta window (one submit each)

| Extra packs in project | ms log grew → meta.json mtime changed | ms total submit |
| --- | --- | --- |
| 0 | ~1.0 | ~3.4 |
| 100 | ~7.4 | ~27.3 |
| 400 | ~25.5 | ~101.0 |

## Manual observations (once each)

- **Simulated lag:** rewrite `meta.json` to pre-submit value after successful submit → verify/rebuild/retry all refuse (lock).
- **Delete `meta.json` by hand:** verify → rebuild → verify exit 0; pack `Returned` with one return; retry exit 6. **Observation only** — skips meta integrity checks.
- **Empty `meta.json`:** open/verify/rebuild/retry exit 1, EOF parse error — reproduced by **hand** in this note’s manual bullet; Prima’s random submit table did not count that bucket separately.

## Checker note (2026-12-24 UTC)

Prima’s line above said empty `meta.json` was “not seen on real kill.” Independent replay in [`CURSOR-RUN.md`](CURSOR-RUN.md) (same pin, 250 random kills during `returns submit`) saw **5** trials with **zero-byte** `meta.json` and the same EOF refusal. **This file’s outcome table is unchanged** — only the manual observation is clarified.

## Limits

Rates apply only when SIGKILL lands during `returns submit`. Real-world frequency unknown. Power loss and Windows not tested. Submit path only.

## Phase 1 `p5b` note

`p5b_sigkill_tiny`: `landed_in_write_window=1` but verify/rebuild **0** and retry **6** ([DIGEST](https://github.com/Amalgamour/Workshop/blob/bde6a0f4de143a3daa2b916866a934b39e91897b/jobs/2026-12-23-interrupted-recovery/phase1/DIGEST.md)). Kill was **during** submit, not after a completed submit; the run still **finished** writing log+views+meta before the probe — so it did **not** reproduce meta-lag lock-up.