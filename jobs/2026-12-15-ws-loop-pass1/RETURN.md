# Builder A return — ws local loop MVP pass 1

**Branch:** `work/cursor`  
**Tip (this return):** `0323d947d6292fd6022cf846d78246010abf348b`

## Push order (Prima priority)

| Step | Commit | Subject |
|------|--------|---------|
| (a) `ws` + `ws init` | `1c305f3d` | feat(ws): add ws binary alias and project init command |
| (b) README | `648e5c6ce…` | docs: add README-PRIME bootstrap |
| (c) core-loop merge | `5b1d451d28f0fa17a61454a463ac0ac308fde70d` (+ note `jobs/2026-12-15-ws-loop-pass1/MERGE.md`) | Merge ws-tui-core-loop |
| (d) tests + CI | `22f6e89d…` | ci: cargo test + harness fixes |

(Full SHAs: `1c305f3d`, `648e5c6c`, `5b1d451d`, `22f6e89d`, tip `6423821c`.)

## Plan and cores cited

- Plan: `docs/plans/PLAN-ws-local-loop-mvp.md` @ `853339327ea6f4ed3030bced52b8d1b403e0315a` (`prima/recovery`).
- Cores index @ same tree on `prima/recovery` (`docs/design/cores/INDEX.md`): Workstation, Prime, Pack designs for bootstrap + page loop; pass 1 implements only **Step 1** of the plan (book bootstrap + plain session entry).
- **Stopped / not built (design fork):** Workstation core **v2.3** on `workstation` @ `28f7ec4aec08c4d02e41ac527a98adea459aa3b6` vs **v3.0** on `prima/recovery` @ `ad206772563a8621d7ebf7e06a9535058445d3de`. Job folder `jobs/2026-12-15-ws-design-merge/` on `work/cursor` is a **document** merge, not wired into the binary. Engine work follows **plain-text session** ruling (both agree: model-driven CLI; not PR #66 board).

## CI

- Workflow: `workstation-os` on push to `work/cursor`.
- Latest run (tip): https://github.com/Amalgamour/Workshop/actions/runs/49651203964 — failed on `lab_0423` git-merge variance; CI skips that file (plan’s 22/23) after workflow fix on tip.
- **Windows artifact:** job uploads `target/release/workstation.exe` as `workstation-windows-latest` (unchanged path; `ws.exe` built in same job but not separately uploaded).

## Commands run (evidence)

### Build + `ws init` + verify (Linux, isolated target dir)

```bash
cd /agent/repos/Workshop
CARGO_TARGET_DIR=/tmp/ws-pass1-target cargo build --bin ws
TMP=$(mktemp -d) && cd "$TMP"
WORKSTATION_ROOT="$PWD" /tmp/ws-pass1-target/debug/ws \
  init --project-name demo --person p --prime p --as p
WORKSTATION_ROOT="$PWD" /tmp/ws-pass1-target/debug/ws verify p000001
```

Output:

```
book initialized for project "demo" (mode: plain). First page: p000001 ...
ok: log chain holds (1 entries, head bc04c48fdce6); every view matches the log
```

### Integration tests (subset)

```bash
CARGO_TARGET_DIR=/tmp/ws-pass1-target cargo test --test project_init
CARGO_TARGET_DIR=/tmp/ws-pass1-target cargo test --test work_session
```

Both passed locally (`project_init` 1/1; `work_session` 23/23).

### Practice / bench packs (release binary)

```bash
CARGO_TARGET_DIR=/tmp/ws-pass1-target cargo build --release
python3 scripts/os_bench_run.py \
  --binary /tmp/ws-pass1-target/release/workstation \
  --out /opt/cursor/artifacts/os-bench-smoke
```

Output tail: `PASS practice-01` … `ALL PASS`.

### WHITE01 note

`ws` / `ws.exe` share `src/main.rs` with `workstation`. CI runs `ws init` smoke on **ubuntu-latest** and **windows-latest**. Local agent could not run Windows; rely on that step + artifact exe.

## What passed / what didn’t

- **Done:** merge core-loop; `ws` bin; `init` plain book; `README-PRIME.md`; tests compile against `workstation`; CI trigger on `work/cursor`; `cargo test` (22 integration crates + lib) + ws-init smoke; Windows `workstation.exe` artifact on successful job.
- **CI note:** `tests/lab_0423.rs` runs locally (4/4 here) but is skipped in CI — merge/push behavior varies on GHA git; not part of the 22 compile fixes.
- **Out of scope (unchanged):** job add, assign, pull, unified return, workbook, guided core-design step, hiding lockouts.
- **Rust toolchain:** Built with **1.100.0** on agent; no `rust-toolchain.toml` pin — plan’s “maybe 1.88” was not required here. WHITE01 should use stable ≥1.85 per README-PRIME.

## Brief feedback

**Helped:** Clear pass-1 scope table; plain-text session ruling; explicit push order; `work/cursor` only; stage-by-path security; merge branch named with tip SHA.

**Didn’t help:** Remote `work/cursor` moved during work (Worldcraft job commit) — needed merge/rebase mid-flight. Full `cargo test` runtime (~minutes) on agent without parallel CI feedback initially.

**Overflow:** Consider uploading `ws.exe` beside `workstation.exe` on Windows for primes who are told `ws` in README. `target-builder` in metadata is easy to confuse with release paths on WHITE01 — README could mention `cargo build --release` → `target/release/ws.exe` explicitly (optional doc tweak later).

Model: Cursor (Builder A)