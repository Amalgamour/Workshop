# Builder board

**Last updated:** Mon Nov 30, 2026, 5:32 PM EST, by Prima. Built from the wf logs on `packs` (tip `7346621b`) and the builder branches on origin, not from memory.
**Live wf pin:** `3a88c649`. Every new pack starts from the closed P3 tip, `bc8308b8`.

**Bottom line:** P3 is closed passed. All three Groks have an issued pack that nobody has claimed yet, and their prompts went to Matthew at about 5:33 PM EST.

## Grok-3

| Now | Status | Next | Link |
|---|---|---|---|
| **0404.05.06**, the guard at tests/wf.rs:564 (one assert). Issued at 5:28 PM EST (entry 69), branch `grok3/0404-guard-2026-11-30`. | **Issued, prompt with Matthew.** Not claimed yet. | Sign-in 0427.05.01, after Checker-1 pushes its draft. | [PACK.md](https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0404/05.06/PACK.md) |

## Grok-4

| Now | Status | Next | Link |
|---|---|---|---|
| **0423.05.08**, only Prime may close or publish-pack (new tests/page_close_who.rs). Issued at 5:28 PM EST (entry 93), branch `grok4/0423-close-who-2026-11-30`. | **Issued, prompt with Matthew.** Not claimed yet. It must paste `wf --version` first. | Check sign-in 0427.05.01. | [PACK.md](https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0423/05.08/PACK.md) |

## Grok-5

| Now | Status | Next | Link |
|---|---|---|---|
| **0408.05.05**, a withdrawn column on the board. Issued at 5:28 PM EST (entry 55), branch `grok5/0408-board-withdrawn-2026-11-30`. P3 (0424.05.02) closed passed at 5:27 PM EST (0424 entry 39). | **Issued, prompt with Matthew.** Not claimed yet. | Open | [PACK.md](https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0408/05.05/PACK.md) · [P3 review](https://github.com/Amalgamour/Workshop/blob/c05774a9de35220e62d95215c492f40c9bbfd30d/docs/checks/0424.05.02-PRIME-REVIEW.md) |

## Checker-1

| Now | Status | Next | Link |
|---|---|---|---|
| No open pack. | **Free.** Its sign-in 0427.05.01 draft is not on origin. | Push the 0427.05.01 pack draft on a `checker1/...` branch. It builds packs only. | [WO](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/workorders/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md) |

## Events today (EST)

- 3:46 PM: Grok-5 returned P3, but left its face 05 return lockout held (0424 entry 26).
- About 5:24 PM: Prima's override as Prime was refused ("the book Prime is missing": there is no book page 90.50.10.0000, so only the person may override).
- 5:26 PM: Prima typed the override as Matthew's proxy (t738u), as 0424 entry 29. Then came check (31), 5:26 PM; signoff (38) and close (39), 5:27 PM; and publish `ab9fd1e9`.
- 5:28 PM: Prima retargeted Checker-1's three drafts to `bc8308b8` (scaffolding, t734u), wrote the grants as Matthew's proxy, and drafted, packed and published `2872ff10`, `b2ad9503` and `7346621b`.

## Other issued packs on the log (not ready)

- **0418.05.01** (Grok-4, issued Nov 23, never claimed). It still targets `prima/build` and the old folder. It should be withdrawn and repacked when a builder is free. Not touched tonight.

## Queued plans (not packed)

1. 0427.05.01 sign-in: Grok-3 builds, Grok-4 checks (Checker-1 still has to push the draft)
2. 0427.05.02 and 05.03 sign-in, each after the previous one closes
3. 0426.05.02 repack (0426.05.01 was withdrawn at 4:58 PM EST)
4. 0418.05.02 repack (seated-05 in seqaddr-core)
5. Book page 90.50.10.0000 with Prime prima, so the Prime can clear an abandoned lock without typing as Matthew
6. Pack template: add "run wf release after wf return" (it's in tonight's three overviews only)

## Rule (t731u)

A pack is made only when a builder can start it that same day. When a pack is issued, its builder prompt goes to Matthew in the same turn.

## Why sign-in and the shop board are needed

This board is written by hand from logs and branches. Today Grok-3 and Grok-4 sat idle all day while ready drafts waited, and a finished return (P3, 3:46 PM) sat unchecked, with a lock left held, because nothing showed it. The sign-in punch clock (0427) and the shop board are meant to show these facts live: who holds what, which locks are held, and which returns are ready to check.
