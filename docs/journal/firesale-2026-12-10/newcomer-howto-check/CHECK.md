# Newcomer proposed HOWTO — checker report (Dec 10 fire sale)

**Checker:** Cursor (checker), report only. No edits to `PROPOSED-HOWTO.md`, `WALKTHROUGH.md`, wf source, or core pages.

**Read on:** `firesale/newcomer-walkthrough-2026-12-10` at `673e7029c95dcfafbe001810c418ac946140f7eb`

**Also compared (read-only fetch):**

| Doc | Branch |
|-----|--------|
| `docs/journal/firesale-2026-12-10/stage1-snags/COMPARE.md` | `firesale/stage1-snags-2026-12-10` |
| `docs/journal/firesale-2026-12-10/stage1-checklist/CHECKLIST.md` | `firesale/stage1-checklist-2026-12-10` |

**Director bar (Matthew, Stage 1):** Matthew verifies Stage 1 himself by running `wf work`. Prima may prepare checkout and build. Do not document that verification already happened, and do not turn optional Prima prep into required Matthew steps beyond what Stage 1 needs.

**Checker runtime:** This pass only read docs and transcripts. It did not re-run `wf work` on this turn.

---

## Verdict on `PROPOSED-HOWTO.md`

The file is explicitly a **draft** (“proposed”, “does not replace `docs/plan/wf-work/HOWTO.md`”). It is **not** current authority for Matthew unless the Director adopts it. It is **much more complete** than the shipped HOWTO for the stuck points the walkthrough found, but it **overshoots Stage 1** (full `wf build` / check / signoff / second pack) and **does not teach** the pass tail display words Matthew asked to keep straight.

---

## Recorded points — point by point

### Matthew verifies Stage 1; prep allowed; no false “already verified”

| Expectation | `PROPOSED-HOWTO.md` |
|-------------|---------------------|
| Matthew runs `wf work` to verify | **Matches intent.** Sections 2–3 are the Stage 1 path (`run-practice.ps1` → sign-in → jobs → `File it?`). |
| Prima may prep checkout / build | **Partial.** The doc never says “skip §1 if Prima already built `wf`.” That is fine for a full tutorial; for **Stage 1-only** it is heavier than `stage1-checklist/CHECKLIST.md`, which ends at `wf show 05.01`. |
| Do not claim verification already happened | **Matches.** Nothing states Matthew or the fire sale already completed Stage 1 on his Windows box. |
| Do not add setup Matthew does not need for Stage 1 | **Drift.** Sections 6–8 (`wf build`, checker, signoff, second pack) are **not** required for Stage 1. They match the walkthrough’s full loop, not the Director’s Stage 1 bar. A newcomer following the whole proposed doc does more than “verify `wf work`.” |

### Live `wf work` prompt order: why first, then typed words

| Source | Job 1 order |
|--------|-------------|
| Transcript `newcomer/transcripts/run-wf-work-discover5.txt` | `Why does this job exist?` → `Type your words…` → blank line → per-job status questions |
| `WALKTHROUGH.md` | Same (stuck point: shipped HOWTO quick-start hid this) |
| `PROPOSED-HOWTO.md` §3 table | **Matches transcript:** why, then `>` lines, then `How did it go?` … |
| `stage1-checklist/CHECKLIST.md` §5 | **Wrong narrative:** type at `>` first, then table lists why **after** “Wrote …”. Live wf matches proposed + transcript, not checklist §5 prose. |

**Answer:** The proposed howto **does** follow the newcomer transcript order on job 1.

### Pass display words: packed → issue → ready → claim → open → return

Recorded vocabulary (also in `GLOSSARY.md`):

- **packed** before issue (log may still say `pack`)
- **ready** after issue until claimed (ready for building)
- **open** after claim until return filed
- **return** after work completed and `File it?` yes

| Doc | Coverage |
|-----|----------|
| `GLOSSARY.md` | **Matches** recorded definitions |
| `PROPOSED-HOWTO.md` | **Gap.** Does not explain packed / ready / open as a sequence. Mentions “Next ready pack” only indirectly via practice flow; cites tail **return** only via expected `DONE. 05.01 is now "return".` (checklist §7), not as part of a taught progression. |
| `WALKTHROUGH.md` | Describes **ready** in setup output (`Pack ready: … issued and ready`); job path ends at **return** tail. Does not teach **packed** or **open** as display words for Stage 1. |

**Wrong:** Not false claims in proposed—**omission** vs the recorded tail vocabulary Matthew cares about.

### Only `wf work` creates the pass branch; job box hand path failed

