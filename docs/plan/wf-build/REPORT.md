# wf build — report

Branch: `cursor/wf-work-session-2026-12-09`

## What was built

Interactive **`wf build`** (`src/build.rs`): sign-in, page pick, **page-set** gate (`must_may_prime_work` with act `build`), face 01/04 fill when missing, existing-pack list, overview + structured task items (build/write/prove/judge), automatic **note** job last, seal loop, then `wf draft` / `wf pack` / `wf issue` and **publish-pack** when the run folder is on the `packs` branch.

Packs use template **5** fields (`kind`, `title`, `reason`, `how`, `file`, `size`, `done when`, `check`) so **`wf work`** can run them. File choice uses numbered paths from the grant (t828u Q3).

**M1:** return filing no longer runs `git add` on paths that are missing and were never tracked (`path_is_tracked`).

**Stop/resume for `wf build`:** not implemented this round (would need a parallel session store like `wf work`); HOWTO notes finishing in one sitting.

## Try it

1. Checkout `cursor/wf-work-session-2026-12-09` and `cargo build --release -p wf` with `CARGO_TARGET_DIR=target-builder`.
2. Point `WF_ROOT` at a practice kit (see [wf work HOWTO](../wf-work/HOWTO.md)).
3. Run `wf build` as the page Prime; answer through **Seal it?** with `yes`.

## Tests

- `tests/build_session.rs` — happy-path seal/issue; refusal for non-prime without set grant.
- `tests/work_session.rs` — M1: deleted untracked (and tracked) in scope during session.
- `work_session`: **23** tests; `build_session`: **2** tests.

`CARGO_TARGET_DIR=target-builder cargo test --tests`:

- **With identity:** **376** passed, **0** failed
- **Without global identity** (`HOME=/tmp/wf-empty-home`, `cargo test --tests --no-fail-fast`): **373** passed, **3** failed (known baseline: two `page_0423` push tests, one `lab_0423`)

## Matthew (Windows)

See [wf work HOWTO](../wf-work/HOWTO.md) — section **Try `wf build` (Prime)** (checkout branch, build, set `WF_ROOT`, run `wf build`).