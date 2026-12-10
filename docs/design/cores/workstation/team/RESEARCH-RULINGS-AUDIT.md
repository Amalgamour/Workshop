# Research rulings audit — workstation core + min demo

**Session:** `bc-a2ea489c` (Researcher)  
**Date:** 2026-12-10  
**Base commit:** `3dc4868c` on `cursor/workstation-team-2026-12-10`  
**Branch for this return:** `cursor/workstation-research-2026-12-10`  
**Rule:** No ruling overridden. WS-O assumptions stay the Wave 1 build base unless Prima/Matthew rules otherwise.

---

## Executive summary

| Result | Count |
| --- | --- |
| WS-D / collab alignments | 11 decided cards + 6 proposals |
| WS-O build assumptions | 8 (WS-O1…WS-O8; WS-O8 confirm-every-run added Wave 1) |
| Conflicts recorded | **C-WS1** (punch / D145–D150 / Stage 2 / 0427) — both sides kept; **build = WS-O2** per Prima |
| | **C-WS2** (fast resume) — closed for Wave 1; confirm every run stays OPINION NEEDED per Prima |
| | **C-WS3** (Stage 2 goal 3 vs ws-only sign-in) — recorded; no Stage 2 edits tonight |
| | **C-WS4** (t849u “filled return” vs WS-O1 job-by-job) — recorded; min demo keeps WS-O1 |
| New blockers | None for Wave 1 |

---

## Prima answers (do not override)

### C-WS1 — Punch gone vs D145–D150

| Side A | Side B |
| --- | --- |
| **WS-D8 / t849u / collab §14:** “The punch clock is gone.” ws does not implement a punch clock. | **D145–D150 / WO-PUNCH-CLOCK-01:** Local punch-clock server; page `90.50.10.0427`; Codex-2 owns design; on-clock states (D146). |
| **WS-O2 (build base):** Append sign-in to `.ws/sign-in.log` only. | **Stage 2 cores:** Goal 3 — “Add sign-in, so the Workshop Manager knows who is working” (`Stage 2 Overview Core Design.html`, t832u). Sign-in core + 0427 WO still on record. |

**Prima (tonight):** Keep **WS-O2**. Demo records sign-in only in `.ws/sign-in.log`. **Do not edit** Stage 2 or 0427 pages. Punch clock stays **gone for the workstation** (t849u). Stage 2 wording is **left for Matthew tomorrow**. Record both sides; do not override either.

**Safe demo assumption:** Local name confirm + `.ws/sign-in.log`; no punch server; no WM hookup.

### C-WS2 — Fast resume vs confirm every run

| Side A | Side B |
| --- | --- |
| **DEMO-NOTES.md** (gap): “Sign-in confirm every run — Low — ask Matthew for fast resume” | **Wave 1 rule:** No wait on Matthew tonight. |

**Prima (tonight):** Keep **confirm-every-run** as an **OPINION NEEDED** assumption. Do not ask Matthew tonight.

**Aligned in core HTML (v2):** Demo learnings — “keep confirm on each run for now; optional fast resume path is OPINION NEEDED later.”

**Recommendation for core designer:** Add explicit **WS-O8** only if a separate card is needed; otherwise the demo-learnings block already carries the assumption.

---

## Table 1 — WS-D decided cards

| ID | Choice in core / demo | Rests on | Conflict? |
| --- | --- | --- | --- |
| WS-D1 | Name **ws**; binary may still say `wf` until rebuild | t849u; collab §8; t851u step 3 deferred | No — WS-O6 matches |
| WS-D2 | Guided CLI = next milestone | t849u; t828u interactive | No |
| WS-D3 | Framing first; no locks this pass | t813u; collab §10 | No |
| WS-D4 | Seven-step loop order | Matthew “framing order is correct”; collab §10 | No — demo transcript matches |
| WS-D5 | Full piece of work by default | t849u; WS-O5 full pack in demo | See **C-WS4** (line-by-line vs full hand) |
| WS-D6 | Save scan first, not only search | t849u; demo rebuilds `folder-view.json` at start | No |
| WS-D7 | Manual sign-in for dev/testing | t849u; D139/D143 unsecured local sign-in | No — confirm yes/no in demo |
| WS-D8 | Punch clock gone in **ws** | t849u; collab §14 | **C-WS1** vs D145–D150 |
| WS-D9 | Compute pushes on routine path | t400u; collab §13 | Demo uses WS-O7 stub (assumption, not override) |
| WS-D10 | help, show pack, show links, show job, answers, stop | collab §18 [AGREED] | Demo: `stop` via `command_gate` / `run_commands` (Builder A; matches v2.2) |
| WS-D11 | Skeleton proved; need guidance + resume | t847u; collab §11 | Demo proved stop/resume; core **v2.2** folded learnings |

