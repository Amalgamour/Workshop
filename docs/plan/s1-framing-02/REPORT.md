# CURSOR-S1-FRAMING-02 — REPORT

**Run:** CURSOR-S1-FRAMING-02 (S1-SET-13 + S1-SET-18)  
**Sub-lead:** Cursor (sub-lead)  
**wf pin:** `workflow` @ `f8ae3863`  
**Ended (CST):** 2026-12-09 11:10:07 CST  
**Packs head:** `b4556fa2`  

## For Matthew

You can read the framing widen **on GitHub only** — no wf or local git required.

| What | Where |
| --- | --- |
| **Work-order view (G5)** | After 0413 merges: on `packs`, open `pages/90.50.10.0498/05.01/WORK-ORDER.md` @ `b4556fa2` — eight sections from the log for the closed 05.01 pass (claim, return, check, signoff, close). |
| **0413 builder code** | Branch `pass/90.50.10.0413.05.02` @ `16d338eb` — `src/render.rs` prints `WORK-ORDER.md`; `tests/lab_0413.rs` proves it (including 0498.05.01 demo). |
| **MVP §4 evidence (G2)** | `docs/plan/s1-framing-02/MVP-EVIDENCE-05.02.md` on `pass/90.50.10.0498.05.02` @ `80cef802` and named on `packs` once that pass closes. |
| **0498 pass 05.02** | On `packs` log: **returned** (not checked). Board snapshot and verify transcript are inside the evidence doc. |
| **0413 pass 05.02** | On `packs` log: **returned** (05.01 withdrawn — start commit fix). |
| **Not in this run** | Director go (criterion 11), check, signoff, close — checker then Prima. |

## Environment (recipe)

1. `remote.origin.url` = `https://github.com/Amalgamour/Workshop.git` (no credential in URL).  
2. `GIT_CONFIG_GLOBAL=/dev/null` `GIT_CONFIG_SYSTEM=/dev/null` around wf; push with normal git + `gh` credential helper.  
3. `assign-set` → `--as prima`; pack `repo: .`; pack `checks:` joined with `&&`.  
4. Secret-scan outgoing commits before every push.  
5. wf binary: `CARGO_TARGET_DIR=target-wf cargo build --release` from `workflow` @ `f8ae3863`.  

## S1-SET-13 — 0413 (G5)

**Pass delivered:** `90.50.10.0413.05.02` (05.01 withdrawn after pages-only `start`).

| Step | Actor | Log seq (0413) |
| --- | --- | --- |
| init-page | matthew | 1 |
| face 01 / 08 | Prima (proxy) | 5–6 |
| grant expand | matthew | 9, 11 |
| draft / pack / issue 05.01 | Cursor | 12–18 |
| withdraw 05.01 | Prima | 32 |
| draft / pack / issue 05.02 | Cursor | 44–49 |
| claim / return 05.02 | Cursor-Builder-1 | 51–52 |

| Field | Value |
| --- | --- |
| **Pack hash (05.02)** | `cf5e9e510ad872bab08f836dc897a7152dce8cbba17d54e6eb8eb0231509261e` |
| **Return commit** | `16d338eb1530bc7f0528e0a74237769160ad593a` on `pass/90.50.10.0413.05.02` |
| **Packs publish** | `fc0f3c5a` (return), `b4556fa2` (family) |

### Why-first (05.02)

- **w01 why:** Matthew needs one pass as a readable work order from the log (G5, t436u).  
- **w01 did:** `work_order()` + `WORK-ORDER.md` in `views()`; `ViewDiff::blocks_commands` so old pages without the file still run.  
- **w02 did:** `tests/lab_0413.rs` (7 tests), including 0498.05.01 from `origin/packs` log.  
- **issues:** 05.01 `start` was `e4ff150` (pages-only tree); withdrawn; 05.02 uses `f8ae3863`.  

### Ready for check (0413.05.02)

| Field | Value |
| --- | --- |
| Return file | `.workshop/returns/90.50.10.0413.05.02.md` @ `16d338eb` |
| Branch / commit | `pass/90.50.10.0413.05.02` @ `16d338eb` |
| Tier | **full** (D159) |
| Checks | `CARGO_TARGET_DIR=target-lab0413 cargo test --test lab_0413 && CARGO_TARGET_DIR=target-wf cargo test --test wf work_order` |
| Template checklists | `pages/90.50.00.0201/02.md`, `pages/90.50.00.0202/02.md` on `packs` |

## S1-SET-18 — 0498.05.02 (G2)

| Step | Actor | Log seq (0498) |
| --- | --- | --- |
| draft / pack / issue 05.02 | Cursor | 41–45 |
| claim / return 05.02 | Cursor-Builder-1 | 47–48 |

| Field | Value |
| --- | --- |
| **Pack hash** | `80f6d53ecb35a72666c0338a99ee79fd633ae4918510b1ed14dcf9c83075046a` |
| **Return commit** | `80cef802910f86128f5f6a5eaa5fb45b3831aeb2` on `pass/90.50.10.0498.05.02` |
| **Packs log head** | `b4556fa2` |

### Why-first (05.02)

- **w01 why:** Capture MVP §4 evidence still open after 05.01 without Director in the loop (t816u).  
- **w01 did:** `docs/plan/s1-framing-02/MVP-EVIDENCE-05.02.md` — verify, board, WORK-ORDER excerpt, handoff table (criteria 4, 6, 7, 8 partial).  
- **issues:** none  

### Ready for check (0498.05.02)

| Field | Value |
| --- | --- |
| Return file | `.workshop/returns/90.50.10.0498.05.02.md` @ `80cef802` |
| Tier | **light** |
| Checks | `true` |

## Friction with wf

| # | Step | What happened | What should happen | Decision |
| --- | --- | --- | --- | --- |
| F-start | 0413 pack | `start: e4ff150` is pages-only; return refused ancestry | Pack `start` = workflow kit pin for code grants | Prima proxy withdraw + 05.02 repack |
| F-publish | publish-pack | Push failed with `GIT_CONFIG_*=/dev/null` | Document: unset null config for push only | Recipe (framing-01) |
| F-face | face 01 / 06 | Cursor refused; lockout ordering | Sub-lead uses Prima proxy for 01; 06 note before draft | D156 |
| F-grant | return | `src/cmd.rs` outside may-touch | Gate only in `src/lib.rs` or grant in pack | Grant + narrower commit |

## Requests to Prime

1. Signoff/close **0413.05.02** and **0498.05.02** after checker passes.  
2. Consider **S1-LATER-C**: pack template default `start` for code pages should name workflow pin, not `packs` tip.  
3. Publish **0413.05.02** seated files on `packs` if not fully seated after this push (verify `pages/90.50.10.0413/05.02/` on `b4556fa2`).  

Model: Cursor (sub-lead)