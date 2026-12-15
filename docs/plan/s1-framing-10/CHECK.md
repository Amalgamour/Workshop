# CURSOR-CHECK-S1-FRAMING-10 — CHECK

**Run:** CURSOR-CHECK-S1-FRAMING-10  
**Checker:** Cursor (checker), independent (axiom 9)  
**Pass:** `90.50.10.0498` **05.10** @ `8cf3f6f7ef3f10a8d6dc57cbc059815802279385` (`pass/90.50.10.0498.05.10`)  
**Report:** PR #30 (`cursor/s1-framing-10-report-a48d`, `docs/plan/s1-framing-10/REPORT.md`, `WF-CHAIN.md`)  
**Prior check:** `docs/plan/s1-framing-09/CHECK.md` / PR #29  
**wf pin:** `workflow` @ `f8ae3863` (`f8ae386366dd5f06c3e5e0380594bd5c77d6dccb`)  
**Packs head (after check push):** `1a1e1945` (log seq **228–230** checker lockout / **check fail** / release)  
**Ended (CST):** 2026-12-09 12:22:33 CST  

## For Matthew

| Line | Judgment |
| --- | --- |
| **Pass 05.10** | Return @ **`8cf3f6f7`** on `origin`; log seq **226** binds the same SHA; all eight pack `checks:` exit **0** at return, but **`wf check` verdict fail** (seq **229**). |
| **Crit 9** | **Partial** — **0413** really advanced in the authoritative **`pages/90.50.10.0413/log.jsonl`** (`seq` **65**) while **0498** pass **05.10** claim **`seq` 207** was open; the second-worker **refusal is not in the 0498 log** (only Parallel-1 lockout/release) and pack checks prove **saved artifacts**, not live refusal lines in `log.jsonl`. |

**Director go (crit 11):** not recorded (correct).

## Commands (exit codes and tests)

| Step | Command | Exit | Notes |
| --- | --- | ---: | --- |
| wf build | `CARGO_TARGET_DIR=target-check cargo build --release` @ `f8ae3863` | 0 | `target-check/release/wf` |
| ancestry | `git merge-base --is-ancestor f8ae3863 8cf3f6f7` | 0 | Pack `start` on return bundle |
| origin tip | `git ls-remote origin refs/heads/pass/90.50.10.0498.05.10` | 0 | **`8cf3f6f7…`** |
| pack check 1–8 | sealed `checks:` @ detached `pass/90.50.10.0498.05.10` HEAD | 0 | `c1`–`c8` all **0** (see pack row in log seq **229**) |
| wf verify | `wf verify 90.50.10.0498` from `packs` @ `983afde5` (pre-check) | 0 | **227** entries; **230** after checker push |
| wf lockout | `wf lockout 90.50.10.0498 05 --reason … --as Cursor-Checker-1` | 0 | seq **228** |
| wf try-out | `wf try-out 90.50.10.0498 --as Cursor-Checker-1` | 0 | lock held |
| wf check | `wf check 90.50.10.0498 10 --as Cursor-Checker-1 --fail "…"` | 0 | verdict **`fail`**; commit **`8cf3f6f7`** |
| wf release | `wf release 90.50.10.0498 --as Cursor-Checker-1` | 0 | seq **230** |
| packs push | `git push origin HEAD:refs/heads/packs` | 0 | **`1a1e1945`** |

All `wf` invocations used `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_SYSTEM=/dev/null`. Remote = `https://github.com/Amalgamour/Workshop.git`.

## Observations (Prima a–f)

