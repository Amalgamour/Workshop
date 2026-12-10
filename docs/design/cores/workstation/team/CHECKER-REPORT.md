# Checker report — workstation Wave 1

**Session:** `bc-028c5c02`  
**Order:** `docs/design/cores/workstation/team/ORDER-CHECKER-bc-028c5c02.md`  
**Team tip reviewed:** `b1172189313f00e7a86c96aa6a08c976c9a3d027`  
**Checker branch:** `cursor/workstation-check-2026-12-10`  
**Date:** 2026-12-10  

## Overall

**pass-with-nits**

Design (v2.2 HTML + README), `demo/workstation/ws.py`, `DEMO-TRANSCRIPT.txt`, and the WS-O1…WS-O8 opinion tables **agree** on resume, stop-as-command, hand-back field list, and Prima bases. **Builder B not required** this wave.

---

## Required checks

| Check | Verdict | Proof |
| --- | --- | --- |
| **Resume** | **pass** | Design: `Workstation Core Design.html` §2 para (~L303), WS-P4 (~L331). Demo: `ws.py` `print_resume_frame` L186–204; called from `resume_or_start` L311–313. Transcript RUN 2 L37–48. Live re-run matched transcript (checker, 2026-12-10). |
| **Stop** | **pass** | Design: WS-D10 (~L319), §2 mock L292–294. Demo: `command_gate` L254–273; `run_commands` `stop` L245–248 (not why path). Transcript RUN 1 L30–32 (`stop` at job gate). |
| **Hand-back** | **pass** | Design: WS-P7 (~L332), §2 mock L284–287. Demo: `hand_back_field_names` L156–166; `print_hand` L180–182; `print_resume_frame` L201–203. Fixture: `fixtures/.../RETURN-TEMPLATE.md`. Transcript L14–19, L41–48. |
| **Opinions** | **pass** | HTML: WS-O1…WS-O8 each `OPINION NEEDED` with `q now` (~L343–350). README table L22–33. DEMO-NOTES L50–61. None settled or dropped. |
| **Prima bases** | **pass** | **WS-O2:** HTML L344 (no Stage 2/0427 edits); `ws.py` appends `.ws/sign-in.log` L111–113 only; wave commits `6df49dcb^..b1172189` touch no `stage2/` or `0427` paths. **WS-O8:** sign-in yes/no every start L93–114; transcript RUN 1 L2–3 and RUN 2 L35–36. **WS-O1:** job-by-job loop L328–358; no paste-return command in `ws.py`; README/HTML keep paste **OPINION NEEDED**. |
| **Bounds** | **pass** | Wave workstation commits change only `docs/design/cores/workstation/**`, `demo/workstation/**`, and `docs/design/workstation-collab/**` (see `git log --name-only 6df49dcb^..b1172189`). No `wf` branch rename; `PUSH-STUB.json` only (`ws.py` L292–302). No edits to `docs/design/cores/wf Core Design.html` in that range. |
| **Transcript** | **pass** | Checker piped the Builder A commands from `BUILDER-A-RETURN.md` L17–19; output aligns with `DEMO-TRANSCRIPT.txt` (sign-in, first screen fields, stop, resume block, finish, return + stub). |

---

## Nits (sub-prime; not blockers)

| # | Path | Note |
| --- | --- | --- |
| 1 | `docs/design/cores/workstation/team/RESEARCH-RULINGS-AUDIT.md` ~L65–66, ~L107 | Still says demo uses a **stop “job-prompt hack”**; Builder A replaced with `command_gate` / `run_commands`. Update wording so audit matches v2.2 demo. |
| 2 | `docs/design/cores/workstation/team/RESEARCH-RULINGS-AUDIT.md` ~L16 | Header says **7** WS-O assumptions; WS-O8 is on HTML/README. |
| 3 | `docs/design/cores/workstation/Workstation Core Design.html` §2 mock ~L296 | Mock line `Resume.` vs demo/transcript `Resume · page …` — cosmetic only. |

---

## Builder B

**Not required.** Wave 2 order is check-only; demo meets v2.2 spec; gaps in `DEMO-NOTES.md` (e.g. no `show return`) are explicitly low / not make-work.

---

## Method

- Read: NIGHT-BOARD, README, core HTML v2.2, DEMO-NOTES, transcript, returns, research audit.  
- Ran demo once from `demo/workstation/sample-worker` (no session junk committed).  
- Did **not** redesign HTML, expand demo, edit Stage 2 / 0427 / `wf`, or change OPINION NEEDED marks.

Model: Cursor (checker)