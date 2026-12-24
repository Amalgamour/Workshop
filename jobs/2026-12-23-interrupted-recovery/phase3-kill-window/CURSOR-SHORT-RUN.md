# Abbreviated replication (Cursor, not Prima counts)

**Env:** release `ws` built from pin on `work/cursor`; `SWEEP_TRIALS=15` only.

- `SIM` after forced old `meta.json`: verify/rebuild/retry exit **1**, error meta deflated (matches Prima).
- `on-log-change` 15/15: locked with meta **6**, events **6**, last line OK.

Full counts: use [`PRIMA-RUN.md`](PRIMA-RUN.md). Checker should run `sweep.py` with `SWEEP_TRIALS=250`.