| Evidence | Proposed howto |
|----------|----------------|
| `WALKTHROUGH.md` extra phase; `EXTRA-MANUAL-PATH.md`; `stage1-snags/COMPARE.md` | `wf claim` / hand commit / `wf return` → `lockout first`, no `pass/…` branch, `fetch it first` with no remote |
| Transcript `run-wf-work-discover5.txt` line 15 | `I made your branch` inside `wf work` after claim |
| `PROPOSED-HOWTO.md` §3 “Do not follow the job box's other path” | **Matches walkthrough.** States claim + branch happen at `Take it?`; warns against RETURN-TEMPLATE / `wf return` mix-in. |

### Role `worker` logged as `builder`; kind `write` shown as `build`

| `PROPOSED-HOWTO.md` | Verdict |
|---------------------|---------|
| §3 after sign-in | **Warns:** log says **builder** when you typed `worker`; explains both mean the pass holder. |
| §6 `Kind?` | **Warns:** pack stores `write`, job screen says `build`; ties to design kinds vs prompt list. |
| Does not repeat the mismatch as if `worker` / `write` were the canonical stored names | **Matches** — it documents the quirk instead of hiding it. |

### Windows PowerShell 5.1

| Source | Claim |
|--------|-------|
| `WALKTHROUGH.md` | Linux checker; **PowerShell 7.5.4** (`pwsh`), **not** Windows PowerShell **5.1**. Original HOWTO said Windows steps untested; pwsh runs succeeded. |
| `stage1-checklist/CHECKLIST.md` footer | Windows steps **not executed** on checker VM. |
| `PROPOSED-HOWTO.md` | Opens with **Windows PowerShell** (blue window), not Git Bash. **Does not** state that 5.1 was tested. **Does not** repeat the shipped HOWTO “untested” disclaimer. **Does not** claim “we verified on Windows.” |
| `PHASE3-POWERSHELL.md` (walkthrough branch) | Script review + pwsh tests; 5.1 called out as **Matthew’s** proof target. |

**Answer:** The proposed howto **does not claim** Windows or 5.1 was run in the fire sale. **Risk:** tone reads as production-ready Windows guidance without the checklist’s explicit “checker did not run these steps” footnote.

---

## What matches (proposed vs walkthrough vs transcripts)

- PowerShell-not-Git-Bash banner and generic clone path (§0), vs `D:\Git\Workshop` failure in walkthrough.
- Build `wf` with `CARGO_TARGET_DIR=target-builder` and `size` warning note (§1).
- Primary Stage 1 entry: `run-practice.ps1` with bypass if needed (§2); wipe-on-re-run and resume without re-running script (§4).
- Sign-in table: Matthew / worker / page / `Take it?` yes (§3).
- Job 1 prompt order and tables for job 2, whole-pack questions, no **Pack review** on first kit (§3 vs §6 distinction).
- Design files in **Workshop root**, not `game/`; honest design-review example; `wf verify` caveat (§3).
- Job box / manual return warning (§3).
- `stop` vs killed window: `.wf-lock`, `Resume?` vs `Continue this pack?` (§4).
- View return: `WF_ROOT`, `05.01` and `05.01 --full`, not face `01` or pass-shaped `06` (§5).
- Full-loop sections align with walkthrough “what worked”: `wf build` sample table, `write`→`build`, closing note job, `Pack review` on build kit, check/signoff/close, `06 note?` second build (§6–8).
- Linux appendix defers to same answer tables without pretending scripts start prompts (§ Linux).
- `GLOSSARY.md` aligns with walkthrough findings and INDEX/HOWTO citations.

---

## What is wrong or misleading (in proposed, vs evidence)

1. **Stage 1 scope creep:** One document runs Stage 1 and the entire practice loop. That contradicts using the doc **only** to verify Matthew’s Stage 1 unless sections 6–8 are clearly marked optional (they are numbered continuations, not “Director optional”).
2. **Tail vocabulary omitted:** No taught progression packed → ready → open → return, though `GLOSSARY.md` holds the definitions.
3. **No checker disclaimer on Windows:** Unlike checklist/snags compare, proposed does not say automation was Linux/pwsh or that **5.1 remains Matthew’s run**.
4. **Bypass-first for `run-practice.ps1`:** §2 uses bypass as the main one-liner; checklist tries direct `.\run-practice.ps1` first. Both work; walkthrough notes policy may block direct run—minor drift between docs, not a wf bug.
5. **Relative to `stage1-checklist/CHECKLIST.md` only:** Checklist §5 job-1 order is wrong; **proposed is right**. If Matthew reads checklist for Stage 1, he may **distrust** the screen when why appears before typing—proposed fixes that, but **adoption** is unset.

Nothing in proposed **reverses** transcript facts (claim/branch, prompt order, manual path failure, worker/builder, write/build).

---

## What is only a proposal (not seated)

