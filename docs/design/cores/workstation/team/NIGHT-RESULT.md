# Night result — workstation demo (2026-12-10)

For Prima’s morning report. Opinions marked; no wait questions for Matthew.

## Verdict

Min workstation **core design v2.2** + **demo** closed tonight with checker **pass-with-nits**. Builder B not used. Branch `wf` untouched. No PR.

## Core design

| Item | Value |
| --- | --- |
| Version | **v2.2** |
| Path | `docs/design/cores/workstation/Workstation Core Design.html` |
| Index | `docs/design/cores/workstation/README.md` |
| Notes | `docs/design/cores/workstation/DEMO-NOTES.md` |

## Demo

| Item | Value |
| --- | --- |
| Path | `demo/workstation/ws.py` |
| Fixtures | `demo/workstation/fixtures/` |
| Worker folder | `demo/workstation/sample-worker/` |
| Transcript | `docs/design/cores/workstation/DEMO-TRANSCRIPT.txt` |

**How a person runs it**

```bash
cd demo/workstation/sample-worker
python3 ../ws.py
```

Optional: `python3 ../ws.py sign-in as <name> builder`

## Checker

| Item | Value |
| --- | --- |
| Verdict | **pass-with-nits** |
| Report | `docs/design/cores/workstation/team/CHECKER-REPORT.md` |
| Builder B | **Not required** |

Nits fixed on team tip: research audit stop wording + WS-O count/WS-O8. Cosmetic HTML `Resume.` left alone.

## OPINION NEEDED (assumptions used tonight)

| ID | Assumed |
| --- | --- |
| WS-O1 | Job-by-job walk; no paste filled-return skip. Paste path stays OPINION NEEDED; t849u not overridden (C-WS4). |
| WS-O2 | Append `.ws/sign-in.log` only; **do not edit** Stage 2 or 0427 (C-WS1 / C-WS3). |
| WS-O3 | All station metadata under `.ws/` (wf keeps `.workshop/` on branch wf). |
| WS-O4 | Pack hash mismatch withholds the pack locally; no cross-host lock. |
| WS-O5 | Full pack in demo (2 jobs); 40k split later only. |
| WS-O6 | Demo script `demo/workstation/ws.py` only; no wf rename / rebuild tonight. |
| WS-O7 | `PUSH-STUB.json` after local return; no live push (compute later). |
| WS-O8 | Confirm yes/no on every ws start, including resume (C-WS2). |

## Conflicts (Prima answered; for Matthew tomorrow only where noted)

| ID | Prima answer |
| --- | --- |
| C-WS1 | Keep WS-O2. Sign-in log only. Do not edit Stage 2 or 0427. Leave Stage 2 wording for Matthew tomorrow. |
| C-WS2 | Keep confirm-every-run as WS-O8 OPINION NEEDED. Do not ask Matthew tonight. |
| C-WS3 | Keep WS-O2. Do not edit Stage 2 or 0427. (With C-WS1.) |
| C-WS4 | Keep job-by-job (WS-O1). Mark filled-return paste OPINION NEEDED. Do not treat t849u as overridden. |

Audit: `docs/design/cores/workstation/team/RESEARCH-RULINGS-AUDIT.md`.

## Links (full commit ids)

| What | Ref |
| --- | --- |
| Designer alone start | `5621a97e45d40ee518dc24eaf2f22aee2f04b9c6` (`cursor/workstation-demo-2026-12-10`) |
| Team board + Wave 1 orders | `3dc4868cd4e9000fd77a874fd863e85378da6194` |
| Designer v2.2 return | `5358bdf35859efa45462439aaf1c182630705980` (`cursor/workstation-design-2026-12-10`) |
| Builder A return | `778449793379d5345ae68e11811c88f3491fe76d` (`cursor/workstation-build-a-2026-12-10`) |
| Researcher return | `3a408abb760287ba77d3f98523567f76af226c5e` (`cursor/workstation-research-2026-12-10`) |
| Team after Wave 1 combine | `b1172189313f00e7a86c96aa6a08c976c9a3d027` |
| Checker return | `ee5ac46db45f0e90fbe04e981f74e714bb3e6132` (`cursor/workstation-check-2026-12-10`) |
| Team tip (this close) | `deaa6952326206c60339fe0e910407b0e9967dcc` (`cursor/workstation-team-2026-12-10`) |

GitHub team branch: https://github.com/Amalgamour/Workshop/tree/cursor/workstation-team-2026-12-10/docs/design/cores/workstation

Model: Cursor (sub-lead/planner/checker)
