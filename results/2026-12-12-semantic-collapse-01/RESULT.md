# Result: semantic-collapse-01

```text
test_or_lab: labs/semantic-collapse-01/
workstation_sha: 2dfdc04c323c3b91cf806d3be109900156654dd4
date_cst: 2026-12-12 ~03:15 PM CST
kind: lab
verdict_or_note: mock pilot only — not proof; live run blocked (no API key)
```

## Pilot run

- **Mode:** `mock` (deterministic toy agents; BoW cosine vs window 0).  
- **Rounds:** 50, window 5.  
- **Harness:** `labs/semantic-collapse-01/harness.py --mode mock --rounds 50 --arms both`  
- **Artifacts:** `metrics.json`, `workstation_sha.txt`

## Summary (mock — OP-SC-3: not comparable to NMI magnitudes)

| Arm | Final semantic displacement (1 − cos to w0) | Unique unigrams (final) | Terminal mean cos to w0 |
| --- | --- | --- | --- |
| **A plain** | **0.000** | 9 | 1.000 |
| **B Workshop** | **0.006** | 24 | 0.993 |

Toy **B** kept slightly higher displacement and richer lexicon than **A** in this plumbing run. **No** inference about real LLMs or axioms until live replication.

## Live run status

See [PILOT-REQUEST.md](./PILOT-REQUEST.md). **Not executed** — `OPENAI_API_KEY` unset on bench VM.

**This lab result must not be read as a test pass.**

Model: Cursor (researcher)