| Item | Status |
|------|--------|
| Entire `PROPOSED-HOWTO.md` | Draft for Matthew; **does not replace** `docs/plan/wf-work/HOWTO.md` per its own header |
| Replacing shipped HOWTO | **Not done** on `cursor/wf-work-session-2026-12-09` |
| Job box text pointing only at `wf work` | Recorded in walkthrough Q3; **later pass** |
| `Kind?` prompt list (`write` vs `build/prove/judge`) | Walkthrough Q2; **later pass** |
| Face-name vocabulary (D24 vs tool vs pack v5) | Walkthrough Q1; **later pass** |
| `GLOSSARY.md` | Journal reference for the fire sale; not asserted as seated product doc |
| This `CHECK.md` | Checker output only |

**Authority for Matthew’s Stage 1 today:** `stage1-checklist/CHECKLIST.md` (per `stage1-snags/COMPARE.md`), with live prompt order corrected from transcript/proposed—not checklist §5 prose.

---

## Parked Director questions

### 1. Which document is Matthew’s Stage 1 source of truth?

**Why it matters:** Checklist is narrow and ends at `wf show`; proposed is richer but includes non–Stage 1 loop; shipped HOWTO still has known traps (Git Bash, job box, `01` vs `05.01`).

**Options:**

- A) `stage1-checklist/CHECKLIST.md` only, fix §5 job-1 order in a later edit on that branch.
- B) Adopt `PROPOSED-HOWTO.md` sections 0–5 (and 4 resume) as Stage 1, mark 6–8 optional.
- C) Keep HOWTO on session branch; checklist + snags compare as overlays until rewrite lands.

**Suggested default:** **A** for tomorrow’s verification, with a one-line erratum: “Job 1: answer why **before** typing lines (ignore §5 paragraph order).”

---

### 2. Should the proposed howto teach pass tails (packed / ready / open / return) in the body?

**Why it matters:** Matthew’s recorded display words are not in proposed §3–5; only in glossary. Newcomers may not read glossary during first run.

**Options:**

- A) Add a short “what you should see on the board” box to Stage 1 section only.
- B) Leave in `GLOSSARY.md` only.
- C) Teach only **ready** (at sign-in) and **return** (at DONE)—minimal.

**Suggested default:** **C** for Stage 1 checklist/proposed intro; full four-word sequence in glossary or §5 when viewing `wf show` / status.

---

### 3. When does `PROPOSED-HOWTO.md` replace or merge into `HOWTO.md`?

**Why it matters:** Duplication drifts (checklist vs proposed vs shipped). Fire sale produced proposed + walkthrough; merge policy decides what Matthew reads next week.

**Options:**

- A) Replace `docs/plan/wf-work/HOWTO.md` on session branch after Director sign-off.
- B) Keep proposed in journal; cherry-pick sections into HOWTO.
- C) Leave HOWTO; maintain parallel checklist for Stage gates only.

**Suggested default:** **B** after Matthew’s Stage 1 pass on Windows—merge stuck-point fixes first, full loop second.

---

### 4. Job box: change printed instructions or only document “stay in prompts”?

**Why it matters:** Careful readers still hit `AGENTS.md` / job text stop rules and manual return path despite proposed §3 warning.

**Options:**

- A) wf/tool change so job box matches `wf work` (walkthrough Q3 default).
- B) Documentation-only warnings (proposed §3, checklist addendum).
- C) Practice kit templates only (pass AGENTS.md / job text in setup scripts).

**Suggested default:** **B** for this fire sale; **A** logged for next wf pass.

---

## Cross-check with `stage1-snags/COMPARE.md`

Substantive agreement:

- Stage 1 can complete on prompt path with checklist + PowerShell + `WF_ROOT`.
- Checklist job-1 order wrong; newcomer/proposed/transcript right.
- Manual claim/`wf return` path broken on practice kit.
- Proposed is future HOWTO, not current authority.
- 5.1 not proven on checker VM.

This report adds explicit scoring of **proposed** against **Matthew’s tail-word notes** and **Stage 1 scope** (sections 6–8 vs Director bar).

---

## References (paths on walkthrough branch)

- `docs/journal/firesale-2026-12-10/newcomer/PROPOSED-HOWTO.md`
- `docs/journal/firesale-2026-12-10/newcomer/WALKTHROUGH.md`
- `docs/journal/firesale-2026-12-10/newcomer/GLOSSARY.md`
- `docs/journal/firesale-2026-12-10/newcomer/transcripts/run-wf-work-discover5.txt`
- `docs/journal/firesale-2026-12-10/newcomer/EXTRA-MANUAL-PATH.md`
- `origin/firesale/stage1-checklist-2026-12-10`: `docs/journal/firesale-2026-12-10/stage1-checklist/CHECKLIST.md`
- `origin/firesale/stage1-snags-2026-12-10`: `docs/journal/firesale-2026-12-10/stage1-snags/COMPARE.md`