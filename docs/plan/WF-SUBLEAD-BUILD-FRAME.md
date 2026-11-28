# Build frame: wf sub-lead pyramid

Prima frame for one wf build page.
Implements `docs/spec/WF-SUBLEAD-PYRAMID.md` on `prima/build` `f2225ab3` (Director answers Nov 28, 2026, 12:53 PM EST) plus the confirmed `close` role gap.
Pins: `origin/returns` `3092d492`; kit `a823ee284574be3d9f6247925b9088137a27a539`.
Page id: **UNKNOWN** (Prima assigns it).
Branch prefix (when packed): set at pack. One pass open at a time. Stage by path only. No new crates. Rust stays in existing `wf` package.

## Goals

1. Six pyramid changes from the spec §4, plus `close` requires Prime (`must_be`).
2. Match Director Q1–Q4 (log+face 08; parent creates listed children only; open child needs a written reason; parent closes children, never its own page).
3. Concise Rust. Tests prove each rule. No bloat.

## Minimum deliverable

- Every pass Done-when below is green on the return.
- Fail as designed on pinned a823 without that pass’s code (0419 entry-22 shape where it applies).
- No `publish-pack` by a sub-lead. No self-close of a lead page.
- Checker never the builder (`checker_not_builder`).

## Passes (one grant each; sequential)

Pack next only after the prior pass is closed. Grants may reuse `src/cmd.rs` across closed passes; never two open grants on the same file.

### 05.01 — `close` requires Prime

**Why:** confirmed gap; AGENTS Prime row; match `pack`/`signoff`.
**May touch:** `src/cmd.rs`, `tests/page_close_role.rs`
**Do:** In `close`, call `must_be(p, who, "prime")` like `pack`/`signoff` (a823 `pack` `:358`, `signoff` `:797`, `close` starts `:842`; tip `3092d492` `close` `:1069`).
**Done-when:** `cargo test --test page_close_role`
**Tests:** `close_requires_prime`

### 05.02 — assign log + face 08

**Why:** Q1; axiom 8.
**May touch:** `src/page.rs`, `src/render.rs`, `tests/page_sublead_assign.rs`
**Do:** Add log kind `assign` (`sublead`, `children[]`). Apply stores the link. Print it on face 08 from the log (not a hand-edited link body). Child side records `parent` when spawned (wire in 05.03 if init lives there; this pass at least accepts/replays `assign` and shows face 08).
**Done-when:** `cargo test --test page_sublead_assign`
**Tests:** `assign_writes_both_ways`

### 05.03 — parent creates listed children only

**Why:** Q2.
**May touch:** `src/cmd.rs`, `src/lib.rs`, `tests/page_sublead_spawn.rs`
**Do:** Parent Prime may `spawn` / init a child only if its address is on the lead’s `assign.children`. Set child `parent` and child `--prime` to the sub-lead. Refuse any other address. Person still inits the lead page.
**Done-when:** `cargo test --test page_sublead_spawn`
**Tests:** `sublead_inits_named_child_only`

### 05.04 — pack own track only

**Why:** t623u track pack.
**May touch:** `src/cmd.rs`, `tests/page_sublead_pack.rs`
**Do:** Refuse `pack` when the actor is not this page’s Prime, or the page is outside the actor’s assigned track (not Prime here, not a listed child they lead).
**Done-when:** `cargo test --test page_sublead_pack`
**Tests:** `pack_own_track_only`

### 05.05 — lead return proof / open-child reason

**Why:** t624u; Q3.
**May touch:** `src/cmd.rs`, `tests/page_sublead_return.rs`
**Do:** On a lead page with `assign.children`, a `return` must, for each child, either name a close `record_hash` (plus check/commit/test proof) or a written reason the child is not closed. Refuse an open child with no reason. Child-page returns stay on the child (lead log unchanged).
**Done-when:** `cargo test --test page_sublead_return`
**Tests:** `worker_return_to_child_prime`, `lead_return_open_child_needs_reason`

### 05.06 — close children, never own page (+ keep checker rule)

**Why:** Q4; axiom 9.
**May touch:** `src/cmd.rs`, `tests/page_sublead_close.rs`
**Do:** Child Prime may signoff/close that child after check. Refuse signoff/close by the claim holder of that pass. Refuse the assigned sub-lead closing/signing the lead page where they are Builder. Keep claim-holder `check` refuse.
**Done-when:** `cargo test --test page_sublead_close`
**Tests:** `child_close_by_parent_prime`, `sublead_cannot_close_lead`, `checker_not_builder`

### 05.07 — publish-pack refuses sub-lead

**Why:** `SUB-LEADS.md:72`; pack vs packs split.
**May touch:** `src/cmd.rs`, `tests/page_sublead_publish.rs`
**Do:** Gate `publish-pack` so a child-track sub-lead alone cannot push to `packs`. Parent / Prima policy may.
**Done-when:** `cargo test --test page_sublead_publish`
**Tests:** `publish_pack_refuses_sublead`

### 05.08 — fractal three levels

**Why:** axiom 2; prove the pyramid end-to-end.
**May touch:** `tests/page_sublead_fractal.rs` only (uses the code from closed passes; stop and raise if a src fix is required).
**Do:** Drive L0→L1→L2: assign + face 08 → spawn listed only → pack track → worker return → check → parent closes child → lead return with close proof or open-reason → sub-lead cannot close lead.
**Done-when:** `cargo test --test page_sublead_fractal`
**Tests:** `fractal_three_levels`

## Stop if

- A file outside the open pass grant is needed (raise it).
- Two passes would stay open on the same file.
- Matthew asks a new question (stop; report).
- You would add a crate, a new numbering scheme, or let a sub-lead `publish-pack` / close its own lead page.

## Return to Prima

Full `cargo test` output for the Done-when commands, commit SHAs, plain account of what changed, pass/fail per pass.
Never close or sign off this build page as the builder (axiom 9).
