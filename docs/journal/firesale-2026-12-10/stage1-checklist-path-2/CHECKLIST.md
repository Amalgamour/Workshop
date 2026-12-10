# Stage 1 — Matthew verifies `wf work` (Windows)

> **Second path draft** — Trial branch `firesale/stage1-checklist-path-2-2026-12-10`, **not seated**. Follow the **live `wf` screen** (it asks **why first**), not this file’s narrative order alone.
>
> **Draft copy** — Copied from `docs/journal/firesale-2026-12-10/stage1-checklist/CHECKLIST.md` on branch `firesale/stage1-checklist-2026-12-10` (tip `b6084dc`). The original checklist branch was **not** edited. **Matthew verifies Stage 1 himself** on Windows; this file is design-path draft only.
>
> **Job 1 prompt order:** §5 below walks typing test words before `Why does this job exist?`. Live `wf work` asks **why first**, then typing (aligned with `docs/journal/firesale-2026-12-10/stage1-aid-path/AID.md` on `firesale/stage1-aid-path-2026-12-10`). Follow the screen, not §5’s narrative order.

**Branch:** `cursor/wf-work-session-2026-12-09` (practice scripts and HOWTO on that branch.)

**Goal:** From PowerShell, start `wf work`, take practice pack **05.01**, walk through each job, file a return, and open the returned **05.01** in `wf show`.

**Practice page:** `10.10.10.9091`  
**Practice kit folder (not the main Workshop tree):** `practice-wf-work` under your repo root  
**First issued pass:** **05.01** (pass number `1`)

---

## Before you start

- You need **Rust** (`cargo`) and **git** on PATH.
- Open **Windows PowerShell** (5.1 is fine) in the Workshop repo.
- **Known snag — repo path:** HOWTO uses `D:\Git\Workshop`. If your clone lives elsewhere, `cd` to that folder instead for every step below.

---

## 1. Get the branch

```powershell
cd D:\Git\Workshop
git fetch origin cursor/wf-work-session-2026-12-09
git checkout cursor/wf-work-session-2026-12-09
```

**You should see:** `git checkout` completes with no error; you are on `cursor/wf-work-session-2026-12-09`.

---

## 2. Build `wf`

```powershell
$env:CARGO_TARGET_DIR = "target-builder"
cargo build --release -p wf
```

**You should see:** build finishes successfully. The binary is at `target-builder\release\wf.exe`.

---

## 3. Set up the practice kit and start `wf work`

Run from the **repo root** (same folder as `Cargo.toml`).

```powershell
.\docs\plan\wf-work\run-practice.ps1
```

**Known snag — script execution policy:** If PowerShell refuses to run the script:

```powershell
powershell -ExecutionPolicy Bypass -File .\docs\plan\wf-work\run-practice.ps1
```

**You should see:**

- Lines about **Using wf:** and **Practice kit ready at:** …\`practice-wf-work`
- **Page: 10.10.10.9091 has issued 05.01.**
- Then `wf work` starts with **Sign in.**

**Known snag — wiping the kit:** Running `run-practice.ps1` again **deletes and recreates** `practice-wf-work`. For Stage 1, run it once; if you need a clean kit, run it again knowing the old practice folder is gone.

---

## 4. Sign in and open the pack

Answer the prompts exactly as below (short test words are fine anywhere wf asks for free text).

| Prompt | Type |
|--------|------|
| `Name? >` | `Matthew` |
| `Role? >` | `worker` |
| `Which page? >` | `10.10.10.9091` |

**You should see:** A line like **Page 10.10.10.9091 "practice". Next ready pack: 05.01.**

| Prompt | Type |
|--------|------|
| `Take it? (yes / no) >` | `yes` |

**You should see:** wf **claims** pass **05.01** and begins **JOB 1 of 2** (then **JOB 2 of 2**). That is wf handing you each work item in the pack.

---

## 5. Job 1 — document item (write test words)

**You should see** lines similar to:

- `JOB 1 of 2 w01`
- `Write docs/practice.md line one`
- `Type your words for this document item (blank line ends).`

Type one or two test lines at `> `, then press **Enter** on an **empty** line to finish typing.

**You should see:** `Wrote docs/practice.md.`

