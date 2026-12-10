# wf build — report

Branch: `cursor/wf-work-session-2026-12-09`

## Round 10 (packed vs ready display)

| Item | Change |
|------|--------|
| **Display** | Log tail stays `pack`; UI shows **`packed`** (no `issue`) vs **`ready`** (issued, unclaimed) in `show`, `status`, `board`, `wf build` Existing packs. |
| **Board** | New **Packed** column; **Ready** is issued-only; book board counts `draft, packed, ready, …` and `step` uses display labels. |
| **Docs** | HOWTO explains Existing packs labels. |

## Round 9 (06 note + loop docs)

| Item | Change |
|------|--------|
| **L2** | After next pack number: ask **`06 note? >`** when face 06 is older than last closed pass; write with face-01 lockout; `with_held` + release `wf build session` lockout on seal failure. Test: close **05.01** then build **05.02**. |
| **L1** | Return **Next** line names `wf lockout` 05 before check; HOWTO **Finish the loop** (check / signoff / close). |

## Round 8 (docs only)

HOWTO: sample `wf build` / `wf work` answers for the no-pack kit (`docs/new.md` when **File** has no list); `.gitignore` adds `practice-wf-build/`; `setup-practice-build.ps1` writes `pack-new.txt` like the shell script. No wf code changes.

## Round 7 (framing)

| Fix | Change |
|-----|--------|
| **D1** | `ensure_faces` holds lockout on the face (06 under 01) before each `face-write`, then releases — no more `lockout first`. |
| **D2** | `path_is_tracked`: drop invalid `git ls-files --quiet` so tracked deletions stage and appear in `changed:`. |
| **D4** | Open-pass check runs right after pack list / next number; same refusal as `wf draft`. `setup-practice-build.*` leaves **9091** with 01/04 and no pack. |
| **D3** | **File** prompt lists repo files under may-touch, numbered; out-of-range numbers re-asked (may-touch grant dirs unchanged). |
| **D5** | HOWTO: sign in as `pri`, no-pack kit, Linux walkthrough; Windows build path marked untested. |

## What was built (round 6+)

Interactive **`wf build`** (`src/build.rs`): sign-in, page pick, **page-set** gate, face fill, pack list, early open-pass gate, overview + items, note last, seal, `draft` / `pack` / `issue`.

**Stop/resume for `wf build`:** still deferred.

## Try it

1. Checkout `cursor/wf-work-session-2026-12-09` and build wf (`CARGO_TARGET_DIR=target-builder`).
2. `bash docs/plan/wf-work/setup-practice-build.sh` (or `.ps1`); `WF_ROOT=practice-wf-build`.
3. `wf build` as **`pri`**; then `wf work` as a worker.

## Tests

- `build_session`: **5** tests (includes second pass after close + 06 note) (faces fill, open-pass early refuse, happy path, sub-lead refuse).
- `work_session`: **23** tests (deleted untracked + tracked deletion in return).

`CARGO_TARGET_DIR=target-builder cargo test --tests`:

- **With identity:** **379** passed, **0** failed
- **Without global identity** (`HOME=/tmp/wf-empty-home`, `cargo test --tests --no-fail-fast`): **376** passed, **3** failed (baseline `page_0423` ×2, `lab_0423`)

## Matthew (Windows)

See [wf work HOWTO](../wf-work/HOWTO.md) — section **Try `wf build` (Prime)** (checkout branch, build, set `WF_ROOT`, run `wf build`).