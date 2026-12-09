# MVP evidence — 90.50.10.0405 pass 05.01 (CURSOR-S1-CRIT10-01)

**Criterion 10:** Second-field trial — one small **non-code** job (this SOP) through the same page / faces / passes / board grammar.

## Deliverable

- `docs/plan/s1-crit10-0405/CURSOR-CLOUD-AGENT-SETUP-SOP.md` (checklist for cloud agents)

## Packs log seq anchors (checker verifies on `packs`)

| Seq | Kind | Actor | Notes |
| ---: | --- | --- | --- |
| **1** | init | mat (person) | page **90.50.10.0405** |
| **18** | draft | Prima | pass **05.01** |
| **21** | pack | Prima | pack hash in return |
| **22** | issue | Prima | branch `pass/90.50.10.0405.05.01` |
| **25** | claim | Cursor-Builder-1 | |
| *(return)* | return | Cursor-Builder-1 | seq filled at return |

Page logs live on **`packs`** only; pass branch evidence does not contain `log.jsonl`.

## Board verification (checker / report branch)

Command: `wf board 90.50.10.0405` — must show page **90.50.10.0405** and pass **05.01** in Ready/Working/return column after issue (saved on report branch).

## Live route record (independent of this file)

`labs/stage1-route/PAGES.csv` row contains `90.50.10.0405` (disposition text may lag init; see misfit list).

**Pack hash:** `deaa1961cd72b4dbd98a4ba1d69272f8d0b8007ccf0c1b4a0abef45fc574e049`

No `artifacts/`, snapshots, or `cmp` on this pass.