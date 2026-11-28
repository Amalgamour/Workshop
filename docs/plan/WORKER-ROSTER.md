# Worker roster

Who works where, and who they report to.
Source: Matthew, t626u (Nov 28, 2026): "My pc has grok1/ grok2/ grok3/ grokcheck/".
Prompts name a worker as `Builder: <name> (Matthew's PC, <folder>)`.

## Matthew's PC (WHITE01)

| Name | Folder | Role | Reports to |
|---|---|---|---|
| Grok-1 | D:\Git\grok1 | builder | Codex (sub-lead), from Nov 28, 2026 |
| Grok-2 | D:\Git\grok2 | builder | Codex (sub-lead), from Nov 28, 2026 |
| Grok-3 | D:\Git\grok3 | builder | Prima |
| Grok-Check | D:\Git\grokcheck | checker (`wf check --as Grok-Check`) | the lead of the page it checks |
| Codex | D:\Git\codex | sub-lead | Prima |
| Claude | D:\Git\claude | fenced lab lanes (no close or signoff) | Prima |

Older packs also name Grok-4 (D:\Git\grok4) and Grok-5 (D:\Git\grok5). Those folders are not on Matthew's t626u list. Do not assign them until he confirms.

## Cloud

| Name | Where | Role | Reports to |
|---|---|---|---|
| Cursor cloud Grok 4.5 | Cursor VM, one branch per job | cheap drafts, audits, docs | Prima |

## Rules

- One worker per page. Every worker has a free lane.
- A checker never checks its own build.
- Each worker works on its own branch and returns to its lead (t622u, t625u).
