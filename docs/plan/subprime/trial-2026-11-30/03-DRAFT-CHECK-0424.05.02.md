# Draft check — 90.50.10.0424.05.02 (P3) — SubPrime trial

**Status:** DRAFT for Prima. Not a close. Not a publish. Not final (axiom 9).  
**Author:** SubPrime (Grok Build), Mon Nov 30, 2026.  
**Note:** Prima already closed this pass (entries 39–40) and published `ab9fd1e9` before this draft was filed. This file is the trial artifact: evidence SubPrime opened and cited. It does not reopen the pass.

## Return under review

| Field | Value |
|---|---|
| Page / pass | 90.50.10.0424.05.02 (P3 book-board) |
| Builder | Grok-5 |
| Branch | `grok5/0424-book-board-2026-11-30` |
| Tip commit | `bc8308b8b398e001b561abf1fc4179d0ca8923a0` |
| Return file | `.workshop/returns/90.50.10.0424.05.02.md` on that branch |
| Pack hash (board / pack) | `3dcc9ec2…` (full hash in return: `3dcc9ec279ad63d84573a4449e483416092b9a712f8e1c7b4012bb3b3513427d`) |
| Prima review | `c05774a9` → `docs/checks/0424.05.02-PRIME-REVIEW.md` — **PASS** |

## Live log (re-verified after Prima's publish)

On `origin/packs` `pages/90.50.10.0424/log.jsonl` (tip cited by board `7346621b`):

| Seq | Kind | Actor |
|---|---|---|
| 23 | lockout | Grok-5 |
| 24 | claim | Grok-5 |
| 25 | release | Grok-5 |
| 26 | lockout | Grok-5 |
| 27 | return | Grok-5 |
| 28 | elevate | wf |
| 29 | release | matthew (override; Prima typed as proxy, t738u) |
| 31 | check | prima-check |
| 38 | signoff | prima |
| 39 | close | prima |
| 40 | release | prima |

Earlier SubPrime read that stopped at seq 22 was **stale** (before intake/publish). Board and logs now agree.

## Evidence opened (not re-run)

1. **Return file** at `bc8308b8`: jobs w01–w08, w10–w12 done; w09 Linux **need** (Prima to run). Time spent 15:36–15:45 EST. Folder `C:\Users\misg\workshop\grok5`. Start `3a88c649`. Merge `5aa66249` of `57592276`; `--why` commit `b6054e2c`; return-only commit then tip.
2. **Prima review** at `c05774a9`: PASS; five pack checks exit 0; Linux suite run by Prima; page_0424 10 passed; known `lab_0423` failure only; edit rate 0; authorship catch-65 class noted (machine user + Builder trailer), not a fail of P3.
3. **Publish** named by Prima: `ab9fd1e9` (not re-walked file-by-file in this draft).

## Tests

**SubPrime did not run** `cargo test`, the five pack checks, or Linux. Any pass/fail numbers above are **quoted from Prima's review and the return**, not from a SubPrime run.

## Draft verdict (for Prima only)

On the evidence above, the return matches Prima's recorded PASS, and the live log now shows check → signoff → close. SubPrime does **not** close, does **not** publish-pack, and does **not** treat this draft as final acceptance.

## Follow-ons (context only)

Issued after close, prompts already with Matthew: 0404.05.06 (Grok-3), 0423.05.08 (Grok-4), 0408.05.05 (Grok-5), all starting at `bc8308b8`.
