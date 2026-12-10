# Stage 1 snags — compare (Dec 10 fire sale)

**Checker:** Cursor (checker), report only. No edits to HOWTO, checklist, or wf source on this pass.

**Sources compared:**

| Source | Ref |
|--------|-----|
| Original HOWTO | `docs/plan/wf-work/HOWTO.md` on `cursor/wf-work-session-2026-12-09` at `180d292a` |
| Newcomer walkthrough | `docs/journal/firesale-2026-12-10/newcomer/WALKTHROUGH.md` and `PROPOSED-HOWTO.md` on `firesale/newcomer-walkthrough-2026-12-10` |
| Stage 1 checklist | `docs/journal/firesale-2026-12-10/stage1-checklist/CHECKLIST.md` on `firesale/stage1-checklist-2026-12-10` |

**Matthew’s Stage 1 bar (Director):** From **Windows PowerShell**, launch `wf` from the shell, open pack **05.01**, see `wf` hand each work item, type a few test words, file the return, and open the returned **05.01** (`wf show`). Prima may prepare checkout and `cargo build`; Matthew should not be a setup gear.

**Checker runtime:** Linux only. Practice was exercised with **PowerShell 7.5.4** (`pwsh`), not **Windows PowerShell 5.1**. This report does **not** claim 5.1 was run here. The newcomer branch cites Microsoft docs and script review for 5.1 behavior; Matthew still verifies Stage 1 on his machine.

---

## Executive summary

- If Matthew follows **`stage1-checklist/CHECKLIST.md`** in **Windows PowerShell** (not Git Bash), sets **`WF_ROOT`** before `wf show`, and **stays inside the `wf work` prompts**, Stage 1 can complete. Transcripts on the newcomer branch show that path with sample answers.
- Several snags from the **original HOWTO** can still **stop** a careful newcomer on Stage 1 even when the checklist is silent. The worst are **wrong shell (Git Bash)**, **obeying the job box / pass `AGENTS.md` instead of the prompts**, and **skipping `WF_ROOT`** when viewing the return.
- **`PROPOSED-HOWTO.md`** is a later-doc draft; it is **not** what Matthew must read for this fire sale unless the Director adopts it. Many items below are “HOWTO rewrite only” because the checklist or Prima prep can bypass them for Stage 1.
- The **checklist and newcomer notes disagree** on job-1 prompt order, on how to view the return (`01` vs `05.01`), and on how much optional-trouble (lock file, design files, job-box path) Stage 1 must warn about.

---

## Snags that can stop Matthew on Stage 1 (his own run)

These matter for **Stage 1 only** (setup → `wf work` → file **05.01** → `wf show`). They assume he uses the HOWTO and/or checklist, not the proposed HOWTO.

### Shell and path (before `wf` starts)

| Snag | Evidence | Checklist | Original HOWTO |
|------|----------|-----------|----------------|
| **Git Bash or bash instead of PowerShell** | Pasting `$env:CARGO_TARGET_DIR` and `.\docs\plan\...` into bash fails silently (`CARGO_TARGET_DIR` unset) or with “command not found” for the script path (`WALKTHROUGH.md`, transcripts). Same on Windows Git Bash per walkthrough. | Says “Windows PowerShell”; does not warn against Git Bash. | PowerShell blocks only; Linux/Git Bash line is easy to miss and **does not** start `wf work`. |
| **Hard-coded `D:\Git\Workshop`** | `cd` fails if clone lives elsewhere. | **Known snag** — `cd` to your clone. | Same fixed path in step 1. |
| **Execution policy blocks `run-practice.ps1`** | Restricted policy stops scripts before prompts (`PHASE3-POWERSHELL.md`). | Documents bypass after direct run. | Documents bypass. |
| **Re-run `run-practice.ps1` while resuming** | Deletes `practice-wf-work` including saved session (`WALKTHROUGH.md`). | **Known snag** — run once for Stage 1; optional resume uses `& $wf work`. | Warns in step 3. Setup script’s own footer still says run again (walkthrough). |

Prima can mitigate: ensure Matthew has the branch checked out, `wf.exe` built, and a one-line “use PowerShell, `cd` here, run bypass command once.” That is prep, not Matthew debugging Rust.

### During `wf work` (can halt progress)

