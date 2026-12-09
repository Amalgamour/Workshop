# wf rewrite build review

> **For Matthew**
> 1. **Built:** D156 wf on `gbtest/wf-build-2026-12-08` — issue/claim, page-set, template 5, check tiers, D157 typo notes, Prime close/publish/unclaim, D152 board labels; full `cargo test` green.
> 2. **Proven:** Builder loop 3 rollout on fresh scratch `/tmp/wf-rollout-l3` (never pushed): throwaway band `90.50.10.0400` / work `90.50.10.0401`; happy path through publish → return → light/full check → signoff → close; refusal drills; old pin `1034432b` cannot read the page log (**99/99 steps pass**).
> 3. **Your call:** Move `workflow` pin to this branch **yes or no** after this read (we did not move it).


For Matthew. Short lines.

## Build check

**Verdict:** Implementation matches D156 on this branch; ready for your review. All 15 pack `checks:` lines exit 0 on tip. Full `cargo test` is green (lib 71, `--test wf` 160, every integration crate). Rollout trial loop 3 completed on scratch `90.50.10.0401` (never pushed; **99/99** scripted steps pass). **Pin move:** still **no** until you accept trial + merge path to `workflow`.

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

**Removed or replaced assert lines vs `1034432b` (4 lines in 3 files, all legitimate):**

1. `tests/page_0424.rs` — one line: `"wf claim"` → `"wf issue"` before issue gate (0447-05.04 / 05.10).
2. `tests/page_why_first.rs` — one line removed: `templates:"5"` log assert left the combined test; same assert lives in `plain_draft_packs_as_5`.
3. `tests/wf.rs` — two lines replaced: pack/prompt `done when:` strings updated for done-when-from-pack (0447-05.03); other `wf.rs` assert edits are replacements, not deletions.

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

Legacy `tests/wf.rs` updated for 0447-05.03 (done-when from pack), 0447-05.04 (issue before claim), 0448-05.02 (template 5 / why-first returns); comments in `tests/common/mod.rs` and touched tests cite those packs. Four assert lines removed or replaced in the three files named in **Build check** (not a silent shrink).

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

**Scratch:** `git clone file:///agent/repos/Workshop` → `/tmp/wf-rollout-l3` (never pushed). **New wf:** `CARGO_TARGET_DIR=/tmp/target-wf-l3-new cargo build --release`. **Old wf rollback probe:** detached worktree at `1034432b`, `CARGO_TARGET_DIR=/tmp/target-wf-l3-old`. **Pages:** band door `90.50.10.0400`, work `90.50.10.0401`, blank `90.50.10.0402`; Prime `Prima`, set sub-lead `SubLead`, builder `bob`, checker `cat`. Re-run: `/opt/cursor/artifacts/run-rollout-l3.sh`.

| Phase | What ran |
|-------|----------|
| Setup | `init-page`, faces 01/04/06, `assign-set`, grants |
| Pass 1 (D159 light) | Sub-lead session issue → draft/pack/issue → `publish-pack` on `packs` branch → bob claim/return with **non-blocking** `pack-typo` → light `check` → Prime signoff/close **passed** |
| Pass 2 (tests + full) | Grant `tests/rollout_l3.rs` → pass 05.02 with `check-tier: full` → return with **blocking** `pack-typo` (w01 → need) → `check --raise-full` → signoff **passed** refused → signoff **failed** → close |
| Refusals | claim before issue; sub-lead claim; non-Prime close/unclaim; unclaim without `--why`; second `issue` while issue-session lock (D158); second issue-session lock |
| Rollback | Old `wf` **exit 1** on `status` and `verify` — log contains `issue` / lock kinds the pin cannot load |

**Pass/fail table** (every row: command, expected exit, actual exit, output snippet in log):

