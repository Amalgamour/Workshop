# Worker roster

Who works where, who they report to, and which lane they are on.
Source: Matthew, t626u (Nov 28, 2026): "My pc has grok1/ grok2/ grok3/ grokcheck/".
Prompts name a worker as `Builder: <name> (Matthew's PC, <folder>)`.
t645u (Nov 29, 2026): Grok-1 and Grok-2 stay linked to Codex. Prima's next packs use Grok-3, Grok-4 and Grok-5.
t646u (Nov 29, 2026): each of those three creates `~/workshop/grokN` and pushes its own `grokN/...` branch space.

This file was extended on Sun Nov 29, 2026, about 2:01 PM EST, for work page `docs/plan/WORK-PAGE-2026-11-29b.md`. That work page is superseded (t651u). Current packs are the wf-issued 05.NN rows below, updated Sun Nov 29, 2026, 3:28 PM EST. Claude's branch prefix is now `claude-build/<topic>-<date>` (the `claude/` prefix is retired; origin protects `refs/heads/claude`).

## Active registry

| builder | model/where it runs | status | in charge | local folder | branch space | current pack | return path | last updated (EST) |
|---|---|---|---|---|---|---|---|---|
| Grok-1 | Grok builder, Matthew's PC | linked to Codex; last lab returned | Codex | D:\Git\grok1 | `codex/0701-lab-0408/grok-1` (repo shows this; otherwise set by Codex) | 0701 lab trial for 0408 (evidence in, not yet filed in wf) | branch `codex/0701-lab-0408/grok-1` (lab file `tests/lab_0408.rs`); lead return on `codex/0701-lab-0408/lead` | Sat Nov 28, 2026, 1:20 PM EST (tip `42304af3`) |
| Grok-2 | Grok builder, Matthew's PC | linked to Codex; last lab was a stale manual return | Codex | D:\Git\grok2 | `codex/0701-lab-0408/grok-2` (repo shows this; otherwise set by Codex) | 0701 lab trial for 0408 (manual return only; stale) | branch `codex/0701-lab-0408/grok-2` | Sat Nov 28, 2026, 1:13 PM EST (tip `6c8de695`) |
| Grok-3 | Grok builder, in Matthew's shell | active from 2026-11-29 | Prima | `C:\Users\misg\workshop\grok3` (05.03 return w01; t646u `~/workshop/grok3`). Earlier roster also lists `D:\Git\grok3` (t626u). | `grok3/...` | 90.50.10.0404.05.05 Done-when label once, catch 38 (drafted by Checker-1 in 0707.05.03, reviewed and issued by Prima; pack entry 49, packs `b76d21f4`). Previous: 05.04 and 05.03 closed passed (entries 41-45) | `.workshop/returns/90.50.10.0404.05.05.md` on `grok3/done-when-once-2026-11-29` (from `ef3c5d5c`). Owns this round: src/page.rs, tests/wf.rs | Sun Nov 29, 2026, 6:01 PM EST |
| Grok-4 | Grok builder, in Matthew's shell | active from 2026-11-29 | Prima | `C:\Users\misg\workshop\grok4` (05.04 return w01; t646u `~/workshop/grok4`). | `grok4/...` | 90.50.10.0423.05.06 seat the pack() hook, carried w10 (drafted by Checker-1, reviewed and issued by Prima; pack entry 62, packs `7bbb95a1`). Previous: 05.05 closed passed with w10 and w11 carried (entries 57-58) | `.workshop/returns/90.50.10.0423.05.06.md` on `grok4/pack-hook-2026-11-29` (from `14f8adbd`). Owns this round: src/cmd.rs, tests/page_pack_delegate.rs | Sun Nov 29, 2026, 6:01 PM EST |
| Grok-5 | Grok builder, in Matthew's shell | active from 2026-11-29 | Prima | `C:\Users\misg\workshop\grok5` (05.02 return w01; t646u `~/workshop/grok5`). | `grok5/...` | 90.50.10.0408.05.04 withdrawn hash note in render.rs (drafted by Checker-1, reviewed and issued by Prima; pack entry 38, packs `f497dfad`). Previous: 05.03 closed passed (entries 33-34) | `.workshop/returns/90.50.10.0408.05.04.md` on `grok5/withdrawn-hash-note-2026-11-29` (from `4903a109`). Owns this round: src/render.rs, tests/page_render_withdrawn.rs | Sun Nov 29, 2026, 6:01 PM EST |
| Checker-1 | Grok build, in Matthew's shell (cheap seat, t644u) | active from 2026-11-29 (trial, t670u) | Prima | set by Checker-1 at setup (t646u); recorded in its 0707.05.01 return w01 | `checker1/...` | 90.50.10.0707.05.03 check-and-draft returned (entries 30-31) and checked PASS WITH FIXES by prima-check (entry 32; not signed off). Its three Grok drafts were issued as 0423.05.06, 0404.05.05 and 0408.05.04 with about 11% content edits (docs/checks/0707.05.03-PRIME-REVIEW.md). Next: 0706.05.04 is first on its check-for-work list. Standing rule t676u: Checker-1 drafts builder packs; Prima reviews and issues. Writes only docs/checks/; never signoff, close, wf check, grant or pack issue | `.workshop/returns/90.50.10.0707.05.03.md` on `checker1/check-and-draft-2026-11-29` (from prima/build `e7f7ee43`) | Sun Nov 29, 2026, 6:01 PM EST |
| Grok-Check | checker (`wf check --as Grok-Check`), Matthew's PC | active | the lead of the page it checks | D:\Git\grokcheck | set per page by the lead | none named on this work page | set per page | Nov 28, 2026 (t626u) |
| Codex | sub-lead, Matthew's PC | active | Prima | D:\Git\codex | `codex/...` | 0701 lab lead (returned to Prima; not filed in wf) | `codex/0701-lab-0408/lead` | Sun Nov 29, 2026, 12:31 PM EST (tip `ed6d685c`) |
| Claude | fenced lab lanes, Matthew's PC | active (no close or signoff) | Prima | D:\Git\claude | `claude-build/<topic>-<date>` (`claude/` prefix retired) | 90.50.10.0706.05.04 template-fields cite fixes returned (entries 30-31, tip `5529c4f4`); waiting for Checker-1 first-pass check, then Prima. Previous: 05.03 closed passed (entries 21-22) | `.workshop/returns/90.50.10.0706.05.04.md` on `claude-build/template-fields-cites-2026-11-29` (from `9fee543f`) | Sun Nov 29, 2026, 6:01 PM EST |
| Cursor-C P1 | Cursor cloud, grok-4.5 | returned | Prima | Cursor VM (no local folder) | `cloud/wf-withdraw-why-2026-11-29` | P1 wf withdraw-with-why | `reports/cloud/2026-11-29/P1-WF-WITHDRAW-WHY-RETURN.md` | Sun Nov 29, 2026, 1:54 PM EST (tip `b382c7c5`) |
| Cursor-C P2 | Cursor cloud, grok-4.5 | not yet on origin (still running, or not yet pushed) | Prima | Cursor VM (no local folder) | `cloud/0423-0504-candidate-2026-11-29` | P2 0423.05.04 tests | `reports/cloud/2026-11-29/P2-0423-0504-RETURN.md` (when pushed) | Sun Nov 29, 2026, 1:56 PM EST (`git ls-remote` had no head) |
| Cursor-C P3 | Cursor cloud, grok-4.5 | returned | Prima | Cursor VM (no local folder) | `cloud/0424-book-board-candidate-2026-11-29` | P3 0424 book board | `reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md` | Sun Nov 29, 2026, 1:53 PM EST (tip `57592276`) |

