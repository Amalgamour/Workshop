# Return — core sign-in, Phase 1 (research and design)

- **Work order:** `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` on `prima/build`.
- **Builder:** Claude (Matthew's PC, worktree `D:\Git\claude\signin-core`).
- **Branch:** `claude-build/signin-core-2026-11-30`.
- **Base commit:** `prima/build` at `35cc5d31ac8a0464537602e3b2e38f98a4447e02`.
- **wf read at:** `origin/returns` `a7f2175bffffedea84afb139eaabbbe812acd160`, and the live pin `3a88c649a3a83b3612286597b095be50fa5fa5c8` where a line says so.
- **Not a wf return.** No wf page was created, no wf command was run, and there is no pack hash. This file does not name the commit that contains it (WO §6 test 1); the final SHA and links are in Claude's reply.

## Files touched

All new, all under `docs/spec/drafts/signin/`. No other path was changed.

| File | What it holds |
|---|---|
| `RESEARCH.md` | wf and compute as the predecessor; prior art (punch clocks, leases, queues, registries, API keys) with take and leave; five hosting options with rough cost; reach; auth and revoke; durability and restart; the link to wf and SeqAddr |
| `DESIGN.md` | authority split; slot page, work-card counters and session counters in SeqAddr terms; work-card template as field cards with a proposed `trust:` line; reported vs verified fields; card states; punch-in, punch-out, return report and return match; the assigner's one-step check with conflicts C0-C9; disconnect, stale and restart; one lineage; paper board; fit and conflicts with other designs |
| `TEST-PLAN.md` | T1-T11: clear assign, each conflict, two assigners at once, stale clock vs wf claim, complete handoff, retries, delayed or mismatched return, secrets, revoke, restart, who sees what. Windows and Linux steps. Timing targets are ESTIMATE |
| `QUESTIONS.md` | Q1-Q9 for Matthew, each with options, a default and a why |
| `RETURN.md` | this file |

## What I proposed

1. **The hosted service is the compute for slot pages only.** It never writes a wf page. wf stays authority for claims, returns, checks and close (t709u).
2. **One page per builder slot.** Work cards are `05.NN` counters; sessions are `06.NN` counters (seqAddr §5.1 already names face 06 "one counter per session").
3. **Three trust marks** on every field: `verified`, `cross-checked`, `reported`. Folder, machine, binary hash and git author stay `reported` until stronger checks exist.
4. **Assign is read, check and reserve in one transaction**, with compare-and-set on the clock seq and a fencing number. Two assigners cannot both win, in warn or refuse mode.
5. **Warn first, refuse later** per conflict (DESIGN.md §6.3). Auth (C0) and broken retries (C9) refuse from the first build. Reported-data conflicts never refuse.
6. **Ready for check only on a match** with the wf return on origin: page, pass, actor, pack hash, branch, commit, file.
7. **Silence is a mark, not a release.** No heartbeat, stale assignment, revoke or restart closes a session or touches a wf claim.
8. **Keys:** key id in records, secret hashed on the server, shown once, revoked by a new entry, two live keys per slot for rotation.

## Hosting default

**Option A: a small Linux VPS (DigitalOcean, Toronto), about $7 a month (ESTIMATE)**, running one Rust binary with SQLite. Fly.io (about $3-4, ESTIMATE) and Cloudflare Durable Objects ($5 minimum, ESTIMATE) are the alternatives. Nothing was signed up. Matthew picks (QUESTIONS.md Q1).

## Conflicts flagged (not resolved)

1. `format.md` §1.2 ("one compute ... only the compute writes") vs two writers (service and wf). Proposed: one writer per page, as a named override (Q7).
2. KINDS.md §3 ("SHA ... only ever compute-filled") vs a client-reported binary hash. Proposed: a SHA-shaped model answer with `trust: reported` (DESIGN.md §2.3; Q7).
3. The wf → slot back-link is missing (`7.8`) until a wf pass adds it (Q8).
4. A proxy-filed wf return needs the proxy record that the guardian review asked for; its shape is still open.

## Marked UNKNOWN

- Current vendor prices (all ESTIMATE, from search snippets on 2026-11-30); whether Matthew owns a domain; who patches a VPS; backup target off the host; Fly snapshot retention and Cloudflare restore on our plan.
- Whether the Linux box allows outbound HTTPS to a new host.
- Which secret store to use on WHITE01 and in Cursor.
- The band for slot pages and the work-card template (Q3).
- One name or a map between slot and `WF_AS` (Q2); case rule.
- Whether wf builds are reproducible; whether wf at the pin exposes `--version` or `BUILT-FROM`.
- Which branch holds a sub-lead page's log, for the match.
- Whether every heartbeat is a log entry.
- The secret-pattern list (Q9).
- The proxy record shape.
- The test wf page and branch; a way to drop a reply on the test host.

## Stop-if check

- No wf run, no wf page created or edited, no wf source or crate edited.
- No file already on `prima/build`, `returns` or `packs` edited.
- No host stood up, no sign-up, no spend.
- No secret in any file. Only environment-variable **names** appear in the test plan.
- Staged by path; pushed only to `claude-build/signin-core-2026-11-30`; no force; no merge.

## Axiom check

- **1:** registration, bands, host and visibility are left to Matthew (QUESTIONS.md).
- **2:** maps to wf's board columns, KINDS field lines and seqAddr faces; two differences named.
- **4:** each section has its why (DESIGN.md §10).
- **6:** every move is a new entry; nothing is closed by guessing.
- **7:** holes are named (`7.8` back-link, UNKNOWN list).
- **8:** wf facts are links to the entry and commit read, never copies.
- **9:** this design is the builder's view. It needs a hostile pass by someone else before it is seated.
