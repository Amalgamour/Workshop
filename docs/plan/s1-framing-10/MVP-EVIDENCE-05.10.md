# MVP evidence — 90.50.10.0498 pass 05.10 (CURSOR-S1-FRAMING-10)

**Criterion 9:** One worker per page — wf refuses a second worker on **0498** while **0413** log lines advance in the same window.

## Named records (live `checks:` targets)

| Record | Location | Why |
| --- | --- | --- |
| Refusal text | `docs/plan/s1-framing-10/artifacts/refusal-excerpt.txt` | Second actor (`Cursor-Parallel-1`) attempted `wf claim` on **05.10** while `Cursor-Builder-1` held the open claim (`seq` **215**). |
| Parallel **0413** lines | `docs/plan/s1-framing-10/artifacts/parallel-0413-log-excerpt.txt` | Face **06** note at **`seq` 65** while **0498** claim **`seq` 207** was already open. |
| Route spine | `labs/stage1-route/` | Scoped `git grep` for `90.50.10.0498` (pathspec excludes `docs/plan/s1-framing-*`). |

## Log seq anchors

| Page | Seq | Kind | Actor |
| --- | --- | --- | --- |
| 0498 | 203 | pack | Prima |
| 0498 | 204 | issue | Prima |
| 0498 | 215 | claim | Cursor-Builder-1 |
| 0498 | 217 | lockout | Cursor-Parallel-1 (refused claim follows) |
| 0413 | 65 | face | Prima (parallel note) |

**Pack hash:** `9c26cb3d3df5a4602f23918de9a50f4e3c990846efb6e48376d451b516eb8c89`

No snapshot grep file and no `cmp` gate on this pass (same design as **05.09**). `WF-CHAIN.md` on report branch after return.