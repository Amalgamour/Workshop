# wf rewrite build review

For Matthew. Short lines.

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
| 0447-05.10 board Ready next | partial | c1131378 | 0 |

Check exit is from each pack draft `checks:` line run on tip `c7a5baf2` (0447-05.04 uses tests added in that commit).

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

Prime-only `unclaim` clears a stuck open claim with a logged why.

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

- Full `cargo test --test wf` was not brought fully green; many seeds still assume claim-at-pack or template 4. Needs a follow-up hygiene pass before pin move.
- D152 board column labels (`claimed by` / `lock held by`) from `grok5/0424-board-labels-2026-12-08` were not merged; 0447-05.10 only fixed Ready **next** text.
- Branch base is workflow pin `1034432b` plus design docs from `gbtest/wf-rewrite-2026-12-08`; `prima/build` has **no git history in common** with this branch, so the draft PR targets `workflow` (PR #10), not `prima/build`, until Matthew rules a merge path.
- Live workflow pin `1034432b` on `workflow` was not moved (by design).
- Commits `cbb9abdb` batches packs 02–04 and 0448 01–02 plus 0445; not one commit per pack for that batch.

No new ruling blockers; D160 Q8 unclaim shipped as Prime-only.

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
- w02: D152 column words not renamed in this pass.
- w03: board tests pass.
- Issues: **partial** — D152 relabel branch not merged; only Ready next fixed.

Model: Cursor (composer builder)