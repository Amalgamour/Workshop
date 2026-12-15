# CURSOR-CHECK-S1-FRAMING-04 — CHECK

**Run:** CURSOR-CHECK-S1-FRAMING-04  
**Checker:** Cursor (checker), independent (axiom 9)  
**Pass:** `90.50.10.0498` **05.04** @ `0a914603734eafdb8b49e263e7d0334f9250199e` (transcript tip `0804ab0c222caacb3d9d930a75cda0270762c0fd`)  
**Report:** PR #20 (`cursor/s1-framing-04-report-a48d`)  
**wf pin:** `workflow` @ `f8ae3863` (`f8ae386366dd5f06c3e5e0380594bd5c77d6dccb`)  
**Packs head (after this check):** `7fbf0f37` (check log seq **93–95**)  
**Prior check:** `docs/plan/s1-framing-03/CHECK.md` / PR #18  
**Ended (CST):** 2026-12-09 11:34:33 CST  

## For Matthew

| Line | Judgment |
| --- | --- |
| **Pass 05.04** | Light-tier **wf check pass** on return `0a914603` (5/5 shell checks green at return commit). Framing evidence is **mostly real**; criteria **3** and **7** stay **partial** — not theater, but not fully proven as claimed. |
| **Crit 1** | **Proven** — Log **86** `pack`, **87** `issue` before **90** `claim`; `seqaddr validate` re-run matches transcript JSON; carries **05.03** spine. |
| **Crit 2** | **Proven** — Unchanged from **05.03** (refusal + retry on **05.03**; no new refusal required on **05.04**). |
| **Crit 3** | **Partial** — Audited `Next:` strings against `wf` @ `f8ae3863` (`draft`/`issue`/`lockout`/`return`/`release`/`claim`); they match. **16** `=== $ wf` blocks only on branch tip `0804ab0c`, not in return tree (**14** at `0a914603`). Transcript mixes non-`wf` `seqaddr` blocks; `publish-pack` shows exit **1** while packs still has publish `f0bc68bc`. |
| **Crit 4** | **Proven** — `packs` log **91** `return` and **92** `release`, both `Cursor-Builder-1`; no `mat`/`matthew` actors in **05.04** seq **81–92**; `wf verify` ok (**95** entries after check). |
| **Crit 5** | **Proven** — Four **05.NN** passes; **05.01–05.03** closes intact; **05.04** waiting check after builder release. |
| **Crit 6** | **Partial** — `wf board 90.50.10.0498` shows holder/step/next for **05.04** (waiting check); full book grid still blocked on **0424** / SET-03 (expected). |
| **Crit 7** | **Partial** — Pass + packs pushed. Saved `git-grep-full.txt` claims **41** body lines; live `git grep -nE '90.50.10.0498|stage1-framing|s1-framing-0' docs/plan/s1-framing-04/` on `0a914603` yields **88** hits. Artifact is a snapshot, not a byte-for-byte re-run match. |
| **Crit 8** | **Proven** — `cold-session-0498.md` cites resolve: `log.jsonl` @ `1a6d4cb2` lines **69–73**, CHECK **#18** lines **53–54**, PACK @ `f0bc68bc` job **w01** (`wf release` after return). |

## Commands (exit codes and tests)

