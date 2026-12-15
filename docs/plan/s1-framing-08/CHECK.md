# CURSOR-CHECK-S1-FRAMING-08 — CHECK

**Run:** CURSOR-CHECK-S1-FRAMING-08  
**Checker:** Cursor (checker), independent (axiom 9)  
**Pass:** `90.50.10.0498` **05.08** @ `742a69ac16b4274f83b08ea4e5587777783399b3` (`pass/90.50.10.0498.05.08`)  
**Report:** PR #26 (`cursor/s1-framing-08-report-a48d`, `docs/plan/s1-framing-08/REPORT.md`)  
**Prior check:** `docs/plan/s1-framing-07/CHECK.md` / PR #25  
**wf pin:** `workflow` @ `f8ae3863` (`f8ae386366dd5f06c3e5e0380594bd5c77d6dccb`)  
**Packs head (after check push):** `88d912de` (log seq **164–166** checker lockout / **check fail** / release)  
**Ended (CST):** 2026-12-09 12:06:27 CST  

## For Matthew

| Line | Judgment |
| --- | --- |
| **Pass 05.08** | Return @ **`742a69ac`** is on `origin`; log seq **162** binds the same SHA; pack checks **1–4** pass; sealed **`cmp`** check **fails** (live **10** lines vs saved **5**); **`wf check` fail** on `packs` seq **165**. |
| **Crit 1** | **Proven** — Seq **157** `pack`, **158** `issue` before **161** `claim`. |
| **Crit 2** | **Proven** — Inherited from earlier **05.03** refusal + retry; not re-tested on **05.08**. |
| **Crit 3** | **Partial** — Two wf blocks (**try-out**, **claim**) are real output, not theater; pass design omits build/return/release from transcript; no demonstrated **Next:**→command chain for the work slice; log **161–163** honestly proves claim/return/release @ **`742a69ac`** but that is not full MVP “after each step run Next:” evidence. |
| **Crit 4** | **Proven** — Builder **return** (**162**) + **release** (**163**); checker **164–166**; no person/Director actors on builder span; `wf verify` ok (**166** entries before push). |
| **Crit 5** | **Proven** — **05.07** closed failed (**147**); **05.08** new pass counter **8**; prior passes retained. |
| **Crit 6** | **Partial** — `wf board 90.50.10.0498` shows **05.08** checked fail / awaiting Prime; book grid still pending **0424** / SET-03. |
| **Crit 7** | **Partial** — Evidence pushed and `git grep` finds the page; `git-grep-full.txt` is non-empty (**5** lines); sealed **`cmp` fails** at return commit; return **`proof`** overstates (“after push … all … exit 0”). |
| **Crit 8** | **Proven** — Unchanged from **05.04** cold-session artifact; **05.08** did not replace it. |

**Director go (crit 11):** not recorded (correct).

## Commands (exit codes and tests)

| Step | Command | Exit | Notes |
| --- | --- | ---: | --- |
| wf build | `CARGO_TARGET_DIR=target-check cargo build --release` @ `f8ae3863` | 0 | `target-check/release/wf` |
| ancestry | `git merge-base --is-ancestor f8ae3863 742a69ac` | 0 | Pack `start` on return bundle |
| origin tip | `git ls-remote origin refs/heads/pass/90.50.10.0498.05.08` | 0 | **`742a69ac…`** |
| wf verify | `wf verify 90.50.10.0498` from `packs` @ `4351e183` (pre-check) | 0 | **163** entries |
| wf board | `wf board 90.50.10.0498` | 0 | **05.08** waiting check → after check: fail recorded |
| pack check 1 | `test -f docs/plan/s1-framing-08/artifacts/wf-session-transcript.txt` @ `742a69ac` | 0 | |
| pack check 2 | `test $(grep -c '^=== \$ wf ' …/wf-session-transcript.txt) -eq 2` @ `742a69ac` | 0 | **2** blocks |
| pack check 3 | `test -f docs/plan/s1-framing-08/artifacts/git-grep-full.txt` @ `742a69ac` | 0 | |
| pack check 4 | `test -s …/git-grep-full.txt` @ `742a69ac` | 0 | **5** lines |
| pack check 5 | scoped `git grep … \| cmp -s - …/git-grep-full.txt` @ `742a69ac` | 1 | live **10** lines (pathspec does not drop `s1-framing-08/artifacts/`) |
| pathspec probe | `:(exclude,glob)docs/plan/s1-framing-0*/artifacts/**` live | — | **2** lines; still ≠ saved **5** (confirms sub-lead + refutes Prima line-count match) |
| wf lockout | `wf lockout 90.50.10.0498 05 --reason … --as Cursor-Checker-1` | 0 | seq **164** |
| wf try-out | `wf try-out 90.50.10.0498 --as Cursor-Checker-1` | 0 | per board **Next:** |
| wf check | `wf check 90.50.10.0498 8 --as Cursor-Checker-1` | 0 | verdict **`fail`**; check 5 **FAIL**; commit **`742a69ac`** |
| wf release | `wf release 90.50.10.0498 --as Cursor-Checker-1` | 0 | seq **166** |
| packs push | `git push -u origin packs` | 0 | **`88d912de`** |

