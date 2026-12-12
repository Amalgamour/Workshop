# Bench master

Band head for the `bench` branch. Short status only — history lives in `results/`.

| Item | Running | Owner | Status | Newest result |
| --- | --- | --- | --- | --- |
<<<<<<< HEAD
| [loop-01](../tests/loop-01/) | grammar-walk loop (tg-0.1) | Builder A / Checker | **pass** | [2026-12-12 @ 123d6e3a](../results/2026-12-12-loop-01/) |
| [req-need](../tests/req-need/) | request kind need | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-req-need/) |
| [req-gap](../tests/req-gap/) | request kind gap | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-req-gap/) |
| [req-blocked](../tests/req-blocked/) | request kind blocked | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-req-blocked/) |
| [req-face](../tests/req-face/) | request kind face | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-req-face/) |
| [fail-blocked](../tests/fail-blocked/) | cannot-complete → blocked | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-fail-blocked/) |
| [stop-resume](../tests/stop-resume/) | stop mid-walk + resume | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-stop-resume/) |
=======
| [loop-01](../tests/loop-01/) | workstation grammar-walk loop (tg-0.1) | Prima (seed from Builder A + Checker) | **pass** (WS-O11 settled) | [2026-12-12 CST @ 3a7c43e8](../results/2026-12-12-loop-01/) |
| [semantic-collapse-01](../labs/semantic-collapse-01/) | NMI 2026 collapse vs axioms+tg-0.1 (arms A/B) | Researcher sub-prime (t892u) | **mock pilot** — live needs API | [2026-12-12 CST @ 2dfdc04c](../results/2026-12-12-semantic-collapse-01/) |
>>>>>>> 02398de4 (Lab semantic-collapse-01: NMI collapse harness and mock pilot)

## Notes

- Tests: pass/fail only. Labs: open answers — never treat as proof.
- Results name the test, workstation SHA `123d6e3afa9a5e241628d26375fd1046ccb9983e`, and CST date.
- Face 05 return is `FF.return` tail (not a plain path copy).
