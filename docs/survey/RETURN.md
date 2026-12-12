# RETURN — D156 recovery cleanup (2026-12-12)

Sub-prime for Prima. Director rulings OP-SV-1…6 plus t881u (`wf` → `workstation` / ws).

## What was mined

- Branch `prima/recovery` cut from `prima/build` @ `97c6309af4b7995376455df3591ea1a86e78a019`.
- **MINE-first** (one commit per source):
  - Layered Intelligence **v1.2** from `e0aa093f` (labs + core HTML/README)
  - Workstation core **v3.0** from `3587315a` (`docs/design/cores/workstation/**`, `demo/workstation/**`)
  - Clay proof plan from `b45a79e6` (receipt: already present via e0aa093f; papers already on `research/reference`)
  - Workshop core proposal from `1534052c` (`docs/design/cores/workshop/**`)
  - Template grammar from `e17d55c7`
  - Stage core reviews `4bd0ff66` + stage HTML cores `06a75717`
  - #41 WM research copies from `8827b915` (PR left open)
  - #38 wf-work docs copies from `180d292a` (PR left open; no Rust/`wf` product rewrite)
- **Remaining MINE set:** all **127** survey MINE branches processed (priority + rest log). Rest log: {'SKIP_DONE': 8, 'COMMITTED': 119}.
- Pass close-out **record only** on recovery: `90.50.10.0418` and `90.50.10.0427` → withdrawn-abandoned (Director abandoned Dec 12, 2026).
- Research papers: not pushed to `research/reference` (not in granted push list). Papers already on that shelf for Clay; other research paths mined onto `prima/recovery` under `research/` / `docs/` for later shelf move.

Commits on recovery since base: **129**.

## Conflicts

- Conflict notes: **58** under `docs/survey/conflicts/`.
- Rule used: first landed / preferred tip kept; later differing bytes recorded, **not resolved**.
- Notable: WM research tip differed on three stage2 files vs stage2-cores tip (Lock the Door, STAGE2-CORE-LIST, Sign-in and Writer) — kept stage2-cores landing.
- Do not resolve conflicts that touch a Director decision already made.

## Branch count

- Remotes **before** this cleanup push/delete: **448** (`git ls-remote --heads`).
- Planned adds: `prima/recovery`, `workstation`, `cursor/work-1`, `cursor/work-2`, `cursor/work-3`, `codex/work`, `claude/design`, `loading`, `return` (**9**).
- Planned deletes: remote `wf` + **274** firesale branches with no open PR (**275**).
- Remotes **after** push/delete: **182** (was 448; Δ -266).
- HOLD PR heads (#8, #9, #11–#65) **untouched**.

## Deletes

- List: `docs/survey/DELETED-BRANCHES.md` (full tip SHA each).
- Skim: every firesale delete candidate was survey **JUNK** or **SUPERSEDED** and had **no open PR**; MINE firesale retained because of HOLD PRs.
- `wf` deleted only after `workstation` created from tip `c5be1ad75d6b6878f2028abd28ae4d961748dd6e`.

## Opinions the Director still needs

- **ASSUME-BS-1…4** in `docs/survey/BRANCH-SET.md` (fixed names; empty cuts from prima/build; historical branches outside set).
- **ASSUME-WS-1 (t881u):** `workstation` starts from former **wf tip** `c5be1ad7…`, **not** from newer ws demo/design tips (`wstat` `3587315a`, template grammar `e17d55c7`). Those remain on `prima/recovery` until seated into the product branch.
- Whether mined `research/` paths on recovery should be bulk-copied to `research/reference` in a later Prima job.
- When/whether to fold `prima/recovery` design into `prima/build` (OP-SV-1: do **not** merge in this job).

## Assumptions made

0. Draft name  became  because  already exists (ASSUME-BS-5).

1. Granted push targets are `prima/recovery`, `workstation`, and the new empty working branches only — not `research/reference`, not `prima/build`, not `main`.
2. HOLD set includes #65 (survey PR); left alone.
3. Pass withdraw for 0418/0427 is **record-only** on recovery (does not rewrite `packs` log).
4. Firesale with open PRs are never deleted even if skim finds little new unique content beyond what was mined as copies.
5. Demo/grammar Python under `demo/workstation/` on recovery is design evidence, not the product `workstation` branch tip.

## Branch name `wf` in docs

See `docs/survey/WF-BRANCH-NAME-INDEX.md`. Old records **not** rewritten.

## Paths

- `docs/survey/BRANCH-SET.md`
- `docs/survey/DELETED-BRANCHES.md`
- `docs/survey/WF-BRANCH-NAME-INDEX.md`
- `docs/survey/RETURN.md` (this file)
- `docs/survey/pass-records/*`
- `docs/survey/conflicts/*`
- `docs/survey/mine-receipts/*`

## Tip

-  @ 
-  @ 