P4 and P5 (Cursor-C grok-4.5) already returned and were copied onto `prima/build` as drafts. They are not current writers.

## Matthew's PC (WHITE01), standing names

| Name | Folder (t626u) | Role | Reports to |
|---|---|---|---|
| Grok-1 | D:\Git\grok1 | builder | Codex (sub-lead), from Nov 28, 2026 |
| Grok-2 | D:\Git\grok2 | builder | Codex (sub-lead), from Nov 28, 2026 |
| Grok-3 | D:\Git\grok3 | builder | Prima |
| Grok-Check | D:\Git\grokcheck | checker (`wf check --as Grok-Check`) | the lead of the page it checks |
| Codex | D:\Git\codex | sub-lead | Prima |
| Claude | D:\Git\claude | fenced lab lanes (no close or signoff) | Prima |

t645u assigns Grok-4 and Grok-5 to Prima for the 2026-11-29b packs. Their shell folders for those packs are `~/workshop/grok4` and `~/workshop/grok5` (t646u).

## Cloud

| Name | Where | Role | Reports to |
|---|---|---|---|
| Cursor cloud Grok 4.5 | Cursor VM, one branch per job | cheap drafts, audits, docs; now a fallback (t644u) | Prima |

t644u: builder work goes to Matthew as ready prompts for Grok builder in his shell. That is far cheaper than Cursor cloud agents.

## Rules

- One worker per page. Every worker has a free lane (its own branch and its own files, with no overlap).
- A checker never checks its own build.
- Each worker works on its own branch and returns to its lead (t622u, t625u).
- Grok-1 and Grok-2 are Codex's builders (t645u). Do not hand them Prima packs while that link holds.
- Stage files by path only. Never push to `main` or `prima/build` from a builder lane. Never force push.
- Claude's branch prefix is `claude-build/<topic>-<date>`. The `claude/` prefix is retired: origin protects `refs/heads/claude` at `bcaaee8c`, so no `claude/...` branch can be pushed (directory/file conflict). Never touch the protected `claude` branch; Matthew decides whether to rename it.
