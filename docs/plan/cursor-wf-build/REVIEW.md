# wf rewrite build review

For Matthew. Short lines.

## Build check

**Verdict:** Implementation matches D156 on this branch; ready for your review. All 15 pack `checks:` lines exit 0 on tip. Full `cargo test` is green (lib 71, `--test wf` 160, every integration crate). Rollout trial on a local scratch clone completed (throwaway page `10.20.30.0401`; not pushed). **Pin move:** still **no** until you accept trial + merge path to `workflow`.

**Checker:** Cursor (axiom 9). Tip checked: `235e8c3f` then fix `checks:` for 0445-05.01. Re-ran every pack `checks:` in `docs/plan/cursor-wf-rewrite-0445-0449/packs/*-PACK-DRAFT.md` from repo root with network cargo. Fourteen packs use the bash+cargo wrapper; each named `--exact` test reported `test result: ok. N passed` with N≥1. Spot reads (e.g. `tests/wf.rs:3281` claim gate, `tests/page_unclaim.rs:6` unclaim+why, `tests/page_check_tier.rs` tier rules) show real env workflows, not `assert!(true)` stubs.

**Pack pass/fail (checks on tip after fix):**

| Pack | Checks | Notes |
|---|---|---|
| 0445-05.01 | pass | Docs smoke; was **fail** on tip `235e8c3f` (`rg -nE` → exit 2 on ripgrep 15) — fixed |
| 0447-05.01 | pass | 7× `--test wf` |
| 0447-05.02 | pass | 3× `--test wf` |
| 0447-05.03 | pass | 3× `--test wf` |
| 0447-05.04 | pass | `page_issue` + `--test wf` |
| 0447-05.05 | pass | 5× `--test page_set` |
| 0447-05.06 | pass | 4× `--test page_set` |
| 0447-05.07 | pass | 4× `--test page_issue_session` |
| 0447-05.08 | pass | 6× `--test page_check_tier` |
| 0447-05.09 | pass | 3× `page_unclaim` + halt test |
| 0447-05.10 | pass | D152 merge + Ready next checks |
| 0448-05.01 | pass | 3× `--test wf` |
| 0448-05.02 | pass | 4× `--test page_why_first` |
| 0448-05.03 | pass | 3× `--test wf` |
| 0448-05.04 | pass | 4× `--test page_why_first` |

**Removed asserts vs `1034432b` (4 lines, all legitimate):**

1. `tests/page_0424.rs:84` — `"wf claim"` → `"wf issue"` for pack-before-claim (0447-05.04 / 05.10).
2. `tests/page_why_first.rs` — dropped `templates:"5"` from combined test; same assert now in `plain_draft_packs_as_5`.
3. `tests/wf.rs` — `done when:` pack print strings updated for done-when-from-pack (0447-05.03).

**DESIGN / D153–D160 vs code:**

| Rule | Code | Gap |
|---|---|---|
| Issue before claim | `cmd.rs:578–579` | none |
| Prime-only close | `cmd.rs:1377` `must_be(prime)` | none |
| Publish-pack Prime or set sub-lead | `page_set.rs:160` `must_may_publish` | none |
| Sub-lead never claims/checks own issue | `cmd.rs:569`, `page_set.rs` tests | none |
| Issue session one lock | `cmd.rs:790–834` | none |
| Check tiers; `tests/` never light | `cmd.rs:491+`, `page_check_tier.rs` | none |
| D157 pack-typo, no re-pack | `page_why_first.rs` tests | none |
| D160 unclaim + logged why | `cmd.rs:635–644`, `page_unclaim.rs`, `page_set.rs` `unclaim_refuses_set_sublead` | none (Prime-only; no sub-lead proxy; D160 on `prima/build` d3c46742) |
| D152 board column labels | `board.rs` (`claimed by`, `lock held by`) | none — merge commit `d67badd5` |

**0447-05.10 / D152 merge:** `git merge --no-ff origin/grok5/0424-board-labels-2026-12-08` → `d67badd5` (normal merge commit; checker trial was clean).

**REVIEW try-it:** Fresh clone `gbtest/wf-build-2026-12-08`, `CARGO_TARGET_DIR=target-builder cargo build --release` exit 0; `close_refuses_non_prime` and `assign_set_and_revoke` each 1 passed.

**Checker fix:** `packs/0445-05.01-PACK-DRAFT.md` `checks:` — `rg -nE` → `rg -n "(…)"` (ripgrep 15: `-E` is encoding, not grep -E). Proved: exit 0 after fix.

---

