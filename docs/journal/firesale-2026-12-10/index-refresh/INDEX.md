# Firesale index refresh — 2026-12-10

**Checker:** Cursor (checker), report for Prima and Matthew (Director).
**Prior index:** `firesale/index-2026-12-10` @ `4dd4d3b60c193107f0c90b193f27d2de3c5ffcf3`.
**This branch:** `firesale/index-refresh-2026-12-10` (pushed after this file is written).
**Remote `firesale/*` heads indexed:** **46** (`git ls-remote origin 'refs/heads/firesale/*'`, fetched 2026-12-10 UTC).
**Trial work only.** Nothing indexed here is merged or seated.

## Standing catches

| Catch | Verdict |
|-------|---------|
| **Stage 2 = Workshop Manager; lock the door later** | Confirmed across Stage 2 plan, walk, stale-lock, and WM spikes. Lock-the-door is a **later unnamed stage**, not Stage 2. |
| **`firesale/doc-audit-2026-12-10` touches v17 copy** | Confirmed: `docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` — **two lineage links** repointed to `docs/design/` v4 paths. Canonical `docs/design/` v17 is untouched. **Do not merge; do not carry v17 edit forward.** |
| **Parked questions** | Overnight `parked-questions` lists open Director questions only; **not decisions**. |

## Delta vs `firesale/index-2026-12-10`

- **Earlier inventory count:** 20 branches; **actual on origin now:** 46 (this refresh does not include itself until pushed).
- **Earlier omission:** claimed `firesale/wm-board-spike-2026-12-10` and `firesale/storage-crash-tests-2026-12-10` were not on origin — **both were pushed** (tips `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` and `307c75fd60f25a8d207b885b1616dc33a36b7edf`).
- **Tips on the original 20 rows:** still match `git ls-remote` — **no wrong SHAs** in the first index for branches it listed.
- **New since that index (26 branches):**
  - `firesale/book-page-kinds-compare-2026-12-10` @ `3c216f3884ccc4c935ab4d9e42430bdcb3dcd2e4`
  - `firesale/book-setup-check-2026-12-10` @ `70aa8972a9370d19e167d6c6a7a94600016fb3b7`
  - `firesale/doc-audit-v17-2026-12-10` @ `6e0cd4643bb05e41585de27afa2e1d5ff1f61876`
  - `firesale/morning-reading-2026-12-10` @ `0bc0ad20a19c926e83ed4916209c9ba61c809eea`
  - `firesale/newcomer-howto-check-2026-12-10` @ `51419142fceb9699165b0f985b2558b0aa0f9871`
  - `firesale/night-summary-2026-12-10` @ `006cb6f989dc2d5082d703fdfe2805aa5b5edcd9`
  - `firesale/parked-questions-2026-12-10` @ `2b235892b323e722d77302592225eb0f833896a2`
  - `firesale/pong-review-2026-12-10` @ `ab4fc4c1b327f5f86cabd7cafed98ba0e272c8ec`
  - `firesale/research-wording-2026-12-10` @ `6e6649188c8989e57d8af2877d273fd71e7c71fd`
  - `firesale/signin-framing-2026-12-10` @ `b1911e5b2ee65c37d300d1625cba8406be31834b`
  - `firesale/stage2-walk-2026-12-10` @ `6dd9e8b2ca0851c681bde851e54295d47e4336a1`
  - `firesale/stage2-walk-check-2026-12-10` @ `548828b00ede5358200a0ee405d151d841ece708`
  - `firesale/stage2-work-orders-check-2026-12-10` @ `102b6d317772387ad3ebc7a0683a157b3939e49e`
  - `firesale/stage3-framing-check-2026-12-10` @ `dbba9e1f4a5886be77c99a16b2a37a72469177cb`
  - `firesale/stage4-5-framing-check-2026-12-10` @ `89060c4d85f6b03e7b90d0329426f63f8151a405`
  - `firesale/stage6-9-framing-check-2026-12-10` @ `fcfe8ec28ab54d599212aac4849a359258714042`
  - `firesale/stale-lock-proposals-2026-12-10` @ `6845b97bd24e307b52cca941cf538715ea2102d8`
  - `firesale/storage-crash-tests-2026-12-10` @ `307c75fd60f25a8d207b885b1616dc33a36b7edf`
  - `firesale/wf-board-fields-2026-12-10` @ `e641b2a2f4c7e766845969a9a5b42a8debd3fd1d`
  - `firesale/wf-board-fields-check-2026-12-10` @ `bbdddea4d6e1dda83a75feb59020a108caee9dde`
  - `firesale/wf-hostile-groups-2026-12-10` @ `182ed55a4494b73076355fce52c91467c58efd63`
  - `firesale/wf-map-check-2026-12-10` @ `0325e76055b7ac1b92a09a1de6376f2c5f68687a`
  - `firesale/why-collector-review-2026-12-10` @ `db038b2e688f304b8f41a405083fcf02f1b9bd4d`
  - `firesale/wm-board-review-2026-12-10` @ `82142e7393dd7570abe439b979bccc2e179828f7`
  - `firesale/wm-board-spike-2026-12-10` @ `f1a70ad969c9a7c1f9a684422a7401d1dc723a28`
