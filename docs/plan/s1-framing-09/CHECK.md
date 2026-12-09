# CURSOR-CHECK-S1-FRAMING-09 — CHECK

**Run:** CURSOR-CHECK-S1-FRAMING-09  
**Checker:** Cursor (checker), independent (axiom 9)  
**Pass:** `90.50.10.0498` **05.09** @ `adba000ef9674fb13dd0b08e9e8ef13e984fdbf8` (`pass/90.50.10.0498.05.09`)  
**Report:** PR #28 (`cursor/s1-framing-09-report-a48d`, `docs/plan/s1-framing-09/REPORT.md`, `WF-CHAIN.md`)  
**Prior check:** `docs/plan/s1-framing-08/CHECK.md` / PR #27  
**wf pin:** `workflow` @ `f8ae3863` (`f8ae386366dd5f06c3e5e0380594bd5c77d6dccb`)  
**Packs head (after check push):** `488048dd` (log seq **183–185** checker lockout / **check pass** / release)  
**Ended (CST):** 2026-12-09 12:12:12 CST  

## For Matthew

| Line | Judgment |
| --- | --- |
| **Pass 05.09** | Return @ **`adba000e`** on `origin`; log seq **181** binds the same SHA; pack checks **1–4** pass at return and via **`wf check` pass** (seq **184**). |
| **Crit 1** | **Proven** — Seq **176** `pack`, **177** `issue` before **180** `claim`. |
| **Crit 2** | **Proven** — Inherited from earlier **05.03** refusal + retry; not re-tested on **05.09**. |
| **Crit 3** | **Proven (scoped)** — No transcript on pass branch (by design); **`WF-CHAIN.md`** (report PR #28) matches log seqs **171–182**; published deviations (face **04** release before pack, **`publish-pack`** off-log, issued-before-claim release) are small and labeled. |
| **Crit 4** | **Proven** — Builder **180** claim · **181** return · **182** release; checker **183–185**; `wf verify` ok (**185** entries). |
| **Crit 5** | **Proven** — **05.08** closed failed (**169**); **05.09** pass counter **9** retained; prior passes not rewritten. |
| **Crit 6** | **Partial** — `wf board 90.50.10.0498` shows **05.09** checked pass / awaiting Prime; full book grid still pending **0424** / SET-03. |
| **Crit 7** | **Proven** — Live greps at **`adba000e`** hit three meaningful records: `labs/stage1-route/PAGES.csv` (inventory row for **0498**), `labs/mvp-plan/README.md` (MVP walkthrough goal), `docs/plan/s1-framing-09/MVP-EVIDENCE-05.09.md` (pass anchor); no snapshot **`cmp`**. |
| **Crit 8** | **Proven** — Unchanged cold-session artifact from earlier passes; **05.09** did not replace it. |

**Director go (crit 11):** not recorded (correct).

## Commands (exit codes and tests)

| Step | Command | Exit | Notes |
| --- | --- | ---: | --- |
| wf build | `CARGO_TARGET_DIR=target-check cargo build --release` @ `f8ae3863` | 0 | `target-check/release/wf` |
| ancestry | `git merge-base --is-ancestor f8ae3863 adba000e` | 0 | Pack `start` on return bundle |
| origin tip | `git ls-remote origin refs/heads/pass/90.50.10.0498.05.09` | 0 | **`adba000e…`** |
| pack check 1 | `test -f docs/plan/s1-framing-09/MVP-EVIDENCE-05.09.md` @ `adba000e` | 0 | |
| pack check 2 | `git grep -lF '90.50.10.0498' -- labs/stage1-route/ \| grep -q .` @ `adba000e` | 0 | → `PAGES.csv` |
| pack check 3 | `git grep -lF '90.50.10.0498' -- labs/mvp-plan/ \| grep -q .` @ `adba000e` | 0 | → `README.md` |
| pack check 4 | `git grep -lF 'CURSOR-S1-FRAMING-09' -- docs/plan/s1-framing-09/ \| grep -q .` @ `adba000e` | 0 | → evidence file |
| wf verify | `wf verify 90.50.10.0498` from `packs` @ `dad55e95` (pre-check) | 0 | **182** entries; **185** after checker push |
| wf board | `wf board 90.50.10.0498` | 0 | **05.09** waiting check → after check: pass recorded |
| wf lockout | `wf lockout 90.50.10.0498 05 --reason … --as Cursor-Checker-1` | 0 | seq **183** |
| wf try-out | `wf try-out 90.50.10.0498 --as Cursor-Checker-1` | 0 | lock held |
| wf check | `wf check 90.50.10.0498 9 --as Cursor-Checker-1` | 0 | verdict **`pass`**; commit **`adba000e`** |
| wf release | `wf release 90.50.10.0498 --as Cursor-Checker-1` | 0 | seq **185** |
| packs push | `git push origin HEAD:refs/heads/packs` | 0 | **`488048dd`** |

All `wf` invocations used `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_SYSTEM=/dev/null`. Remote = `https://github.com/Amalgamour/Workshop.git`.

## Template checklists (0201 / 0202)

**PACK (`90.50.00.0201/02.md`):** `templates: 5`; log **177** `issue` before **180** `claim`; `check-tier: light` (docs-only); four live `checks` (no sealed snapshot). **Gaps:** `wf pin used: unknown` on pack.

**RETURN (`90.50.00.0202/02.md`):** **w01** block complete; `pack review` before `proof`; log seq **181** `data.hash` matches return file (`1f726f7c…`). **Gaps:** `proof` points to report branch for step-5 exits (not inlined in return); intentional for this pass design.

## Criteria 3 and 7 — framing-first judgment

**Crit 3 — proven (scoped).** Evidence is **real**: page log seqs **171–182** cover draft through builder release; checker compared each logged step to **`WF-CHAIN.md`** on `cursor/s1-framing-09-report-a48d`. Rows without seq (**try-out**, **`publish-pack`**) are labeled; workflow deviations (release face **04** before pack on **05**, release face **05** after issue before claim/publish) match the log order and are explained in the chain doc — not hidden theater. There is **no** wf transcript at **`adba000e`**; MVP §4.3 full replay still depends on the report-branch chain, which this pass explicitly scopes as sufficient for framing **05.09**.

**Crit 7 — proven.** The three greps find **pre-existing lab records** plus pass evidence, not the check command strings. `PAGES.csv` line names **0498** as “MVP walkthrough”; `labs/mvp-plan/README.md` states the same in the goal paragraph; the framing-09 file documents the run id. All four pack checks exit **0** at **`adba000e`**; **`wf check`** agrees (seq **184**).

## Problems (severity)

| Sev | Finding |
| --- | --- |
| **low** | `wf pin used: unknown` on sealed pack. |
| **low** | Crit **3** chain evidence lives on report branch, not sealed on pass (Prima design). |
| **info** | Third named record is pass-local; greps for `CURSOR-S1-FRAMING-09` only hit `MVP-EVIDENCE-05.09.md`. |
| **info** | Sub-lead REPORT noted pre-add check **4** failure on untracked file — step **5** clean before return; not re-audited line-by-line here. |

## Ready for Prime signoff

**Yes** — independent **`wf check` pass**; crit **3** and **7** judged **proven (scoped)** / **proven** for this framing pass; crit **6** remains **partial** (book board). Prime **signoff** and **close** still required; checker does not close.

Model: Cursor (checker)