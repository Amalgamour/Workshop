# Benchmark record: cheap researcher plus refiner (Nov 28, 2026)

Asked by Matthew (t601u to t609u).
The idea: cheap models do the first research pass, then a stronger model checks the sources and refines.
The question: C vs C++ vs Rust for the compute core.
The prompt was the same for all three first-pass runs.
Only one test ran at a time, and the meter was read between tests.

## How cost was measured

The only meter is the plan's weekly usage %. It's pooled: Grok Bot, Cursor cloud agents and anything else on the plan all count in it.
So each change below is approximate. Overlaps are noted.
The models run on $0 credits: Grok 4.5, 4.6, 4.7, Composer 2.5 and Auto. Others (Haiku and the like) need paid credits.

## Results

| Run | Model | Time | Usage change | Sources | Claims checked (8) | Scores acc/cov/clar/rules | Rule breaks |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A | Grok 4.5 low (cloud) | ~1 min | 2.4 to 2.4 (no visible change) | 24 | 7 confirmed, 1 blocked page (quote real) | 4/5/4/4 | Over the word cap; a few uncited claims despite "0 UNSOURCED" |
| B | Composer 2.5 (cloud) | ~1 min | 2.4 to 2.7 (my check of Claude's returns overlapped) | 23 | 7 confirmed, 1 wrong | 3/4/3/4 | One wrong number (arXiv 2504.15254); its counts were a little off |
| C | Grok 4.7 medium (cloud) | ~8 min | 2.7 to 4.4 (an executor overlapped until 11:59) | 31 | 7 confirmed, 1 blocked page (quote real) | 5/5/2/2 | Split into 2 files to get around the cap (~4,500 words); catch row 26 |
| R | Researcher bot (Grok Bot), refiner | ~6 min (12:08 to 12:14 EST) | 5.0 to 5.5 | checked 24 claims | - | - | Did not push (its own rule); Prima published |

## What we learned

- Grok 4.5 low gave the best value: fast, close to free, and accurate on the claims checked.
- Composer 2.5 was just as cheap, but it made one wrong factual claim.
- Grok 4.7 was the most accurate and thorough, but it cost about 1.7% of a week for one answer, and it broke the file and length rules.
- The refiner pass caught what the cheap runs missed: a wrong number, uncited claims, and miscounted marks.
- Decision (Matthew, t618u): Grok 4.5 is the default cheap worker for now.
- Next (December, when credits are added): rerun the same prompt with Haiku, and later with Grok 5, so we can compare them on this record.

## Files

- Drafts: labs/research/2026-11-28-lang-core/ on research/grok45-, research/composer- and research/grok47-lang-core-2026-11-28.
- Scores: docs/benchmarks/2026-11-28-cheap-researcher-SCORES.md
- Refined answer: docs/benchmarks/2026-11-28-lang-core-REFINED.md
