# Cloud branch audit — 2026-11-28 (t621u)

Who: Cursor-C, for Prima. Director Matthew John Fisher approved deleting the four `cloud/*` branches if they are stale and nothing important would be lost. This audit classifies unique content, salvages KEEP files, and leaves deletion to Prima.

This agent did **not** delete or modify any `cloud/*` branch, `prima/build`, `returns`, `packs`, or `main`.

Base compared against: `origin/prima/build`, `origin/returns`, `origin/packs`.
Command used for unique commits: `git log --oneline origin/<b> --not origin/prima/build origin/returns origin/packs`.

---

## Master workbook branch

**Branch: `packs`**

Why, with evidence from `docs/MASTER-DIRECTORY.md` on `prima/build`:

1. Section 3 (`packs`) states published page packs live under `pages/`, and `pages/<page>/` holds face files `00`–`08` plus `log.jsonl`, with pass folders under `05.xx/`.
2. Section 3 (`prima/build`) states `reports/`, `labs/`, and `pages/` are **not** on `prima/build`. `books/` holds `.book` / `.jsonl` logs, not page face folders. `kernel/` holds seed axiom/sample books, not the `90.50.10.*` work pages.
3. Section 3 (`returns`) holds wf kit, labs, and reports — not the published `pages/<page>/` face tree.
4. Section 4: "Where are published packs? Branch `packs` → `pages/.`"

Salvage branch `cleanup/cloud-salvage-2026-11-28` was created from `origin/packs` (`c697e035`). KEEP design drafts for pages that already have newer published faces on `packs` went under `pages/<page>/archive/design-drafts/`. KEEP drafts for pages never published on `packs` (0413, 0414, 0417) kept their original `docs/design/drafts/` paths. Trial and stage notes kept `docs/` paths.

---

## Open pull request `refs/pull/1/head`

Tip SHA: `b11becea2ae594c06481c076f5f6c775254ed2a0` — **identical** to `origin/cloud/test`. Same unique commit and same KEEP/DROP classification as `cloud/test` below. No separate salvage.

---

## `cloud/design` (tip `e46126ec`, 2026-11-23)

### Unique commits

| SHA | Subject |
| --- | --- |
| `e46126ec9cab3190b89be7efe9ff0aceb719f247` | design: t511 seats face 05; blank limits are 0 |
| `82b31b73a9842bf3d54bba173676ac0223b557a7` | State how wf runs checks on Windows and a safe grep form. |
| `5aa8cf3bd070af9762ad18ec95fe36e341275884` | design: research loop follows t509, band 0900 and a limited pack |
| `2ddf315a792a58fe2721dbb7044ec5cb43041bfc` | design: research loop draft from t506u, t507u, and t508u |
| `35a3f18a2aa34ccdaf048a3a6b3a551808778213` | Note the Windows check-command quoting bug. |
| `d399dcbdf380acc462114e5d47358f03d081fdba` | design: redraw 0413 and 0414, add 0417 for the packs update |
| `799a984c721ca472c845879545fe2882fd842cdf` | design: page 90.50.10.0405, the five Windows test failures |
| `025ef967ddf7ed568cc3c0d5cefdc1eec9eef7d4` | design: page 90.50.10.0415, Windows log folder sync |

### KEEP / DROP (unique tip files)

| Path | Class | Reason |
| --- | --- | --- |
| `docs/design/drafts/90.50.10.0413/*` (7 files) | KEEP | Work-page face/pack drafts; nowhere on live branches; Director called out 0413 |
| `docs/design/drafts/90.50.10.0414/*` (7 files) | KEEP | Same for 0414 |
| `docs/design/drafts/90.50.10.0417/*` (7 files) | KEEP | Packs-update page design; nowhere on live branches |
| `docs/design/drafts/STAGE-PLAN-s17.md` | KEEP | Design decision note (t461u–t463u, 0413/0414/0416/0417) |
| `docs/design/STAGE-PLAN-90.50.10.md` section 16 only | KEEP | v8 0415 plan text missing from live STAGE-PLAN; saved as extracted note (not full file) |
| `docs/design/drafts/90.50.10.0415/*` | KEEP | Design drafts; live `packs` has newer published faces → archived under page |
| `docs/design/drafts/90.50.10.0405/*` (faces/pack) | DROP | Address parked; job moved to 0416; superseded |
| `docs/design/drafts/DIRECTOR-WORDS-t506-t511.md` | DROP | Same blob already on `prima/build` |
| `docs/design/drafts/RESEARCH-LOOP.md` | DROP | Same blob already on `prima/build` |
| `docs/design/drafts/SEATED-05-PROPOSAL.md` | DROP | Same blob already on `prima/build` |
| `docs/design/drafts/WF-WINDOWS-QUOTING.md` | DROP | Same blob already on `prima/build` |
| `docs/design/drafts/DIRECTOR-WORDS-t506-t509.md` | DROP | Renamed away at tip; content folded into t506-t511 on `prima/build` |
| Full `docs/design/STAGE-PLAN-90.50.10.md` tip blob | DROP | Older base than `prima/build` tip; only section 16 was unique |