---

## Table 2 — WS-O assumptions (build base)

| ID | Assumed tonight | Cite / aligns with | Conflict? |
| --- | --- | --- | --- |
| WS-O1 | Job-by-job; no paste-return skip | t828u interactive; t849u “fully filled return” as compute output | **C-WS4** |
| WS-O2 | `.ws/sign-in.log`; no Stage 2 / 0427 edits | WS-D8; D139 local unsecured | **C-WS1**, **C-WS3** |
| WS-O3 | Metadata under `.ws/` | collab §13; wf keeps `.workshop/` on wf branch | No |
| WS-O4 | Hash mismatch withholds pack locally | t813u no remote lock; `ws.py` `withhold_reason` | No |
| WS-O5 | Full pack (2 jobs); 40k split later | t849u hand full pieces; practice pack tiny | No |
| WS-O6 | `demo/workstation/ws.py` only; no wf rename | t851u; collab §5 step 3 not tonight | No |
| WS-O7 | `PUSH-STUB.json`; no live push | t400u compute push; t816u Matthew not a gear | No |
| WS-O8 | Confirm yes/no every ws start (incl. resume) | C-WS2; identity clear in logs | No (Prima: keep OPINION NEEDED) |

---

## Table 3 — WS-P proposals (not seated)

| ID | Proposal | Rests on | Demo tonight |
| --- | --- | --- | --- |
| WS-P1 | `.ws/` layout (config, folder-view, sessions, outbox) | WS-O3; collab returns | Yes |
| WS-P2 | Land pack under `pages/.../05.NN/` | collab §13 packs branch | Fixtures only (no git pull) |
| WS-P3 | Deeper find ladder | t849u save not only search | Not in demo |
| WS-P4 | stop/resume session files | t840u; DEMO-NOTES | Yes (resume at job 2) |
| WS-P5 | Return field split compute vs worker | template-fields hand-out/back; kit vN | Partial — outbox `.return.md` |
| WS-P6 | Smallest proof loop | collab §11 | One practice loop run |

---

## Table 4 — Demo implementation choices

| Demo choice | File / behavior | Ruling or assumption | Notes |
| --- | --- | --- | --- |
| Python CLI beside wf | `demo/workstation/ws.py` | WS-O6; t724u no wf code change | `wf` branch untouched |
| Practice page `10.10.10.9091` | `fixtures/` + `sample-worker/` | WS-P6 | Not wf book `90.50.10` |
| Folder view first | `rebuild_folder_view()` | WS-D6 | |
| Sign-in confirm | config name + yes/no every start | WS-D7; D139; WS-O2; **WS-O8** | Appends `.ws/sign-in.log` |
| Full pack on first screen | PROMPT + both jobs | WS-O5; WS-D5 | |
| Why per job | interactive loop | WS-O1; t828u | |
| `stop` + resume | `.ws/sessions/` + `command_gate` / compact resume frame | WS-P4; v2.2 / Builder A | Stop is a command, not a why |
| Return file local | `.ws/outbox/...return.md` | WS-D9 local file before push | |
| PUSH-STUB | no network | WS-O7 | |
| `pack.meta.json` state `"ready"` | fixture metadata | collab pass-cycle t828u | Display label only; not a ruling change |

---

## Table 5 — DECISIONS-INDEX sign-in / punch rows

