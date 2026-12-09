# CURSOR-S1-FRAMING-01 — REPORT

**Run:** CURSOR-S1-FRAMING-01 (S1-SET-16 + S1-SET-17)  
**Sub-lead:** Cursor (sub-lead)  
**wf pin:** `workflow` @ `f8ae3863`  
**Ended (CST):** 2026-12-09 10:54:19 CST  

## For Matthew

| Item | Result |
| --- | --- |
| **What was built** | Template book **00.00.02** pages **PACK** (`90.50.00.0201`) and **RETURN** (`90.50.00.0202`) with face **02** field/check cards + checklists; page **0498** face **01** (MVP-aligned), face **04** (your why), face **06** note; pass **05.01** issued with template **5**, light tier; builder witness `docs/plan/s1-framing-01/LOOP-01.md` on branch `pass/90.50.10.0498.05.01`. |
| **0498 first pass** | **Returned** (seq **34**, commit `6aede47…` on `pass/90.50.10.0498.05.01`). Stopped before check per plan. |
| **Needs you** | (1) **`publish-pack` to `packs` is blocked** on this VM: `git remote get-url origin` embeds the Cloud Agent credential into `BUILDER-PROMPT.md`, and GitHub push protection rejects the publish commit (see Friction). 0498 page log + seated `05.01` on `packs` are **not** on GitHub yet; the loop is proven locally and the **pass branch is pushed**. (2) **Face 06**: D156 grants sub-lead 06 notes in-grant, but wf still refuses `face-write 06` as Cursor — we used **Prima proxy** (t812u). (3) **0424 / 0427**: board and clock not required for this pass; gap noted for shop visibility during walkthrough. |

## S1-SET-16 — G6 templates (on `packs`)

| Page | Role | Face 02 |
| --- | --- | --- |
| `pages/90.50.00.0201/` | PACK template (book **00.00.02**) | Field/check table for template **5** `PACK.md` / `PROMPT.md` + checklist for judging 0498 pack |
| `pages/90.50.00.0202/` | RETURN template | Field/check table for template **5** return + checklist for judging 0498 return |

**Packs commits:** `5204d60` (template pages), `3c34c2c` (door assign-set).

## S1-SET-17 — 0498 faces and pass 05.01

**Faces (local kit `/tmp/wf-framing-01`, log head `3d1028da…`):**

- **01** — Goal + Done-when aligned to MVP §4 (criteria 1, 3, 4, 7) and framing spine through return.
- **04** — `goals` section for you (plain language); `responses` empty.
- **06** — Pass 05.01 note (witness doc; stops at returned). Written via **Prima proxy** (D156 / t812u).

**Pass 05.01 (template 5, D130 seated shape locally):**

| Step | Actor | Log |
| --- | --- | --- |
| draft / pack | Cursor (delegate) | seq 27–29 |
| issue | Cursor | seq 30, pack hash `e47eadb32df9…` |
| publish-pack | Cursor | **push failed** (credential in publish commit; see Friction) |
| claim | Cursor-Builder-1 | seq 33 |
| return | Cursor-Builder-1 | seq 34, return hash `d47b91e7…` |

**Pack hash:** `e47eadb32df9c643bae7de4a59f080f74787951ad7e71e2e6a6841426966fc11`  
**Return commit:** `6aede47feafd0d2ff458b2e11afc1f5a6ddc971d`  
**Pass branch (pushed):** `pass/90.50.10.0498.05.01`

## Why-first return (w01)

- **why:** Matthew needs a readable witness for MVP §4 criterion 3 without touching src.
- **did:** `docs/plan/s1-framing-01/LOOP-01.md` with seven hand steps and pack hash.
- **issues:** none

## Friction with wf

| # | Step | What happened | What should happen | Decision |
| --- | --- | --- | --- | --- |
| F-publish | `publish-pack` | GitHub **push protection** rejects commit: `BUILDER-PROMPT.md` + pack log `remote` contain an installation credential from `git remote get-url origin` on the Cloud Agent VM. | Pack records a **public** clone URL (or placeholder) in sealed artifacts; publish succeeds on `packs`. | D156, axiom 7; safety rules |
| F2 | `face-write 06` as Cursor | Refused: only Prime. | Sub-lead may write **06** in-set (Prima ruling). | D156 |
| F3 | assign-set | Door prime is `prima` (lowercase); `assign-set` must use `--as prima`, not `Prima`. | Doc band-door recipe. | D156 |
| F4 | draft `outcome` | First draft without `outcome` refused at pack. | Clear required-field hint at draft. | — |
| F5 | `repo: Workshop` | `commit … not found in ./Workshop`. | Document `repo: .` for kit-root runs. | F3 sublead test |
| F6 | `git reset` on `packs` | Lost in-progress page-set until re-`assign-set`. | Caution in scratch recipes. | — |

## Ready for check (independent checker)

| Field | Value |
| --- | --- |
| Return file (in commit) | `.workshop/returns/90.50.10.0498.05.01.md` @ `6aede47feafd0d2ff458b2e11afc1f5a6ddc971d` on `pass/90.50.10.0498.05.01` |
| Check tier | **light** (docs-only may-touch) |
| Checks line | `true` |
| Template checklists | `pages/90.50.00.0201/02.md` (PACK), `pages/90.50.00.0202/02.md` (RETURN) on `packs` @ `5204d60` |
| wf command (not run here) | `wf check 90.50.10.0498 1 --as <checker-not-builder>` |

## Walkthrough for Matthew

1. Clone `packs` and build wf @ `f8ae3863` (`CARGO_TARGET_DIR=target-builder cargo build --release`).
2. Confirm door assign-set names **Cursor** on `90.50.10.0400` (`pages/90.50.10.0400/log.jsonl` @ `3c34c2c`).
3. Intake or copy local `pages/90.50.10.0498` log through **return** (or wait until `publish-pack` lands on `packs` after the credential fix).
4. `wf status 90.50.10.0498` — expect pass **05.01** at **return**, next **check**.
5. Fetch `pass/90.50.10.0498.05.01`, read `docs/plan/s1-framing-01/LOOP-01.md` and the return file; compare to template face **02** checklists on `90.50.00.0201` / `0202`.
6. Checker runs `wf check 90.50.10.0498 1`; you sign off and close (Prime-only).

## Requests to Prime

1. **Unblock `publish-pack`:** wf should not seal credential-bearing `remote` URLs from Cloud Agent git (pack-time fix or environment recipe).
2. **Seat F2:** allow set sub-lead `face-write 06` in-grant, or keep proxy rule documented.
3. **Push 0498 log** to `packs` after a clean repack or approved publish path.

Model: Cursor (sub-lead)