### Where KEEP went

| Source | Salvage destination |
| --- | --- |
| `docs/design/drafts/90.50.10.0413/*` | same path |
| `docs/design/drafts/90.50.10.0414/*` | same path |
| `docs/design/drafts/90.50.10.0417/*` | same path |
| `docs/design/drafts/STAGE-PLAN-s17.md` | same path |
| STAGE-PLAN section 16 | `docs/design/drafts/STAGE-PLAN-90.50.10-v8-section16-from-cloud-design.md` |
| `docs/design/drafts/90.50.10.0415/*` | `pages/90.50.10.0415/archive/design-drafts/` (from `cloud/pack` tip; newer COMMANDS/face06 than design) |

**SAFE TO DELETE: yes** — unique KEEP content is on `cleanup/cloud-salvage-2026-11-28`; remaining unique files are duplicates or superseded parked drafts.

---

## `cloud/pack` (tip `27e575e4`, 2026-11-23)

### Unique commits

| SHA | Subject |
| --- | --- |
| `27e575e4295e0e253f7d7a1c2e2086ede660c61e` | Hold the 0404 and 0415 lab trials, and move the Windows pack to 0416. |
| `9bb77e967193b253c68af08366c6d47ad0cde815` | Add the held 0405 pack for the Windows test failures. |
| `5cc3ad2ad69d10fb5910044a1d85cf0fa2ecd975` | Add scratch drafts for wave 4 pages 0407 and 0408. |
| `f4fc8d7911595bcd067f2294b4acc296af2e993a` | Record the 0404 refresh and the 0415 grant note. |
| `025ef967ddf7ed568cc3c0d5cefdc1eec9eef7d4` | design: page 90.50.10.0415, Windows log folder sync (shared with cloud/design) |

### KEEP / DROP (unique tip files)

| Path | Class | Reason |
| --- | --- | --- |
| `docs/design/drafts/90.50.10.0416/*` (5 files) | KEEP | Design drafts for Windows failures page; live packs faces are newer → archive |
| `docs/design/drafts/90.50.10.0415/*` (pack tip) | KEEP | Newer than design tip for COMMANDS + face06; archive under 0415 |
| `docs/design/drafts/90.50.10.0701/*` (5 files) | KEEP | Lab trial packs 05.02/05.03 + faces; not on live design drafts → archive under 0701 |
| `docs/design/drafts/90.50.10/FINAL-0404-face*.txt`, `FINAL-PACK-0404-05.01.txt`, `PACK-NOTE-0404-0415.md` | KEEP | Face/pack texts and pack note absent from `prima/build`; packs has newer live 0404 → archive |
| `docs/design/drafts/90.50.10.0405/DROPPED.md` | KEEP | Decision record that 0405 was dropped for 0416 |
| `docs/design/drafts/90.50.10.0405/PRIMA-RULINGS.md` | KEEP | Prima rulings applied to the held 0405 pack |
| `docs/design/drafts/90.50.10.0405/` faces/pack/check | DROP | Parked/superseded; DROPPED.md says not published |
| `docs/design/drafts/90.50.10.0407/*` | DROP | Commit labels scratch; page published on `packs` |
| `docs/design/drafts/90.50.10.0408/*` | DROP | Same |
| `docs/design/drafts/90.50.10/PREP-WAVE3-TRIALS.md` | DROP | Scratch prep note |
| `docs/design/drafts/90.50.10/PREP-WAVE4-0407-0408.md` | DROP | Scratch prep note |
| `docs/design/drafts/90.50.10/PACK-0404-v3.md` | DROP | Divergent older edit; `prima/build` already has PACK-0404-v3.md |
| `docs/design/drafts/90.50.10/RELEASE-CHECK-0404-v3.md` | DROP | Same |
| `docs/design/STAGE-PLAN-90.50.10.md` | DROP | Same handling as cloud/design (section 16 extracted once) |

