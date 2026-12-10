# Workstation demo notes

Date: 2026-12-10. Demo: `demo/workstation/ws.py`. Worker: `sample-worker/`.

## What we ran

One loop on practice page **10.10.10.9091** pass **05.01**.

| Step | Result |
| --- | --- |
| Folder view | `.ws/folder-view.json` rebuilt |
| Sign-in | Config name shown; confirmed yes |
| First screen | Goal, jobs, links, commands before job 1 why |
| Full pack | Both jobs listed upfront |
| Why first | Asked on each job |
| Stop | After job 1; session saved |
| Resume | Second run continued at job 2 |
| File return | `.ws/outbox/10.10.10.9091.05.01.return.md` |
| Push | `PUSH-STUB.json` only (WS-O7) |

Transcript: [DEMO-TRANSCRIPT.txt](./DEMO-TRANSCRIPT.txt)

## What worked

| Area | Note |
| --- | --- |
| Framing order | Scan → sign-in → hand → walk matches core §1 |
| Save first | folder-view is rebuilt at start |
| No wf touch | wf branch not checked out or changed |
| Refusal shape | Bad status would get form hint (not exercised in transcript) |

## Core design status

| Learning | Core v2.2 |
| --- | --- |
| Resume compact context | In §2 + WS-P4 |
| `stop` as command | WS-D10 + §2 + WS-P4 |
| Hand-back field list | §2 + WS-P7 |

Builder A implements demo to match; transcript refresh on team branch.

## OPINION NEEDED marks (assumptions used)

| ID | Assumption used in demo |
| --- | --- |
| WS-O1 | Job-by-job only; no paste return |
| WS-O2 | Append `.ws/sign-in.log`; no Stage 2 edits |
| WS-O3 | All metadata under `.ws/` |
| WS-O4 | Hash check; practice pack matches |
| WS-O5 | Full pack (2 jobs) |
| WS-O6 | `demo/workstation/ws.py` only |
| WS-O7 | PUSH-STUB.json, no live push |
| WS-O8 | Confirm sign-in every run (C-WS2) |

## Gaps found (not fixed tonight)

| Gap | Severity |
| --- | --- |
| No `show return` command | Low |
| No pull from git; fixtures only | Expected for min demo |
| Commands only via job prompt hack for stop | Medium — Builder A (v2.2 spec) |
| Sign-in confirm every run | WS-O8 assumption (C-WS2); not blocking |

Matthew is never asked to run shell commands.