# CURSOR-CHECK-S1-FRAMING-05 — CHECK

**Run:** CURSOR-CHECK-S1-FRAMING-05  
**Checker:** Cursor (checker), independent (axiom 9)  
**Pass:** `90.50.10.0498` **05.05** @ bundle `ee6ebdfada2737f4a5847b3bcc4888210ae5477b` (`pass/90.50.10.0498.05.05`)  
**Report:** PR #22 (`cursor/s1-framing-05-report-a48d`)  
**Prior check:** `docs/plan/s1-framing-04/CHECK.md` / PR #21  
**wf pin:** `workflow` @ `f8ae3863` (`f8ae386366dd5f06c3e5e0380594bd5c77d6dccb`)  
**Packs head (incoming):** `c20e9565` (log seq **100–111** builder release; **no** check seq appended — see problems)  
**Ended (CST):** 2026-12-09 11:49:37 CST  

## For Matthew

| Line | Judgment |
| --- | --- |
| **Pass 05.05** | Return bundle @ **`ee6ebdfa`** has **16** wf-only transcript blocks at return, but pack **`cmp`** grep check **fails** (78 vs 117 lines) and log **`return.commit`** points at a **missing** SHA; **`wf check` could not append** to `packs`. |
| **Crit 1** | **Proven** — Log **105** `pack`, **106** `issue` before **109** `claim`; spine carries closed **05.04**. |
| **Crit 2** | **Proven** — Unchanged from **05.03** (refusal + retry); not re-tested on **05.05**. |
| **Crit 3** | **Partial** — Exactly **16** `=== $ wf` blocks at **`ee6ebdfa`** (wf-only). Several steps skip the prior **`Next:`** (no **try-out** before **`pack`** on face 05; **`publish-pack`** after **`issue`** though **Next** was **claim**; builder **`release`** after **`return`** instead of **check**, per pack job). Transcript **`wf return --commit`** names **`9aa08cac…`** (not on `origin`). Log seq **110** **`commit`** is **`092af16c…`** (not on `origin`); evidence bundle is **`ee6ebdfa`**. |
| **Crit 4** | **Proven** — Builder **return** (**110**) + **release** (**111**); no `mat`/`matthew` actors in **05.05** seq **100–111**; `wf verify` ok (**111** entries before checker attempts). |
| **Crit 5** | **Proven** — Five **05.NN** passes; **05.01–05.04** closed passed; **05.05** waiting check. |
| **Crit 6** | **Partial** — `wf board 90.50.10.0498` shows **05.05** waiting check; full book grid still pending **0424** / SET-03. |
| **Crit 7** | **Not proven** — Pack check **`git grep … \| cmp -s - artifacts/git-grep-full.txt`** fails at **`ee6ebdfa`** (artifact **78** lines, live **117**). **Confirmed:** snapshot path is inside the grep scope (**80** live hits name `git-grep-full.txt`; saved file has **41** self-line refs). Excluding all of `artifacts/` leaves **4** live hits vs **78** in the saved file (transcript and timing mismatch). Records are searchable in GitHub, but **not** byte-stable per the sealed check. **One-line fix:** use `git grep -nE '…' -- docs/plan/s1-framing-05/ ':!docs/plan/s1-framing-05/artifacts'` (or store the snapshot outside that tree). |
| **Crit 8** | **Proven** — Unchanged from **05.04** (`docs/plan/s1-framing-04/artifacts/cold-session-0498.md` at return **`0a914603`**); **05.05** did not replace it. |

**Director go (crit 11):** not recorded (correct).

## Commands (exit codes and tests)

