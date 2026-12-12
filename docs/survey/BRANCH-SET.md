# Working branch set — D156 (Director Dec 12, 2026)

Fixed named working branches. No hard count cap; avoid sprawl (300+ is not good).

| Branch | Purpose | Who may push | Retire / prune rule |
|---|---|---|---|
| `main` | Untouched default / public face. | Director / Prima only. | Never used for agent work; do not land recovery here. |
| `prima/build` | Integration line (book pin). | Prima / Director. | Agents do not merge recovery into it unless Director says. |
| `prima/recovery` | Mined designs and survey close-out (D156). Working designs under `docs/design`; research papers staged under `research/` for later shelf. | Cursor sub-prime / Prima for recovery work. | Retire when Director folds needed pieces into `prima/build` / `research/reference`; keep tip SHA. |
| `workstation` (short: **ws**) | Current version of the workstation tool (replaces former branch `wf`, Director t881u). | Prima / builders seated for workstation product work. | One live product tip; older product tips recorded before delete. Do not treat as a dump for design-only demos. |
| `research/reference` | Research shelf and papers. | Research workers / Prima. | Land papers here (OP-SV-2); prune only with Director. |
| `cursor/work-1` | Cursor job slot 1. | Cursor agents on an assigned job. | Delete or reset to `prima/build` when the job’s PR is done or discarded. |
| `cursor/work-2` | Cursor job slot 2. | Cursor agents on an assigned job. | Same as work-1. |
| `cursor/work-3` | Cursor job slot 3. | Cursor agents on an assigned job. | Same as work-1. |
| `codex/work` | Codex job slot. | Codex agents on an assigned job. | Reset/delete when job done. |
| `claude-design` | Claude design-only work. **Claude never writes Workshop code.** | Claude design agents. | Design docs only; prune when landed to recovery/build. **ASSUME-BS-5:** named `claude-design` not `claude/design` because remote already has branch `claude` (git ref namespace conflict). |
| `loading` | Packs and inputs prepared for workers. | Prima / sub-leads packing work. | Clear when packs are issued or withdrawn. |
| `return` | Worker and model returns to Prima. | Workers / models filing returns for Prima. | Clear when Prima has taken the return. |

## Assumptions for Director review

- **ASSUME-BS-1:** Names `cursor/work-1..3`, `codex/work`, `claude-design`, `loading`, and `return` are accepted as the fixed set (Prima’s draft, refined for `wf`→`workstation` and `claude/design`→`claude-design`).
- **ASSUME-BS-5:** `claude-design` replaces draft name `claude/design` due to existing `refs/heads/claude`.
- **ASSUME-BS-2:** `workstation` starts from former `wf` tip `c5be1ad75d6b6878f2028abd28ae4d961748dd6e`, not from newer ws demo tips (`3587315a` / `e17d55c7`). Demo/design stay on `prima/recovery` until seated.
- **ASSUME-BS-3:** Empty working branches are cut from `prima/build` @ `97c6309af4b7995376455df3591ea1a86e78a019` and stay empty until a job lands.
- **ASSUME-BS-4:** Historical branches (`packs`, `workflow`, `returns`, HOLD PR heads) are outside this fixed set; they are not deleted by the fixed-set rule alone.
- **ASSUME-WS-1:** `workstation` is cut from former `wf` tip `c5be1ad75d6b6878f2028abd28ae4d961748dd6e`, not from wstat `3587315a` or template-grammar `e17d55c7` demo tips (those stay on `prima/recovery` until seated).