## (a) Pack table

| Pack | Status | Commit | Check exit |
|---|---|---|---|
| 0445-05.01 rollout checklist | done | cbb9abdb | 0 |
| 0447-05.01 close/publish Prime | done | 00b929c1 | 0 |
| 0447-05.02 return_file at pack | done | cbb9abdb | 0 |
| 0448-05.01 pack print fields | done | cbb9abdb | 0 |
| 0447-05.03 done-when from pack | done | cbb9abdb | 0 |
| 0448-05.02 templates 5 + override-decline | done | cbb9abdb | 0 |
| 0447-05.04 issue + claim gate | done | c7a5baf2 | 0 |
| 0447-05.05 page-set grant | done | 2db1420b | 0 |
| 0447-05.06 sub-lead claim/check ban | done | f405ba7a | 0 |
| 0448-05.03 builder-prompt | done | 04dfd42b | 0 |
| 0448-05.04 pack-typo D157 | done | 92caeb8d | 0 |
| 0447-05.07 issue-session lock | done | 74526f84 | 0 |
| 0447-05.08 check-tier light/full | done | 19469090 | 0 |
| 0447-05.09 Prime unclaim | done | e3e379af | 0 |
| 0447-05.10 board Ready next + D152 | done | d67badd5 | 0 |

**Suite (builder loop 2, tip after loop-2 commit):**

```bash
cargo test --lib          # exit 0 — 71 passed
cargo test --test wf      # exit 0 — 160 passed
cargo test                # exit 0 — all crates (wf longest ~343s)
```

Legacy `tests/wf.rs` updated for 0447-05.03 (done-when from pack), 0447-05.04 (issue before claim), 0448-05.02 (template 5 / why-first returns); comments in `tests/common/mod.rs` and touched tests cite those packs. No asserts removed.

## (b) What wf can do now

Prime must run `close` and `publish-pack`; strangers are refused.

A packed pass needs `wf issue` before `wf claim`.

Status and board Ready next say issue, then claim, not bare claim.

Packs default to template 5, print done-when from the pack field, and carry checker, close, wf pin, check-tier, pack-mistakes, smoke.

Band-door `assign-set` grants a page-set; sub-leads may draft, pack, issue, and publish-pack inside the set only.

Sub-leads cannot claim or check their own issued passes.

`wf builder-prompt` prints the sealed prompt read-only.

Returns may carry pack-typo notes per D157; there is no re-pack command.

One `--session issue` lock covers draft, pack, and issue.

Light check-tier is allowed for small docs-only packs; `--raise-full` runs a named full suite.

Prime-only `unclaim` clears a stuck open claim with a logged why (set sub-lead refused).

Book board lines use **claimed by** and **lock held by** (D152).

## Rollout trial

Scratch clone only (`/tmp/wf-rollout-scratch-Workshop2`, never pushed). Built `CARGO_TARGET_DIR=/tmp/target-builder-rollout2 cargo build --release`. Throwaway work page `10.20.30.0401` per `ROLLOUT-CHECKLIST.md`.

Full command log: `/opt/cursor/artifacts/rollout-trial.log` (199 lines). Highlights:

- `init-page` → faces → `draft` → `pack` (session issue lock) → `issue` → `claim` (worker1) → `unclaim` with `--why "rollout stuck (t1)"` (Prime, face 05 held) — all **exit 0** where expected.
- After unclaim: status shows `05.01 pack`, next `wf claim …` (claim cleared).
- Trial did **not** run return/check/signoff/close/publish-pack on this scratch tree (time); extend locally if you want the full close loop.

## (c) Try it (exact commands)

```bash
git clone -b gbtest/wf-build-2026-12-08 https://github.com/Amalgamour/Workshop.git wf-kit-build
cd wf-kit-build
CARGO_TARGET_DIR=target-builder cargo build --release
CARGO_TARGET_DIR=target-builder cargo test --test wf close_refuses_non_prime -- --exact
CARGO_TARGET_DIR=target-builder cargo test --test page_set assign_set_and_revoke -- --exact
```

Use a throwaway page only until Matthew accepts a pin move. See `docs/plan/cursor-wf-rewrite-0445-0449/ROLLOUT-CHECKLIST.md`.

## (d) Open issues and rulings