| Step | Result | Exp | Act | Command |
|------|--------|-----|-----|---------|
| `setup-door` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf init-page 90.50.10.0400 --title door...` |
| `setup-work` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf init-page 90.50.10.0401 --title roll...` |
| `setup-verify-door` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf verify 90.50.10.0400 --fix` |
| `lock-setup1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 04 --reason sc...` |
| `setup-goals` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf face-write 90.50.10.0401 04 --sectio...` |
| `rel-setup2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `lock-setup3` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 01 --reason sc...` |
| `setup-face01` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf face-write 90.50.10.0401 01 --text G...` |
| `Done when: checks pass. --as Prima` | ** ** |  |  | `` |
| `setup-face06` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf face-write 90.50.10.0401 06 --text r...` |
| `rel-setup4` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `verify-door-sync` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf verify 90.50.10.0400 --fix` |
| `lock-set1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 04 --reason se...` |
| `assign-set` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf assign-set 90.50.10.0400 --sub-lead ...` |
| `rel-set2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `verify-door-sync2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf verify 90.50.10.0400 --fix` |
| `grant-docs` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf grant 90.50.10.0401 --paths docs/ --...` |
| `p1-session` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason is...` |
| `p1-draft` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf draft 90.50.10.0401 --file /tmp/wf-r...` |
| `p1-pack` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf pack 90.50.10.0401 1 --as SubLead` |
| `p1-issue` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf issue 90.50.10.0401 1 --as SubLead` |
| `p1-session-end` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --session issu...` |
| `p1-publish` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf publish-pack 90.50.10.0401 1 --as Su...` |
| `lock-p1c1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason wo...` |
| `p1-claim` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf claim 90.50.10.0401 1 --as bob` |
| `p1-return` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf return 90.50.10.0401 1 --branch pass...` |
| `rel-p1r2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as bob` |
| `d157-p1-nonblock` | **pass** | 0 | 0 | `grep done why on w01 in log after non-blocking pack-typo` |
| `lock-p1k1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason ch...` |
| `p1-check-light` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf check 90.50.10.0401 1 --as cat` |
| `rel-p1k2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as cat` |
| `lock-p1s1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason si...` |
| `p1-signoff` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf signoff 90.50.10.0401 1 --outcome pa...` |
| `rel-p1s2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `lock-p1cl1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason cl...` |
| `p1-close` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf close 90.50.10.0401 1 --as Prima` |
| `rel-p1cl2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `p2-grant` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf grant 90.50.10.0401 --paths tests/ro...` |
| `lock-p2n1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 04 --reason no...` |
| `p2-note` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf face-write 90.50.10.0401 06 --text p...` |
| `rel-p2n2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `p2-session` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason is...` |
| `p2-draft` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf draft 90.50.10.0401 --file /tmp/wf-r...` |
| `p2-pack` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf pack 90.50.10.0401 2 --as SubLead` |
| `p2-issue` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf issue 90.50.10.0401 2 --as SubLead` |
| `p2-session-end` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --session issu...` |
| `p2-publish` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf publish-pack 90.50.10.0401 2 --as Su...` |
| `lock-p2c1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason wo...` |
| `p2-claim` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf claim 90.50.10.0401 2 --as bob` |
| `p2-return` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf return 90.50.10.0401 2 --branch pass...` |
| `rel-p2r2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as bob` |
| `d157-p2-block` | **pass** | 0 | 0 | `grep need w01 + elevate item after blocking pack-typo` |
| `lock-p2k1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason ch...` |
| `p2-check-full` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf check 90.50.10.0401 2 --raise-full -...` |
| `rel-p2k2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as cat` |
| `lock-p2sf1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason si...` |
| `p2-signoff-pass-refused` | **pass** | 1 | 1 | `/tmp/target-wf-l3-new/release/wf signoff 90.50.10.0401 2 --outcome pa...` |
| `p2-signoff-failed` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf signoff 90.50.10.0401 2 --outcome fa...` |
| `rel-p2sf2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `lock-p2cl1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason cl...` |
| `p2-close-failed` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf close 90.50.10.0401 2 --as Prima` |
| `rel-p2cl2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `p2-status` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf status 90.50.10.0401` |
| `lock-p3n1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 04 --reason no...` |
| `p3-note` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf face-write 90.50.10.0401 06 --text p...` |
| `rel-p3n2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `lock-p3d1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 04 --reason dr...` |
| `p3-draft` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf draft 90.50.10.0401 --file /tmp/wf-r...` |
| `rel-p3d2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `lock-p3p1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason pa...` |
| `p3-pack` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf pack 90.50.10.0401 3 --as Prima` |
| `rel-p3p2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `lock-ref-cbi` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason wo...` |
| `ref-claim-before-issue` | **pass** | 1 | 1 | `/tmp/target-wf-l3-new/release/wf claim 90.50.10.0401 3 --as bob` |
| `rel-ref-cbi2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as bob` |
| `ref-session-pack3` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason is...` |
| `p3-issue` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf issue 90.50.10.0401 3 --as Prima` |
| `ref-second-issue` | **pass** | 1 | 1 | `/tmp/target-wf-l3-new/release/wf issue 90.50.10.0401 3 --as Prima` |
| `ref-session-pack3-end` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --session issu...` |
| `lock-ref-slc` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason wo...` |
| `ref-sublead-claim` | **pass** | 1 | 1 | `/tmp/target-wf-l3-new/release/wf claim 90.50.10.0401 3 --as SubLead` |
| `rel-ref-slc2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as SubLead` |
| `lock-p3c1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason wo...` |
| `p3-claim-bob` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf claim 90.50.10.0401 3 --as bob` |
| `rel-p3c2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as bob` |
| `lock-ref-clnp` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason cl...` |
| `ref-close-nonprime` | **pass** | 1 | 1 | `/tmp/target-wf-l3-new/release/wf close 90.50.10.0401 3 --as SubLead` |
| `rel-ref-clnp2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as SubLead` |
| `ref-unclaim-nonprime` | **pass** | 1 | 1 | `/tmp/target-wf-l3-new/release/wf unclaim 90.50.10.0401 3 --why no (t1...` |
| `lock-p3u1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason un...` |
| `ref-unclaim-no-why` | **pass** | 1 | 1 | `/tmp/target-wf-l3-new/release/wf unclaim 90.50.10.0401 3 --as Prima` |
| `rel-p3u2` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `ref-session1` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason se...` |
| `ref-second-session` | **pass** | 1 | 1 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason se...` |
| `ref-session-release` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --session issu...` |
| `lock-p3u3` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason un...` |
| `ref-unclaim-ok` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf unclaim 90.50.10.0401 3 --why refusa...` |
| `rel-p3u4` | **pass** | 0 | 0 | `/tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima` |
| `old-status` | **pass** | 1 | 1 | `/tmp/target-wf-l3-old/release/wf status 90.50.10.0401` |
| `old-verify` | **pass** | 1 | 1 | `/tmp/target-wf-l3-old/release/wf verify 90.50.10.0401` |


### Rollout trial log

<details>
<summary>Verbatim log (638 lines) — command, expected/actual exit, full stdout per step</summary>

```
=== setup-door (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf init-page 90.50.10.0400 --title door --person mat --prime Prima --grant src/ --grant-ref t0 --system --system-ref tdoor --as mat
page 90.50.10.0400 started. Next: Prime writes 01 and 04 goals.
exit:0

=== setup-work (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf init-page 90.50.10.0401 --title rollout-l3 --person mat --prime Prima --grant src/ --grant-ref t1 --as mat
page 90.50.10.0401 started. Next: Prime writes 01 and 04 goals.
exit:0

=== setup-verify-door (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf verify 90.50.10.0400 --fix
reprinted from the log: 00.md
exit:0

=== lock-setup1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 04 --reason scope --as Prima
locked face 04. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== setup-goals (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf face-write 90.50.10.0401 04 --section goals --text rollout l3 --as Prima

exit:0

=== rel-setup2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 04. The page has no holder.
exit:0

=== lock-setup3 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 01 --reason scope --as Prima
locked face 01. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== setup-face01 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf face-write 90.50.10.0401 01 --text Goal: rollout.
Done when: checks pass. --as Prima

exit:0

=== setup-face06 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf face-write 90.50.10.0401 06 --text read 04 --as Prima

exit:0

=== rel-setup4 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 01. The page has no holder.
exit:0

=== verify-door-sync (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf verify 90.50.10.0400 --fix
ok: log chain holds (1 entries, head af3c506f9dca); every view matches the log
exit:0

=== lock-set1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 04 --reason set --as Prima
locked face 04. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== assign-set (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf assign-set 90.50.10.0400 --sub-lead SubLead --pages 90.50.10.0401 --blanks 90.50.10.0402 --blank-paths src/ --ref tset --as Prima
page-set on 90.50.10.0400 names sub-lead SubLead for 1 page(s).
exit:0

=== rel-set2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 04. The page has no holder.
exit:0

=== verify-door-sync2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf verify 90.50.10.0400 --fix
ok: log chain holds (2 entries, head c541af7c0aea); every view matches the log
exit:0

=== grant-docs (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf grant 90.50.10.0401 --paths docs/ --ref tdocs --as mat

exit:0

=== p1-session (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason issue-p1 --session issue --as SubLead
locked issue session on face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p1-draft (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf draft 90.50.10.0401 --file /tmp/wf-rollout-l3/pack1.txt --as SubLead
drafted 05.01. Next: wf pack 90.50.10.0401 1 --as SubLead
exit:0

=== p1-pack (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf pack 90.50.10.0401 1 --as SubLead
=== WORKSHOP JOB 90.50.10.0401.05.01 ===
Pack hash: 6d307b5dfec342d88872e687eb1f75222f408769717a9bc8dbfd798463cb3927 (log entry 14, 2026-12-08T22:54:51Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0401 01 --as <your-name>
Repo: game   Branch: pass/90.50.10.0401.05.01   Start: db646c93fe948d9816972e79873a6dc592e21df8
Read first: pages/90.50.10.0401/05.01/AGENTS.md (sha256 5dd0c4d6055a), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: rollout.
Done when: checks pass.
Jobs:
  w01: note rollout doc
May touch: docs/rollout-trial.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: true
Done when (face 01): pass1 light ok
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0401/05.01/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0401.05.01.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0401 01 --branch pass/90.50.10.0401.05.01 --commit <sha> --file .workshop/returns/90.50.10.0401.05.01.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
exit:0

=== p1-issue (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf issue 90.50.10.0401 1 --as SubLead
issued 05.01. Next: a builder runs wf claim 90.50.10.0401 1 --as <name>
exit:0

=== p1-session-end (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --session issue --as SubLead
released the issue session. The page has no holder.
exit:0

=== p1-publish (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf publish-pack 90.50.10.0401 1 --as SubLead
nothing new to publish under pages/90.50.10.0401
published 90.50.10.0401.05.01 to packs (c4806f9)
exit:0

=== lock-p1c1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason work --as bob
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p1-claim (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf claim 90.50.10.0401 1 --as bob
claimed 05.01. Read pages/90.50.10.0401/05.01/PROMPT.md and pages/90.50.10.0401/05.01/AGENTS.md
exit:0

=== p1-return (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf return 90.50.10.0401 1 --branch pass/90.50.10.0401.05.01 --commit 1acafa05552b5c93d7f40b17024e0bed96259313 --file .workshop/returns/90.50.10.0401.05.01.md --as bob
return filed on 05.01. Next: a checker runs wf check 90.50.10.0401 1 --as <checker>
exit:0

=== rel-p1r2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as bob
released face 05. The page has no holder.
exit:0

=== d157-p1-nonblock (pass) expected_exit=0 actual_exit=0 ===
$ grep done why on w01 in log after non-blocking pack-typo
{"actor":"bob","data":{"branch":"pass/90.50.10.0401.05.01","changed":[{"letter":"A","path":".workshop/returns/90.50.10.0401.05.01.md"},{"letter":"A","path":"docs/rollout-trial.md"}],"commit":"1acafa05552b5c93d7f40b17024e0bed96259313","file":".workshop/returns/90.50.10.0401.05.01.md","hash":"f8adcdaa3be5ccb3f2acb4d4adadd26f47561aef801471963c1c882364cf6266","jobs":{"w01":"done why: rollout trial docs did: wrote rollout-trial.md issues: none"},"pass":1,"text":"pack: 6d307b5dfec342d88872e687eb1f75222f408769717a9bc8dbfd798463cb3927\ndone: noted doc\nchanged: create docs/rollout-trial.md\nnoticed: none\nw01:\n  why: rollout trial docs\n  status: done\n  did: wrote rollout-trial.md\n  issues: none\npack-typo: w01 | blocking=no | note: sealed checks line typo (item w01)\npack review: doc-only pass ok\nproof: true\ndesign review: docs/AXIOMS.md and docs/DESIGN.md match\nnot done: none\nunprompted: none\noverflow: none"},"kind":"return","prev":"e25e9c62279fbb006317c7e783fc6da63293a6700394dcb35ec2ae27f1806312","role":"builder","seq":19,"time":"2026-12-08T22:54:58Z","time_s":1796770498}
exit:0

=== lock-p1k1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason check --as cat
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p1-check-light (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf check 90.50.10.0401 1 --as cat
check 05.01: pass
  check ok: true
  frame ok: changed A .workshop/returns/90.50.10.0401.05.01.md, A docs/rollout-trial.md
  job w01: done why: rollout trial docs did: wrote rollout-trial.md issues: none
  done when (01): pass1 light ok -> checks ok; the checker judges the rest
exit:0

=== rel-p1k2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as cat
released face 05. The page has no holder.
exit:0

=== lock-p1s1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason signoff --as Prima
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p1-signoff (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf signoff 90.50.10.0401 1 --outcome passed --as Prima
signed off 05.01 passed. Next: wf close 90.50.10.0401 1
exit:0

=== rel-p1s2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 05. The page has no holder.
exit:0

=== lock-p1cl1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason close --as Prima
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p1-close (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf close 90.50.10.0401 1 --as Prima
close record 90.50.10.0401.05.01
pack:       6d307b5dfec342d88872e687eb1f75222f408769717a9bc8dbfd798463cb3927
return:     f8adcdaa3be5ccb3f2acb4d4adadd26f47561aef801471963c1c882364cf6266
commit:     1acafa05552b5c93d7f40b17024e0bed96259313 on pass/90.50.10.0401.05.01 (not merged by wf v0)
check:      by cat: pass (true ok)
signed off: Prima, face 00 prime at entry 25
outcome:    passed
cards:      w01 accepted
note:       none
git: A .workshop/returns/90.50.10.0401.05.01.md, A docs/rollout-trial.md
exit:0

=== rel-p1cl2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 05. The page has no holder.
exit:0

=== p2-grant (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf grant 90.50.10.0401 --paths tests/rollout_l3.rs --ref tl3 --as mat

exit:0

=== lock-p2n1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 04 --reason note --as Prima
locked face 04. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p2-note (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf face-write 90.50.10.0401 06 --text pass2 after close 05.01 --as Prima

exit:0

=== rel-p2n2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 04. The page has no holder.
exit:0

=== p2-session (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason issue-p2 --session issue --as SubLead
locked issue session on face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p2-draft (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf draft 90.50.10.0401 --file /tmp/wf-rollout-l3/pack2.txt --as SubLead
drafted 05.02. Next: wf pack 90.50.10.0401 2 --as SubLead
exit:0

=== p2-pack (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf pack 90.50.10.0401 2 --as SubLead
=== WORKSHOP JOB 90.50.10.0401.05.02 ===
Pack hash: 77b84c0865b54170bceb393b785bd5d39e6c2cd14dc704e6306c0324b207db7a (log entry 36, 2026-12-08T22:55:10Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0401 02 --as <your-name>
Repo: game   Branch: pass/90.50.10.0401.05.02   Start: db646c93fe948d9816972e79873a6dc592e21df8
Read first: pages/90.50.10.0401/05.01/AGENTS.md (sha256 5dd0c4d6055a, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: rollout.
Done when: checks pass.
Jobs:
  w01: add rollout test marker file
May touch: tests/rollout_l3.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test --lib --quiet
Done when (face 01): pass2 full ok
Stop if: none (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0401/05.02/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0401.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0401 02 --branch pass/90.50.10.0401.05.02 --commit <sha> --file .workshop/returns/90.50.10.0401.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
exit:0

=== p2-issue (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf issue 90.50.10.0401 2 --as SubLead
issued 05.02. Next: a builder runs wf claim 90.50.10.0401 2 --as <name>
exit:0

=== p2-session-end (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --session issue --as SubLead
released the issue session. The page has no holder.
exit:0

=== p2-publish (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf publish-pack 90.50.10.0401 2 --as SubLead
nothing new to publish under pages/90.50.10.0401
published 90.50.10.0401.05.02 to packs (9865660)
exit:0

=== lock-p2c1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason work --as bob
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p2-claim (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf claim 90.50.10.0401 2 --as bob
claimed 05.02. Read pages/90.50.10.0401/05.02/PROMPT.md and pages/90.50.10.0401/05.01/AGENTS.md
exit:0

=== p2-return (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf return 90.50.10.0401 2 --branch pass/90.50.10.0401.05.02 --commit 520a5aac5c7bf24f21f2bf2c39bba72b2f7071ff --file .workshop/returns/90.50.10.0401.05.02.md --as bob
return filed on 05.02. Next: a checker runs wf check 90.50.10.0401 2 --as <checker>
exit:0

=== rel-p2r2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as bob
released face 05. The page has no holder.
exit:0

=== d157-p2-block (pass) expected_exit=0 actual_exit=0 ===
$ grep need w01 + elevate item after blocking pack-typo
{"actor":"bob","data":{"branch":"pass/90.50.10.0401.05.02","changed":[{"letter":"A","path":".workshop/returns/90.50.10.0401.05.02.md"},{"letter":"A","path":"tests/rollout_l3.rs"}],"commit":"520a5aac5c7bf24f21f2bf2c39bba72b2f7071ff","file":".workshop/returns/90.50.10.0401.05.02.md","hash":"e4f36da9486930ca99236724cc8d88ad9d1280256b2750a13d2a4c08a705342b","jobs":{"w01":"need why: rollout needs tests file did: tests/rollout_l3.rs issues: none"},"pass":2,"text":"pack: 77b84c0865b54170bceb393b785bd5d39e6c2cd14dc704e6306c0324b207db7a\ndone: marker test\nchanged: create tests/rollout_l3.rs\nnoticed: none\nw01:\n  why: rollout needs tests file\n  status: done\n  did: tests/rollout_l3.rs\n  issues: none\npack-typo: w01 | blocking=yes | note: wrong may-touch on sealed pack\npack review: blocking typo demo\nproof: cargo test --lib --quiet\ndesign review: docs/AXIOMS.md and docs/DESIGN.md match\nnot done: none\nunprompted: none\noverflow: none"},"kind":"return","prev":"f1026ff508063f74b49ac10fe446e48f536bf783c59375e892d2be4cc4cc8ce7","role":"builder","seq":41,"time":"2026-12-08T22:55:13Z","time_s":1796770513}
{"actor":"wf","data":{"item":"w01 need why: rollout needs tests file did: tests/rollout_l3.rs issues: none","pass":2,"to":"prime"},"kind":"elevate","prev":"5ef5dbee9dc450c547156addc2b341271f160ea6ee3bf25da519cd2d6980ea8e","role":"tool","seq":42,"time":"2026-12-08T22:55:13Z","time_s":1796770513}
exit:0

=== lock-p2k1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason check --as cat
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p2-check-full (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf check 90.50.10.0401 2 --raise-full --as cat
check 05.02: pass
  check ok: cargo test --test rollout_l3_marker --quiet
    running 1 test
    .
    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
  frame ok: changed A .workshop/returns/90.50.10.0401.05.02.md, A tests/rollout_l3.rs
  job w01: need why: rollout needs tests file did: tests/rollout_l3.rs issues: none
  jobs not done: w01
  done when (01): pass2 full ok -> checks ok; the checker judges the rest
exit:0

=== rel-p2k2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as cat
released face 05. The page has no holder.
exit:0

=== lock-p2sf1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason signoff --as Prima
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p2-signoff-pass-refused (pass) expected_exit=1 actual_exit=1 ===
$ /tmp/target-wf-l3-new/release/wf signoff 90.50.10.0401 2 --outcome passed --as Prima
wf: refused: cannot sign off 'passed' while jobs not done: w01. Name each in --cards and give --note "<why> (ref)"
exit:1

=== p2-signoff-failed (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf signoff 90.50.10.0401 2 --outcome failed --as Prima
signed off 05.02 failed. Next: wf close 90.50.10.0401 2
exit:0

=== rel-p2sf2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 05. The page has no holder.
exit:0

=== lock-p2cl1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason close --as Prima
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p2-close-failed (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf close 90.50.10.0401 2 --as Prima
close record 90.50.10.0401.05.02
pack:       77b84c0865b54170bceb393b785bd5d39e6c2cd14dc704e6306c0324b207db7a
return:     e4f36da9486930ca99236724cc8d88ad9d1280256b2750a13d2a4c08a705342b
commit:     520a5aac5c7bf24f21f2bf2c39bba72b2f7071ff on pass/90.50.10.0401.05.02 (not merged by wf v0)
check:      by cat: pass (cargo test --test rollout_l3_marker --quiet ok)
signed off: Prima, face 00 prime at entry 48
outcome:    failed
cards:      w01 discarded
note:       none
git: A .workshop/returns/90.50.10.0401.05.02.md, A tests/rollout_l3.rs
exit:0

=== rel-p2cl2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 05. The page has no holder.
exit:0

=== p2-status (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf status 90.50.10.0401
NOW  page 90.50.10.0401 (rollout-l3)  prime: Prima  person: mat
  active:  none
  waiting: entry 42 05.02 wf -> prime: w01 need why: rollout needs tests file did: tests/rollout_l3.rs issues: none
  next:    Prime writes a 06 note, then wf draft 90.50.10.0401
  log:     52 entries, last 2026-12-08T22:55:23Z, head 721f076d61c5

BOARD
  pass   tail     outcome          claim        checker      cards
  05.01  closed   passed           bob          cat          w01 accepted
  05.02  closed   failed           bob          cat          w01 discarded

FEED (newest first)
   52 2026-12-08T22:55:23Z release        by Prima (worker)
   51 2026-12-08T22:55:23Z close          05.02 by Prima (prime)
   50 2026-12-08T22:55:22Z lockout        by Prima (worker)
   49 2026-12-08T22:55:21Z release        by Prima (worker)
   48 2026-12-08T22:55:20Z signoff        05.02 by Prima (prime)
   47 2026-12-08T22:55:16Z lockout        by Prima (worker)
   46 2026-12-08T22:55:16Z release        by cat (worker)
   45 2026-12-08T22:55:15Z check          05.02 by cat (checker)
   44 2026-12-08T22:55:15Z lockout        by cat (worker)
   43 2026-12-08T22:55:13Z release        by bob (worker)
exit:0

=== lock-p3n1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 04 --reason note --as Prima
locked face 04. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p3-note (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf face-write 90.50.10.0401 06 --text pass3 for refusal drills --as Prima

exit:0

=== rel-p3n2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 04. The page has no holder.
exit:0

=== lock-p3d1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 04 --reason draft --as Prima
locked face 04. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p3-draft (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf draft 90.50.10.0401 --file /tmp/wf-rollout-l3/pack3.txt --as Prima
drafted 05.03. Next: wf pack 90.50.10.0401 3 --as Prima
exit:0

=== rel-p3d2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 04. The page has no holder.
exit:0

=== lock-p3p1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason pack --as Prima
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p3-pack (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf pack 90.50.10.0401 3 --as Prima
=== WORKSHOP JOB 90.50.10.0401.05.03 ===
Pack hash: 5da5ad5461d242dd987eec8ab44c61b38c5dc5704c5c5345b38ade79dfa99447 (log entry 60, 2026-12-08T22:55:30Z)
You are: the builder. Claim first:
  wf claim 90.50.10.0401 03 --as <your-name>
Repo: game   Branch: pass/90.50.10.0401.05.03   Start: db646c93fe948d9816972e79873a6dc592e21df8
Read first: pages/90.50.10.0401/05.01/AGENTS.md (sha256 5dd0c4d6055a, reused from 05.01), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: rollout.
Done when: checks pass.
Jobs:
  w01: x
May touch: src/a.rs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: true
Done when (face 01): x
Stop if: x (then end that job need or blocked, say why)
Before each job, write the why first. Then status, did, and issues.
Status is done, partly-done, declined, need, or blocked.
A bad or incomplete task may be declined. Write the report in did and issues. Do not mark it done.
After all jobs, fill pack review, before proof.
If a sealed pack field is wrong, follow pack-mistakes on PACK.md: pack-typo on the return (D157). There is no wf re-pack.
Do not write a fake why. A missing why is refused at return. A fake why is for the checker to judge.
A draft job may carry reason: in its text until work-card types are seated.
Hand back: copy pages/90.50.10.0401/05.03/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.0401.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.0401 03 --branch pass/90.50.10.0401.05.03 --commit <sha> --file .workshop/returns/90.50.10.0401.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
exit:0

=== rel-p3p2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 05. The page has no holder.
exit:0

=== lock-ref-cbi (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason work --as bob
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== ref-claim-before-issue (pass) expected_exit=1 actual_exit=1 ===
$ /tmp/target-wf-l3-new/release/wf claim 90.50.10.0401 3 --as bob
wf: refused: Prime has not issued this pass yet; run wf issue <page> <NN> --as Prime
exit:1

=== rel-ref-cbi2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as bob
released face 05. The page has no holder.
exit:0

=== ref-session-pack3 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason issue-p3 --session issue --as Prima
locked issue session on face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p3-issue (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf issue 90.50.10.0401 3 --as Prima
issued 05.03. Next: a builder runs wf claim 90.50.10.0401 3 --as <name>
exit:0

=== ref-second-issue (pass) expected_exit=1 actual_exit=1 ===
$ /tmp/target-wf-l3-new/release/wf issue 90.50.10.0401 3 --as Prima
wf: refused: 05.03 was already issued
exit:1

=== ref-session-pack3-end (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --session issue --as Prima
released the issue session. The page has no holder.
exit:0

=== lock-ref-slc (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason work --as SubLead
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== ref-sublead-claim (pass) expected_exit=1 actual_exit=1 ===
$ /tmp/target-wf-l3-new/release/wf claim 90.50.10.0401 3 --as SubLead
wf: refused: a page-set sub-lead may not claim; workers build inside the set
exit:1

=== rel-ref-slc2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as SubLead
released face 05. The page has no holder.
exit:0

=== lock-p3c1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason work --as bob
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== p3-claim-bob (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf claim 90.50.10.0401 3 --as bob
claimed 05.03. Read pages/90.50.10.0401/05.03/PROMPT.md and pages/90.50.10.0401/05.01/AGENTS.md
exit:0

=== rel-p3c2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as bob
released face 05. The page has no holder.
exit:0

=== lock-ref-clnp (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason close --as SubLead
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== ref-close-nonprime (pass) expected_exit=1 actual_exit=1 ===
$ /tmp/target-wf-l3-new/release/wf close 90.50.10.0401 3 --as SubLead
wf: refused: only the prime (Prima) may do this, not SubLead
exit:1

=== rel-ref-clnp2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as SubLead
released face 05. The page has no holder.
exit:0

=== ref-unclaim-nonprime (pass) expected_exit=1 actual_exit=1 ===
$ /tmp/target-wf-l3-new/release/wf unclaim 90.50.10.0401 3 --why no (t1) --as SubLead
wf: refused: only the prime (Prima) may do this, not SubLead
exit:1

=== lock-p3u1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason unclaim --as Prima
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== ref-unclaim-no-why (pass) expected_exit=1 actual_exit=1 ===
$ /tmp/target-wf-l3-new/release/wf unclaim 90.50.10.0401 3 --as Prima
wf: missing --why
exit:1

=== rel-p3u2 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 05. The page has no holder.
exit:0

=== ref-session1 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason seq1 --session issue --as Prima
locked issue session on face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== ref-second-session (pass) expected_exit=1 actual_exit=1 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason seq2 --session issue --as Prima
wf: refused: face 05 is locked by Prima
exit:1

=== ref-session-release (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --session issue --as Prima
released the issue session. The page has no holder.
exit:0

=== lock-p3u3 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf lockout 90.50.10.0401 05 --reason unclaim --as Prima
locked face 05. Next: wf try-out 90.50.10.0401 before work.
exit:0

=== ref-unclaim-ok (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf unclaim 90.50.10.0401 3 --why refusal drill done (t1) --as Prima
unclaimed 05.03. Another builder may claim after issue.
exit:0

=== rel-p3u4 (pass) expected_exit=0 actual_exit=0 ===
$ /tmp/target-wf-l3-new/release/wf release 90.50.10.0401 --as Prima
released face 05. The page has no holder.
exit:0

=== old-status (pass) expected_exit=1 actual_exit=1 ===
$ /tmp/target-wf-l3-old/release/wf status 90.50.10.0401
wf: log entry 13 is out of order: refused: face 05 is locked by SubLead; the page cannot be read
exit:1

=== old-verify (pass) expected_exit=1 actual_exit=1 ===
$ /tmp/target-wf-l3-old/release/wf verify 90.50.10.0401
wf: log entry 13 is out of order: refused: face 05 is locked by SubLead; the page cannot be read
exit:1

TABLE_ROWS:100 PASS:99 FAIL:0
SCRATCH:/tmp/wf-rollout-l3 (never pushed)
NEW_WF:/tmp/target-wf-l3-new/release/wf
OLD_WF:/tmp/target-wf-l3-old/release/wf @ 1034432b
```

</details>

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
- Commits `cbb9abdb` batches several packs; not one commit per pack for that batch.

No new ruling blockers.

## Ready to move pin?

**No** — only until **you** accept moving the pin (nothing else blocks the trial). Still open without your yes:

- Merge path: PR #10 targets `workflow`; this branch shares no git history with `prima/build` (see (d)).
- Process: pack batch `cbb9abdb` is several packs in one commit (not one commit per pack).
- Live pages must stay on pin `1034432b` until you say yes (`ROLLOUT-CHECKLIST.md`); rollback trial confirms old binary cannot read logs that already hold `issue` / new lock kinds.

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