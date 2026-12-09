# MVP section 4 evidence — `90.50.10.0498` pass 05.03 (CURSOR-S1-FRAMING-03)

**Pack hash:** `80e6e01748894b2282eaed8c723f59705e98c026e72fdf7c7012cc8743dbd82c` (log entry **66**)  
**Start pin:** `f8ae386366dd5f06c3e5e0380594bd5c77d6dccb` (`workflow` @ f8ae3863)  
**Packs publish commits:** `a701fff6`, `44790445` on branch `packs`

## Criteria map (1–8)

| Crit | Evidence in this pass |
| --- | --- |
| **1** Real pack + seqaddr validate before claim | Log **66** pack, **67** issue; `artifacts/seqaddr-validate-0498.txt`; packs git commits above |
| **2** Refusal + fixed retry | Log `return-refused` then `return` — excerpt in `artifacts/return-refused-excerpt.txt` |
| **3** Worker follows `Next:` | `artifacts/run-transcript-next-lines.md` |
| **4** Handoffs | Table below; `wf verify 90.50.10.0498` ok after publish |
| **5** Pass history | **05.01**, **05.02** closed on packs @ 0dc4f13; **05.03** open tail; counters not rewritten |
| **6** Board | `artifacts/wf-board-snapshots.txt` (0424 book-board dependency noted) |
| **7** Push + search | `artifacts/git-grep-hits.txt`; pass branch push |
| **8** Cold session | `artifacts/cold-session-0498.md` with file:line cites |

## Handoffs (holder changes)

| When (log seq) | From → To | Kind |
| --- | --- | --- |
| 66 | Prima packs 05.03 | `pack` |
| 67 | Prima issues to builder pool | `issue` |
| 70 | Builder claims | `claim` Cursor-Builder-1 |
| (after return) | Builder → checker queue | `return` |
| 35–36 / 55–57 | Prior passes: builder → checker → Prima close | 05.01 / 05.02 close records |

## Non-vacuous checks (pack field)

```
test -f docs/plan/s1-framing-03/MVP-EVIDENCE-05.03.md; test -f docs/plan/s1-framing-03/artifacts/seqaddr-validate-0498.txt; grep -q '"ok": true' docs/plan/s1-framing-03/artifacts/seqaddr-validate-0498.txt; test -f docs/plan/s1-framing-03/artifacts/return-refused-excerpt.txt; grep -q return-refused docs/plan/s1-framing-03/artifacts/return-refused-excerpt.txt
```

Five separate shell tests; not `checks: true`.

## Pass history (criterion 5)

- **05.01** — closed passed entry **36**; witness `docs/plan/s1-framing-01/LOOP-01.md`
- **05.02** — closed passed entry **57**; partial §4 evidence; checker noted vacuous pack checks on 0413 (framing-02 CHECK)
- **05.03** — this pass; adds refusal+retry and completes open §4 rows 1–3, 5 and partials 4,6,7,8