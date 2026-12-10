# Workstation demo notes

Date: 2026-12-10. Demo: `demo/workstation/ws.py`. Worker: `sample-worker/`.

## What we ran

One loop on practice page **10.10.10.9091** pass **05.01** (Builder A re-run after Wave 1 fixes).

| Step | Result |
| --- | --- |
| Folder view | `.ws/folder-view.json` rebuilt |
| Sign-in | Config name shown; confirmed yes (WS-O8) |
| First screen | Goal, jobs, links, **hand-back field list**, commands before job 1 why |
| Full pack | Both jobs listed upfront |
| Why first | Asked on each job |
| Stop | `stop` at job command gate; session saved |
| Resume | Compact frame (goal, answered jobs, next job, hand-back fields) then next job |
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

## Fixed in demo (Builder A, 2026-12-10)

| Fix | How |
| --- | --- |
| Resume compact context | `print_resume_frame` on resume (page, pass, goal, answered jobs, next job, hand-back fields) |
| `stop` as command | Job gate before each why prompt; `stop` saves session (no why hack) |
| Hand-back field list | First screen and resume list RETURN-TEMPLATE field names |

## Core design status (Designer v2.2)

| Learning | Core v2.2 |
| --- | --- |
| Resume compact context | In §2 + WS-P4 |
| `stop` as command | WS-D10 + §2 + WS-P4 |
| Hand-back field list | §2 + WS-P7 |

Demo matches; transcript refreshed on team branch.

## OPINION NEEDED marks (assumptions used)

| ID | Assumption used in demo |
| --- | --- |
| WS-O1 | Job-by-job only; no paste filled-return skip (C-WS4); paste path stays OPINION NEEDED |
| WS-O2 | Append `.ws/sign-in.log`; no Stage 2 / 0427 edits (C-WS1 / C-WS3) |
| WS-O3 | All metadata under `.ws/` |
| WS-O4 | Hash check; practice pack matches |
| WS-O5 | Full pack (2 jobs) |
| WS-O6 | `demo/workstation/ws.py` only |
| WS-O7 | PUSH-STUB.json, no live push |
| WS-O8 | Confirm sign-in every run (C-WS2) |

## Gaps found (not fixed tonight)

| Gap | Severity |
| --- | --- |
| No `show return` command | Low — not Wave 2 make-work |
| No pull from git; fixtures only | Expected for min demo |

Matthew is never asked to run shell commands.
