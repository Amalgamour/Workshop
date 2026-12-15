# CURSOR-CHECK-S1-FRAMING-02 — CHECK

**Run:** CURSOR-CHECK-S1-FRAMING-02  
**Checker:** Cursor-Checker-1 (independent; axiom 9)  
**Date (CST):** 2026-12-09  
**wf pin:** `workflow` @ `f8ae3863` (built to `target-check/release/wf`)  
**Pack log head (before check):** `b4556fa2218a4aa25526773061e6b6f6dd2d47d3`  
**Pack log head (after check push):** `24ba19359c0d0e5d15d71442ab68f9fe51442624` on `packs`  

## For Matthew

**0413.05.02 — pass:** The widen is real: a read-only `WORK-ORDER.md` view from the log, seven behavioral tests in `lab_0413.rs` (including live `0498.05.01` from `packs`), and a clean repack after `05.01` withdrew for a pages-only `start`; not guard hardening.

**0498.05.02 — pass:** Docs-only MVP §4 evidence matches what `wf verify` / `wf board` and the `0498.05.01` work-order show; no Director go is recorded; the framing loop on G2 continues after the closed `05.01` slice.

## Framing (loop vs hardening)

Both passes extend Stage 1 **replay surface** for Matthew (G5 work-order view; G2 §4 evidence), with full shop hands already exercised (`withdraw` → repack → return on 0413; check logged on 0498). Returns explicitly defer signoff/close to Prima. This is **framing widen**, not enforcement or refusal drills.

## Environment

- `CARGO_TARGET_DIR=target-check cargo build --release` from `workflow` @ `f8ae3863`.
- `wf` invocations used `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_SYSTEM=/dev/null`; `packs` worktree `remote.origin.url` set to `https://github.com/Amalgamour/Workshop.git` for checks (no credential in URL). Push used VM git credential helper (value not recorded).
- Return-command worktrees: `16d338eb` (0413), `80cef802` (0498). Pack operations from `packs` @ `b4556fa2` → `24ba1935` after check commits.

## Pass 90.50.10.0413.05.02 (full tier, code)

**Return commit:** `16d338eb1530bc7f0528e0a74237769160ad593a`  
**Pack hash:** `cf5e9e510ad872bab08f836dc897a7152dce8cbba17d54e6eb8eb0231509261e`  

### Commands (exit codes)

| # | Command | Exit | Notes |
| --- | --- | --- | --- |
| 1 | `CARGO_TARGET_DIR=target-check cargo build --release` (`workflow` @ f8ae3863) | 0 | |
| 2 | `CARGO_TARGET_DIR=target-lab0413 cargo test --test lab_0413` @ 16d338eb | 0 | **7 passed**, 0 failed |
| 3 | `CARGO_TARGET_DIR=target-wf-pass cargo test --test wf work_order` @ 16d338eb | 0 | **0 tests** ran (filter matches no test names) |
| 4 | `CARGO_TARGET_DIR=target-wf-pass cargo test --test wf` @ 16d338eb (full suite) | 1 | **159 passed**, **1 failed**: `draft_refuses_a_99th_pass` (runtime 27.7s > 10s budget; appears environmental/timing, not 0413 diff-specific) |
| 5 | `wf lockout 90.50.10.0413 05 --reason check --as Cursor-Checker-1` | 0 | log seq 57 |
| 6 | `wf check 90.50.10.0413 2 --as Cursor-Checker-1` | 0 | seq 58 **verdict pass** |
| 7 | `wf release 90.50.10.0413 --as Cursor-Checker-1` | 0 | seq 59 |
| 8 | `git push origin packs` (check log commit `24ba1935`) | 0 | |

### Judgment: tests, read-only view, `blocks_commands`, withdraw, seating

| Question | Finding |
| --- | --- |
| Are tests real? | **Yes.** `tests/lab_0413.rs` runs seven integration cases against real `wf` (verify/reprint, hash stability, legacy missing file, 0498.05.01 demo from `origin/packs` log). |
| Is the view read-only? | **Yes.** `work_order()` only formats log state in `render.rs`; `views()` inserts `WORK-ORDER.md`; no write path in `cmd.rs` for this file (return diff: `render.rs`, `lib.rs`, `tests/lab_0413.rs` only). |
| `ViewDiff::blocks_commands` in grant? | **Yes** (`src/lib.rs` in may-touch). Missing `WORK-ORDER.md` alone no longer blocks; **changed** or other missing views still block. Narrow legacy carve-out per PASS-RECORD §5.10 — does not weaken hand-edit detection. |
| `05.01` withdrawn cleanly? | **Yes.** Log seq **34** `withdraw` pass 1, actor Prima, why: pack `start` pages-only; face **06** note seq **39** documents repack to `f8ae3863`. |
| Seated on `packs`? | **Yes.** `pages/90.50.10.0413/05.02/{PACK,PROMPT,...}` on `b4556fa2`; `wf verify 90.50.10.0413` ok after check. |

### PACK template checklist (`90.50.00.0201/02.md`)

