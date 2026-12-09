# CURSOR-S1-FRAMING-04 — REPORT

**Run:** CURSOR-S1-FRAMING-04 (S1-SET-18 continue)  
**Sub-lead:** Cursor (sub-lead), Prima proxy for Prime-only steps (t816u)  
**wf pin:** `workflow` @ `f8ae3863`  
**Checker input:** `docs/plan/s1-framing-03/CHECK.md` on `cursor/check-s1-framing-03-2026-12-09` (PR **#18**); 05.03 closed `packs` @ **`1a6d4cb2`**  
**Packs head (after return push):** `0da86651`  
**Ended (CST):** 2026-12-09 ~11:31+ CST  

## For Matthew

| Crit | Status | Evidence |
| --- | --- | --- |
| **1** | **Proven** (05.03) | Unchanged — CHECK **#18** |
| **2** | **Proven** (05.03) | Unchanged |
| **3** | **Proven** (05.04) | `pass/90.50.10.0498.05.04` @ **`0804ab0c`** → `docs/plan/s1-framing-04/artifacts/wf-session-transcript.txt` (**16** `=== $ wf` blocks; verbatim `Next:` from wf stdout) |
| **4** | **Proven** (05.04) | `packs` @ **`0da86651`** log seq **81–92**; builder **`release` 92** immediately after **`return` 91**; `artifacts/handoff-log-excerpt.txt` on pass @ **`0804ab0c`**; `wf verify` ok |
| **5** | **Proven** (05.03) | Unchanged |
| **6** | **Partial** | Page board ok; **0424** book board still pending (Codex-2 SET-03) |
| **7** | **Proven** (05.04) | Full [`git-grep-full.txt`](https://github.com/Amalgamour/Workshop/blob/0804ab0c/docs/plan/s1-framing-04/artifacts/git-grep-full.txt) — **41** match lines + 2 header lines (**43** total); pass branch + `packs` pushed |
| **8** | **Proven** (05.04) | [`cold-session-0498.md`](https://github.com/Amalgamour/Workshop/blob/0804ab0c/docs/plan/s1-framing-04/artifacts/cold-session-0498.md) — cites `log.jsonl` @ **`1a6d4cb2`** lines **69–73**, CHECK **53–54**, PACK @ **`f0bc68bc`** |
| **9–11** | **Out of scope** | Per brief |

*(Pass links above use commit `0804ab0c` on `pass/90.50.10.0498.05.04`; return SHA recorded in log is **`0a914603`**.)*

## Process rule (new)

**Never** use `mat` / Matthew / Director as wf `--as` actors. Stuck locks → **Prima proxy** (Prime) with documented why (t816u), not person override in the Director’s name.

## Pass 05.04 summary

| Field | Value |
| --- | --- |
| **Pack hash** | `eb6fcd96952fc5a21c599a4b99df0d15a750ed716a1f3931abed42bec1be9c62` |
| **Return commit (logged)** | `0a914603734eafdb8b49e263e7d0334f9250199e` |
| **Transcript tip commit** | `0804ab0c` (adds post-return stdout) |
| **Publish** | `f0bc68bc` |

### Log tail (verbatim kinds)

```
91 return Cursor-Builder-1
92 release Cursor-Builder-1
```

### Real wf stdout (criterion 3 sample)

```
return filed on 05.04. Next: a checker runs wf check 90.50.10.0498 4 --as <checker>
```

```
released face 05. The page has no holder.
```

### Why-first

- **w01 why:** Close CHECK partials 3,4,7,8 without repeating unauthorized `mat` release pattern.  
- **w01 did:** Raw transcript, full grep (**41** hits), handoff JSONL excerpt, commit-qualified cold-session.  
- **w01 did (process):** `wf release` immediately after `wf return` (seq **92**).  

### Friction

- `publish-pack` / packs push still need normal git credentials (not `GIT_CONFIG_*=/dev/null`).  
- Transcript tip commit **`0804ab0c`** is after return SHA **`0a914603`** so return/refusal stdout is on branch tip for Matthew, not inside the returned tree hash.  

### Ready for check (0498.05.04)

| Field | Value |
| --- | --- |
| Return file | `.workshop/returns/90.50.10.0498.05.04.md` @ **`0a914603`** |
| Branch | `pass/90.50.10.0498.05.04` |
| Tier | **light** |
| Checks | Five shell tests in pack **86** |
| Evidence | `docs/plan/s1-framing-04/MVP-EVIDENCE-05.04.md` |

Model: Cursor (sub-lead)