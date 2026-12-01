# Return — core sign-in, Phase 1 (research and design), rev 2

- **Work order:** `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` on `prima/build`.
- **Builder:** Claude (Matthew's PC, worktree `D:\Git\claude\signin-core`).
- **Branch:** `claude-build/signin-core-2026-11-30`.
- **Base commit:** `prima/build` at `35cc5d31ac8a0464537602e3b2e38f98a4447e02`.
- **Rev 1:** `f5627346aa6d9228938c7112e363685a18ff7267` (2026-11-30).
- **wf read at:** `origin/returns` `a7f2175bffffedea84afb139eaabbbe812acd160`, and the live pin `3a88c649a3a83b3612286597b095be50fa5fa5c8` where a line says so.
- **Not a wf return.** No wf page was created, no wf command was run, and there is no pack hash. This file doesn't name the commit that contains it (WO §6 test 1). The final SHA is in Claude's reply.

## Why rev 2

Matthew answered rev 1's questions, and the follow-ups, while the Workshop Core Design was built (rulings D1–D50, v15; Matthew holds the file). He asked for these drafts to be rewritten to match, on 2026-12-01 ("Yes, rewrite them").

## Files touched

All five are rewritten, all under `docs/spec/drafts/signin/`. No other path was changed.

| File | What changed |
|---|---|
| `DESIGN.md` | §0 maps every rev 1 choice to the ruling that replaced it. The rest follows D1–D50: <ul><li>no page per builder</li><li>registries on `0010` and `NN00`</li><li>passes `05.NN` and sessions `06.NN` on the work page</li><li>states on the settled tails</li><li>a return always required</li><li>an honor system</li><li>models see page number and title only</li><li>conflicts warn except C0 and C9</li><li>the clerk runs on Matthew's PC</li></ul> |
| `RESEARCH.md` | §1 and §2 are unchanged. §3–§8 are rewritten for local first, VPS options kept for later, the honor system with keys kept for later, a backup copy on the PC, and no mirror |
| `TEST-PLAN.md` | T1–T10, all local on `127.0.0.1`. New T8 tests registry and revoke reach, and T9 tests that models see no addresses. The cloud handoff waits for the VPS |
| `QUESTIONS.md` | rev 1's Q1–Q9 mapped to the rulings that answered them; two new questions, S1 and S2 |
| `RETURN.md` | this file |

## Conflicts

- **Resolved by rulings:**
  - Two writers versus `format.md` §1.2: resolved by D1.
  - The mirror: removed by D47.
  - Slot pages: replaced by D17 and D27.
  - The secret scan: moved to the guardian by D49.
- **Still named, not resolved:**
  - A client-reported SHA versus KINDS §3. Kept as `trust: reported`, so it isn't a SHA fact (DESIGN.md §3.3).
  - The wf back-link (`7.8`). Any wf change is Prima's (D48).
  - The proxy record shape for a return Prima files on a builder's behalf.

## Marked UNKNOWN

- Whether wf builds are reproducible, and whether wf at the pin exposes `--version` or `BUILT-FROM`.
- Which branch holds a sub-lead page's log, for the match.
- The test wf page and branch.
- Where the backup copy goes (S2).
- VPS prices and who patches it, later.

## Stop-if check

- No wf run, no wf page created or edited, and no wf source or crate edited.
- No file already on `prima/build`, `returns` or `packs` edited.
- No host stood up, no sign-up and no spend.
- No secret in any file.
- Staged by path, pushed only to `claude-build/signin-core-2026-11-30`, no force and no merge.

## Axiom check

- **1:** registration, revoke, levels and both new questions are left to Matthew.
- **2:** uses the settled counter tails, the face jobs and the registry page, with no new id scheme.
- **4:** each section carries its why, and each rev 1 change cites its ruling (DESIGN.md §0).
- **6:** every move is a new entry, and a stale record never releases a claim.
- **7:** holes are named (the `7.8` back-link, the UNKNOWN list).
- **9:** this is the builder's view. It needs a check by someone else before it's seated.
