# CURSOR-S1-FRAMING-08 — REPORT

**Run:** CURSOR-S1-FRAMING-08 · pass **05.08**  
**wf pin:** `workflow` @ `f8ae3863`  
**Prior check:** `docs/plan/s1-framing-07/CHECK.md` (PR **#25**); **05.07** closed failed @ packs **`55017e22`**  
**Ended (CST):** 2026-12-09 12:03:48 CST  

## For Matthew

| Crit | Line |
| --- | --- |
| **3** | **Proven** — Return bundle has **2** wf blocks (**try-out**, **claim** only; no return/release transcript); log seq **162** binds **`742a69ac`** matching `git ls-remote` pass tip. |
| **7** | **Partial** — `git-grep-full.txt` is **non-empty** (5 lines @ return) and pre-push `cmp` **exit 0**; step **5** clean worktree `cmp` **exit 1** because pathspec `':!docs/plan/s1-framing-0*/artifacts'` does **not** exclude `docs/plan/s1-framing-08/artifacts/` on this git (live **10** lines vs **5** saved). Return `proof` overstates step 5 — see below. |

## Pack / return / log

| Field | Value |
| --- | --- |
| **Pack hash** | `973b16d8186cad608c2f7eb4c9df73140963064c62e821a1ccea62eb108bbc7e` |
| **Return SHA** | `742a69ac16b4274f83b08ea4e5587777783399b3` |
| **ls-remote** | `742a69ac16b4274f83b08ea4e5587777783399b3` (= return SHA) |
| **Step 5 checks** | `c1=0` `c2=0` `c3=0` `c4=0` **`cmp=1`** |
| **Packs head** | `4351e183` (`wf: 0498.05.08 return + builder release (log)`) |
| **Log seqs** | **157** pack · **158** issue · **161** claim · **162** return · **163** builder **release** |

**Rule observed:** no sub-lead `wf check` / `signoff` / `close`.

**Return `proof` correction:** step 5 scoped `cmp` did **not** exit 0 at **`742a69ac`**; only checks 1–4 passed in the clean worktree.

## Status

Pass **05.08** is **RETURNED**. Awaiting independent **CHECK** / Prima close.

Model: Cursor (sub-lead/planner/checker)