### Where KEEP went

| Source | Salvage destination |
| --- | --- |
| `…/90.50.10.0416/*` | `pages/90.50.10.0416/archive/design-drafts/` |
| `…/90.50.10.0415/*` | `pages/90.50.10.0415/archive/design-drafts/` |
| `…/90.50.10.0701/*` | `pages/90.50.10.0701/archive/design-drafts/` |
| `…/90.50.10/FINAL-0404-*`, `PACK-NOTE-0404-0415.md` | `pages/90.50.10.0404/archive/design-drafts/` |
| `…/90.50.10.0405/DROPPED.md`, `PRIMA-RULINGS.md` | same `docs/design/drafts/90.50.10.0405/` paths |

**SAFE TO DELETE: yes** — KEEP content salvaged; remainder is scratch, parked 0405 faces, or superseded by published packs / `prima/build`.

---

## `cloud/pack-probe` (tip `4f080e7e`, 2026-11-19)

### Unique commits

| SHA | Subject |
| --- | --- |
| `4f080e7e6b0653ac229dcbf041eb6aaa8da76adb` | Add a push test file for packer readiness. |

### KEEP / DROP

| Path | Class | Reason |
| --- | --- | --- |
| `probe/README.md` | DROP | Push-test probe only ("This is a push test.") |

Note: the branch also carries an early `pages/` snapshot. Those commits are ancestors already covered by comparing tip files: every pack-probe `pages/` path exists on live `packs` (0 only-on-probe paths). Where blobs differ (25 files under 0700–0703), live `packs` is newer/richer (341 page files vs 96). No KEEP from that snapshot.

**SAFE TO DELETE: yes** — only unique tip file is a probe; page snapshot superseded by `packs`.

---

## `cloud/test` (tip `b11becea`, 2026-11-19)

### Unique commits

| SHA | Subject |
| --- | --- |
| `b11becea2ae594c06481c076f5f6c775254ed2a0` | trial: hostile pass of the work order pages 0413 and 0414 |

### KEEP / DROP

| Path | Class | Reason |
| --- | --- | --- |
| `docs/trial/TRIAL-WORK-ORDER-1.md` | KEEP | Hostile-pass trial result for work pages 0413 and 0414; not on live branches |

Note: the branch tree is large (~601 files), but only this one path is introduced by the unique commit. Other tree content is reachable from live branches via shared history.

### Where KEEP went

| Source | Salvage destination |
| --- | --- |
| `docs/trial/TRIAL-WORK-ORDER-1.md` | same path |

**SAFE TO DELETE: yes** — trial result salvaged; no other unique tip content.

---

## Secrets

No KEEP candidate looked like a secret store. Paths whose names mention secrets/tokens on cloud trees (`docs/design/agents-pieces/11-secrets.md`, a screenshot filename containing "token") were **not** in unique commits and were not opened or copied. Name-only note for Prima.

---

## Salvage summary

| Item | Detail |
| --- | --- |
| Branch | `cleanup/cloud-salvage-2026-11-28` |
| Based on | `packs` @ `c697e035` |
| KEEP highlights | 0413, 0414, 0417 drafts; TRIAL-WORK-ORDER-1; STAGE-PLAN-s17; section-16 note; 0415/0416/0404/0701 archives; 0405 DROPPED + PRIMA-RULINGS |

### SAFE TO DELETE verdicts

| Branch | Verdict |
| --- | --- |
| `cloud/design` | **yes** — KEEP salvaged |
| `cloud/pack` | **yes** — KEEP salvaged |
| `cloud/pack-probe` | **yes** — probe only; pages superseded |
| `cloud/test` | **yes** — trial salvaged |
| `refs/pull/1/head` | same tip as `cloud/test`; no separate branch action |
