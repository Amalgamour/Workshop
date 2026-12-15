# CURSOR-CHECK-S1-FRAMING-03 — CHECK

**Run:** CURSOR-CHECK-S1-FRAMING-03  
**Checker:** Cursor (checker), independent (axiom 9)  
**Pass:** `90.50.10.0498` **05.03** @ `911eba82553a2083f1df0f5349ca53975d7944ca`  
**Return tree:** `docs/plan/s1-framing-03/` on `pass/90.50.10.0498.05.03`  
**wf pin:** `workflow` @ `f8ae3863` (`f8ae386366dd5f06c3e5e0380594bd5c77d6dccb`)  
**Packs head (builder return):** `1ef39b7c` — checker log appended after this check  
**Report:** PR #17 (`cursor/s1-framing-03-report-a48d`)  
**Ended (CST):** 2026-12-09 11:27:28 CST  

## For Matthew

| Line | Judgment |
| --- | --- |
| **Pass 05.03** | Light-tier **wf check pass** on return `911eba82`; MVP §4 rows 1–8 judged below (9–11 out of scope; no Director go recorded). |
| **Crit 1** | **Proven** — Log **66** `pack`, **67** `issue` before **70** `claim`; packs publish `a701fff6` / `44790445`; live `seqaddr validate` output matches saved artifact. |
| **Crit 2** | **Proven** — Log **71** `return-refused` from `wf` names missing `design review:`; bad commit `3b36774` omits that line; **72** `return` succeeds after fix. |
| **Crit 3** | **Partial** — Board snapshot `next:` at claim matches re-read book/page board; transcript is narrative, not a full wf stdout trace (lockout vs `try-out` wording). |
| **Crit 4** | **Partial** — Pack/issue/claim/return/refuse entries real; `wf verify` ok; builder **never** `release`d face **05** after return (lock until person override). |
| **Crit 5** | **Proven** — **05.01** / **05.02** closed (**36**, **57**); **05.03** adds pass **3** without rewriting closes; refusal story is on **05.03** itself. |
| **Crit 6** | **Partial** — Page board shows holder, step, `next`; saved snapshot matches `wf board` at claim; book board row is thin until **0424** (acknowledged). |
| **Crit 7** | **Partial** — `pass/90.50.10.0498.05.03` and packs commits pushed; `git-grep-hits.txt` is a **21-line** sample (live `git grep` ~59 hits on return tip). |
| **Crit 8** | **Partial** — Cold-session answer is on-record and cites log **62** / **66** and `RETURN-TEMPLATE.md:14`; one cite path is wrong (`Workshop-packs`); framing-02 vacuous-check cite is real on remote `cursor/check-s1-framing-02-2026-12-09`. |

## Commands (exit codes and tests)

| Step | Command | Exit | Notes |
| --- | --- | ---: | --- |
| wf build | `CARGO_TARGET_DIR=target-check cargo build --release` @ `f8ae3863` | 0 | Checker binary `target-check/release/wf` |
| seqaddr build | `CARGO_TARGET_DIR=/tmp/seqaddr-target cargo build --release` from `prima/build` `crates/seqaddr-core` | 0 | |
| seqaddr validate | `/tmp/seqaddr-target/release/seqaddr validate 90.50.10.0498` | 0 | JSON matches `artifacts/seqaddr-validate-0498.txt` |
| wf verify | `GIT_CONFIG_*=/dev/null wf verify 90.50.10.0498` (kits + packs log @ `1ef39b7c`) | 0 | 72 entries; 05.01–05.03 views hold |
| wf board | `wf board 90.50.10.0498` and `wf board \| grep 0498` | 0 | Post-return: waiting check; refused returns **1** |
| pack checks | `wf check 90.50.10.0498 3 --as Cursor-Checker-1 --dry-run` | 0 | **5/5** shell checks ok on `911eba82` |
| wf check | `wf check 90.50.10.0498 3 --as Cursor-Checker-1 --note "…"` | 0 | Verdict **pass**; log seq **75** |
| git grep | `git grep -n '90.50.10.0498\|s1-framing-03'` on return tip | 0 | **59** lines (artifact lists **21**) |
| ancestry | `git merge-base --is-ancestor f8ae3863 911eba82` | 0 | Pack `start` on return |
| refused commit | `git show 3b36774:…05.03.md` | 0 | No `design review:` line (intentional) |

**Checker unblock (not part of pass return):** `wf release 90.50.10.0498 --override --reason "…" --as mat` (seq **73**) — builder lock **69** blocked `wf check` until person override. Prima override refused (missing book Prime).

## Template checklists (0201 / 0202)

**PACK card (`90.50.00.0201/02.md`):** `templates: 5`; issue **67** before claim **70**; light tier docs-only; non-vacuous **five-command** `checks` (not `checks: true`); `done-when` matches pack field; pack hash matches log **66** and return. **Gaps:** `wf pin used: unknown`; `builder` not set at issue (filled at claim).  

**RETURN card (`90.50.00.0202/02.md`):** Packed jobs have why/status/did/issues; `design review` present on good return; `pack review` before `proof`; return hash matches log **72**. **Gap:** v5 job line **w01** on template still single-line in pack copy (return uses expanded block — acceptable on return file).

## Problems (severity)

| Sev | Finding |
| --- | --- |
| **med** | Builder left face **05** locked after **72** `return` (no `release` until person override). Real LOTO leak; blocked independent check without `mat` override. |
| **low** | `run-transcript-next-lines.md` paraphrases wf `Next:` (not byte-for-byte command log). |
| **low** | `git-grep-hits.txt` is curated, not the full search transcript. |
| **low** | `cold-session-0498.md` cites a non-repo path for log location. |
| **info** | Book-board full holder grid still depends on **0424** (expected in REPORT). |

## Criteria vs evidence (1–8)

1. **Real pack + validate before claim** — **proven** (log order, publishes, timestamp on seqaddr artifact before claim time, live re-run).
2. **Refusal + fixed retry** — **proven** (wf refusal text, commits, log order).
3. **Worker follows `Next:`** — **partial** (snapshot aligns for return step; full run not captured as wf transcripts).
4. **Handoffs recorded** — **partial** (roles in log through return; missing builder release; check/signoff intentionally absent at return).
5. **Work-order history** — **proven** (three counters, prior closes intact).
6. **Board holder/step/next** — **partial** (page board yes; book board per-page line yes; G5 full book grid pending).
7. **Saved and searchable** — **partial** (pushes real; grep sample incomplete).
8. **Cold session** — **partial** (sound answer; file:line mostly valid).

**Director go (crit 11):** not recorded (correct for framing pass).

## Ready for Prime signoff

**Yes, with reservations** — Pass **05.03** is **substantively real** framing evidence (not hardening theater): intentional wf refusal, non-vacuous checks, and artifacts match recomputed commands. Prime should note the **builder lockout leak** and **partial** rows 3, 4, 7, 8 before closing; checker does **not** sign off or close.

Model: Cursor (checker)