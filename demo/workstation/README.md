# Minimum ws demo (beside wf)

This is **not** the `wf` binary on branch `wf`. It tests the v2 workstation core design.

## Run

```bash
cd demo/workstation/sample-worker
python3 ../ws.py
```

Manual sign-in for tests:

```bash
python3 ../ws.py sign-in as test-name builder
```

Between jobs, the job gate accepts **commands** (`stop`, `help`, `show pack`, …) or Enter to continue into the why prompt. On resume, ws prints a short frame (goal, jobs already answered, next job, hand-back field names).

## Layout

| Path | Role |
| --- | --- |
| `ws.py` | Demo guided CLI |
| `fixtures/packs/` | Practice page 10.10.10.9091 |
| `sample-worker/.ws/` | Worker station files after run |

Compute push is `sample-worker/.ws/outbox/PUSH-STUB.json` only.