| Row | Text (short) | vs workstation tonight |
| --- | --- | --- |
| D139 | Sign-in unsecured; work first then secure | Aligns — demo confirm, no keys |
| D142 | Keys + punch clock in **later** stage list (v17 note) | Tension with D146 “in Stage 1” — **pre-existing**; not resolved here |
| D143 | Local sign-in now; cloud waits for thin key | Aligns — local demo |
| D145 | Local punch-clock **server** on PC | **C-WS1** — ws does not build server (WS-D8) |
| D146 | Punch clock **in Stage 1**; three on-clock states | **C-WS1** — recorded; ws behavior omits clock |
| D147 | 0424 then 0427 track for Codex-2 | **C-WS1** — do not edit 0427 pages |
| D148 | Work page `90.50.10.0427` | **C-WS1** — no edits tonight |
| D149 | Builder names on 0427 | WO scope only |
| D150 | Codex-2 owns punch/sign-in **design** for 0427 | Design track stands; ws demo is separate min path |

---

## Table 6 — Collab rulings touched by ws v2

| Collab ref | Ruling | Workstation use |
| --- | --- | --- |
| §5 t851u | Core → update files → rebuild wf→ws | Step 1 done as v2; steps 2–3 not tonight |
| §8 t848u | Server sign-in not next door | ws is CLI in assigned folder |
| §9 t849u | ws name, guided CLI, punch gone, full hand | WS-D1–D8 |
| §13 | Pull/push built on wf CLI, not in wf work | WS-O7 defers push |
| §14 | D139, manual sign-in, punch gone; Stage 2 goals **unchanged** | **C-WS1**, **C-WS3** |
| §15 t849u | Hand full pieces; may hand filled return | **C-WS4** vs WS-O1 |
| §17 t828u | Interactive only; same words people/models | WS-O1 |
| §18 | Command set agreed | WS-D10 |
| t816u | Matthew never a gear | Demo needs no shell from Matthew |
| t400u | Compute pushes returns | WS-D9; demo stub |

---

## Conflicts register (full)

| ID | Tension | Side A (quote / cite) | Side B (quote / cite) | Build base tonight | Matthew / Prima |
| --- | --- | --- | --- | --- | --- |
| **C-WS1** | Punch clock vs ws | t849u: “punch clock is gone”; WS-D8 | D145–D150; WO-PUNCH-CLOCK-01; 0427 | **WS-O2**; `.ws/sign-in.log` | **Prima:** keep WS-O2; no Stage 2/0427 edits; remap tomorrow |
| **C-WS2** | Fast resume | DEMO-NOTES asked Matthew | Wave 1: no wait | Confirm each run; OPINION NEEDED for fast path | **Prima:** closed; OPINION NEEDED |
| **C-WS3** | Stage 2 sign-in goal | Stage 2 goal 3: WM knows who is working (t832u) | WS-O2: local log only; no WM read | WS-O2 | Prima: Stage 2 text for **Matthew tomorrow** |
| **C-WS4** | How interactive is the walk | t849u: compute may hand “fully filled” return; full pack default | WS-O1: job-by-job; no paste skip | **WS-O1** for min demo; paste stays **OPINION NEEDED** | **Prima:** keep WS-O1; do not treat t849u as overridden; Matthew may allow paste later |

**Not elevated to C-WS** (noted only):

- D142 (punch later stage) vs D146 (punch in Stage 1) — already in DECISIONS-INDEX; ws does not pick a side.
- Collab §8 casual “model will push” vs t400u compute push — collab §19 notes tension; WS-O7 is demo-only scope.

---

## Stage 2 / 0427 — read-only cross-check

Read for punch/sign-in **text only** (no edits):

| Path | Relevant text |
| --- | --- |
| `docs/design/cores/stage2/Stage 2 Overview Core Design.html` | Goals 3–4: sign-in + wf into WM |
| `docs/design/cores/stage2/STAGE2-CORE-LIST.md` | Sign-in core; 0427 not opened by researcher |
| `docs/design/cores/stage2/Sign-in and Writer Core Design.html` | Writer list later; sign-in for WM |

Workstation demo **does not** implement WM or punch clock. Conflicts are **documentary** until Matthew remaps goal 3 (collab §14 [OPEN]).

---

## Checker hints (not checker pass)

- Verify demo ↔ WS-O1–7 ↔ this audit row for row.
- Confirm no commits touch `wf` branch, Stage 2 cores, or `90.50.10.0427` pages.
- C-WS1/C-WS3: expect Stage 2 HTML to still mention sign-in + punch rulings elsewhere — **not** a fail if untouched.

---

Model: Cursor (researcher)