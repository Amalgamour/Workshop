# Bench master

Band head for the `bench` branch. Short status only — history lives in `results/`.

| Item | Running | Owner | Status | Newest result |
| --- | --- | --- | --- | --- |
| [practice-01](../tests/practice-01/) | Director warm-up pack (tic-tac-toe + face 01) | Designer / dry-run | **pass** | [2026-12-12 @ 92ae309f](../results/2026-12-12-practice-01/) |
| [os-linux](../results/2026-12-12-os-linux/) | ubuntu-latest GHA suite (6 tests) | Sub-prime / Builder A / Checker | **pass** | [2026-12-12 @ 1fed70ee](../results/2026-12-12-os-linux/) |
| [os-windows](../results/2026-12-12-os-windows/) | windows-latest GHA suite (6 tests) REAL | Sub-prime / Builder A / Checker | **pass** | [2026-12-12 @ 1fed70ee](../results/2026-12-12-os-windows/) |
| [root-dot](../tests/root-dot/) | WORKSTATION_ROOT=. + ../pack | Sub-prime | **pass** | [2026-12-13 @ bb2c7e1c](../results/2026-12-13-root-dot/) |
| [verify-fail](../tests/verify-fail/) | non-zero verify → blocked §2c | Sub-prime | **pass** | [2026-12-13 @ 68743925](../results/2026-12-13-verify-fail/) |
| [os-linux-wg](../results/2026-12-13-os-linux-wg/) | ubuntu-latest after WG framing fixes | Sub-prime | **pass** | [2026-12-13 @ bb2c7e1c](../results/2026-12-13-os-linux-wg/) |
| [os-windows-wg](../results/2026-12-13-os-windows-wg/) | windows-latest after WG framing fixes | Sub-prime | **pass** | [2026-12-13 @ bb2c7e1c](../results/2026-12-13-os-windows-wg/) |
| [loop-01](../tests/loop-01/) | grammar-walk loop (tg-0.1) / S1-c1,c3 | Builder A / Checker | **pass** | [2026-12-12 @ cf5b2698](../results/2026-12-12-loop-01/) |
| [s1-c2-refuse-retry](../tests/s1-c2-refuse-retry/) | Stage1 criterion 2 | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-s1-c2-refuse-retry/) |
| [s1-c5-two-pass](../tests/s1-c5-two-pass/) | Stage1 criterion 5 | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-s1-c5-two-pass/) |
| [s1-report-override](../tests/s1-report-override/) | §2c report + override | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-s1-report-override/) |
| [fail-blocked](../tests/fail-blocked/) | cannot-complete → blocked+report | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-fail-blocked/) |
| [stop-resume](../tests/stop-resume/) | S1-c8 session | Builder A / Checker | **pass** | [2026-12-12-stop-resume](../results/2026-12-12-stop-resume/) |
| [req-need](../tests/req-need/) | request kind need | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-req-need/) |
| [req-gap](../tests/req-gap/) | request kind gap | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-req-gap/) |
| [req-blocked](../tests/req-blocked/) | request kind blocked (pre-report) | — | **superseded** by fail-blocked / s1-report-override | [2026-12-12](../results/2026-12-12-req-blocked/) |
| [req-face](../tests/req-face/) | request kind face | Builder A / Checker | **pass** | [2026-12-12](../results/2026-12-12-req-face/) |
| [semantic-collapse-01](../labs/semantic-collapse-01/) | NMI 2026 collapse vs axioms+tg-0.1 (arms A/B) | Researcher sub-prime | **mock pilot** (lab — not proof) | [2026-12-12](../results/2026-12-12-semantic-collapse-01/) |

## Notes

- Tests: pass/fail only. Labs: never proof.
- Stage 1 framing suite vs workstation `cf5b269887e035a284850ad6f903a112bdf5546e`. OS suite (Linux+Windows) vs `1fed70ee8b73e0e5cc0b14a25c4cdc7df0a74c9d` (GHA run 49035223871). (see `docs/plan/STAGE1-ON-WORKSTATION.md` on `workstation`).
- Criterion 9 deferred; 10 after rest; 11 Director-only.