| Snag | Why it stops | Checklist coverage |
|------|----------------|-------------------|
| **Quick-start list omits real questions** | HOWTO lists name / role / page / yes / “follow each job.” First concrete prompt is `Why does this job exist? >` plus note questions, design review, pack-typo (`WALKTHROUGH.md`). A newcomer may freeze or hunt the doc; wf still asks in order, so this is a **confidence** snag more than a hard block if he reads the screen. | Sections 5–7 list prompts; better than HOWTO alone. |
| **Pass `AGENTS.md` + design review: “stop if sources cannot be opened”** | Practice **game** repo has no `docs/AXIOMS.md`, `docs/DESIGN.md`, or kit `AGENTS.md`; hashes point at **Workshop root** (`WALKTHROUGH.md`, `EXTRA-MANUAL-PATH.md`). A careful reader **stops** before finishing. Prompts accept any design-review sentence; `wf verify` can pass without opening files. | Mentions design review prompt; **does not** say files live in Workshop root or that stopping is optional for practice. |
| **Job box path: claim, hand commit, `wf return`** | After `Take it?` = yes, `wf work` already claimed and owns the branch. Following printed job text hits `lockout first`, wrong branch, `fetch it first` with no remote (`EXTRA-MANUAL-PATH.md`). | Says nothing; assumes prompt path only. |
| **Status words** | Only `done`, `partly-done`, `declined`, `need`, `blocked` accepted (`WALKTHROUGH.md`). | Section 5 says `done`. |
| **Killed window / `.wf-lock`** | No session file; next run errors until lock removed; then `Continue this pack?` not `Resume?` (`WALKTHROUGH.md`). | Optional resume covers `stop` only, **not** lock file. |

### After filing (viewing **05.01**)

| Snag | Why it stops Stage 1 “view the return” | Checklist |
|------|----------------------------------------|-----------|
| **`WF_ROOT` not set for `wf show`** | Error `no page ... under ./pages/...`; does not name `WF_ROOT` (`WALKTHROUGH.md`). | **Known snag** in §8 with exact three lines. |
| **Original HOWTO “View the return” uses `wf show ... 01 --full`** | `01` looks like face 01; done line and checklist use **`05.01`** (pass id). Transcripts: `wf show ... 06` fails for face-06 note (`WALKTHROUGH.md`). | Correct: `05.01` and `05.01 --full`. |

### Windows PowerShell 5.1 — unverified on checker VM

