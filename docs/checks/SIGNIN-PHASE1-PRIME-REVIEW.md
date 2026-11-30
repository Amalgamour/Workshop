# Prime review of sign-in Phase 1 (Claude)

Written by Prima, Mon Nov 30, 2026, about 3:31 PM EST. Work order: `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (seated on `prima/build` at `35cc5d31`, still that text on today's tip). Rules: Phase 1 is research and design only (t707u–t709u). t715u: this review, then QUESTIONS.md to Matthew. No host, no spend, no wf run.

## 1. What was reviewed

- Branch: `claude-build/signin-core-2026-11-30`
- Tip: `f5627346aa6d9228938c7112e363685a18ff7267` (verified on origin with `git ls-remote`; one commit)
- From: `prima/build` `35cc5d31ac8a0464537602e3b2e38f98a4447e02` (the work-order fold-in, ancestor of today's `prima/build` tip `2a304044e4861db08ef42ad42ac512d98041ae49`)
- Files added (only these, only under the grant `docs/spec/drafts/signin/`):
  - [RESEARCH.md](https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RESEARCH.md)
  - [DESIGN.md](https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/DESIGN.md)
  - [TEST-PLAN.md](https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/TEST-PLAN.md)
  - [QUESTIONS.md](https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/QUESTIONS.md)
  - [RETURN.md](https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RETURN.md)
- Branch views: https://github.com/Amalgamour/Workshop/tree/claude-build/signin-core-2026-11-30/docs/spec/drafts/signin
- No file outside the grant. No wf run. No host. No secrets in the five files (pattern scan for `ghp_`, `github_pat_`, `sk-`, `xai-` values: none).
- Commit author and committer: `Mathias <amalgamoure@gmail.com>` (the machine user). Trailers: `Builder: Claude` and `Co-Authored-By: Claude Opus 5.5`. Claude named this in the return. Catch 65. The commit was not rewritten.

`prima/build` moved after the base (catch 63-64, then Checker-1 roster). `origin/returns` moved from the SHA Claude read (`a7f2175b`) to `fe1fc3bec612adbe22961ba984ed0c039b64ac0b`. Pin `3a88c649a3a83b3612286597b095be50fa5fa5c8` is still not an ancestor of either returns tip. Claude's note is true; cites that differ name both SHAs.

Edit rate of Claude's drafts: **0%**. This review does not change those five files.

## 2. Verdict

**PASS**, with notes (catch 65, and one small cite slip). Phase 1 may go to Matthew for Q1–Q9. Do not stand up a host, spend, or start a wf pass until Matthew answers the first widget card (see §8).

## 3. Work-order §6 acceptance tests

| # | Test | Result | Cite |
|---|---|---|---|
| 1 | Branch on origin, no force, only the grant folder, RETURN.md cites base and branch only, final SHA in the reply not in the file | **PASS** | `git ls-remote` tip `f5627346`. Diff vs `35cc5d31`: five new files under `docs/spec/drafts/signin/` only. RETURN.md lines 5–8 name base `35cc5d31` and the branch, and say "The tip SHA is in my reply, not here." The file does not name `f5627346`. |
| 2 | Sign-in and work card in SeqAddr (page, face, counter). Field-based templates. Fields marked reported vs independently verified. Slot and server time kept apart from client-reported machine, folder, binary hash, git identity. Stronger verification named, with limits. Who may see paths and identities. Credential revocation. No secrets in records or views. | **PASS** | DESIGN §2 (slot page, faces 00/01/04/05/06/08, template face 02). DESIGN §3.1–3.6 (three trust marks; field table; five later checks and their limits; person and Prime only for paths/IPs/identities; revoke does not close sessions or touch wf; key ids only, header dropped, pattern scan). RESEARCH §5. |
| 3 | Punch-out is not a return. Card states: assigned → working → paused/stopped → return reported → ready for check. A builder can stop without filing a return. A pushed commit is not a filed return. Evidence for ready-for-check is a matching wf return (page, pass, pack hash, branch, commit SHA). The board shows the card while that evidence is pending. | **PASS** | DESIGN §4 states and rules; §5.3–5.5 match table. TEST-PLAN T5, T7 "Commit only" row. |
| 4 | Assignment check for two assigners at once. Which conflicts warn first vs refuse later. Refusal mode: check and reservation are one operation. Disconnect, stale assignment, and host restart are specified. A stale clock record never releases a wf claim by itself. | **PASS** | DESIGN §6.1–6.4 (compare-and-set, one transaction, fencing number, C0–C9, "A stale clock record never releases a wf claim by itself"). TEST-PLAN T2, T3, T4, T10. |
| 5 | Hosting is designed, not stood up. Research covers options and rough monthly cost, auth without leaking tokens, durability and backup, and the link to wf and SeqAddr. The hosted service is the source of live work-card state. wf stays the authority for claims, filed returns, checks, and close. | **PASS** | RESEARCH §3–§7. DESIGN §1 authority split. No host, no signup. Costs labeled ESTIMATE, with vendor URLs (see §6). |
| 6 | The complete handoff test is specified, not run: a cloud builder punches in, stops, and files a return; a lead on Matthew's PC sees the activity and opens the exact filed return, with no one relaying a SHA or copying page files. Pass/fail is defined for delay, duplicates, a delayed or mismatched wf return, and a retry that must not create a second work interval or return record. | **PASS** | TEST-PLAN T5 (D1/D2 targets labeled ESTIMATE), T6, T7. |
| 7 | Prior art is cited. For each source: what is taken, and what is left because our axioms or wf already cover it. | **PASS** | RESEARCH §2, summary table §2.6. |
| 8 | The design ties the work card to the wf log in an append-only way, and never claims more than it shows. | **PASS** | DESIGN §7 (same entry shape as wf, pointers to wf lines, corrections are new entries, "working" means an open session exists). |
| 9 | Every design choice can say why, against the axioms. Where Matthew must decide, the write-up gives two or three options, a recommended default, and why. | **PASS** | DESIGN §10 axiom check. QUESTIONS.md Q1–Q9, each with options, a default, and why. |

## 4. Codex's t709u points

| # | Point | Result | Cite |
|---|---|---|---|
| 1 | Separate punch-out from return; card states; stop without a return; a push is not a filed return; match evidence; board while pending | **PASS** | DESIGN §4–§5; TEST-PLAN T5, T7 |
| 2 | Two assigners; warn vs refuse; check + reserve one operation; disconnect / stale / restart; stale clock never releases a wf claim | **PASS** | DESIGN §6; TEST-PLAN T2–T4, T10 |
| 3 | What the service knows: authenticated slot + server time vs client-reported machine / folder / binary hash / git identity; marks; stronger verification; who can see paths; revoke; no secrets | **PASS** | DESIGN §3; RESEARCH §5; TEST-PLAN T8, T9, T11 |
| 4 | Complete handoff test, with delay, duplicates, delayed or mismatched wf return, and retry rules | **PASS** | TEST-PLAN T5–T7 |
| 5 | RETURN.md cites base and branch only; final SHA and immutable links stay in the reply | **PASS** | RETURN.md lines 5–8; the tip SHA is in Claude's reply, not in the file |

## 5. Claude's conflict claims, checked

| Claim | Result |
|---|---|
| `format.md` §1.2 says one compute per repository, and only the compute writes. This design has two writers (the service and wf) on different pages. | **True.** `docs/spec/format.md` §1.2, line 41: "One compute per repository. Only the compute writes to disk. Many writers at once is solved by the compute." Claude does not hide this. It is Q7, with a proposed temporary reading (one writer per page now, later one compute that runs both). |
| KINDS.md §3 says SHA and timestamp are only ever compute-filled. A client-reported binary hash would break that unless it is marked as a model answer with `trust: reported`. | **True.** `docs/spec/template-fields/KINDS.md` §3. DESIGN §2.3 names the override and leaves it to Matthew (Q7). |
| The wf → slot back-link is missing (`7.8`) until a later wf pass. | **True, and honest.** DESIGN §2.2: the service may not write wf pages (WO §4). The board is to say "back-link from wf: missing" on every card. Q8 proposes a later wf change. Axiom 8 is named, not waived. |
| A proxy-filed return needs the guardian review's named proxy record. | **True.** Guardian review Q1 default (Matthew, Nov 29–30): add a named proxy record now; the shape is still open. DESIGN §5.5 and TEST-PLAN T7 use that. |
| `origin/returns` `a7f2175b` does not contain pin `3a88c649`. | **True.** `3a88c649` is not an ancestor of `a7f2175b` or of today's `fe1fc3be`. Claude names both SHAs where line numbers differ. Cites I re-checked against `a7f2175b` hold: `src/log.rs:32-43` (`WF_NOW`), `:96-99` (entry shape), `:103` (`sync_all`); `src/page.rs:199-200` (wf kinds, no `assign`); README line 88 (STALE after 24 hours). `crates/compute/src/identity.rs:23-24` (lowercase names) and the module rule that the server sets the actor from the key also hold. |

Small cite slip, not a fail: DESIGN §9, WF-SUBLEAD-PYRAMID row, says who may assign which pages is UNKNOWN "until the pyramid is seated (Q2)". Q2 is about one slot name vs a map, not the pyramid. The UNKNOWN itself is fair.

## 6. Hosting costs, labels, secrets, axioms

- Cost numbers are labeled **ESTIMATE**. RESEARCH §3.1 lists sources read 2026-11-30 "via search snippets; confirm on vendor pages": DigitalOcean droplets and weekly backups (20% of droplet price), Hetzner CX23, Fly.io 2026 pricing, Cloudflare Durable Objects. Default A is DigitalOcean Toronto, $6 droplet + $1.20 weekly backup ≈ **$7/mo**. Alternates: Fly.io **~$3–4**, Cloudflare **$5** minimum. I did not re-open the vendor pages in this review; the labels and the "confirm on the page" note are honest (axiom 6).
- Heartbeat (5 min), silent (30 min), stale assignment (24 h, matching wf STALE), match poll (60 s), and T5 delay targets are all labeled **ESTIMATE**.
- UNKNOWN lists in RESEARCH §8, DESIGN §12, TEST-PLAN, QUESTIONS, and RETURN are real open items, not hidden.
- No secrets in the drafts. Design keeps secrets out of logs, cards, views, mirrors, prompts, and returns (DESIGN §3.6, RESEARCH §5, TEST-PLAN T8).
- Axiom check (DESIGN §10): authority split (1), SeqAddr not a second id and the 7.8 hole named (2, 8), trust marks never claim more than shown (4, 6, 9), personal data only where granted (1), states as new steps and stop without a return (6, 7), silence is not a release (1, 7). I agree with this reading.

## 7. Catch

Catch **65** in `docs/quality/CATCH-LOG.md`: the Phase 1 tip is authored by the machine user Mathias, not by Claude. Left as is (a fix would need a rewrite or a force push). Trailers already name Claude. Same family as catch 11 and catch 63: the git author must be true.

## 8. Questions for Matthew (plain words)

Use two widget cards. Mark Claude's default as the primary choice and add "(default)". 👍 means proceed with the proposed answers. Prima's take is below, checked against the axioms.

**Card 1 — answer these before any host is stood up (most important):** Q1, Q7, Q4, Q5, Q6, Q8.

**Card 2 — can follow shortly:** Q2, Q3, Q9.

### Q1. Where should the clock live?

One always-on small computer that holds the live punch clock.

- **A (default):** a small Linux VPS in Toronto at DigitalOcean, about **$7 a month** (estimate: $6 machine + $1.20 weekly backup). Close to you. Our own Rust program. Easy to move later.
- **B:** Fly.io, about **$3–4 a month**. Cheaper. The disk sits on one of their machines; a host loss means a restore from a snapshot.
- **C:** Cloudflare, **$5 a month** minimum. Least upkeep, but the code is tied to their runtime and is not plain Rust.

Claude's default: **A**. Prima: **agree.** We need a clock we can run and inspect (axiom 5), in Rust as `format.md` §5 already says. The $3–4 saving on B is small next to a lost clock (t708u: it has to hold work for us). Confirm the vendor page before any signup. Nothing is signed up in this phase.

### Q2. One name for a slot, or a map?

Should the punch-clock name and the name wf already uses (`WF_AS`, like `Grok-4`) be the same word?

- **A (default):** yes, one name. A match ignores letter case.
- **B:** no, keep a map between them.

Claude's default: **A**. Prima: **agree**, with one note. Axiom 2: do not invent a second name system. Our compute already requires lowercase names (`identity.rs:23-24`), and today's wf names use mixed case (`Grok-4`). "Ignore case" is the least new rule. Do not add a map unless a real clash appears.

### Q3. Where do the new pages live?

Slot pages and the work-card template need a home in the books. Phase 1 does not need the number yet.

- **A (default):** leave the band open. Pick it when we build, in a later ruling.
- **B:** name a band now.

Claude's default: **A**. Prima: **agree.** Axiom 1: a band is a ruling. Axiom 7: leave a missing thing missing until it is needed.

### Q4. Who may register a slot, and who may revoke a key?

- **A (default):** you register every slot. You, or Prima acting for you with a recorded proxy, may revoke a key. Effect is immediate. Open work is not closed by the revoke, and wf is not touched.
- **B:** only you may revoke.
- **C:** a named list of people may register and revoke.

Claude's default: **A**. Prima: **agree.** Axiom 1: a slot is a grant from you. Revoke must be fast when a key leaks. Prima already files some returns as proxy (t641u); the guardian review already asked for a named proxy record. The revoke must be written the same way.

### Q5. Who may see local paths, machine names, IPs, and git emails?

- **A (default):** you and Prima only. Everyone else sees the slot, the card, the times, the wf links, and the trust marks, but not those personal fields.
- **B:** builders may also see their own.
- **C:** the public board may see them.

Claude's default: **A**. Prima: **agree.** Axiom 1: personal data is shown only where you granted it. A handoff does not need a folder path. Prima does need those fields to catch a wrong folder or a wrong git name (axiom 6; catch 11 and catch 13).

### Q6. How does the clock leave a record in git?

- **A (default):** a lead (you or Prima) pulls a redacted export and commits it. The host holds **no** GitHub write key.
- **B:** the service pushes the redacted log itself. That needs a narrowly scoped write key on the host, never a key that can write `pages/`.
- **C:** no git mirror in the first build. The host and its backups are enough.

Claude's default: **A**. Prima: **agree.** A GitHub write key on the clock host is a new way to write the repo (axiom 1). TEST-PLAN T4 is easier to prove if the service has no write key. The mirror is a record, not the live source (axiom 6).

### Q7. One compute, or two writers for a while?

Our book law (`format.md` §1.2) says one compute per repository, and only that compute writes. This design has the punch-clock service writing slot pages, and wf writing work pages.

- **A (default):** for construction, allow one writer per page: the service writes slot pages, wf writes wf pages. Write that down as a named, temporary override. The later goal is one compute that runs both.
- **B:** do not start until one program is both the clock and wf.
- **C:** treat "one writer per page" as the new standing rule.

Claude's default: **A**. Prima: **agree with A as a temporary construction override only, not as a new standing law.** Axiom 2: a named override is how a difference is written; a silent rewrite of §1.2 is not. Axiom 6: do not claim the law already changed. B would block t708u until a much larger merge. Do not pick C.

### Q8. Two later, small wf changes?

These are not in Phase 1. They would be later packs, after the clock itself is proven.

- **A (default):** two small later passes. First: wf `claim` and `return` carry the slot page and session, so wf itself writes the missing back-link (the 7.8 hole). Second, only after tests T1–T11 pass: wf may refuse a `claim` when the clock is in refuse mode and the slot has no session.
- **B:** the back-link only, never a claim refusal.
- **C:** no wf change.

Claude's default: **A**. Prima: **agree.** Axiom 8: a one-way link is a named hole, and wf must write its own back-link (the service must not write wf pages). Axiom 9: each later pass can be checked on its own. The claim-refusal pass must wait until the clock is proven, or a clock bug could block real work.

### Q9. What secret-like text should the clock refuse to store?

- **A (default):** a short list: `ghp_`, `github_pat_`, `sk-`, `xai-`, and a private-key block. A match is refused and not stored.
- **B:** a longer list, named in the build pack.
- **C:** no scan in the first build; rely on "do not put secrets in fields".

Claude's default: **A**. Prima: **agree.** A leaked secret cannot be taken back. The guardian review (F8) already asked for a pattern scan. A short list is cheap and can grow later. C is too weak for the first build.

## 9. What is next

1. Matthew answers Card 1 (Q1, Q7, Q4, Q5, Q6, Q8). Card 2 can follow.
2. After those answers, a later phase may stand up a host and build. Not this pass. No signup from this review.
3. Grok Build work waits for coming weeks (t715u). The wf and this sign-in service stay the priority.
