# Stage 1 — short aid for Matthew (optional)

You chose to run `wf` yourself. This page is a thin helper. The full steps live in `docs/journal/firesale-2026-12-10/stage1-checklist/CHECKLIST.md` on branch `firesale/stage1-checklist-2026-12-10`.

**Practice:** page `10.10.10.9091`, first pass **05.01**.  
**wf scripts and HOWTO:** branch `cursor/wf-work-session-2026-12-09`, commit `180d292ad50fed8731697539d3bbaed93e930c5f`.

The team can prepare checkout, `wf` build, and practice setup before you start. You do not need to repeat that setup for Stage 1 verification.

Use **Windows PowerShell** in the Workshop folder. Not Git Bash.

---

## What you are checking

1. Start `wf work` from the shell.
2. Open pack **05.01**.
3. See wf hand **each** job (two jobs in this pack).
4. Type a few test words on job 1.
5. Say **yes** at **File it?** and see **DONE** for **05.01**.
6. View the return with `wf show` (pass **05.01**, not face `01`).

Stage 1 stops there. No checker, signoff, second pack, or lockout steps.

---

## Pass words on the board

These are display words for one pass:

| Word | When |
|------|------|
| **packed** | Sealed, not issued yet |
| **ready** | Issued, waiting for someone to take it — **ready for building** |
| **open** | You took it; work in progress |
| **return** | You filed the return after the work is done |

You will mostly see **ready** before **Take it?**, then **open** while you answer, then **return** after **File it?** yes.

---

## Start

From the Workshop folder (repo root):

```powershell
powershell -ExecutionPolicy Bypass -File .\docs\plan\wf-work\run-practice.ps1
```

If the team already started practice for you, set the kit folder and run work instead:

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
$wf = (Get-Content .\practice-wf-work\.wf-path.txt).Trim()
& $wf work
```

You should see **Sign in.** and a line that page `10.10.10.9091` issued **05.01**.

---

## Sign in and take the pack

| Prompt | Type |
|--------|------|
| `Name?` | `Matthew` |
| `Role?` | `worker` |
| `Which page?` | `10.10.10.9091` |
| `Take it?` | `yes` |

The log may say **builder**. That is normal. It still means you hold the pass.

Stay in these prompts. Do not follow the printed job box path (`wf claim`, hand commit, `wf return`). `wf work` already claimed and made your branch.

---

## Job 1 — document (live order)

wf shows **JOB 1 of 2**. The screen order is:

1. **`Why does this job exist?`** — any short words  
2. **`Type your words`** at `>` — one or two test lines, then **Enter on a blank line**  
3. **`How did it go?`** — `done`  
4. **`What did you do?`** — any words  
5. **`Any issues?`** — `none`

**Important:** wf asks **why first**, then typing. If the long checklist §5 reads the other way round, trust the screen.

---

## Job 2 — note

**JOB 2 of 2.** Short answers are fine, for example:

- What were you doing?
- What did not work? (`nothing` is fine)
- What did you learn?
- Where did you stop?
- What comes next?

---

## Whole pack and file

Answer the summary lines. For **Pack-typo**, type **`none`**.

On the design-review line, short honest words are fine. The real AXIOMS and DESIGN files sit in the **Workshop** folder you cloned, not in `practice-wf-work\game`.

wf runs a check on `docs/practice.md`. Then you see **Here is your return.**

| Prompt | Type |
|--------|------|
| `File it?` | `yes` |

You should see **`DONE. 05.01 is now "return".`**

---

## View returned **05.01**

Use `wf show` to view the return. From the Workshop folder:

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
$wf = (Get-Content .\practice-wf-work\.wf-path.txt).Trim()
& $wf show 10.10.10.9091 05.01
& $wf show 10.10.10.9091 05.01 --full
```

`--full` should show your test words from job 1.

File on disk:

`practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md`

---

## Stage 1 done when

- [ ] `wf work` ran from the shell.
- [ ] You took **05.01** and saw **both** jobs.
- [ ] Job 1: **why**, then typed test words.
- [ ] **File it?** = **yes** and **DONE** for **05.01**.
- [ ] `wf show 10.10.10.9091 05.01 --full` shows your return.

---

## About this aid

Draft for the fire sale. Written from the Stage 1 checklist, snag compare on `firesale/stage1-snags-2026-12-10`, and newcomer walkthrough / howto-check on their journal branches.

**Checker note:** Source material was checked on **Linux** with **PowerShell 7** (`pwsh`), not Windows PowerShell 5.1. Your Windows run is the proof for your machine.

---

## Parked questions (team — not for Matthew)

1. **Matthew’s source of truth for Stage 1** — checklist only, checklist plus this aid, or adopt proposed HOWTO sections 0–5 later?
2. **Teach all four pass tails in the body** — full packed → ready → open → return, or only ready + return for Stage 1?
3. **When proposed HOWTO merges into shipped HOWTO** — after Matthew passes Stage 1 on Windows?
4. **Job box text** — document-only “stay in prompts” for this fire sale, or change printed instructions in a later wf pass?

---

## Changes from `stage1-aid/AID.md` on `firesale/stage1-aid-2026-12-10`

1. **Return file path** — `game` segment added: `practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md` (was missing `game\` under `practice-wf-work`).
2. **Setup wording** — “Prima can leave you…” replaced with the team preparing checkout, build, and practice setup; scope called **Stage 1 verification**.
3. **Practice already started** — “Prima already started” → “the team already started”.
4. **View return** — section lead states explicitly that **`wf show`** is how you view the return.