| Snag | Status |
|------|--------|
| Scripts ASCII, LF in git; CRLF pack drafts OK; `Set-Content` not UTF-16 (`PHASE3-POWERSHELL.md`). | Review + pwsh 7 runs only. **5.1 not executed here.** |
| `$ErrorActionPreference = Stop` but external `git` failures may not abort setup on 5.1; `init.defaultBranch=main` vs `checkout -b main` (`PHASE1-NOTES.md` #25, `PHASE3`). | Reported as **risk**, not reproduced on Windows in this checker run. Matthew’s Stage 1 run is the proof for 5.1 + his git defaults. |

---

## Snags recorded for a later HOWTO rewrite (not Stage 1 blockers if checklist + prompts path)

These appear in **`WALKTHROUGH.md`**, **`PROPOSED-HOWTO.md`**, or phase notes. They do not need to block Stage 1 when Matthew follows the checklist and the on-screen prompts.

| Topic | Notes |
|-------|--------|
| **worker → builder**, **write → build** on job screen | Naming mismatch; both accepted at sign-in / `Kind?` (`WALKTHROUGH.md`, questions for Matthew in walkthrough summary). |
| **Pack review** question | Only after `wf build` kit, not first `run-practice.ps1` kit (`PROPOSED-HOWTO.md` §3 vs §6). Confusing if newcomer uses later HOWTO table on first kit. Stage 1 checklist does not mention Pack review — **aligned with first kit**. |
| **`Next: wf try-out ...`** without `--as` | Misleading after lockout; HOWTO’s next step is `wf check` (`WALKTHROUGH.md`). Out of scope for Stage 1 checklist end state. |
| **`Publish skipped`** | Normal for local practice; sounds like failure (`WALKTHROUGH.md`). |
| **`wf show` for face 06 / Prime notes** | Open `pages\...\06.md` (`PROPOSED-HOWTO.md` §5). Stage 1 does not require 06. |
| **Face-name vocabulary** (D24 vs tool vs pack design v5) | `PHASE2-WORDS.md`, walkthrough questions — doc alignment, not Stage 1. |
| **Kind? offers `write`** vs design kinds `build/prove/judge/note` | Suggested later prompt list change (`WALKTHROUGH.md` Q2). |
| **Job box should point at `wf work`** | Suggested later (`WALKTHROUGH.md` Q3). |
| **Full loop**: `wf build`, check, signoff, close, second build `06 note?` | In original HOWTO and walkthrough; **explicitly not required** in Stage 1 checklist. |
| **`y` vs `yes`** | Accepted in walkthrough; prompts say yes/no — minor (`PHASE1-NOTES.md` #22). |
| **PROPOSED-HOWTO** as replacement doc | Incorporates stop/resume, design-file location, job-box warning, PowerShell-only banner — **future** HOWTO, not current authority. |

---

## Checklist vs newcomer notes — agreements and disagreements

### Agree

- **Stage 1 scope:** `run-practice.ps1` → sign-in → take **05.01** → both jobs → **File it?** yes → view **`05.01`** return. Checklist matches the happy path in `WALKTHROUGH.md` §“What worked” for the default kit (without requiring `wf build`).
- **`WF_ROOT` + `.wf-path.txt` + `& $wf show ... 05.01`** for viewing (checklist §8; walkthrough and `PROPOSED-HOWTO.md` §5).
- **Execution policy bypass** form exists in both checklist and HOWTO.
- **Resume:** do not re-run `run-practice.ps1`; use `$env:WF_ROOT` and `& $wf work` (checklist optional section; `PROPOSED-HOWTO.md` §4; HOWTO step 3).
- **Checker did not run Windows:** checklist footer and walkthrough both state Linux / pwsh 7 for automation; Matthew owns Windows verification.

### Disagree or drift

| Item | Stage 1 checklist | Newcomer walkthrough / PROPOSED |
|------|---------------------|----------------------------------|
| **Job 1 prompt order** | §5: type document lines at `>`, **then** table includes `Why does this job exist?` **after** “Wrote …” block order in prose is: type first, then why (`CHECKLIST.md` §5). | Transcript `run-wf-work-discover5.txt`: **`Why does this job exist?` first**, then “Type your words…”. `PROPOSED-HOWTO.md` §3 matches transcript. **Checklist order is wrong**; wf UI matches newcomer/proposed. |
| **View return id** | `05.01` and `05.01 --full` | Original HOWTO at `180d292a` still says `01 --full` in “View the return.” Walkthrough flags `01` vs pass id confusion. Checklist fixes this vs HOWTO; aligns with `PROPOSED-HOWTO.md`, not shipped HOWTO. |
| **Git Bash warning** | Absent | Central in `WALKTHROUGH.md` and `PROPOSED-HOWTO.md` §0. |
| **Design files location / don’t stop on missing kit AXIOMS** | Design review listed; no Workshop-root hint | Explicit in `PROPOSED-HOWTO.md` §3 “Design files”; walkthrough stuck point #4 in `AGENTS.md`. |
| **Job box: do not leave prompts** | Silent | `PROPOSED-HOWTO.md` §3; `EXTRA-MANUAL-PATH.md` — **material for careful newcomers**; checklist omits. |
| **`.wf-lock` / killed window** | Silent | `WALKTHROUGH.md`, `PROPOSED-HOWTO.md` §4. |
| **Default invoke script** | Tries `.\run-practice.ps1` first | `PROPOSED-HOWTO.md` §2 uses bypass line as the primary one-liner. |
| **“05.NN” wording** | Stage 1 is **05.01** (pass **1**, display **05.01**) | Walkthrough also discusses **05.02** only in full-loop / second build — not Stage 1. |

---

## What Matthew should use for Stage 1

1. **Branch:** `cursor/wf-work-session-2026-12-09` (scripts + HOWTO there).
2. **Procedure:** Prefer **`stage1-checklist/CHECKLIST.md`** over the shipped HOWTO for prompt tables and **`05.01`** show — but **trust the live prompt order on job 1** (why, then typed words), not checklist §5’s reversed narrative.
3. **Shell:** Windows PowerShell only; use the **ExecutionPolicy Bypass** line if the direct script fails.
4. **Do not:** follow the job box’s manual claim/`wf return` path; do not stop solely because kit `game` lacks design files (for practice, answer design review honestly and continue, as in transcripts).
5. **Prima prep (allowed):** clone/fetch/checkout, `cargo build --release -p wf`, optionally confirm `target-builder\release\wf.exe` exists; point Matthew at his repo path and the checklist branch/file.

---

## References (read paths on this repo)

- `docs/journal/firesale-2026-12-10/newcomer/WALKTHROUGH.md`
- `docs/journal/firesale-2026-12-10/newcomer/PROPOSED-HOWTO.md`
- `docs/journal/firesale-2026-12-10/newcomer/PHASE1-NOTES.md`, `PHASE3-POWERSHELL.md`, `EXTRA-MANUAL-PATH.md`
- `docs/journal/firesale-2026-12-10/newcomer/transcripts/run-wf-work-discover5.txt`
- `docs/plan/wf-work/HOWTO.md` @ `180d292a` (via `git show`)
- `docs/journal/firesale-2026-12-10/stage1-checklist/CHECKLIST.md` on `origin/firesale/stage1-checklist-2026-12-10`