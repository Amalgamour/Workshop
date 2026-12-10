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
| Stop | `stop` at job 2 command gate; session saved |
| Resume | Compact frame (goal, answered jobs, next job, hand-back fields) then job 2 |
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

## What should change in the core design

| Change | Where |
| --- | --- |
| Above three learnings | Folded into core v2.2 (designer Wave 1); demo matches |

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

## Gaps found (not fixed tonight)

| Gap | Severity |
| --- | --- |
| No `show return` command | Low |
| No pull from git; fixtures only | Expected for min demo |
| No `show return` command | Low |
| Sign-in confirm every run | Low — **OPINION NEEDED** (C-WS2): keep confirm every run for min demo; do not block on Matthew |

Matthew is never asked to run shell commands.