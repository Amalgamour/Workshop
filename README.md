# Throwaway: Workshop model, Pong

**This branch is throwaway.** It is a small model of Workshop, built to learn from and then break.
It never merges into prima/build or main.

made: Sun Nov 29, 2026, about 9:00 PM EST, by Prima. Source: Matthew, t684u and t685u.
Brief (the frame; it governs this branch): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKSHOP-MODEL-PONG-BRIEF.md

## What is here

| Folder | What it is | Who may change it |
|---|---|---|
| `handed-in/` | The best current design, copied in byte for byte. Listed in `HANDED-IN.md`. | Nobody. Read only. |
| `HANDED-IN.md` | The manifest: every handed-in file, where it came from, its commit and blob. | Prima only. |
| `space/` | The model's own work space. Its pages, packs, returns, code and Pong live here. | Codex (lead) and its Grok builders, by pack. |

## Branches

**Granted by Matthew's 👍 (Mon Nov 30, 2026, 11:15 AM EST).** Under construction (t641u): Prima recorded this grant as Matthew's proxy. Full record: brief §6, https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKSHOP-MODEL-PONG-BRIEF.md

| Branch | Who pushes |
|---|---|
| `throwaway/model-pong/base` | Prima only: this seed and records |
| `throwaway/model-pong/lead` | Codex (lead) |
| `throwaway/model-pong/grok1` | Grok-1 |
| `throwaway/model-pong/grok2` | Grok-2 |

No other branch is granted. Never prima/build, main, `packs` or `returns`.

Questions Q1-Q5 in the brief are answered (rulings). Codex may start.

This branch has no shared history with prima/build (it was made as an orphan).
So git refuses to merge it into prima/build or main by mistake.
Its lineage is written in `HANDED-IN.md` instead (axiom 6).

## Hard rules

- **Use wf** (the Workshop management system) for the work, and push its pages and logs here, so Matthew can watch work move (t685u).
- **Record every hand step** in `space/HAND-STEPS.md`, and tag it in the wf log (t686u). A hand step is anything the compute could not do, so a person or model did it by hand.
- **Never run wf against the real Workshop branches.** wf at a823 has defaults that push to `packs` and fetch `returns`. In this model, do not run `publish-pack` or `intake`, and always pass `--branch` with a `throwaway/model-pong/...` branch.
- Stage files by path only. Never `git add -A`, `git add .` or `git commit -a`. Push only to your granted branch. Never force push. Never print or commit a token, password or key.