| Step | Command | Exit | Notes |
| --- | --- | ---: | --- |
| wf build | `CARGO_TARGET_DIR=target-check cargo build --release` @ `f8ae3863` | 0 | `target-check/release/wf` |
| ancestry | `git merge-base --is-ancestor f8ae3863 ee6ebdfa` | 0 | Pack `start` on return bundle |
| wf verify | `wf verify 90.50.10.0498` from `packs` @ `c20e9565` | 0 | **111** entries |
| wf board | `wf board 90.50.10.0498` | 0 | **05.05** waiting check |
| pack check 1 | `test -f docs/plan/s1-framing-05/artifacts/wf-session-transcript.txt` @ `ee6ebdfa` | 0 | |
| pack check 2 | `test $(grep -c '^=== \$ wf ' …/wf-session-transcript.txt) -eq 16` @ `ee6ebdfa` | 0 | **16** blocks |
| pack check 3 | `test -f docs/plan/s1-framing-05/artifacts/git-grep-full.txt` @ `ee6ebdfa` | 0 | |
| pack check 4 | `git grep -nE '90.50.10.0498\|stage1-framing\|s1-framing-0' docs/plan/s1-framing-05/ \| cmp -s - …/git-grep-full.txt` @ `ee6ebdfa` | 1 | **78** saved vs **117** live |
| crit 7 audit | live hits naming `git-grep-full.txt` | — | **80** lines (self-reference) |
| crit 7 audit | `git grep … -- docs/plan/s1-framing-05/ ':!docs/plan/s1-framing-05/artifacts'` | 0 | **4** lines |
| wf lockout | `wf lockout 90.50.10.0498 05 --reason … --as Cursor-Checker-1` | 0 | Attempted on `packs` |
| wf check | `wf check 90.50.10.0498 5 --as Cursor-Checker-1 --fail …` | 1 | **Refused:** `git worktree add … 092af16c…` invalid (SHA absent on `origin`); **no** `check` log entry written |
| wf release | `wf release 90.50.10.0498 --as Cursor-Checker-1` | 0 | After failed check |

All `wf` invocations used `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_SYSTEM=/dev/null`. **`packs` was not pushed** — no durable `check` row; log left @ **`c20e9565`**.

## Template checklists (0201 / 0202)

**PACK (`90.50.00.0201/02.md`):** `templates: 5`; log **106** `issue` before **109** `claim`; light tier docs-only; four sealed `checks` (exact **16** count + **`cmp`** grep). **Gaps:** `wf pin used: unknown`; `builder` unset at pack (filled at claim). Sealed **`cmp`** check is **not satisfiable** at return when the snapshot sits in the grep path (see crit 7).

**RETURN (`90.50.00.0202/02.md`):** **w01** block complete; `pack review` before `proof`; design review names kit docs; return **file** hash **`ac189c12…`** matches log seq **110** `data.hash`. **Gaps:** log **`commit`** **`092af16c…`** ≠ bundle tip **`ee6ebdfa`**; return **`proof`** claims pack checks green but **`cmp`** fails at bundle tip.

## Problems (severity)

| Sev | Finding |
| --- | --- |
| **high** | Log seq **110** `data.commit` **`092af16c8cd58598e415a216fcc5d7eadeda0e1d`** is **not** on `origin` (`pass/90.50.10.0498.05.05` tip is only **`ee6ebdfa`**). **`wf check` cannot run** `in_worktree` checks; checker did not push a `check` log entry. |
| **high** | Pack check 4 **`cmp`** fails @ **`ee6ebdfa`** — MVP crit **7** not proven; sealed **`done-when`** overclaims. |
| **med** | Transcript block 16 uses **`wf return --commit 9aa08cac…`** (object absent on `origin`). |
| **med** | Crit **3** workflow: after lockout face **05** for **pack**, transcript goes to **`wf pack`** without **`wf try-out`**; **`publish-pack`** not named in prior **`Next:`** (after **issue**). |
| **low** | Return text claims pack checks passed before **`wf return`**; independent re-run shows **`cmp`** exit **1** @ **`ee6ebdfa`**. |
| **info** | Sub-lead REPORT correctly predicted **`cmp`** failure; framing evidence for **16** blocks is real, not theater. |

## Criteria vs evidence (1–8)

1. **Real pack + validate before claim** — **proven** (**105→106→109**).
2. **Refusal + fixed retry** — **proven** (inherited).
3. **Worker follows `Next:`** — **partial** (16 wf-only blocks at return; Next-chain gaps; log/transcript commit mismatch).
4. **Handoff recorded** — **proven** (**110–111**).
5. **Work-order history** — **proven**.
6. **Board holder/step/next** — **partial** (page yes; book grid pending).
7. **Saved and searchable** — **not proven** (`cmp` fails; self-referential grep scope).
8. **Cold session** — **proven** (**05.04** artifact still valid).

## Ready for Prime signoff

**No** — Pass **05.05** improved crit **3** evidence (16 wf-only blocks at return) but did **not** prove crit **3** or **7**. Prime should fix log **`return.commit`** to **`ee6ebdfa`** (or push the missing SHA), adjust grep check scope, then re-run **`wf check`**. Checker does **not** sign off or close.

Model: Cursor (checker)