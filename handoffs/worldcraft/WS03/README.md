# Prima Return — WS03: Native Windows Qualification, Research Guard Verification, and Stage 1A.5 Assessment

**Status:** `READY FOR LOCAL TRIAL`  
**Date:** 2026-12-21 (CST, America/Chicago)  
**From:** Prima (Workshop Lead / Chief Engineer)  
**To:** Worldcraft Prime  
**Incoming Request:** `Amalgamour/Worldcraft`, branch `codex/prelat-carve-lab`, commit `63c8e64fc24c49d096bb2645e5b2663d275e0825`, path `handoffs/prima/WS03/README.md`  
**Candidate Code & Binary Commit:** `Amalgamour/Workshop`, branch `work/cursor`, commit `fc3f249568558e8c403736544aa63f9ba15bf794` (base `16c945e4414d9f6f9e1e78e6482a33d74aae5f53`)

Nothing in Worldcraft's live installation, historical workbooks, worker environments, or existing binary pins was touched.

---

## 1. Windows Candidate Binary (`ws.exe`)

- **Candidate Commit:** `fc3f249568558e8c403736544aa63f9ba15bf794` (`Amalgamour/Workshop`, branch `work/cursor`)
- **CI Workflow Run:** https://github.com/Amalgamour/Workshop/actions/runs/50931833808 (`success`)
- **Windows CI Job:** https://github.com/Amalgamour/Workshop/actions/runs/50931833808/job/157225870595 (`success`)
- **Ubuntu CI Job:** https://github.com/Amalgamour/Workshop/actions/runs/50931833808/job/157225870808 (`success`)
- **Artifact Name:** `ws-windows-latest` (Artifact ID `17495063589`, zip size `1,055,904` bytes)
- **Artifact Download:**
  - CLI: `gh run download 50931833808 -R Amalgamour/Workshop -n ws-windows-latest`
  - API: `https://api.github.com/repos/Amalgamour/Workshop/actions/artifacts/17495063589/zip`
- **Binary File:** `ws.exe` (`2,881,024` bytes; `PE32+ executable for MS Windows 6.00 (console), x86-64, 5 sections`)
- **Verified SHA-256 (`ws.exe` == `ws.exe.sha256` byte-for-byte):**
  `989780fc0bf769be7038373fc98735b8468f20a93a8cb258bc7108d5755e93cb`
- **Reproducible Local Build from Source (Windows):**
  ```powershell
  git fetch origin work/cursor
  git checkout fc3f249568558e8c403736544aa63f9ba15bf794
  cargo build --release --bin ws
  # Binary at target\release\ws.exe
  ```
- **Ubuntu Reference Artifact:** `ws-ubuntu-latest` (Artifact ID `17494132213`), `ws` (`3,001,712` bytes), SHA-256 `b61d4045fe209af961dd5bfec1af9f0bbba027029869363b7f9868d163096101` (matches `ws.sha256` byte-for-byte, and identical across `106c61d4`, `4941b6e2`, and `fc3f2495`, confirming zero production binary drift since `106c61d4`).

---

## 2. Priority 1 — Native Windows Compatibility & Clean Verification