| Step | Command | Exit | Notes |
| --- | --- | ---: | --- |
| wf build | `CARGO_TARGET_DIR=target-check cargo build --release` @ `f8ae3863` | 0 | `target-check/release/wf` |
| seqaddr build | `CARGO_TARGET_DIR=/tmp/seqaddr-target cargo build --release -p seqaddr-core` @ `origin/prima/build` | 0 | |
| seqaddr validate | `/tmp/seqaddr-target/release/seqaddr validate 90.50.10.0498` | 0 | Matches transcript JSON block |
| wf verify | `wf verify 90.50.10.0498` from `packs` @ `7fbf0f37` | 0 | **95** entries; views ok |
| wf board | `wf board 90.50.10.0498` | 0 | **05.04** waiting check; three closed passes |
| ancestry | `git merge-base --is-ancestor f8ae3863 0a914603` | 0 | Pack `start` on return |
| pack checks | `wf check 90.50.10.0498 4 --as Cursor-Checker-1 --dry-run` @ `0a914603` | 0 | **5/5** shell checks; **14** wf blocks in transcript at return |
| wf lockout | `wf lockout 90.50.10.0498 05 --reason "…" --as Cursor-Checker-1` | 0 | Seq **93** |
| wf check | `wf check 90.50.10.0498 4 --as Cursor-Checker-1 --note "…"` | 0 | Verdict **pass**; seq **94** |
| wf release | `wf release 90.50.10.0498 --as Cursor-Checker-1` | 0 | Seq **95** |
| git grep (audit) | `git grep -nE '…' docs/plan/s1-framing-04/` @ `0a914603` | 0 | **88** lines vs artifact **41** |
| wf block count | `grep -c '^=== \$ wf ' wf-session-transcript.txt` @ `0a914603` / `0804ab0c` | 0 | **14** / **16** |

All `wf` invocations for the check used `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_SYSTEM=/dev/null` from the `packs` worktree; git push used normal credentials.

## Template checklists (0201 / 0202)

**PACK card (`90.50.00.0201/02.md`):** `templates: 5`; **87** before **90**; light tier docs-only; five non-vacuous `checks` (semicolon-separated shell); `done-when` matches return; hash matches log **86**. **Gaps:** `wf pin used: unknown`; `builder` unset at pack (filled at claim).  

**RETURN card (`90.50.00.0202/02.md`):** Job **w01** has why/status/did/issues; `pack review` before `proof`; `design review` names kit docs; return hash matches log **91**. **Gap:** `handoff-log-excerpt.txt` on return commit ended at **claim** (**90**); return/release JSONL appended only on transcript tip `0804ab0c` (log **91–92** on `packs` is authoritative).

## Problems (severity)

| Sev | Finding |
| --- | --- |
| **med** | **`git-grep-full.txt` is not a full re-run** — live grep **88** hits vs saved **41**; pack `done-when` claims completeness. |
| **med** | **Transcript vs return SHA** — return/release `wf` stdout lives on `0804ab0c`, outside return commit `0a914603` tree (report acknowledges). |
| **low** | **`publish-pack` failure** in transcript (no credentials under `GIT_CONFIG_*=/dev/null`) while `f0bc68bc` publish exists — confusing witness, not a false log. |
| **low** | **Transcript includes manual `seqaddr` blocks** — not `wf` stdout; weakens criterion 3 strict reading. |
| **info** | Book-board full holder grid still depends on **0424** (expected). |

## Criteria vs evidence (1–8)

1. **Real pack + validate before claim** — **proven** (log order **86→87→90**; seqaddr re-run).
2. **Refusal + fixed retry** — **proven** (from **05.03**; unchanged).
3. **Worker follows `Next:`** — **partial** (strings match `wf` source; transcript incomplete at return SHA; mixed non-`wf` lines).
4. **Handoff recorded** — **proven** (builder **return** + **release**; verify ok; no person override on this pass).
5. **Work-order history** — **proven**.
6. **Board holder/step/next** — **partial** (page yes; book grid pending).
7. **Saved and searchable** — **partial** (pushes real; saved grep ≠ live count).
8. **Cold session** — **proven** (cites open correctly at pinned commits).

**Director go (crit 11):** not recorded (correct for framing pass).

## Ready for Prime signoff

**Yes, with reservations** — Pass **05.04** is **substantive** framing progress (builder **release** fixes **05.03** LOTO leak; no `mat` in this pass). Prime should **not** mark MVP §4 criteria **3** or **7** **proven** until transcript-at-return and full grep are fixed or explicitly accepted. Checker does **not** sign off or close.

Model: Cursor (checker)