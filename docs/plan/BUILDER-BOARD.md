# Builder board

**Last updated:** Mon Nov 30, 2026, 5:05 PM EST, by Prima. Built from the wf logs on `packs` and the builder branches on origin, not from memory.
**Live wf pin:** `3a88c649`.

**Bottom line:** No builder has a ready pack right now. The one open pack (P3) has already been built and returned, and it is waiting on Prima's check. Once Prima checks and closes P3, Checker-1's three drafts can be packed from the P3 tip, and Grok-3, Grok-4 and Grok-5 can all start tonight.

## Grok-3

| Now | Status | Next | Link |
|---|---|---|---|
| No open pack. Its last return was 0404.05.05 on Sun Nov 29 at 8:10 PM EST. | **Idle** since then. | **0404.05.06**, the tests/wf.rs:564 guard (one assert). Checker-1 has drafted it and Prima found it sound, but it is not packed yet. After that: sign-in 0427.05.01. | [draft](https://github.com/Amalgamour/Workshop/blob/checker1/p3-pack-2026-11-30/docs/checks/90.50.10.0404.05.06-NEXT-PACK-DRAFT.md) |

## Grok-4

| Now | Status | Next | Link |
|---|---|---|---|
| No open pack. Its last return was 0423.05.06 on Sun Nov 29 at 8:11 PM EST. | **Idle.** It still has to confirm `wf --version` on 3a88c649. | **0423.05.08**, the prime-only close and publish-pack check, in new tests/page_close_who.rs. Drafted and found sound, but not packed yet. After that it checks sign-in 0427.05.01. | [draft](https://github.com/Amalgamour/Workshop/blob/checker1/p3-pack-2026-11-30/docs/checks/90.50.10.0423.05.08-NEXT-PACK-DRAFT.md) |

## Grok-5

| Now | Status | Next | Link |
|---|---|---|---|
| **0424.05.02 (P3)**, issued 3:31 PM EST, claimed 3:44 PM, returned 3:46 PM (commit `bc8308b8`). | **Returned, waiting on Prima's check.** Prima's Linux run has no new failure names. | **0408.05.05**, the withdrawn board column. It must start from the closed P3 tip. | [return](https://github.com/Amalgamour/Workshop/blob/grok5/0424-book-board-2026-11-30/.workshop/returns/90.50.10.0424.05.02.md) |

## Checker-1

| Now | Status | Next | Link |
|---|---|---|---|
| No open pack. Its last job, 0707.05.05 (P3 design and the three drafts above), closed passed. | **Free.** Its sign-in 0427.05.01 draft is not on origin. | Push the 0427.05.01 pack draft on a `checker1/...` branch. It builds packs only: no code, and it doesn't check these packs. | [WO](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/workorders/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md) |

## Other issued packs on the log (not ready)

- **0426.05.01** (Grok-3, issued Nov 23). Being withdrawn by another helper. It comes back as 0426.05.02.
- **0418.05.01** (Grok-4, issued Nov 23 at 11:49 AM EST, never claimed). It still targets `prima/build` and the old `D:\Git\grok4` folder, so a builder can't use it as it is. It should be withdrawn with a reason and repacked onto a `grok4/...` branch when a builder is free. The crate files haven't changed since its start (`c1750c32`).

## Queued plans (not packed)

1. 0404.05.06: Grok-3 (drafted)
2. 0423.05.08: Grok-4 (drafted)
3. 0408.05.05: Grok-5, after P3 closes (drafted)
4. 0427.05.01 sign-in: Grok-3 builds, Grok-4 checks (Checker-1 still has to push the draft)
5. 0427.05.02 and 05.03 sign-in, each after the previous one closes
6. 0426.05.02 repack (after the withdraw)
7. 0418.05.02 repack (seated-05 in seqaddr-core)

## Rule (t731u)

A pack is made only when a builder can start it that same day. When a pack is issued, its builder prompt goes to Matthew in the same turn.

## Why sign-in and the shop board are needed

This board is written by hand from logs and branches. Today Grok-3 and Grok-4 sat idle all day while ready drafts waited, and a finished return (P3, 3:46 PM) sat unchecked because nothing showed it. The sign-in punch clock (0427) and the shop board are meant to show these facts live: who holds what, and which returns are ready to check. Then a lead can't miss them.