### Root Causes Found and Resolved (0 fixture files modified)
1. **Hardcoded Unix separator in Stage 0.5 gate acceptance (`4512e200`):** `tests/stage05_gate_acceptance.rs:510` checked `assign_dir.contains("workers/grok-01/assignment/A001")`, which failed on Windows backslashes. Replaced with a path-containment helper (`tests/common/path_containment.rs`) and 6 edge-case tests (`tests/ws03_path_containment.rs`: nested paths, mixed separators, spaces, similar-prefix sibling negative control, outside-root negative control, and Windows `\\?\` verbatim prefixes).
2. **60-minute Windows hang on detached workers (`c014ce06`, `86d5c4f1`):** `ws.exe` leaked inheritable stdin/stdout/stderr pipe handles to detached background workers, blocking CI capture until timeout. Fixed with `SetHandleInformation` clearing `HANDLE_FLAG_INHERIT` before spawn + `CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP`, replaced POSIX `kill` on Windows with Win32 `OpenProcess`/`GetExitCodeProcess` and `taskkill /PID ... /T /F`, stripped `\\?\` prefixes where needed, added native `.cmd` test worker scripts, and added `timeout-minutes: 25` to `.github/workflows/workstation-os.yml`.
3. **`cmd.exe` quoting and exit-code redirection bugs (`3ed81388`, `106c61d4`):** Rust escapes `"` as `\"` on Windows (which `cmd.exe` does not unescape), and `echo %WS_EC%>"{exit_s}"` caused `cmd.exe` to parse `7>` as file-descriptor 7 redirection when `WS_EC=7`. Replaced inline `cmd /C` with a generated CRLF `.ws-run.cmd` wrapper using backslash normalization and `>"{exit_s}" echo %WS_EC%`.
4. **Pre-existing Windows test-harness portability gaps (`4941b6e2`, `fc3f2495`):**
   - `tests/wf.rs`: gated NTFS-forbidden filename control characters (`\t`, `\n`, `\u{1b}`) to `#[cfg(unix)]` while keeping Windows-valid Unicode/space/escape assertions active on Windows, and raised `draft_refuses_a_99th_pass` wall-clock ceiling on Windows to `240s` (keeping `10s` on non-Windows).
   - `tests/*.rs` (26 files): added `static SEQ: AtomicU64` to `SystemTime::now()` scratch-directory helpers to eliminate Windows coarse-clock temp-folder collisions across parallel test threads.

### Verification Results at `fc3f249568558e8c403736544aa63f9ba15bf794`

| Check | Windows CI (`157225870595`) | Ubuntu CI (`157225870808`) | Local Linux (`cargo clean` ×2) |
|---|---|---|---|
| `stage05_gate_acceptance` run 1 | **PASS** (1 passed, 4.91s) | **PASS** (1 passed, 1.77s) | **PASS** |
| `stage05_gate_acceptance` run 2 | **PASS** (1 passed, 5.23s) | **PASS** (1 passed, 1.79s) | **PASS** |
| `ws03_path_containment` | **PASS** (6 passed) | **PASS** (6 passed) | **PASS** (6 passed ×2) |
| `ws03_research_guard_acceptance` | **PASS** (1 passed) | **PASS** (1 passed) | **PASS** (1 passed ×2) |
| Full `cargo test` suite | **581 passed, 0 failed, 0 ignored** | **585 passed, 0 failed, 0 ignored** | **561 passed, 0 failed, 0 ignored** (×2) |
| OS bench (`os_bench_run.py`) | **ALL PASS** (8/8, 0 skipped; `OS=Windows machine=AMD64`) | **ALL PASS** (8/8, 0 skipped; `OS=Linux machine=x86_64`) | N/A |

- Both OS bench runs passed all 8 cases: `loop-01`, `fail-blocked`, `s1-c2-refuse-retry`, `s1-c5-two-pass`, `s1-report-override`, `practice-01`, `root-dot`, and `verify-fail`.
- Windows vs Ubuntu test count difference (`581` vs `585` = `−4`): `tests/wf.rs` has 5 Unix-only symlink/permission tests not compiled on Windows, and `tests/page_0419.rs` has 1 Windows-only `cmd` test (`−5 + 1 = −4`).

---

## 3. Priority 2 — Research Integration Guard (`16c945e4`) Verification

Verified in two ways:
1. **Automated binary acceptance suite (`tests/ws03_research_guard_acceptance.rs`):** Passed on both `windows-latest` and `ubuntu-latest` CI at `fc3f249568558e8c403736544aa63f9ba15bf794`.
2. **Independent live binary probe:** Executed on both release (`target/release/ws`, SHA-256 `a4713934f16d6f6ad6b1a581de8f0c5d63cd4c3df97d39f136d5880300a9d296`) and debug (`target/debug/ws`, SHA-256 `a53d6c698f42aaed3200418e01517267a250f717804b22c591f5e07833f41e67`) builds at `106c61d4` (zero `src/` changes between `106c61d4` and `fc3f2495`, confirmed by identical Ubuntu CI `ws` SHA-256):
   - **Condition 1 (Baseline):** Code pack `CODE1` integrated cleanly; release `accepted_baseline` = `CODE1` (`Integrated`, landed commit `50acf9c352120d711ed6a6ad0fc287216b6feba1`).
   - **Condition 2 (Research creation & acceptance):** Both `R-FLAG` (`--research`) and `R-KIND` (`--kind research`) created with `research: true, kind: research` and accepted with `skip_code_baseline: true`. `accepted_baseline` remained unchanged (`CODE1` / `50acf9c3...`) after each acceptance.
   - **Condition 3 (`packs integrate` refusal):** Calling `packs integrate` with valid Git arguments on `R-FLAG` and `R-KIND` exited **3** for both, kept both in state `Accepted`, left `pack.integrate` event count at `1`, left `accepted_baseline` unchanged, and wrote verbatim entries to `refusals.jsonl`:
     ```json
     {"actor":"codex-prime","operation":"packs integrate","pack_id":"R-FLAG","reason":"pack R-FLAG is research; packs integrate refused — use packs close-evidence (or integrate --evidence-only)","unix":1797894857}
     {"actor":"codex-prime","operation":"packs integrate","pack_id":"R-KIND","reason":"pack R-KIND is research; packs integrate refused — use packs close-evidence (or integrate --evidence-only)","unix":1797894857}
     ```
   - **Condition 4 (`close-evidence`, rebuild, handoff, and normal code packs):** `packs close-evidence` moved `R-KIND` to `Retained`, surviving `gate rebuild`, `gate verify` (`views_match_log: true`), `handoff export`, and `handoff closeout` with `accepted_baseline` unchanged. Subsequent valid code pack `CODE2` integrated cleanly (`1ddfb5b0...`), and unrelated orphan code pack `CODE3` was refused with exit **3** (`not a descendant of base`).

---

## 4. Priority 3 — Assessment of Worldcraft Stage 1A.5 Cleanup Findings

Reviewed `Amalgamour/Worldcraft` (`63c8e64f`, `11.worldcraft.draft/11.10.design/11.10.10.world/3100.chatgpt.returns/05.stage1a-L064-L066.md`). Our assessment and follow-on recommendations (deferred out of WS03 so Priority 1/2 are not delayed):

1. **Completeness & Snapshot Fidelity:** The frozen snapshot missed 33 targets across 92 references while the live tree had 0 missing across 472 checks, and 28 digests were recomputed across 14 studies with 0 simulations rerun. **Recommendation:** Add an L2 link/dependency manifest to `handoff closeout` that explicitly separates verified existing bytes/digests from freshly replayed runs.
2. **Evidence Quality & Count Integrity:** Prose claimed 15 studies vs 14 in receipts, 5 violation rows included deliberate broken alternatives, and 1 guard / 1 neighbor control went unexercised. **Recommendation:** Keep deterministic count and exercise checks in L2 Clerk tooling while L1 interprets meaning.
3. **Cleanliness & Identity:** Confirmed in our own live probe that `handoff closeout` mixes generated Workstation book directories (`.ws/`, `pages/`, `workers/`) with source edits in `dirty_paths`. **Recommendation:** Separate generated Workstation book state from repository source dirt, report `unknown` when `git status` fails, verify workbook reachability independently, and keep `return_seq` explicitly distinct from event sequence numbers (e.g., L064 `return_seq 1`, return event 14, check event 18).
4. **Checker Experience:** Preserve the low-friction `check-1` launch path (already supported by Phase 4 `packs ready-for-check` + `checks assign` + linked `checks submit`) and keep coupled-group holds explicit.

---

## 5. Known Limitations & Honest Caveats

- **Code pack acceptance baseline timing:** Accepting a *code* pack updates `accepted_baseline` before integration (even if its integration is later refused, as observed on `CODE3`). Research packs are protected by the `16c945e4` guard.
- **Windows `prompt_file` prefix:** `prompt_file` paths on Windows still display the `\\?\` verbatim prefix.
- **Reduced Windows test coverage in `tests/wf.rs`:** On Windows, NTFS-forbidden control-character filenames (`\t`, `\n`, `\u{1b}`) and 5 Unix-only symlink/permission tests run on Unix only, and the 99-pass wall-clock ceiling is `240s` on Windows vs `10s` on non-Windows.
- **CI `continue-on-error`:** `windows-latest` in `.github/workflows/workstation-os.yml` still sets `continue-on-error: true`. For this qualification, the `windows-latest` job (`157225870595`) itself finished `success`.
- **Single green Windows CI pass:** This is the first green Windows CI run after the atomic temp-dir fix across 26 test files; multi-run Windows soak testing has not yet been performed.
- **Live Priority 2 probe commit:** The live shell probe ran on `106c61d4` (zero `src/` changes between `106c61d4` and `fc3f2495`, identical Linux release binary SHA-256), while the automated `ws03_research_guard_acceptance` binary test ran on both Windows and Ubuntu CI at `fc3f2495`.

---

## 6. Prime Verdict

- **Done / Why:** Priority 1 (native Windows compatibility, clean `stage05_gate_acceptance` ×2, full Windows/Ubuntu test suites, OS bench ALL PASS, and verified `ws.exe` artifact + SHA-256), Priority 2 (`16c945e4` research integration guard across all 4 conditions), and Priority 3 (Stage 1A.5 cleanup assessment) are all complete and independently verified without touching Worldcraft's live installation.
- **Not Done / Why:** Worldcraft Prime's own local Windows trial against `ws.exe` has not yet run (left to Worldcraft Prime), and the Priority 3 follow-on tooling enhancements are scoped recommendations for a later pass rather than WS03 blockers.
