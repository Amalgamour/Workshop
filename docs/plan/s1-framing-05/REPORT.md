# CURSOR-S1-FRAMING-05 — REPORT

**Run:** CURSOR-S1-FRAMING-05 (S1-SET-18 continue)  
**Sub-lead:** Cursor (sub-lead), D156 (full set through builder **release**; stop at **returned**)  
**wf pin:** `workflow` @ `f8ae3863` (`f8ae386366dd5f06c3e5e0380594bd5c77d6dccb`)  
**Prior check:** `docs/plan/s1-framing-04/CHECK.md` (PR **#21**); **05.04** closed `packs` @ **`2fa564bb`**  
**Ended (CST):** 2026-12-09 11:47:01 CST  

## For Matthew

| Crit | Status | Why |
| --- | --- | --- |
| **3** | **Proven** | Return tree `pass/90.50.10.0498.05.05` @ **`ee6ebdfa`** commits `docs/plan/s1-framing-05/artifacts/wf-session-transcript.txt` with **16** `=== $ wf` blocks (wf-only; no seqaddr; no failed publish); blocks follow the ordered Prima → builder chain through **return** / **release**. |
| **7** | **Partial** | Pack check `git grep … \| cmp -s - artifacts/git-grep-full.txt` **fails** on that return tree (saved **78** lines; live **117**). The snapshot path sits inside the grep scope, so each update adds self-referential hits and `cmp` does not stabilize (39→78→117→…). Independent checker should re-run the pack-exact command. |

## Pack / return / log

| Field | Value |
| --- | --- |
| **Pack hash** | `ada09faab4be108d36fa2c9bba928684101bc2204197e52e29f9aef1855f516b` (log **105**) |
| **Return commit (bundle)** | `ee6ebdfada2737f4a5847b3bcc4888210ae5477b` |
| **Packs head** | `c20e9565` (`wf: 0498.05.05 return + builder release (log)`) |
| **Log seqs (05.05)** | **100–107** draft→publish; **108** lockout; **109** claim; **110** return; **111** builder **release** |

**Note:** Log **110** `commit` field may still cite an earlier return SHA (`092af16c`) before the final bundle amend; use bundle **`ee6ebdfa`** for criteria **3** / **7** and `wf verify`.

### Grep (pack-exact)

```bash
git grep -nE '90.50.10.0498|stage1-framing|s1-framing-0' docs/plan/s1-framing-05/
```

| @ `ee6ebdfa` | Lines |
| --- | ---: |
| `artifacts/git-grep-full.txt` | **78** |
| Live re-run | **117** |

## Return branch

- `pass/90.50.10.0498.05.05` @ **`ee6ebdfa`**
- `.workshop/returns/90.50.10.0498.05.05.md`
- Evidence: `docs/plan/s1-framing-05/MVP-EVIDENCE-05.05.md`

## Status

Pass **05.05** is **RETURNED** (builder **release** seq **111**). Awaiting independent **CHECK** / Prima close. Pack mechanical `cmp` check expected **fail** until grep-scope or check wording is adjusted.

Model: Cursor (sub-lead/planner/checker)