Then answer the per-job questions (any short text is fine unless noted):

| Prompt | Type |
|--------|------|
| `Why does this job exist? >` | any words |
| `How did it go? done / partly-done / declined / need / blocked >` | `done` |
| `What did you do? >` | any words |
| `Any issues? >` | `none` |

**On disk (practice game repo):** `practice-wf-work\game\docs\practice.md` should contain your test words.

---

## 6. Job 2 — note item

**You should see** something like **JOB 2 of 2** for the note job, then note questions, for example:

- `What were you doing? >`
- `What did not work? >`
- `What did you learn? >`
- `Where did you stop? >`
- `What comes next? >`

Use short test answers for each.

---

## 7. Whole-pack questions and file the return

**You should see** **Whole-pack questions.** wf asks several summary lines, including:

- `What did you notice? >`
- `What is not done? >`
- `Anything unprompted? >`
- `Anything that did not fit? >`
- `Design review (files compared and result)? >`
- `Pack done summary? >`
- `Pack-typo (none or wNN | blocking=yes/no | note: ...)? >` — type **`none`**

wf runs the pack check (`file-exists:docs/practice.md`). **You should see** check output with **ok** or **FAIL**.

**You should see** **Here is your return.** followed by a preview of the return text.

| Prompt | Type |
|--------|------|
| `File it? (yes / no) >` | `yes` |

**You should see:**

- **`DONE. 05.01 is now "return".`**
- **`To see it: wf show 10.10.10.9091 05.01`**
- A **Next** line mentioning later steps (for example lockout / check). You do **not** need those for Stage 1.

---

## 8. View the returned 05.01

Still in PowerShell, from the **Workshop repo root**:

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
$wf = (Get-Content .\practice-wf-work\.wf-path.txt).Trim()
& $wf show 10.10.10.9091 05.01
& $wf show 10.10.10.9091 05.01 --full
```

**Known snag — `WF_ROOT`:** Page and return data live under **`practice-wf-work`**, not the main Workshop tree. If you skip setting `WF_ROOT`, `wf show` may not find the page.

**You should see:**

- Pass **05.01** with tail **return** (not only **pack**).
- `--full` shows the pack and your answers; your **test words** from job 1 appear in the return body.

**Where the return file lives on disk:**

```
practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md
```

You can open that path in an editor, or use `wf show` as above.

Optional sanity check:

```powershell
& $wf verify 10.10.10.9091
```

**You should see:** verify completes without asking you to fix the page log.

---

## Stage 1 done when

- [ ] You started `wf work` from the shell (via `run-practice.ps1`).
- [ ] wf offered **05.01** and you took it.
- [ ] You saw **both** jobs (document + note).
- [ ] You typed test words for the document job.
- [ ] You answered **`yes`** at **File it?** and saw **DONE** for **05.01**.
- [ ] `wf show 10.10.10.9091 05.01 --full` shows your return (and the file `practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md` exists).

---

## If you stopped mid-session (optional)

Do **not** re-run `run-practice.ps1` if you want to keep progress. From repo root:

```powershell
$env:WF_ROOT = Join-Path $PWD "practice-wf-work"
$wf = (Get-Content .\practice-wf-work\.wf-path.txt).Trim()
& $wf work
```

Sign in again; when asked **Resume where you stopped?**, type **`yes`**.

---

*Checker: this checklist was written from `docs/plan/wf-work/HOWTO.md` and the practice setup at commit `180d292a`. The checker environment was Linux only; these Windows steps were not executed on the checker VM.*

---

## Parked questions (team — not for Matthew)

1. **Canonical Stage 1 doc** — promote this path draft, the original checklist on `firesale/stage1-checklist-2026-12-10`, checklist plus `stage1-aid-path/AID.md`, or merge path fixes back into the source checklist?
2. **§5 job 1 narrative** — rewrite §5 to match live why-then-typing order on a future checklist edit, or leave narrative and rely on the aid + banner?
3. **Done-when checkbox** — should the last checkbox name `game\.workshop\returns\` explicitly like the corrected disk path?
4. **Optional `wf verify`** — keep in the long checklist for Stage 1, or reserve for a later stage?