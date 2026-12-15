# Stage 1 map

**Planner run:** CURSOR-STAGE1-PLANNER-01, 2026-12-09. Branch written: `gbtest/stage1-planner-2026-12-09`.

**Evidence pins (fetched this run):** `packs` `ed29c146`, `returns` `85aa65f2` (no `pages/` tree on this tip; live page logs read from `packs`), `workflow` `f8ae3863` (wf pin, D161), `prima/build` at branch base.

**What “Stage 1 done” means (newer wins):** Matthew adopted **goals G1–G7** (D131, `docs/plan/STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md`). That doc still points at **page 0498 / MVP section 4** as the walkthrough gate. The stage plan (`docs/design/STAGE-PLAN-90.50.10.md` §7, §11.9) still says every routed page **closed `passed`** plus door review — **tension** with G1–G7 scope; this map tracks both and marks G-links.

**In-flight (plan around; do not pack or edit):** Codex-2 **0424** (`codex-2/0424-01`), **0427** (`codex-2/0427-01`); Grok **0427** clock (`grok3/0427-local-clock-2026-12-08`), **0424** labels (`grok5/0424-board-labels-2026-12-08`).

| Address | Title (short) | Goal (face 01 / stage plan) | MVP met | Proof seen | Open passes | What is left | Depends on | Source |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 90.50.10.0400 | Band door | Stage goal line; lists band | partial | Door exists on `packs`; stage plan not seated on door face | none | Seat reviewed stage plan; hostile pass per roadmap | — | STAGE-PLAN §3; `packs` pages/0400 |
| 90.50.10.0403 | Address guard | Refuse invalid work addresses; system pages with ref | **yes** | Close passed packs log; code `d9110934` cited Nov status | none | w03 elevated at close (Windows `init_page_address`); confirm on pin if needed | — | STAGE-PLAN §10.2; `packs` log closes `{1: passed via elevate}` |
| 90.50.10.0404 | Design review line | t416u: returns name design files compared | **no** | Latest face 01 is **guard assert** pass (Nov 30); 05.05 closed passed for *that* goal only | **05.06** `pack` (issued) | Finish 05.06; original design-review MVP still needs a pass + `tests/lab_0404.rs` | 0403; 0701 harness | STAGE-PLAN §11.3; `packs` 05.06; BUILDER-BOARD |
| 90.50.10.0405 | (unused) | Windows tests → moved to lab | n/a | Slot unused per v5 | — | None unless Matthew reopens | — | STAGE-PLAN §13.5 |
| 90.50.10.0406 | Needs links both ways | wf writes reciprocal needs; verify flags one-way | **no** | Not initialized in wf | none | Init page; implement + lab trial | 0404; 0701 | STAGE-PLAN §13.5 |
| 90.50.10.0407 | Door type & contents | Band door lists pages and state | **no** | 05.01 **close failed** (lab trial carried) | none | Repack: finish `tests/lab_0407.rs` / page tests | 0403, 0406; 0701 | `packs` log close 1 failed |
| 90.50.10.0408 | Withdraw unclaimed pack | Prime withdraw at pack; claim refused | partial | 05.02–05.04 closed passed (board-related); withdraw MVP not re-proved on pin | **05.05** `pack` | Finish 05.05 withdrawn column; core withdraw MVP + `tests/lab_0408.rs` | 0406; 0423.05.04 chain (historical) | `packs` log; **G3** board |
| 90.50.10.0409 | Retire page | Retire with reason; refuse if open pass | **no** | Not on `packs` | none | Scope Q1; init after 0408 MVP | 0408 | STAGE1-STATUS Q1 |
| 90.50.10.0410 | (unused) | Security intake — parked | n/a | Unused per t424/D131 | — | After whole build | — | STAGE-PLAN §11.4 |
| 90.50.10.0411 | Runner starts page | `--grant-ref` on init when runner ≠ person | **no** | Not on `packs` | none | Init + build + lab trial | cmd.rs queue; 0701 | STAGE-PLAN §13.5 |
| 90.50.10.0412 | Runner records grant | Grant cites Matthew words file | **no** | Not on `packs` | none | Init + build + lab trial | 0411 | STAGE-PLAN §13.5 |
| 90.50.10.0413 | Work order view | Print 05.NN as one WORK-ORDER record | **no** | Not on `packs` | none | Build read-only view from log (**G5**) | 0701.05.01; render.rs slot | STAGE-PLAN §14; **G5** |
| 90.50.10.0414 | Builder in prompt | Pack names builder; wrong claim elevates | **no** | Not on `packs` | none | After 0404 template v4 | 0404, 0701 | STAGE-PLAN §15 |
| 90.50.10.0415 | Windows log folder sync | wf log dir sync on Windows | **yes** | 05.01 close **passed**; commit `0e7708d3` on returns path in log | none | On returns integration / pin move | — | `packs` log close 1 passed |
| 90.50.10.0416 | Windows e2e parity | `cargo test --test wf` on Windows + Linux | **no** | 05.01 close **failed**; carries Linux + 99th-pass timing | none | Repack follow-up | 0415; 0701 lab | `packs` log close 1 failed |
| 90.50.10.0417 | Publish pass views | (route extension) | **no** | Not on `packs` | none | Define + init | returns chain | STAGE1-STATUS |
| 90.50.10.0418 | Core seated-05 | seqaddr-core seated 05 body | **no** | **05.01 packed**, never claimed | **05.01** pack | Claim, build, check, close (**G4** slice) | 0423/0424 pin; M5 board | `packs` 05.01; **G4** |
| 90.50.10.0419 | Windows pack-check grep | Lab trial for grep form | **yes** | 05.02 close **passed** | none | — | 0701 | `packs` closes `{2: passed}` |
| 90.50.10.0420 | Dead lock recovery | (Codex Q2) | **no** | Not on `packs` | none | Later / scope | Matthew Q2 | STAGE1-STATUS |
| 90.50.10.0421 | wf seated-05 | (Codex Q3) | **no** | Not on `packs` | none | Later / scope | 0418 | STAGE1-STATUS |
| 90.50.10.0422 | Worker reports | wf pushes worker reports | **no** | Faces/init only; no pack | none | Claude track; not MVP blocker (t541u G8) | 0426/0425 | `packs` page only |
| 90.50.10.0423 | One worker per page | Lockout while worker holds page | partial | 05.07 close **passed** (close-who); **G1** test pin moves | **05.08** `pack` | Issue/claim/build/check **05.08** Prime-only close tests; prior passes not on live pin | 0407 grant history; 0408 | `packs` 05.08; **G1**, MVP §9 |
| 90.50.10.0424 | Book board | holder/step/next on book board (**G3**) | partial | 05.02 close **passed** (D151 pin); 05.03 at **check** (D152 labels) | **05.03** check | Codex-2: check/signoff/close 05.03; prove board labels | — **in-flight** | D151–D152; `packs` log |
| 90.50.10.0425 | Book Prime | Record Prime on `…0000` | **no** | Draft text only | none | Codex draft; blocks override without book Prime | 0424 | STAGE1-STATUS |
| 90.50.10.0426 | Split wf commands | Kernel + command groups, no behavior change | **no** | 05.01 **withdrawn** | none | M1 set-prime, repack golden 05.02 after 0424 | 0424, M1 | `packs` withdraw 1 |
| 90.50.10.0427 | Sign-in / punch clock | Local clock; who is on/off; pass state | **no** | 05.01 **return** on log (design draft) | **05.01** return | **Codex-2** owns design (D150); then build passes | After 0424 plan | D150; `packs` log — **in-flight** |
| 90.50.10.0497 | (unused) | Band lab slot retired | n/a | — | — | — | — | STAGE-PLAN §13.4 |
| 90.50.10.0498 | MVP tie-together | Section 4 acceptance + Matthew go | **no** | **Not initialized** | none | Faces 01/04, first seated pack (D130), full walkthrough (**G2**, **G4**) | G1–G7 foundations | MVP-GOAL-PROPOSAL §4; **G2** |
| 90.50.10.0700 | Lab band door | Lists labs | partial | Page on `packs`; drafts no passes | none | Keep face 01 lab list current | — | STAGE-PLAN §13.4 |
| 90.50.10.0701 | wf loop lab | Harness + per-page `tests/lab_*` | partial | 05.01 passed; 05.05 passed; several trials open/failed | trials for 0407, 0416, etc. | Close carried lab trials; unblocks work-page MVPs | 0403 closed | `packs` closes |
| 90.50.10.0702–0707 | Other labs | Grammar, storage, drift, reports, template fields, checker MVP | partial | Mixed passes; 0707 checker MVP rounds | varies | Finish open trials tied to stage pages | work pages | `packs` logs |
| 90.50.10.0430–0439 | GB sub-prime reserve | Grok Build trial (**draft only**) | n/a | Reservation only (D154) | — | Not Stage-1-done criteria | Matthew block pick | D154 |
| 90.50.10.0445–0449 | wf rewrite reserve | Design + change plan (**draft only**) | n/a | Design packs landed in wf **f8ae3863** (D161) | — | Not work-page MVP; informs G1 enforcement | D155 | D161; workflow REVIEW |