- **Stale counts inside other trial reports (not fixed here):** `firesale/night-summary-2026-12-10` cites tip `bc348c87…` and 37 branches (actual tip `006cb6f989dc2d5082d703fdfe2805aa5b5edcd9`, {count} heads); `firesale/parked-questions-2026-12-10` cites 31 heads.

## How to read each row

- **Tip** — full `git ls-remote` / fetch head.
- **Delta vs parent** — file adds/changes from merge-base with the named session branch (`cursor/stage2-cores-2026-12-09` @ `06a75717687a097686251e6c04cec28207bdae7b`, `cursor/wf-work-session-2026-12-09` @ `180d292ad50fed8731697539d3bbaed93e930c5f`, or `cursor/wm-research-2026-12-09` @ `a89b8474…`, or `prima/build` @ `97c6309af4b7995376455df3591ea1a86e78a019`) unless a stacked parent is noted.
- **Summary** — one plain sentence from the branch report.

## Branch inventory

| Branch | Tip | Delta vs parent | Summary |
|--------|-----|-----------------|--------|
| `firesale/book-page-kinds-compare-2026-12-10` | `3c216f3884ccc4c935ab4d9e42430bdcb3dcd2e4` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: book-page-kinds-compare, page-kinds (2 paths) | This document cross-compares the two designer proposals and notes how their disagreements relate to the two checker passes and to **recorded rulings** supplied for this fire-sale (listed below). It does not seat law. |
| `firesale/book-setup-2026-12-10` | `8b673f9af325a503ca6c347d83124ef1b42dc004` | stage2-cores a89b8474ad6b65a7fa879d462f05640fdb624026; journal: book-setup; wm-research copy (5 files) | Workshop keeps two books side by side. |
| `firesale/book-setup-check-2026-12-10` | `70aa8972a9370d19e167d6c6a7a94600016fb3b7` | stage2-cores a89b8474ad6b65a7fa879d462f05640fdb624026; journal: book-setup, book-setup-check (2 paths); wm-research copy (5 files) | This report compares the walk-through to **recorded rulings** supplied for the overnight fire-sale. It does not re-litigate seated law. The walk-through itself is marked **proposal, not seated** — that status is consistent with this check. |
| `firesale/doc-audit-2026-12-10` | `277737fbf4fe1a4acd38cecb176cb2aa2651ba8a` | stage2-cores 97c6309af4b7995376455df3591ea1a86e78a019; **Do not merge.** Trial branch edits the Gemini-pack **v17 copy** (two lineage links to v4 design paths) plus kernel workflow draft link fix and `QUESTIONS-FOR-DIRECTOR.md`; do not carry the v17 edit forward. journal: doc-audit; scratch (14 files); kernel: kernel/00.00.00/00.00.00.0057.workflow-loop.01.draft.md; MOD v17 gemini-pack copy | What this pass did. It checked every markdown and html file for broken relative links and missing anchors, then checked branch names, pins, and commit ids against origin, then counted the words that drift (pack, ready, sub-lead, face numbers, band, book). One extra pass looked at… |
| `firesale/doc-audit-v17-2026-12-10` | `6e0cd4643bb05e41585de27afa2e1d5ff1f61876` | stage2-cores 97c6309af4b7995376455df3591ea1a86e78a019; **Do not merge** (inherits same v17 gemini-pack delta as `doc-audit`; adds v17-only inventory). journal: doc-audit, doc-audit-v17 (2 paths); scratch (14 files); kernel: kernel/00.00.00/00.00.00.0057.workflow-loop.01.draft.md; MOD v17 gemini-pack copy | Only one path whose name contains `WORKSHOP-CORE-DESIGN-v17` differs between `97c6309` and `277737fb`: |
| `firesale/index-2026-12-10` | `4dd4d3b60c193107f0c90b193f27d2de3c5ffcf3` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: index | Several wf-related branches (`newcomer-walkthrough`, `wf-hostile`, `wf-source-map`, `stage1-checklist`, `stage1-snags`) sit on **`cursor/wf-work-session-2026-12-09`** history (`180d292a` area). Their firesale work is journal-only; older commits on those branches contain wf code,… |
| `firesale/morning-reading-2026-12-10` | `0bc0ad20a19c926e83ed4916209c9ba61c809eea` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: morning-reading, stage2-plan (11 paths) | Prima queued this overnight. Cursor (checker) wrote this file. Report only. Nothing here opens a pass or changes a ruling. |
| `firesale/newcomer-howto-check-2026-12-10` | `51419142fceb9699165b0f985b2558b0aa0f9871` | wf-work-session 180d292ad50fed8731697539d3bbaed93e930c5f; journal: newcomer, newcomer-howto-check (42 paths) | The file is explicitly a **draft** (“proposed”, “does not replace `docs/plan/wf-work/HOWTO.md`”). It is **not** current authority for Matthew unless the Director adopts it. It is **much more complete** than the shipped HOWTO for the stuck points the walkthrough found, but it **ov… |
| `firesale/newcomer-walkthrough-2026-12-10` | `673e7029c95dcfafbe001810c418ac946140f7eb` | wf-work-session 180d292ad50fed8731697539d3bbaed93e930c5f; journal: newcomer (41 paths) | I played a newcomer who had only the HOWTO. I followed it on a clean checkout of `cursor/wf-work-session-2026-12-09` at `180d292a`, then compared every prompt to the stage2 designs and the decisions index, then reviewed the PowerShell scripts. No wf code was changed. The original… |
| `firesale/night-summary-2026-12-10` | `006cb6f989dc2d5082d703fdfe2805aa5b5edcd9` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: index, night-summary (2 paths) | Report only. Nothing here opens a pass, seats a page, or merges work. |
| `firesale/page-kinds-2026-12-10` | `3ef645d3bd966a2ae67126ca9dee59c6a1a55a19` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: page-kinds | When sources disagree, both are recorded in § Conflicts and in per-kind notes. Nothing here overrides a seated decision. |
| `firesale/page-kinds-check-2026-12-10` | `8dc5514544e469ef7b1b02a44cebea310df82eae` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: page-kinds, page-kinds-check (2 paths) | Recorded rulings for this pass are the bullet list in the checker brief (two books, `0000`, faces, checks, seated address, pass cycle, Stage 2 / lock-the-door, axioms desk placement, below-`0100` bands). Proposals in source material are not rulings. |
| `firesale/parked-questions-2026-12-10` | `2b235892b323e722d77302592225eb0f833896a2` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: index, parked-questions (2 paths) | These already settle topics that appear in overnight questions. They stay in this file for orientation only. |
| `firesale/pong-review-2026-12-10` | `ab4fc4c1b327f5f86cabd7cafed98ba0e272c8ec` | stage2-cores 97c6309af4b7995376455df3591ea1a86e78a019; journal: pong-review, pong-spike (3 paths); scratch (4 files) | state: overnight fire-sale review. Report only. Not a pack. Not a ruling. |
| `firesale/pong-spike-2026-12-10` | `c8602abefaeebf5905e7618cbfb83edaac575893` | stage2-cores 97c6309af4b7995376455df3591ea1a86e78a019; journal: pong-spike (2 paths); scratch (4 files) | state: practice notes. Not a pack. Not a ruling. |
| `firesale/research-wording-2026-12-10` | `6e6649188c8989e57d8af2877d273fd71e7c71fd` | stage2-cores a89b8474ad6b65a7fa879d462f05640fdb624026; journal: research-wording; wm-research copy (5 files) | This file is **report only**. Every replacement below is marked **Proposal (not applied)**. Research files were not changed. |
| `firesale/signin-framing-2026-12-10` | `b1911e5b2ee65c37d300d1625cba8406be31834b` | parent branch `firesale/wf-board-fields-2026-12-10` @ `e641b2a2f4c7e766845969a9a5b42a8debd3fd1d`; signin-framing/NOTE.md only (vs wf-board-fields tip) | Designer note only. No wf source, no spike edits, no implementation. Matthew is not asked to run commands. |
| `firesale/stage1-checklist-2026-12-10` | `b6084dcee20c2b53dfc9d6f8e9fa24bb8406ee71` | wf-work-session 180d292ad50fed8731697539d3bbaed93e930c5f; journal: stage1-checklist | - You need **Rust** (`cargo`) and **git** on PATH. |
| `firesale/stage1-snags-2026-12-10` | `259198184b0e4acddda891b5e9c617053615b624` | wf-work-session 180d292ad50fed8731697539d3bbaed93e930c5f; journal: newcomer, stage1-snags (42 paths) | - If Matthew follows **`stage1-checklist/CHECKLIST.md`** in **Windows PowerShell** (not Git Bash), sets **`WF_ROOT`** before `wf show`, and **stays inside the `wf work` prompts**, Stage 1 can complete. Transcripts on the newcomer branch show that path with sample answers. |
| `firesale/stage2-plan-2026-12-10` | `d132c9b4ad3c2c83accf3498264e295b40f9cd5e` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stage2-plan (10 paths) | This is the queued plan for Stage 2, the Workshop Manager. It is not a pack. No pass was opened. No lock was built. |
| `firesale/stage2-plan-check-2026-12-10` | `ea21577a54028fa050ddd20668e20344ac709905` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stage2-plan, stage2-plan-check (11 paths) | Plan branch read: `firesale/stage2-plan-2026-12-10` (tip `d132c9b4`). |
| `firesale/stage2-walk-2026-12-10` | `6dd9e8b2ca0851c681bde851e54295d47e4336a1` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stage2-walk, wm-board-spike (2 paths); scratch (25 files) | Audience: Matthew (Director). |
| `firesale/stage2-walk-check-2026-12-10` | `548828b00ede5358200a0ee405d151d841ece708` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stage2-walk, stage2-walk-check, wm-board-spike (3 paths); scratch (25 files) | Also read (not edited): `firesale/wm-board-spike-2026-12-10` (`wm-board-spike/REPORT.md`), `firesale/wm-board-review-2026-12-10` (`wm-board-review/REVIEW.md`), `firesale/stage2-work-orders-check-2026-12-10` (`stage2-work-orders-check/CHECK.md`). |
| `firesale/stage2-work-orders-check-2026-12-10` | `102b6d317772387ad3ebc7a0683a157b3939e49e` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stage2-plan, stage2-work-orders-check (11 paths) | Plan branch read (not edited): `firesale/stage2-plan-2026-12-10` at `d132c9b4`. |
| `firesale/stage3-framing-2026-12-10` | `c82f8be615812ae6ba50961ed3e0045eea256edd` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stage3-framing | Stage 3 is roadmap stage **“First proof”** (`docs/design/ROADMAP-2026-11-18.md` §3). It lives in page space **2000–2999** on the work book, using the same **N-digit band shape** as Stage 2 (N0 plan/docs, N4 dev, N7 labs; other hundreds TBD). |
| `firesale/stage3-framing-check-2026-12-10` | `dbba9e1f4a5886be77c99a16b2a37a72469177cb` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stage3-framing, stage3-framing-check (2 paths) | **Recorded decisions used as yardstick** (Matthew / seated notes cited elsewhere in repo): |
| `firesale/stage4-5-framing-2026-12-10` | `af646ef189d4f4067d6e23aa9edee8e98bc08b59` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stage4-5-framing | Both stages are **proposal, not seated** (`STAGE4-CORE-LIST.md`, `STAGE5-CORE-LIST.md`). Design cores are drawn; **execution passes (`05.NN`) are parked** until Matthew unparks (`S4-A2`, `S5-A2`). Drawings show *what* to prove later—not live enforcement. |
| `firesale/stage4-5-framing-check-2026-12-10` | `89060c4d85f6b03e7b90d0329426f63f8151a405` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stage4-5-framing, stage4-5-framing-check (2 paths) | `FRAMING.md` is a solid plain-words map of Stage 4/5 design cores and correctly surfaces the **Stage 2 lock vs Workshop Manager** conflict without picking a winner. Stage identity, page thousands, and N0/N4/N7 register numbers **match** `STAGE-PAGE-SPACES.md` §4 and the decided c… |
| `firesale/stage6-7-framing-2026-12-10` | `7bf921e9f6432be28a608eac088d3e243a657dc3` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stage6-7-framing | This document surveys framing only. It does not seat passes, harden locks, or specify art/sound. |
| `firesale/stage6-9-framing-check-2026-12-10` | `fcfe8ec28ab54d599212aac4849a359258714042` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stage6-7-framing, stage6-9-framing-check (2 paths) | Both framing surveys **match** the seated page-space map and stage names on the Stage 6–9 overview/register cores. They **correctly** carry Matthew’s 2026-12-09 Stage 2 reframe (Workshop Manager; lock the door later, stage unnamed) and **do not** seat passes or harden locks. **St… |
| `firesale/stage8-9-framing-2026-12-10` | `d26b07e1d46e118111f37754460608c136625a97` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stage8-9-framing | Stage 8 is the roadmap stage **“The whole Workshop.”** At a high level it aims to: |
| `firesale/stale-lock-proposals-2026-12-10` | `6845b97bd24e307b52cca941cf538715ea2102d8` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stale-lock-proposals, stale-lock-wording (2 paths) | These paths are **out of scope** for this firesale; list them only — **no proposed edits**: |
| `firesale/stale-lock-wording-2026-12-10` | `3903f1b7f26f988899d6c10173098b83446bbd0a` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: stale-lock-wording | Those journals **document** stale sources; one line on `stage3-framing` still **states** lock as Stage 2 work (hit **J-1** below). `stage4-5-framing` and `stage6-7-framing` echo roadmap / Stage 5 banner conflicts. `stage8-9-framing` reports no stale wording on Stage 8–9 core page… |
| `firesale/storage-crash-tests-2026-12-10` | `307c75fd60f25a8d207b885b1616dc33a36b7edf` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: storage-crash-tests, storage-research (10 paths) | Fire sale checker pass, 2026-12-10. Prima / Cursor checker for Matthew. |
| `firesale/storage-research-2026-12-10` | `ba2e84af75cc016658a675670aff84d3ea1b02e6` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: storage-research (6 paths) | Base: `cursor/stage2-cores-2026-12-09`. |
| `firesale/wf-board-fields-2026-12-10` | `e641b2a2f4c7e766845969a9a5b42a8debd3fd1d` | wf-work-session 180d292ad50fed8731697539d3bbaed93e930c5f; journal: wf-board-fields | Checker report only. No wf source edits. No spike edits. Stage 2 goal 4 framing: what must be read from wf records so the Workshop Manager board and sign-in can show the same facts wf already derives. |
| `firesale/wf-board-fields-check-2026-12-10` | `bbdddea4d6e1dda83a75feb59020a108caee9dde` | parent branch `firesale/wf-board-fields-2026-12-10` @ `e641b2a2f4c7e766845969a9a5b42a8debd3fd1d`; journal: wf-board-fields, wf-board-fields-check (2 paths) | Checker only. No wf source edits. No spike edits. No merge. Matthew is not asked to run commands. |
| `firesale/wf-hostile-2026-12-10` | `60a3c9422065966b5b02abac617026e5cd1fd618` | wf-work-session 180d292ad50fed8731697539d3bbaed93e930c5f; journal: wf-hostile (18 paths); wf: tests/firesale_hostile.rs | What I did. I built `wf` from `cursor/wf-work-session-2026-12-09`. I did not change `wf` source. I ran the test suite with a git identity and without one. I ran the HOWTO Linux loop twice (build, work, check, signoff, close). I then tried odd input, wrong actors, wrong order, cut… |
| `firesale/wf-hostile-groups-2026-12-10` | `182ed55a4494b73076355fce52c91467c58efd63` | wf-work-session 180d292ad50fed8731697539d3bbaed93e930c5f; journal: wf-hostile, wf-hostile-groups (19 paths); wf: tests/firesale_hostile.rs | Sources read (report only; no `wf` or `src` edits): |
| `firesale/wf-map-check-2026-12-10` | `0325e76055b7ac1b92a09a1de6376f2c5f68687a` | wf-work-session 180d292ad50fed8731697539d3bbaed93e930c5f; journal: wf-map, wf-map-check (3 paths) | Document checked: `docs/journal/firesale-2026-12-10/wf-map/WF-SOURCE-MAP.md` on `firesale/wf-source-map-2026-12-10` at `3d201190`. |
| `firesale/wf-source-map-2026-12-10` | `3d201190e368e4429230669a41dda45ef6e644a1` | wf-work-session 180d292ad50fed8731697539d3bbaed93e930c5f; journal: wf-map (2 paths) | This file tells you where each `wf` behavior lives, in plain words. You can change the tool yourself if you open the file named here. |
| `firesale/why-collector-2026-12-10` | `e154d06d43a13cd7a410e0ffbb589777f35c1bbf` | stage2-cores 97c6309af4b7995376455df3591ea1a86e78a019; journal: why-collector (2 paths); scratch (24 files) | State: design, not a ruling. By Prima's fire-sale worker, Thu Dec 10 2026. |
| `firesale/why-collector-review-2026-12-10` | `db038b2e688f304b8f41a405083fcf02f1b9bd4d` | stage2-cores 97c6309af4b7995376455df3591ea1a86e78a019; journal: why-collector, why-collector-review (3 paths); scratch (24 files) | State: report only. By Cursor (checker), Thu Dec 10 2026. |
| `firesale/wm-board-review-2026-12-10` | `82142e7393dd7570abe439b979bccc2e179828f7` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: wm-board-review, wm-board-spike (2 paths); scratch (25 files) | Checker only. Spike unchanged. wf source unchanged. Not seated. Not merged to main. |
| `firesale/wm-board-spike-2026-12-10` | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` | stage2-cores 06a75717687a097686251e6c04cec28207bdae7b; journal: wm-board-spike; scratch (25 files) | Trial only. Not seated. Not merged to main. wf source unchanged. |
| `firesale/wm-research-review-2026-12-10` | `dba110c7879941a481a70b2c3f9c95e65a4a3f3c` | stage2-cores a89b8474ad6b65a7fa879d462f05640fdb624026; journal: wm-research-review; wm-research copy (5 files) | This file is review only. It does not change research, cores, or rulings. |

---

*End of refresh index.*