| Id | Finding |
| --- | --- |
| **a** | **Snapshots, not live log checks.** Pack `checks:` and **w01** target `docs/plan/s1-framing-10/artifacts/*.txt` on the pass branch. **c4–c6** grep those files only; **none** search `pages/90.50.10.0498/log.jsonl` or `pages/90.50.10.0413/log.jsonl`. That contradicts NEXT.md / **05.09** design (live named records in real logs). |
| **b** | **Named-record vs live refusal.** `refusal-excerpt.txt` mixes a **human “Named record”** line (`…not returned; a second claim is refused`) — wording from `page.rs` / design, not logged on this run — with a separate **“Live capture”** line (`already claimed … (first claim wins)`). **c4** greps **`second claim is refused`**, which hits the template line only; it does **not** require the live `first claim wins` stdout. |
| **c** | **c7 pathspec:** sealed pack uses `':!docs/plan/s1-framing-*'` on the `labs/stage1-route/` grep (same intent as `(exclude,glob)`). |
| **d** | **0498 log:** for **05.10** there is **no** `claim-refused` / wf tool refusal for Parallel-1; **seq 209–210** and **217–218** are lockout/release only. **Seq 222/225** are **return-refused**, unrelated to crit 9. **Logs alone do not show the duplicate claim was refused.** |
| **e** | **Sub-lead as Prima:** **seq 190–205** (face **06**, draft, pack, issue), **unclaim** **211–213**, duplicate **0413** face notes **65** and **68**. D156 covers draft/pack/issue; orchestration under actor **Prima** and **unclaim** to redo the scenario add process noise and break the clean “hold claim → refuse second worker” story for framing, though they do not by themselves disprove a refusal if it were logged. |
| **f** | **Timing:** **0413** `seq` **65** timestamp **`2026-12-09T18:18:19Z`** matches **0498** claim **`seq` 207** (same second). **Seq 68** repeats the note at **18:18:25Z** while claim **207** was still open (before **unclaim** **212**). Parallel advance **is** inside the claimed window. |

## Criterion 9 — judgment

**Partial.** Real evidence: open claim on **0498** pass **10**; **0413** log advanced at **`seq` 65** in the same window (authoritative `packs` log). Missing for **proven**: refusal text in the **0498** `log.jsonl` (wf did not record the Parallel-1 claim attempt as a refusal entry); pack checks do not read live logs; **c4** validates a paraphrase string, not the captured `first claim wins` line. REPORT/WF-CHAIN narrative is plausible but is not substitute evidence under the **05.09** live-check design.

**Do pack `checks:` passing ⇒ crit 9 proven?** **No.** They only show artifact files exist and contain chosen substrings; they do not demonstrate wf refused a second worker in the durable page record.

## Problems (severity)

| Sev | Finding |
| --- | --- |
| **high** | Crit **9** refusal not anchored in **0498** `log.jsonl`; evidence is pass-branch artifacts only. |
| **high** | Pack `checks:` are snapshot greps over `artifacts/`, not live `log.jsonl` lines (regression vs **05.09** / NEXT.md). |
| **med** | **c4** string (`second claim is refused`) ≠ live wf text (`first claim wins`). |
| **med** | **Unclaim** **212** and duplicate **0413** notes (**65**, **68**) complicate the walkthrough story. |
| **low** | Return claims “live grep evidence only (no snapshot)”; pack text contradicts. |
| **low** | `wf pin used: unknown` on sealed pack. |
| **info** | REPORT “Crit 9 proven” overstates; checker disagrees. |

## Recommendation

**Fail** the check record (logged: **`wf check` fail**, seq **229**). **Repack** should: (1) replace **c4–c6** with live greps on `pages/90.50.10.0498/log.jsonl` and `pages/90.50.10.0413/log.jsonl` (or wf log API) for refusal stdout and **0413** `seq` **65**, with pathspec excluding `docs/plan/s1-framing-*`; (2) ensure wf logs duplicate-claim refusal (tool entry or typed refusal in log) before return; (3) avoid **unclaim** mid-demo unless the chain doc treats it as out-of-scope; (4) align **c4** with the actual refusal string (`first claim wins` or logged kind). Optional: cite **0423** suite only if this pass is meant to rely on lab tests per MVP §4.9.

## Ready for Prime signoff

**No** — independent **`wf check` fail** on criterion **9** evidence shape; Prime may still sign off with override policy, but checker does not recommend pass. Checker does not sign off, close, or move the pin.

Model: Cursor (checker)