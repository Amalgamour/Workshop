# Ready-pack list — SubPrime trial session

**When:** Mon Nov 30, 2026, after Prima's board at 5:32 PM EST.  
**Reader:** SubPrime under Prima.  
**Board:** `docs/plan/BUILDER-BOARD.md` on `prima/build` at `030ea62797f8f1165c971321ef63f0b08c071f0f`.  
**Live packs tip cited by board:** `7346621b`.  
**Live wf pin:** `3a88c649`. New pack starts: closed P3 tip `bc8308b8`.

## Verdict

**No new ready packs.** Do not invent one. Do not pack.

All three Grok builders already have an **issued** pack whose prompt is with Matthew. None of those builder branches is on origin yet (not claimed / not returned as of this fetch). Until a Grok returns, there is nothing new to assign.

| Builder | Pack | Branch (issued) | Status | Ready for a new assign? |
|---|---|---|---|---|
| Grok-3 | 0404.05.06 | `grok3/0404-guard-2026-11-30` | Issued ~5:28 PM EST (0404 entry 69); prompt with Matthew; not claimed on origin | No |
| Grok-4 | 0423.05.08 | `grok4/0423-close-who-2026-11-30` | Issued ~5:28 PM EST (0423 entry 93); prompt with Matthew; must paste `wf --version` first; not claimed on origin | No |
| Grok-5 | 0408.05.05 | `grok5/0408-board-withdrawn-2026-11-30` | Issued ~5:28 PM EST (0408 entry 55); prompt with Matthew; not claimed on origin | No |
| Checker-1 | — | — | Free. Next: push 0427.05.01 draft on `checker1/...` | Not a Grok builder pack |

## Closed since earlier stale read

P3 (0424.05.02) **closed passed** at entries 39–40. Matthew's override (typed by Prima as proxy, t738u) cleared the held face-05 lock at entry 29. Publish `ab9fd1e9`. Verified on `origin/packs` log: seq 23–40 present (claim/return/check/signoff/close).

## Stale sources (ignore)

`checker1/p3-pack-2026-11-30` next-pack drafts that still named start `3a88c649` / "does not wait on P3" are **stale**. Live packs on `packs` start at `bc8308b8`.

## Next step (not packing)

1. Wait for a Grok return on its issued branch.  
2. SubPrime drafts a check for Prima.  
3. Prima reviews; only Prime closes / `publish-pack`.  
4. Checker-1 may still push the 0427.05.01 pack draft when free (pack design only).

## Rule cites

- Catch 69 / t731u: pack only when a builder can start that day.  
- t733u / catch 70: issued pack prompts already went to Matthew same turn (board).  
- t679: SubPrime does not close or publish-pack.
