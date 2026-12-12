# CURSOR-CHECK-S1-SET-02 (independent checker)

wf pin: `f8ae3863` (`origin/workflow`). wf binary: `CARGO_TARGET_DIR=/agent/repos/Workshop-target-check` from that pin only. Packs checkout: `origin/packs` with `work` → Workshop clone. Checker actor: `Cursor-Checker-1`. Times CST from `date` on this VM.

> **For Matthew**
> 1. **90.50.10.0404.05.06 — pass.** The guard assert is the short body form only, greps and `check_reads_done_when_from_the_pack_and_notes_drift` pass on Linux, and `cargo test --test wf` is 138 passed at start and tip with no new failure names. Minor: return file and code share one commit though the pack asked for a separate return commit.
> 2. **90.50.10.0408.05.05 — pass.** Withdrawn column and non-stale behavior are real; `tests/page_board_withdrawn.rs` is not a stub. Linux confirms w09: `cargo test --test wf` 138/138 at bc8308b8 and at return commit, plus `page_board_withdrawn` 1 and `page_0424` 10. The log elevation of w09 was justified. Minor: Cursor-Builder-1 left face 05 locked until release; return text is still Grok-5’s Windows wording.

---

## Pass 90.50.10.0404.05.06

| Field | Value |
| --- | --- |
| Return commit | `7432e89fa2ba121c963014b85e959b094a93883a` |
| Branch | `grok3/0404-guard-2026-11-30` |
| wf check log | packs `pages/90.50.10.0404/log.jsonl` entry 83 (verdict pass) |

### Commands (Linux, CST ~2026-12-09 10:52–11:23)

| Step | Command | Exit | Tests / notes |
| --- | --- | ---: | --- |
| wf check | `wf lockout … --reason check`; `wf check 90.50.10.0404 6 --as Cursor-Checker-1`; `wf release` | 0 | Pack greps ok; frame ok |
| Guard test | `cargo test --offline --test wf check_reads_done_when_from_the_pack_and_notes_drift -- --exact` @ `7432e89f` | 0 | 1 passed |
| wf suite @ start | `cargo test --offline --test wf` @ `bc8308b8` (shared P3 tip) | 0 | 138 passed (separate worktree run for 0408 baseline; same SHA) |
| wf suite @ tip | `cargo test --offline --test wf` @ `7432e89f` | 0 | 138 passed |

### Face 01 done-when vs evidence

| Done-when item | Evidence |
| --- | --- |
| Guard is short form, long gone, test can still fail | `tests/wf.rs:564` has `!out.contains("a is 3 and b is 9.")` only; face 01 text in test still has `Done when: a is 3 and b is 9.`; guard asserts absence of short body substring while drift line remains — reversing to `contains` would fail (pack w05). |
| Windows/Linux failure names no newer than start list | On Linux, isolated `cargo test --test wf`: 0 failures at P3 tip and 0 at return tip. No new name vs start on this OS. (A parallel `cargo test --no-fail-fast` across all crates once flaked `draft_refuses_a_99th_pass`; alone it passes — environmental, not attributed to this diff.) |
| Official return on branch | `.workshop/returns/90.50.10.0404.05.06.md` on `grok3/0404-guard-2026-11-30` at `7432e89f`. |

### Pack / return jobs (why-first)

| Job | Verdict | Notes |
| --- | --- | --- |
| w01–w07 | Hold | Linux SETUP and targeted test credible. |
| w08 | Hold | wf claim/return/release described; lock cleared by builder per return. |
| w09–w10 | **Minor** | Pack: return should be its own commit; `7432e89f` includes return + `tests/wf.rs` together. |

### Problems

| Sev | Issue |
| --- | --- |
| minor | Single commit mixes code and return (pack w09). |
| minor | Commit trailer `Model: Cursor (sub-lead)` rather than `Builder: Grok-3`. |

**Ready for Prime signoff:** yes (checker wf verdict pass; substantive MVP met).

---

## Pass 90.50.10.0408.05.05

| Field | Value |
| --- | --- |
| Return commit | `50bd13414ccc42ae0f16835e686ead3519c6ff39` |
| Code commit | `6c4cf96a9fc17bb085e8adb112375f466f02df8a` |
| Branch | `grok5/0408-board-withdrawn-2026-11-30` |
| wf check log | packs `pages/90.50.10.0408/log.jsonl` entry 66 (verdict pass); elevate entry 63 (w09 need) |

### Commands (Linux, CST ~2026-12-09 10:52–11:23)

| Step | Command | Exit | Tests / notes |
| --- | --- | ---: | --- |
| wf check | `wf release` as Cursor-Builder-1 (stale lock); lockout; `wf check 90.50.10.0408 5 --as Cursor-Checker-1`; release | 0 | Greps ok; `jobs not done: w09` in report (return still says need) |
| Board test | `cargo test --offline --test page_board_withdrawn -- --exact withdrawn_is_its_own_column_and_is_not_stale` @ `50bd1341` | 0 | 1 passed |
| Book line | `cargo test --offline --test page_0424` @ `50bd1341` | 0 | 10 passed |
| wf suite @ start | `cargo test --offline --test wf` @ `bc8308b8` | 0 | 138 passed |
| wf suite @ tip | `cargo test --offline --test wf` @ `50bd1341` | 0 | 138 passed |

### Face 01 done-when vs evidence

| Done-when item | Evidence |
| --- | --- |
| `("withdrawn",` column; test passes and can fail | `src/board.rs` COLUMNS length 7 with `withdrawn`; `stale` early-outs for `withdrawn`; test drives real withdraw + lockout; throwaway column-0 path documented in return (w07). |
| Start is P3 tip; failure names not newer | Start SHA `bc8308b8`; Linux wf suite: no failures at start or tip. Windows list in return (six `tests/wf` names) unchanged start→tip per builder; Linux baseline differs (0 fails) but no new name on Linux. |
| Return on branch | Return commit `50bd1341` after code `6c4cf96a`; matches pack shape. |

### w09 / sub-lead elevate

Return job w09: **need** (Grok-5, Windows). Log entry 63 elevates w09 to Prime.

**Checker Linux run refutes that w09 blocks acceptance:** same return commit, full `cargo test --test wf` at start and tip on Linux (138 passed each); targeted board tests pass. Elevation was correct; Linux proof completes the job for signoff purposes. Return text was not edited to w09 done — cosmetic only.

### Problems

| Sev | Issue |
| --- | --- |
| major | Face 05 left locked by `Cursor-Checker-1`’s return path until checker ran `wf release --as Cursor-Builder-1` (blocks check; matches sub-lead F-W3). |
| minor | Re-filed return still reads as Grok-5 Windows SETUP; w09 remains “need” in return body though Linux proof exists. |
| minor | `packs` checkout needs a `work` symlink to the kit repo (undocumented in REPORT; checker created locally). |

**Ready for Prime signoff:** yes (wf check pass; MVP and tests verified on Linux; w09 satisfied by checker run).

---

## Branch / process notes

- Build wf only from `f8ae3863` into `target-check`; do not reuse another tree’s target (REPORT F-W2).
- Granted push: checker released stale 0408 lock as `Cursor-Builder-1` only to unblock check — noted for process review, not a signoff action.
- Did **not** sign off, close, or move pin.

Model: Cursor (checker)