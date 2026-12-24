# Phase 3 — kill window on `returns submit`

Reproduces Prima’s Dec 23 meta-lag lock-up on throwaway projects. **Does not touch Worldcraft.**

## Env

| Variable | Default |
| --- | --- |
| `WS_BIN` | `/tmp/ws-fc3f249-build/target/release/ws` |
| `PK_BASE` | `/tmp/ws-pk/base` |
| `PK_TRIAL` | `/tmp/ws-pk/trial` |
| `PK_BIG` | `/tmp/ws-pk/big` |
| `SWEEP_TRIALS` | `250` |

Build pin: `fc3f249568558e8c403736544aa63f9ba15bf794`.

## Run

```bash
export WS_BIN=/path/to/ws
bash jobs/2026-12-23-interrupted-recovery/phase3-kill-window/prep.sh
python3 jobs/2026-12-23-interrupted-recovery/phase3-kill-window/sweep.py
python3 jobs/2026-12-23-interrupted-recovery/phase3-kill-window/more.py
```

Recorded Prima counts: [`PRIMA-RUN.md`](PRIMA-RUN.md). Checker replay: [`CURSOR-RUN.md`](CURSOR-RUN.md). Tamper baseline: `python3 refusals.py` → [`REFUSALS-OUTPUT.txt`](REFUSALS-OUTPUT.txt).