## G1–G7 coverage (required per D131)

| Goal | MVP / done test (summary) | Pages / proof | Status |
| --- | --- | --- | --- |
| **G1** wf trustworthy | Prime-only close/publish refusal; tests green ×2; pin on `workflow` | 0423.05.08; wf tests; pin **f8ae3863** | Pin **yes** (D161). 05.08 **open**. Test count **not re-run this run** |
| **G2** Real page pack→close | 0498 walkthrough | 0498 | **Not started** |
| **G3** Board holder/step/next | Book board during 0498 | 0424 (+ 0408/0427 board UX) | **Partial** — 05.02 passed; D152 05.03 in check |
| **G4** Seated-05 in use | 0498 pack seated with D130 | 0418, 0498 | **Not met** — D130 unused on a live pack |
| **G5** Work-order view | Read-only pass history from log | 0413 | **Not started** |
| **G6** Two templates | Pack + return templates w/ checks on face 02 | (no page yet) | **Not started** |
| **G7** Sub-prime one track | Codex-2 plan→build→check→Prime close | 0424, 0427 | **In flight** |

## Counts (route pages on `packs` + plan-only slots)

- **Routed Stage 1 work pages (0403–0427, 0498, unused 0405/0410/0497):** 28 addresses (25 active + 3 unused).
- **MVP met (`yes`):** **3** (0403, 0415, 0419) — strict page-local done-when; 0403 with elevated w03 caveat.
- **Partial:** **6+** (0404, 0408, 0423, 0424, 0701, 0700).
- **Not started / no:** remainder.

Model: Cursor (planner)