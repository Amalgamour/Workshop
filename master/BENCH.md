# Bench master

Band head for the `bench` branch. Short status only — history lives in `results/`.

| Item | Running | Owner | Status | Newest result |
| --- | --- | --- | --- | --- |
| [loop-01](../tests/loop-01/) | grammar-walk loop (tg-0.1) | Builder A / Checker | **pass** | [2026-12-12 @ 123d6e3a](../results/2026-12-12-loop-01/) |
| [req-need](../tests/req-need/) | request kind need | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-req-need/) |
| [req-gap](../tests/req-gap/) | request kind gap | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-req-gap/) |
| [req-blocked](../tests/req-blocked/) | request kind blocked | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-req-blocked/) |
| [req-face](../tests/req-face/) | request kind face | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-req-face/) |
| [fail-blocked](../tests/fail-blocked/) | cannot-complete → blocked | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-fail-blocked/) |
| [stop-resume](../tests/stop-resume/) | stop mid-walk + resume | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-stop-resume/) |
| [semantic-collapse-01](../labs/semantic-collapse-01/) | NMI 2026 collapse vs axioms+tg-0.1 (arms A/B) | Researcher sub-prime | **mock pilot** (lab — not proof) | [2026-12-12](../results/2026-12-12-semantic-collapse-01/) |

## Notes

- Tests: pass/fail only. Labs: open answers — never treat as proof.
- Framing suite results name workstation SHA `123d6e3afa9a5e241628d26375fd1046ccb9983e` and CST date 2026-12-12.
- Face 05 return is `FF.return` tail (not a plain path copy).
- Builder A confirm: `cursor/work-1` @ `cb2e674e`. Checker PASS: `cursor/work-2` @ `f7c5af21`.