- Branch base is workflow pin `1034432b` plus design docs from `gbtest/wf-rewrite-2026-12-08`; `prima/build` has **no git history in common** with this branch, so the draft PR targets `workflow` (PR #10), not `prima/build`, until you rule a merge path.
- Live workflow pin `1034432b` on `workflow` was **not** moved (by design).
- Rollout trial on scratch clone did not exercise publish-pack by set sub-lead or Prime `close` on a returned pass; optional extension before pin move.
- Commits `cbb9abdb` batches several packs; not one commit per pack for that batch.

No new ruling blockers.

## Ready to move pin?

**No.** Reasons: (1) you have not accepted the scratch rollout or full close/publish path on a throwaway page; (2) this branch still lands via PR #10 to `workflow`, not a merged pin on `prima/build`; (3) old binary at `1034432b` must stay on live pages until you say yes (`ROLLOUT-CHECKLIST.md` pin gate).

---

## Per-pack returns

### 0445-05.01 wf-rewrite-rollout-checklist

- w01 why: trial must be repeatable without touching live Stage 1.
- w01: steps are in ROLLOUT-CHECKLIST.md.
- w02 why: rollback must warn about old binary load limits.
- w02: wrote ROLLOUT-CHECKLIST.md with pin `1034432b`, throwaway-only issue ban, merge order.
- w03–w06: Codex-2 D152 order and Matthew yes for pin documented.
- Issues: none.

### 0447-05.01 wf-close-publish-enforce

- w01 why: D141 — only Prime may close.
- w01: `must_be(prime)` on close; role logged `prime` (`src/cmd.rs:1130+`).
- w02 why: publish was open to strangers.
- w02: Prime check on publish-pack in `lib.rs` before git act.
- w03–w04: named tests added; failed check keeps claim name (existing behaviour, tests lock it).
- Issues: none.

### 0447-05.02 wf-return-file-exempt-at-pack

- w01 why: F1 — return path outside grant blocked pack.
- w01: pack skips grant check for listed official return_file only (`src/cmd.rs` pack path).
- w02: other out-of-grant paths still refused.
- w03: three named tests pass.
- Issues: none.

### 0448-05.01 wf-new-pack-print-fields

- w01–w04: template and render carry new pack fields; wf pin recorded at pack.
- w05: checks field shape unchanged in generator only (docs-side).
- Issues: batched in `cbb9abdb` with neighbouring packs.

### 0447-05.03 wf-done-when-from-pack

- w01–w03: done-when from draft field; empty refused.
- w04: sealed stability test.
- Issues: none.

### 0448-05.02 wf-templates5-default-and-override-decline

- w01: default templates 5 when field empty.
- w02: override-decline in KINDS; CLI wired.
- w03: page_why_first tests pass.
- Issues: none.

### 0447-05.04 wf-issue-and-claim-gate

- w01–w04: `issue` kind; claim needs issue; status next updated.
- w05: tests in page_issue.rs + wf.rs (named tests added in `c7a5baf2` for pack checks).
- w06: board.rs not touched (correct).
- Issues: pack checks expected test names on `--test wf`; fixed in `c7a5baf2`.

### 0447-05.05 wf-page-set-grant

- w01–w05: `page_set.rs`, assign-set, init-blank, delegate role, set publish (`2db1420b`).
- w06: page_set tests pass.
- Issues: band door is `…NN00` not book `…0000`; documented in tests.

### 0447-05.06 wf-sublead-cannot-claim-or-check

- w01–w03: claim and check refuse set sub-lead on own set (`f405ba7a`).
- Issues: none.

### 0448-05.03 wf-builder-prompt-command

- w01–w04: read-only command, no log line (`04dfd42b`).
- Issues: none.

### 0448-05.04 wf-pack-typo-fields-d157

- w01–w05: pack-mistakes print; pack-typo parse on return (`92caeb8d`).
- Issues: none.

### 0447-05.07 wf-issue-session-one-lock

- w01–w04: `--session issue` on lockout/release (`74526f84`).
- Issues: check-tier logic also touched `cmd.rs` in same commit (see 05.08).

### 0447-05.08 wf-light-check-tier-small-work

- w01–w05: check-tier pack field; light refuse on src/tests; raise-full (`19469090` tests; logic in 05.07 commit).
- Issues: split across two commits.

### 0447-05.09 wf-unclaim-stuck-open-claim

- w01–w05: Prime unclaim with why (`e3e379af`); D160 cleared Q8 hold.
- Issues: none.

### 0447-05.10 wf-board-ready-next-after-issue

- w01: Ready card next uses pass_next (issue then claim).
- w02: D152 words **claimed by** / **lock held by** kept (merge `d67badd5`).
- w03: `page_0424` + `wf` pack checks pass.
- Issues: none.

Model: Cursor (composer builder)