# Pilot request: semantic-collapse-01 (live LLM)

**Lab:** `labs/semantic-collapse-01`  
**Blocked:** 2026-12-12 CST — no paid API credentials on bench runner.

## What to run

```bash
export OPENAI_API_KEY=<Director-provided — never commit>
python3 labs/semantic-collapse-01/harness.py --mode live \
  --rounds 200 --window 10 --arms both \
  --out results/YYYY-MM-DD-semantic-collapse-01-live/
```

(`--mode live` not implemented yet on bench; wire to paper repo or implement chat+embed loop — **need** small follow-up once key is granted.)

## Credentials

| Name | Use |
| --- | --- |
| `OPENAI_API_KEY` | Chat: **gpt-4o-mini** × 3 agents @ temp **0.9**; embeddings: **text-embedding-3-large** (paper protocol) |

Do **not** print or store key values in `results/`.

## Rough cost (estimate only — OP-SC-7)

| Item | Order of magnitude |
| --- | --- |
| 200 rounds × 3 agents × ~300 tokens out | ~180k completion tokens / arm |
| Embeddings on cumulative windows | ~20 windows × 2 arms × 8k tokens | 

At public list pricing for gpt-4o-mini + embedding-3-large, **order ~USD 1–5 per arm** for 200-round pilot (verify current pricing before spend).

## Preferred replication path

Clone upstream simulation code (MIT):

- [https://github.com/TeerryKkkk/semantic-collapse-replication](https://github.com/TeerryKkkk/semantic-collapse-replication)  
- Zenodo [https://doi.org/10.5281/zenodo.23374539](https://doi.org/10.5281/zenodo.23374539)

Add **arm B** system prompt from `labs/semantic-collapse-01/PAGE.md` + `docs/AXIOMS.md` as a new condition; keep measurement pipeline unchanged.

Model: Cursor (researcher)