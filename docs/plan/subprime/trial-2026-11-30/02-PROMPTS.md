# Paste-ready prompts — SubPrime trial session

**When:** Mon Nov 30, 2026, after board `030ea627` (5:32 PM EST).  
**Verdict:** **No new builder prompts in this turn.**

## Why none

The three packs that were ready are **already issued**, and their prompts are **already with Matthew** (~5:33 PM EST per the board):

- Grok-3 — 0404.05.06 — `grok3/0404-guard-2026-11-30` — [PACK.md on packs](https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0404/05.06/PACK.md)
- Grok-4 — 0423.05.08 — `grok4/0423-close-who-2026-11-30` — [PACK.md on packs](https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0423/05.08/PACK.md)
- Grok-5 — 0408.05.05 — `grok5/0408-board-withdrawn-2026-11-30` — [PACK.md on packs](https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0408/05.05/PACK.md)

Writing a second paste-ready builder prompt for the same issued pack would duplicate work already in Matthew's hands (t733u / catch 70 is about missing prompts, not double-sending).

No additional pack is ready to invent (catch 69).

## Optional next-step prompt (Checker-1 draft only — not issued)

Use only if Prima wants Checker-1 moving on sign-in while the three Groks run. This is **not** a builder pack and must not start Grok code work.

```text
Builder: Checker-1 (Matthew's PC, folder from your last 0707 return w01)

You are Checker-1 under Prima. Pack design only. Do not write Workshop service code. Do not check a pack you built (axiom 9). Do not issue, claim, close, or publish-pack.

Read on origin/prima/build (tip at least 030ea627):
- docs/plan/workorders/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md
- docs/plan/BUILDER-BOARD.md
- docs/plan/WORKER-ROSTER.md

Job: push the 0427.05.01 pack draft only, on a new checker1/... branch from origin/prima/build. Name the prima/build SHA you branched from. Name proposed --branch for the future Grok-3 build. Do not create the Grok builder branch. Do not start Grok-3 or Grok-4.

Safety: stage by path only (never add -A, never add ., never commit -a). Push only your checker1/... branch. Never merge into main, packs, returns, or prima/build. Never force push. Never print, copy, or commit a token, password, or key. Do not ask Matthew to run a wf command. Claude does not write our code.

Stop after the draft is on origin and paste the branch tip SHA and immutable blob links to Prima.
```

## After a return

When any of Grok-3 / Grok-4 / Grok-5 returns, SubPrime drafts a check in a later session and hands it to Prima. No builder prompt until the next pack is actually ready and not yet prompted.
