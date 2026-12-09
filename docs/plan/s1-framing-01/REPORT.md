# CURSOR-S1-FRAMING-01 — REPORT

**Run:** CURSOR-S1-FRAMING-01 (S1-SET-16 + S1-SET-17)  
**Sub-lead:** Cursor (sub-lead)  
**wf pin:** `workflow` @ `f8ae3863`  
**Ended (CST):** 2026-12-09 10:57:32 CST  

## For Matthew

| Item | Result |
| --- | --- |
| **What was built** | Template book **00.00.02** on `packs`: **PACK** `90.50.00.0201`, **RETURN** `90.50.00.0202` (face **02** field/check cards). **0498** faces **01**, **04**, **06** (06 via Prima proxy). Pass **05.01** template **5**, light tier; witness `LOOP-01.md` on `pass/90.50.10.0498.05.01`. |
| **0498 first pass** | **Returned** on GitHub `packs` (log seq **29**, head `62770df61949` @ `148d5dd`). Stopped before check. |
| **Needs you** | Read-only: watch status/board and the records below. **Checker** runs `wf check`; **Prima** signs off and closes. **0424 / 0427** shop views may lag this pass (not blocking). |

**Voided run (never pushed):** local seq 27–34 and credential-bearing publish attempts were discarded. Remote pass branch from that run (`6aede47…`) was deleted and replaced; clean pass head is `a51abb94730b…`.

## Scratch + `packs` recipe (environment)

1. Clone `packs`; set `remote.origin.url` to `https://github.com/Amalgamour/Workshop.git` only (no credential in the URL).
2. Before **every `wf` command** that drafts/packs/publishes, export `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_SYSTEM=/dev/null` so global `url.*.insteadOf` rules do not embed VM credentials in sealed `remote` / `BUILDER-PROMPT.md`. Keep auth in the VM **git credential helper** (configured globally on this agent; location only — value never stored in repo or report).
3. Set **local** `user.name` / `user.email` on the kit (publish-pack commits need identity when global config is off).
4. **`assign-set` on band door:** use `--as prima` (lowercase), not `Prima`.
5. **Draft field `repo:`** use `.` when the kit root is the repo (not `Workshop` as a subdirectory).
6. Before **every push**, scan outgoing commits for credential markers (Prima safety grep on each commit in `origin/packs..HEAD`; stop on any hit).

## S1-SET-16 — G6 templates (on `packs`)

| Page | Role |
| --- | --- |
| `pages/90.50.00.0201/` | PACK template (book **00.00.02**) |
| `pages/90.50.00.0202/` | RETURN template |

**Packs commits:** `5204d60` (templates), `3c34c2c` (door assign-set).

## S1-SET-17 — 0498 pass 05.01 (on GitHub `packs` @ `148d5dd`)

| Step | Actor | Log seq |
| --- | --- | --- |
| draft / pack | Cursor | 22–24 |
| issue | Cursor | 25 |
| publish-pack | Cursor | commit `f7e9848` on `packs` |
| claim | Cursor-Builder-1 | 28 |
| return | Cursor-Builder-1 | 29 |

| Field | Value |
| --- | --- |
| **Pack hash** | `d1c701eac595bb359e1ae12c6227430101a4787d9b103919588a3f7cf8881fe3` |
| **Return commit** | `a51abb94730b1f8f3d1343580cc6cd545c3eb883` on `pass/90.50.10.0498.05.01` |
| **Log head (`packs`)** | `148d5dd05f15abee01a9bea573c20d23bcba31cb` (30 entries; last seq 30 release) |

## Why-first return (w01)

- **why:** Matthew needs a readable witness for MVP §4 criterion 3 without touching src.
- **did:** `docs/plan/s1-framing-01/LOOP-01.md` with seven hand steps and pack hash.
- **issues:** none

## Friction with wf

| # | Step | What happened | What should happen | Decision |
| --- | --- | --- | --- | --- |
| F-publish | pack / publish | Global git `insteadOf` rewrote URLs with VM credential into sealed artifacts; fixed by env isolation (recipe above). | Public URL only in pack artifacts. | Prima ruling 2026-12-09 |
| F2 | `face-write 06` as Cursor | Code refuses; used Prima proxy. | Sub-lead 06 in-grant when seated. | D156 |
| F3 | `assign-set` | `--as Prima` refused; door prime is `prima`. | Use `--as prima` on band door. | D156 |
| F5 | `repo: Workshop` | Wrong tree path at pack. | `repo: .` for kit-root scratch. | Recipe |
| F-git | publish-pack | With env isolation, `git user.*` required locally for publish commit. | Document local identity on scratch kit. | Env |

## Ready for check

| Field | Value |
| --- | --- |
| Page log | `pages/90.50.10.0498/log.jsonl` on `packs` @ `148d5dd` |
| Return file | `.workshop/returns/90.50.10.0498.05.01.md` in commit `a51abb94730b…` |
| Check tier | **light** |
| Checks line | `true` |
| Template checklists | `pages/90.50.00.0201/02.md`, `pages/90.50.00.0202/02.md` |
| Checker command | `wf check 90.50.10.0498 1 --as <independent-checker>` |

## Walkthrough for Matthew (read-only)

You do not need to run wf for this pass to keep moving.

1. Open **`packs`** @ `148d5dd`: page `90.50.10.0498` — log shows pass **05.01** at **return** (seq 29).
2. Open branch **`pass/90.50.10.0498.05.01`** @ `a51abb9`: read `docs/plan/s1-framing-01/LOOP-01.md` and `.workshop/returns/90.50.10.0498.05.01.md`.
3. Optional: compare pack/return to template face **02** on `90.50.00.0201` / `0202`.
4. **Checker** (not the builder) runs `wf check` on a kit checkout; **Prima** signs off and closes.

## Prime rulings applied

- F-publish: environment-only fix; wf pin unchanged @ `f8ae3863`.
- Voided credential-bearing local state; redo from `packs`.
- F2: face **06** via Prima proxy (approved).

Model: Cursor (sub-lead)