# Plan: workstation core-loop TUI (t944u)

**Branch:** `cursor/ws-tui-core-loop-2026-12-15` from `workstation` @ `28f7ec4a`.  
**Authority:** D156. Trailer: `Model: Cursor (sub-prime)`.

## Sources cited

| Doc | Pin |
| --- | --- |
| Workstation Core Design v2.3 | `workstation` @ 28f7ec4a |
| TEMPLATE-GRAMMAR / RETURN | same |
| DECISION-REVIEW D162–D169 | same |
| INT-LEVEL-TEST-DESIGN §5–§6 | `design/int-levels` @ 369ba336 |
| Gap check | CORE-DESIGN-GAP-CHECK (attached) |
| Step 1 board | layout reference only — NOT merge; no shop/ |

## Architecture (ASSUME-CL-1)

1. **Default `workstation`** → interactive **session** (t918u).  
2. **Primary I/O = plain text** stdin/stdout (t939u) so a model can drive it.  
3. **Optional `--screen`** → ratatui visual board (Matthew); same commands, same log.  
4. **No `shop/`**, no `t0001` (t944u / WS-D6). Board rows = **page / 05.NN / wNN**.  
5. **Pass state** from `pages/<page>/log.jsonl` + pack + `.ws` outbox; reuse existing `draft|pack|issue|claim|return|check|signoff|close` and grammar `walk`.  
6. **Sign-in** every start (who + role); every printed action prefixes actor (framing; close not blocked — t944u).  
7. **Level card** plain words from a rule table file under `.ws/` or demo (codes only in files).  
8. **Seams:** Step 2 handoff / Step 3 climb not built; stubs only.

## Worker split

| Worker | Branch | Deliverable |
| --- | --- | --- |
| Builder A | `cursor/ws-core-a-2026-12-15` | `src/session/` plain REPL + board text from page/pack; full-screen help; `--screen` optional ratatui shell |
| Builder B | `cursor/ws-core-b-2026-12-15` | Wire loop cmds into session; sign-in; show pack/job; item work → walk/return path; level plain words; practice wiring |
| Checker | `cursor/work-2` or granted | Gap checklist vs core design + MVP |

Sub-prime integrates, records MVP, PLAY.md, Windows exe, release.

## MVP checklist

1. Linux Cursor agent drives practice pack via plain-text session → recording + transcript  
2. Same commands work for Director on WHITE01  
3. Windows `workstation.exe` prerelease tagged at real commit  
4. PLAY.md with PowerShell + sample screens  
5. Tests Linux + Wine smoke  

## Opinions / assumptions

| Id | Note |
| --- | --- |
| ASSUME-CL-1 | Architecture above until Director seats otherwise |
| ASSUME-CL-2 | Practice pack = existing `demo/workstation/practice` |
| ASSUME-CL-3 | Level rules file seeded from int-levels kinds; page 1801 not seated yet |
| ASSUME-CL-4 | Non-Prime close shown with actor, not refused (t944u) |
| OPINION-CL-1 | Exact column mapping open/claimed/blocked/done ↔ pass tails |