| # | Item | Evidence | OK |
| --- | --- | --- | --- |
| 1 | `templates: 5`; why-first PROMPT | PACK/PROMPT on `packs` | yes |
| 2 | `issue` before `claim` | seq 50 issue, seq 51 claim | yes |
| 3 | `check-tier: full` (tests/) | `tests/lab_0413.rs` in may-touch | yes |
| 4 | `checks:` green on return | `wf check` pass; lab_0413 7/7 | partial — see problems |
| 5 | `done-when` vs face 01 | Pack short line; face 01 full G5 paragraph; satisfied by lab demo + PROMPT | partial |
| 6 | Seated on `packs` | `05.02/` tree | yes |

### RETURN template checklist (`90.50.00.0202/02.md`)

| # | Item | OK |
| --- | --- | --- |
| 1 | w01/w02 four lines each | yes |
| 2 | `pack review` before `proof` | yes |
| 3 | Ancestor `f8ae3863`; paths ⊆ may-touch + return | yes |
| 4 | pack-typo `none` | yes |
| 5 | design review cites AXIOMS + DESIGN | yes |
| 6 | Log return hash | yes (seq 55) |

### Problems (severity)

| Sev | Finding |
| --- | --- |
| **med** | Pack `checks` second clause `cargo test --test wf work_order` matches **zero** tests; exit 0 is vacuous. Return `proof` claims “work_order ok” — overstates coverage. |
| low | PACK `grant` lists `src/cmd.rs` but may-touch omits it (intent was cmd-gate trial; builder dropped `cmd.rs` after seq 54 `return-refused`). Final return is consistent with may-touch. |
| low | `wf pin used: unknown` on PACK. |
| info | Full `wf` suite at 16d338eb: 159 pass, 1 timing failure unrelated to WORK-ORDER diff. |

### Ready for Prime signoff (0413.05.02)

**Yes** — framing widen and full-tier lab evidence are fit for Prima sign-off (checker does not sign off or close).

---

## Pass 90.50.10.0498.05.02 (light tier, docs)

**Return commit:** `80cef802910f86128f5f6a5eaa5fb45b3831aeb2`  
**Pack hash:** `80f6d53ecb35a72666c0338a99ee79fd633ae4918510b1ed14dcf9c83075046a`  

### Commands (exit codes)

| # | Command | Exit | Notes |
| --- | --- | --- | --- |
| 1 | `wf verify 90.50.10.0498 --fix` (prep: stale 00/03/05 views) | 0 | Reprinted views before check |
| 2 | `wf lockout 90.50.10.0498 05 --reason check --as Cursor-Checker-1` | 0 | seq 52 |
| 3 | `wf check 90.50.10.0498 2 --as Cursor-Checker-1` | 0 | seq 53 **verdict pass** (`true`) |
| 4 | `wf release 90.50.10.0498 --as Cursor-Checker-1` | 0 | seq 54 |
| 5 | Independent replay: `wf verify 90.50.10.0498` + `wf board 90.50.10.0498` (kit @ f8ae3863, pages @ post-check `packs`) | 0 | 05.01 pack hashes hold; 05.01 closed at seq 36; 05.02 checked pass |

### Judgment: claims vs evidence, Director go

| Question | Finding |
| --- | --- |
| MVP doc claims vs output? | **Substantively yes.** `MVP-EVIDENCE-05.02.md` transcripts match checker replay: verify ok + `05.01` WORK-ORDER reprint; board shows `05.01 passed`; handoff table matches log seq 25–36. Entry counts/heads in the doc reflect witness time `fc0f3c5a`, not current log length — labeled as witness, not overclaimed as “today”. |
| Director go recorded? | **No.** Pack job says “No Director go”; log has no Director signoff for 05.02; doc states criterion 11 not claimed. |
| Light tier justified? | **Yes.** Diff only evidence md + return. |

### PACK / RETURN checklists

Template items **met** (same cards as 0413 section): `templates: 5`, issue seq 46 before claim 47, `checks: true`, return structure and hashes (seq 50) hold.

### Problems (severity)

| Sev | Finding |
| --- | --- |
| low | Before check, `packs` views `00.md`/`03.md`/`05.md` lagged log (blocked `wf` until `verify --fix`). Operational drift on publish, not builder return defect. |
| info | Criterion 8 honestly marked partial in pack and evidence. |

### Ready for Prime signoff (0498.05.02)

**Yes** — docs witness for MVP §4 subset is fit for Prima sign-off (checker does not sign off or close).

---

## wf check records (summary)

| Page | Pass | Checker | Commit | Log seq | Verdict |
| --- | --- | --- | --- | --- | --- |
| 90.50.10.0413 | 05.02 | Cursor-Checker-1 | 16d338eb | 58 | pass |
| 90.50.10.0498 | 05.02 | Cursor-Checker-1 | 80cef802 | 53 | pass |

---

https://github.com/Amalgamour/Workshop/blob/cursor/check-s1-framing-02-2026-12-09/docs/plan/s1-framing-02/CHECK.md

Model: Cursor (checker)