All `wf` invocations used `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_SYSTEM=/dev/null`. Remote = `https://github.com/Amalgamour/Workshop.git`.

## Template checklists (0201 / 0202)

**PACK (`90.50.00.0201/02.md`):** `templates: 5`; log **158** `issue` before **161** `claim`; `check-tier: light` (docs-only); five sealed `checks` (2-block count + scoped **`cmp`**). **Gaps:** `wf pin used: unknown`; sealed **`cmp` pathspec `':!docs/plan/s1-framing-0*/artifacts'` does not exclude `docs/plan/s1-framing-08/artifacts/` on git **2.43.0** — checker confirms sub-lead report.

**RETURN (`90.50.00.0202/02.md`):** **w01** block complete; `pack review` before `proof`; log seq **162** `data.hash` matches return file (`17c1a7e2…`). **Gaps:** **`proof`** claims post-push clean worktree checks all **exit 0** — false at **`742a69ac`** for **`cmp`**; transcript intentionally excludes return/release (pack job, not RETURN template gap).

## Criteria 3 and 7 — framing-first judgment

**Crit 3 — partial.** Evidence is **real** (captured wf stdout for try-out and claim; log binds return SHA on `origin`). It is **not complete** for MVP §4.3: the pass narrows the transcript to two commands and relocates return/release to the log only, so a skeptic cannot replay “each command matched the prior **Next:**” through build and return. That is an honest scoped slice, not full criterion closure.

**Crit 7 — partial.** Records are on GitHub and searchable; the saved grep file is populated. The sealed **exact-match** check fails at the return commit because (a) the exclusion pathspec does not hide `artifacts/` under `s1-framing-08`, and (b) the saved **5**-line snapshot does not equal live **10** lines at **`742a69ac`** (extra self-references inside `git-grep-full.txt` plus artifact paths). Prima’s `:(exclude,glob)…` probe yields **2** lines — also not equal to saved **5** — so the mismatch is not fixed by that pathspec alone.

## Problems (severity)

| Sev | Finding |
| --- | --- |
| **high** | Sealed **`cmp`** fails at return commit; `wf check` **fail** seq **165**; crit **7** exact-match requirement not met. |
| **high** | Return **`proof`** claims post-push checks all **exit 0** — false for **`cmp`** at **`742a69ac`**. |
| **med** | Crit **3** still **partial**: two real wf blocks do not prove full **Next:** chain; design trades completeness for framing slice. |
| **med** | Pack `checks` pathspec `':!docs/plan/s1-framing-0*/artifacts'` ineffective for `s1-framing-08/artifacts/` on this git; sub-lead REPORT **confirmed**; Prima **2-line** glob variant still ≠ saved **5**. |
| **low** | `wf pin used: unknown` on pack. |
| **info** | Sub-lead REPORT correctly predicted **`cmp`** failure and **`proof`** correction. |

## Ready for Prime signoff

**No** — independent check recorded **fail** on sealed grep **`cmp`**; crit **3** and **7** remain **partial**, not **proven**.

Model: Cursor (checker)