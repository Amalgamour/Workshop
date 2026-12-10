# Workstation core design (step 1 only)

This folder holds a **proposal** for the Workstation (`ws`) core. It is not seated. Nothing in the repo was renamed or rebuilt.

## What this design proposes

| Topic | Proposal |
| --- | --- |
| Purpose | Guided CLI where a model opens its assigned folder, sees context, takes a **full piece** of work by default, files a return, and leaves **Git push** to the compute. |
| Scope | **One complete guided loop** — framing first (t813u). No locks, guards, or cross-host hardening in this pass. |
| Loop | Folder layout → pull pack / read log identity → rebuild folder view → sign-in → hand out + hand back + links → walk answers and file locally → compute delivers outside the conversation. |
| Screen | Show who, pack, goal, grant, done-when, jobs, links (with one-line why), hand-back fields, and commands **before** the first job question. |
| Smallest proof | One worker, one real two-card pack, stop once and resume, then compute push; checker reads diff and whys. |

Main drawing: [Workstation Core Design.html](./Workstation%20Core%20Design.html)

Inputs: `docs/design/workstation-collab/` on this branch.

## Where the three returns agree

| Area | Agreement |
| --- | --- |
| Name | Use **workstation / ws** in design; keep **wf** entry until a later rebuild proves ws. |
| Framing | Follow collab §10 order; defer distributed locks and Prime-only close enforcement. |
| Hand size | Default **full pack**; split only when context forces it; carry grant and done-when across pieces. |
| Save view | Rebuildable scan; **first** search, not the only search; pass truth stays in the log. |
| Push | File locally in the loop; **compute** runs delivery (t400u). |
| Sign-in | Config from assigned folder; **manual sign-in** stays for test; punch clock stays gone (t849u). |
| Session | Interactive CLI (t828u); keep Cursor session across jobs where roster allows; resume from records for a fresh model. |
| Templates | Render from live kit `templates/vN` until Book 00.00.02 is seated; one presentation path. |
| Commands | Core six from collab §18; refusals must show valid form and a next step. |
| Stage 2 | Do **not** edit seated Stage 2 pages now; Manager may later read ws events instead of punch-clock flow — **Matthew must rule**. |

## Where the returns differ

| Topic | Claude | Gemini | Unnamed (third return) |
| --- | --- | --- | --- |
| Metadata folder | `.ws/` tree (config, folder-view, sessions, outbox) | Same idea, shorter tables | `.workshop/workspace-scan.json` for scan; `work/` + run root |
| Extra commands | `show return`, `show prompt`, `find` in first proof | Sticks to agreed six first | Same six first; add gaps after first run |
| Hash mismatch | Stop before walk (asks Matthew if that is framing) | Report; stop before hand | Withhold pack from ready list; show expected vs observed |
| Claims | Honest local line in v1; branch claim later | Defer | Show shared record vs local session separately |
| Stage 2 | Manager reads ws sign-ins; no view on D145–D150 | Same; standing until Matthew | Read view over ws + page events; Matthew rules goal 3 |

## Conflicts for Matthew

Rulings win. These items still need your call.

| # | Issue | Ruling / tension | What returns suggest |
| --- | --- | --- | --- |
| 1 | Paste full return in one go | t849u vs t828u (non-interactive) | Claude asks explicitly; others keep step-by-step walk unless you say otherwise. |
| 2 | Stage 2 goal 3 and punch-clock text | t849u punch gone; D145–D150 still in Stage 2 | Retire or remap sign-in language when Manager reads ws events. |
| 3 | `.ws` vs `.workshop` scan path | Not ruled | Pick one prefix at build time. |
| 4 | Hash/seal stop in v1 framing | t813u vs exact print (t373u) | Report-and-stop vs screen-only diagnosis for first proof. |
| 5 | Default context budget | t849u adjustable | Profile-based default; full pack when it fits. |
| 6 | Casual “model will push” wording | **t400u** compute pushes | Design keeps compute delivery; collab §19 tension only in older phrasing. |

## What we did not do (t851u)

| Step | Status |
| --- | --- |
| 1 Core design | **This folder** |
| 2 Update other files | Not done |
| 3 Rebuild wf → ws | Not done |

No pull request for this design-only branch unless you ask later.