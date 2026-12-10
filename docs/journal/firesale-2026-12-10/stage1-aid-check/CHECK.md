# Stage 1 aid — checker report (Cursor)

**Role:** Cursor checker for Prima. Report only. This is **not** Matthew’s Windows verification.

**Aid under review:** `docs/journal/firesale-2026-12-10/stage1-aid/AID.md` on `firesale/stage1-aid-2026-12-10` at `8a197eb083a409915b7fb0bd483e209c89d09d17`.

**Compared against:**

| Source | Ref |
|--------|-----|
| Live `wf` + practice scripts | `cursor/wf-work-session-2026-12-09` at `180d292ad50fed8731697539d3bbaed93e930c5f` |
| Stage 1 checklist | `firesale/stage1-checklist-2026-12-10` → `stage1-checklist/CHECKLIST.md` |
| Stage 1 snags compare | `firesale/stage1-snags-2026-12-10` → `stage1-snags/COMPARE.md` |

**Checker runtime:** Linux. Source review used `git show` on the pinned `wf` commit and read the aid/checklist/snags journal files. **Practice loop:** built `wf` from `180d292a`, ran `docs/plan/wf-work/setup-practice.sh` (bash), piped answers into `WF_ROOT=practice-wf-work ./target-builder/release/wf work`. **Did not** run `run-practice.ps1` on this VM (no `pwsh` installed). That Linux run exercises the aid’s *content* against live prompts; it is not a substitute for Matthew on Windows PowerShell.

---

## Confirmations requested

| Item | Result |
|------|--------|
| **Job 1 order: why first, then typed words** | **Pass.** `src/work.rs` at `180d292a` runs `Why does this job exist?` before `do_work` (typing). Live `wf work` transcript showed that order. Aid §“Job 1” matches live `wf` and disagrees with checklist §5 (type-first narrative); aid explicitly tells Matthew to trust the screen. |
| **Practice page `10.10.10.9091` and return file** | **Page pass.** **Return path partial.** Setup issues **05.01** on `10.10.10.9091`. After **File it?** `yes`, live `wf` wrote the return under the **game** repo: `practice-wf-work/game/.workshop/returns/10.10.10.9091.05.01.md`. Aid (and checklist) cite `practice-wf-work\.workshop\returns\10.10.10.9091.05.01.md` **without** `game\`. `wf show 10.10.10.9091 05.01 --full` still works with `WF_ROOT=practice-wf-work`. |
| **Commands named in the aid exist** | **Pass** at `180d292a`: `docs/plan/wf-work/run-practice.ps1`, subcommands `work` and `show` (with `--full`). Env pattern `WF_ROOT` + `.wf-path.txt` matches shipped scripts. |
| **Pass words packed, ready, open, return** | **Pass.** Aid table lists all four. **ready** = issued, waiting to take — **ready for building** (matches aid wording). **return** = after work filed (**File it?** yes). Live run ended with `DONE. 05.01 is now "return".` Board source at `180d292a` distinguishes packed vs ready on issued packs. |
| **Stays inside Stage 1 verification** | **Pass.** Aid caps at take **05.01**, both jobs, file return, `wf show`; explicitly excludes checker, signoff, second pack, lockout follow-on. |
| **Linux PowerShell 7 for source checks, not Windows 5.1** | **Pass** in aid §“About this aid”. This checker used Linux + bash for the practice replay and `git show` for source; no Windows 5.1 and no `pwsh` on this VM. |

---

## Aid vs checklist and snags

**Aligns**

- Stage 1 scope, page **05.01**, `wf show … 05.01` (fixes shipped HOWTO’s `01 --full` drift noted in snags).
- `WF_ROOT` before `wf show`; execution-policy bypass one-liner.
- “Stay in `wf work` prompts” — matches snags on job-box / manual `wf return` trap; checklist is silent, aid is not.
- Job 1 **why → type** — aid matches live `wf` and newcomer transcripts; snags COMPARE flags checklist §5 as wrong; **aid corrects that for Matthew**.

**Drift / gaps**

- **Return file on disk:** aid copies checklist’s path omitting `game\`. Matthew can succeed via `wf show` but may not find the file at the path the aid prints.
- **Short “What you are checking” list** (items 1–6) says “type test words” without “why first” in the same bullet; the done-when checklist and Job 1 section fix that — minor, not a blocker.
- **Git Bash:** aid says Windows PowerShell, not Git Bash; snags treat missing Git Bash warning as a Stage 1 stopper for newcomers who use the wrong shell — aid is slightly thinner than PROPOSED-HOWTO on that point.
- **Checklist still authoritative for full prompt tables** per aid intro; aid is a thin helper, not a full replacement.

---

## Linux practice replay (checker only)

Piped session (worker **Matthew**, page **10.10.10.9091**, pack **05.01**): saw **JOB 1 of 2** → **Why** → **Type your words** → **JOB 2** → whole-pack questions → **File it?** → **`DONE. 05.01 is now "return".`** Typed lines appeared in `wf show … 05.01 --full`. This validates aid ordering and end state; **Matthew still owns Windows PowerShell proof.**

---

## Parked questions (team)

Carried from aid (unchanged intent):

1. Matthew’s Stage 1 source of truth — checklist only, checklist + aid, or adopt proposed HOWTO §0–5 later?
2. Teach all four pass tails in the aid body vs only ready + return for Stage 1?
3. When proposed HOWTO merges into shipped HOWTO — after Matthew passes Stage 1 on Windows?
4. Job box text — document-only “stay in prompts” for this fire sale vs change printed instructions later?

**Added by this checker:**

5. **Return file path in aid/checklist** — should both say `practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md` (repo-relative to kit `game`), or is the shorter path intentional because `wf show` is the primary view?

---

## Verdict (plain words)

The Stage 1 aid is **fit for purpose** as Matthew’s thin helper: it matches live `wf` at `180d292a` on job order, pass id **05.01**, pass-word meanings, Stage 1 scope, and checker disclosure (Linux / not Windows 5.1). It **improves** on the checklist on prompt order and job-box warning. Fix **before or during** Matthew’s run if you care about on-disk path literacy: add **`game\`** to the return file line (same fix needed on the checklist). Otherwise Matthew can complete Stage 1 using the screen and `wf show` as written.

Model: Cursor (checker)