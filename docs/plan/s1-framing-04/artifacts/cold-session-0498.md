# Cold-session drill — page `90.50.10.0498` only

**Commit pins:** `packs` @ **`1a6d4cb2`** (05.03 close); checker doc on branch `cursor/check-s1-framing-03-2026-12-09` @ `origin` tip.

**Question:** Why must the builder run `wf release` immediately after `wf return` on this page?

**Answer:** Face **05** lockout blocks the next worker (including the checker) until the holder releases. On pass **05.03**, the builder logged **return** at seq **72** but left lockout **69** active; independent check required a person override at seq **73** (`actor` **mat**), which the framing-04 brief forbids repeating. The shop rule is: return records work; **release** clears the bay. Pass **05.04** pack job **w01** requires builder `wf release` right after a successful return.

**Cites (file @ commit, line)**

| Cite | Resolves |
| --- | --- |
| `pages/90.50.10.0498/log.jsonl` @ **`1a6d4cb2`**, line **72** | JSONL entry `"seq":72`, `"kind":"return"`, actor `Cursor-Builder-1` |
| same file @ **`1a6d4cb2`**, line **69** | `"kind":"lockout"`, builder still holds face **05** (no builder release before seq 73) |
| same file @ **`1a6d4cb2`**, line **73** | `"kind":"release"`, `"actor":"mat"` — checker override, not builder |
| `docs/plan/s1-framing-03/CHECK.md` @ **`origin/cursor/check-s1-framing-03-2026-12-09`**, lines **53–54** | Med finding: builder never released after return |
| `pages/90.50.10.0498/05.04/PACK.md` @ **`f0bc68bc`**, job **w01** text | Requires `wf release` after return (published pack on packs) |

Line numbers for `log.jsonl` verified with: `git show 1a6d4cb2:pages/90.50.10.0498/log.jsonl | nl -ba | sed -n '69,73p'`.