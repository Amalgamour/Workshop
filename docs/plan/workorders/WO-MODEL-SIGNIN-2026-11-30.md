# Work order: core sign-in, work cards, and punch clock

state: work order. Not a pack. Not law.
made: Mon Nov 30, 2026, about 2:30 PM EST, by Prima.
source: Matthew, t705u (2:22 PM EST), t706u (2:23 PM EST), t707u (2:40 PM EST), t708u (2:41 PM EST), t709u (2:45 PM EST, Codex review relayed by Matthew).
updated: Mon Nov 30, 2026, 2:46 PM EST, by Prima: folded Codex's Phase 1 review (t709u) into the goals, design, acceptance, decisions, and Claude prompt.
lead: Prima. Phase 1: Claude researches and designs. Build and hosting come after Matthew reviews the design.

This folder is new. There was no `docs/plan/workorders/` on prima/build.
The shape follows Prima's earlier briefs and frames: why, goals, MVP, who does each step, decisions, and the prompt to order the work.

---

## 1. Why (the gap)

Matthew's first words (t705u):

> So I realized we need to set up a signin system for our models. So they can register with a signin before they start using WF. So the compute can track for you who is working and on what. They punch in and out in each task when they start and what is running. When they are done with the return they did where and when. This is a gap I am seeing. I want to be able to have it launched so I can view it live. We need to plan this out. Perhaps we can have claude work on it?

His go-ahead and sharper scope (t707u, 2:40 PM EST):

> Lets get claude to start researching and designing the signin for the core so we have a work card for the models. So compute is how work is started and models are registered, so before you assign work you check the punch clock for who is working and where.

And (t708u, 2:41 PM EST):

> This is our first form of true interconnection. We'll want to actually host and run this so it starts to hold work for us not just github and local.

Sign-in is part of the **core** (the compute). It is not a side tool.
Models register with the compute.
The compute is how work is started.
Each model has a **work card**: what it holds, where, since when, and how the card moves through assigned, working, paused or stopped, return reported, and ready for check.

**Authority split (t709u, Codex):** the hosted service is the source of live work-card state. wf is the authority for claims, filed returns, checks, and close. A punch-out is not a return. A pushed commit alone is not a filed return. A stale clock record must never release a wf claim by itself.

Before any work is assigned, the assigner (Prima or the compute) checks the punch clock for who is working and where.
Assignment refuses or warns on a conflict. The check must work if two assigners act at once.

The punch clock and the work cards live in a **hosted, always-running service**.
That service is the source of live work-card state.
GitHub and local folders become mirrors or records, not the live clock.
This is our first form of true interconnection: work is held for us, not only in a repo or on one machine.

Today, wf only knows a typed name (`--as` or `WF_AS`).
It does not record which folder, which wf binary, which branch, or which git author was actually in use.
A model can start work, or a person can type that model's name, and the log will believe it.
Nothing checks the clock before a new assignment.
That is the gap.

### Evidence from today, Mon Nov 30

These are why a session should record the wf binary SHA, the folder, the branch, and the git identity at punch-in, and why those fields must be marked reported or verified.

1. **Wrong git author (catch 63 pending).**
   Catch 11 already recorded eight Prima commits authored `t <t@t>` on Nov 25, from a test setting left on in the shell.
   The same author is back on prima/build at `601ec387` (four commits with the right Prima trailer, authored `t <t@t>`: `21cdfd56`, `54217200`, `e6550f6c`, `601ec387`).
   Catch 11 said the setting was removed and the author would be confirmed Prima before later commits.
   That did not hold.
   Lineage does not show who acted (axiom 6).
   Cite: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/quality/CATCH-LOG.md (row 11).

2. **Stale or borrowed wf binaries (folder check today).**
   After the pin moved to `3a88c649`, each Grok folder was asked to rebuild wf there (roster; pin-move checklist step 4, still waiting on Checker-1's confirm).
   In today's folder check: Grok-4 used Grok-3's `wf.exe`; Grok-5 ran a Nov 19 cargo-installed wf; Grok-3's `BUILT-FROM` named the pin while its source was still a823.
   The log of any work those binaries did would not show that. A client-reported binary hash is not the same as an independently verified one.
   Cite: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md ; https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/repack-2026-11-29/PIN-MOVE-CHECKLIST.md (step 4 still open).

3. **Wrong folders are already a known catch.**
   Catch 13: a Claude prompt said `cd D:\Git\claude`, which is not its own repo.
   The roster still lists more than one folder for some builders (for example Grok-3: `C:\Users\misg\workshop\grok3` and `D:\Git\grok3`).
   Without a punch-in that records the real folder, we cannot tell which one ran. A client-reported folder is not proof.
   Cite: CATCH-LOG row 13; WORKER-ROSTER.md.

4. **What wf records today.**
   Live pin: `3a88c649a3a83b3612286597b095be50fa5fa5c8`, okayed by Matthew at 1:18 PM EST (t701s3132), on door 0400 face 08, entry 7.
   Writes need `--as` or `WF_AS`. Claim, return, check, signoff, close, grant, publish-pack, and withdraw already exist.
   The log `pages/<addr>/log.jsonl` is the authority for those acts. Faces are 00-08.
   That is a work log on GitHub or a local folder. It is not a live punch clock, and a clock must not override it.
   Cite: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0400/08.md ; https://github.com/Amalgamour/Workshop/blob/returns/src/lib.rs (WF_AS).

A related sign-in already exists on the reader app: WhoAmI pastes a secret token from `books/.identities`.
That must not be copied into logs, work cards, or the hosted board.
Cite: https://github.com/Amalgamour/Workshop/blob/prima/build/crates/compute/src/identity.rs ; https://github.com/Amalgamour/Workshop/blob/prima/build/app/components/WhoAmI.tsx

---

## 2. Goals

1. Sign-in lives in the **core**. Models register with the compute. The compute is how work is started.
2. Each model has a **work card**. The card moves through assigned, working, paused or stopped, return reported, and ready for check. Punch-out is not a return. A builder can stop without filing a return.
3. Before any work is assigned, the assigner (Prima or the compute) **checks the punch clock** for who is working and where. The check works if two assigners act at once. Assignment warns or refuses on a conflict, as designed. A stale clock record must never release a wf claim by itself.
4. The hosted, always-running service is the source of **live work-card state**. wf is the authority for claims, filed returns, checks, and close. GitHub and local are mirrors or records, not the live clock.
5. The service says what it really knows: the authenticated builder slot and server-recorded time are separate from client-reported machine, folder, binary hash, and Git identity. Each field is marked reported or independently verified. Secrets stay out of records and views. A lost credential can be revoked.
6. A lead can complete a handoff from another machine: see the activity and open the exact filed return, without anyone relaying a SHA or copying page files.
7. The record is append-only and honest (axiom 6). A record must never claim more than it shows. A pushed commit alone is not a filed return.
8. Phase 1 is research and design only. Building and standing up the host come after Matthew reviews the design.

---

## 3. Phase 1 (this Claude pass): research and design

Claude researches, then designs. It does not build wf, and it does not stand up or pay for a host.

Research must cover:

- Prior art for punch clocks, leases, and agent registries, and what we should take or leave.
- Hosting options for an always-on service, with a rough monthly cost, on a tight budget.
- How a model reaches the service, and how auth works without leaking tokens, including how a lost credential is revoked.
- Durability and backup of the live clock and work cards, including what happens if the host restarts.
- How the hosted state links to wf logs and SeqAddr pages (GitHub and local as mirrors or records, not the live source of work-card state).

The design must cover, in SeqAddr / page / face terms, and with templates as field-based (t657u, t660u: each field has an owner lead, a data kind, choices, and who fills it; a template's id is its SeqAddr plus title):

- Register and sign-in. Separate the authenticated builder slot and server-recorded time from client-reported machine, folder, binary hash, and Git identity. Mark each field as reported or independently verified. Say how stronger verification could work, who can see local paths and Git identities, and how a lost credential is revoked. No secrets in logs, cards, or views.
- The work card, and how it moves through **assigned**, **working**, **paused or stopped**, **return reported**, and **ready for check**.
- Punch-in at the start of a pass, with server time (not a typed time). Punch-out / stop is separate from a filed return. A builder can stop without filing a return. A pushed commit alone is not a filed return.
- What evidence moves a card to **ready for check**: the matching wf return, page, pass, pack hash, branch, and commit SHA. What the board says while that evidence is pending.
- The assigner's punch-clock check before any assignment, including two assigners acting at once. Name which conflicts warn in the first build and which would refuse later. For refusal mode, the conflict check and the reservation are one operation. Show what happens if a worker disconnects, an assignment goes stale, or the host restarts. A stale clock record must never release a wf claim by itself.
- How the hosted service (live work-card state) and wf (authority for claims, filed returns, checks, and close) stay in one lineage (axiom 6). A record must never claim more than it shows.

Later-phase notes (not this pass; defaults kept):

- Scaffolding first, under construction, when we build. wf does not yet refuse a claim that has no active session.
- A local static page may be a mirror of the board. The live source of work-card state is the hosted service.
- A Grok Bot Page/Canvas may show the same board later.

Where a design decision needs Matthew, Claude gives two or three options, a recommended default, and the reason.

---

## 4. Out of scope (Phase 1)

- Editing wf `src/` or any crate.
- Standing up, buying, or signing in to a host. No spend. No secrets in the repo.
- Seating the design as law, or opening a wf page, until Matthew says go after the design review.
- Implementing the assignment refusal or warning in wf in this pass (the design must specify it).
- Putting tokens, passwords, or keys in any log, card, or view.
- Rewriting the old `t <t@t>` commits. No force push. Catch 63 stays a new row; it does not rewrite the past.
- Starting Stage 2, or mixing this up with template-page identity (that's a different "identity").
- The Pong throwaway model (Matthew is still improving that game; it is not this work).

---

## 5. Steps (who and how)

1. **Matthew's go-ahead (done).**
   Who: Matthew, t707u at 2:40 PM EST, with t708u at 2:41 PM EST.
   How: He asked Claude to start researching and designing core sign-in and the work card, with a hosted clock that holds work for us.

2. **Codex review folded in (done).**
   Who: Codex, relayed by Matthew at t709u, 2:45 PM EST. Prima wrote it into this page.
   How: The five points in §2, §3, §6, §7, and the §9 prompt.

3. **Issue the Claude prompt.**
   Who: Matthew pastes the prompt in §9.
   How: One code box, on his PC. Claude uses a worktree under `D:\Git\claude`, not `D:\Git\claude` itself (catch 13).
   Status: pending his paste.

4. **Claude researches and designs (Phase 1).**
   Who: Claude, under Prima.
   How: Branch `claude-build/signin-core-2026-11-30` from `origin/prima/build`. Write only under `docs/spec/drafts/signin/`. No wf source edits. No host signup. Push only that branch. The return file cites the base commit and branch. The final pushed SHA and immutable file links go in Claude's reply, not as a self-SHA inside RETURN.md.

5. **Prima reviews the return.**
   Who: Prima.
   How: Check the design against this work order, including Codex's five points, hosting with cost, honest fields, and no secrets. Report to Matthew in plain words.

6. **Matthew reviews the design and picks a host from the costed options.**
   Who: Matthew.
   How: Rule on Claude's questions, or accept the defaults. Then we may pack a build and stand the service up. Not before.

7. **Later build and hosting (not this phase).**
   Who: Prima packs a wf pass after Matthew's go. A Grok builder implements. A checker who did not build it checks it (axiom 9). Hosting follows the option he picked.
   How: Follow the accepted design. Scaffolding first, unless he already chose otherwise. The hosted service holds live work-card state; wf stays the authority for claims, filed returns, checks, and close.

---

## 6. Acceptance tests (for the Phase 1 design)

The design pass is done when all of these hold:

1. The branch `claude-build/signin-core-2026-11-30` is on origin. No force push. No files outside `docs/spec/drafts/signin/`. RETURN.md cites the base commit and branch only. The final pushed SHA and immutable file links are in Claude's reply, not as a self-SHA inside that file.
2. Sign-in and the work card are designed in SeqAddr / page / face terms, with field-based templates (t657u, t660u). Each identity field is marked reported or independently verified. Authenticated builder slot and server-recorded time are separate from client-reported machine, folder, binary hash, and Git identity. The design says how stronger verification could work, who can see local paths and Git identities, and how a lost credential is revoked. No secrets in records or views.
3. Punch-out is separate from a filed return. The card states are designed: assigned, working, paused or stopped, return reported, and ready for check. A builder can stop without filing a return. A pushed commit alone is not a filed return. Evidence that moves a card to ready for check is defined: the matching wf return, page, pass, pack hash, branch, and commit SHA. The design shows what the board says while that evidence is pending.
4. The assigner's punch-clock check is designed for two assigners acting at once. The design names which conflicts warn in the first build and which would refuse later. For refusal mode, the conflict check and the reservation are one operation. Disconnect, stale assignment, and host restart are specified. A stale clock record must never release a wf claim by itself.
5. Hosting is designed, not stood up: options with a rough monthly cost (tight budget), how models reach it, auth without leaking tokens, durability and backup, and how hosted work-card state links to wf and SeqAddr records. Live work-card state is on the host; wf is the authority for claims, filed returns, checks, and close.
6. The eventual hosting test is written as a complete handoff (specified, not run, in this phase): a cloud builder punches in, stops, and files a return; a lead on Matthew's PC sees the activity and opens the exact filed return without anyone relaying a SHA or copying page files. Pass/fail is specified for delay, duplicate requests, and a delayed or mismatched wf return. A retry must not create a second work interval or return record.
7. Prior art (punch clocks, leases, agent registries) is cited, with what we take or leave.
8. The design ties the work card to the wf log as append-only lineage, and it never lets a record claim more than it shows.
9. Each section has a why against the axioms. Where a decision needs Matthew, there are two or three options, a recommended default, and the reason.

The later build and the stand-up of the host have their own acceptance, after this design is accepted.

---

## 7. Decisions for Matthew

t707u and t708u are his go-ahead on the work, with the scope above.
t709u (2:45 PM EST) is Codex's review, which Matthew asked Prima to fold in. The authority split, card states, concurrent assignment, field honesty, complete handoff test, and RETURN.md SHA rule come from that review.
A 👍 on this revision means proceed with the defaults still open below.
Q1 is settled, unless he says otherwise.
Where Claude later needs a new ruling, it will give two or three options, a recommended default, and the reason.

**Q1. Where should Claude write? (settled)**
- **A (settled):** `docs/spec/drafts/signin/` on `claude-build/signin-core-2026-11-30`.
- Why: this is research and design, like the guardian-layer and template-fields drafts. The branch name matches the core scope. Kept after t709u.

**Q2. Later build: should wf refuse a claim that has no active session? (later-phase default)**
- **A (default, later):** No, not in the first build. Scaffolding first, under construction. Punch-in writes a record. A later pass can add the refusal once the clock is proven.
- B: Yes, refuse claim without an active session in the first wf pass.
- Why A: Phase 1 does not edit wf. A hard gate too early would block real work if the clock is wrong. A stale clock must never release a wf claim by itself (t709u), so the clock does not outrank wf.

**Q3. Later build: how do we view the board first? (later-phase default)**
- **A (default, later):** The hosted service is the live work-card board. A local static page, or GitHub Pages, may be a mirror. A Grok Bot Page/Canvas may show the same data later.
- Why A: t708u, live work-card state is hosted, not GitHub or local alone.

**Q4. Hosting, after the design.**
- **A (default):** Claude lists always-on options with a rough monthly cost, on a tight budget, and proposes one. Matthew picks after he reviews the design. No one signs up or spends money in Phase 1.
- B: Matthew names a host now, before the research.
- Why A: he asked for research and design first. Cost, restart behaviour, and the complete handoff test should be visible before a pick.

**Q5. On a punch-clock conflict, should assignment warn or refuse? (later-phase default)**
- **A (default, later):** The design names which conflicts warn in the first build and which would refuse later (t709u). For refusal mode, the conflict check and the reservation are one operation. Until then, the first build warns.
- B: Refuse every named conflict from the first build, with check and reservation as one operation.
- Why A: he said "refuses or warns". Codex asked for a split, not a single gate. Warn first so a mistaken clock does not halt the shop, and so a clock record cannot override a wf claim.

### Phase 1 design rulings (Claude's QUESTIONS.md)

Matthew, t717s3210, 3:36 PM EST, Card 1; and t718u, 3:39 PM EST, shop board. Full write-up: `docs/checks/SIGNIN-PHASE1-RULINGS.md`. Claude's branch was not edited.

- **Q1 (host):** answered, t719u–t722u, 3:41–3:49 PM EST. He prefers a VPS because it can do more (clock, shop board later, wf tools, backups, repo mirror). He compared prices in CAD and chose to **prep for** the WHC self-managed VPS 2G (about C$18.99/mo, CAD billing, Canadian vendor). He will talk with his wife and set up hosting himself later this week. A local home server may come later. **DigitalOcean Toronto is the fallback. Nothing is bought yet.** Prep: `docs/plan/hosting/WHC-VPS-SETUP-PREP.md`. Full write-up: `docs/checks/SIGNIN-PHASE1-RULINGS.md`.
- **Q7:** A. One writer per page, as a temporary named override of `format.md` §1.2. Later goal remains one compute that runs both.
- **Q4:** For now (testing), Prima may register slots and revoke keys. Later, he authorizes or revokes models from the shop board.
- **Q5:** B. Builders may also see their own paths, machine names, and git emails (not other builders').
- **Q6:** A. A lead pulls a redacted export. No GitHub write key on the host.
- **Q8:** A. Both later wf packs; claim refusal only after tests T1–T11 pass.
- **Shop board (t718u):** the shop management software is customer-management software, run like an auto body shop. A Kanban board of pages and work orders shows the signed-in model on each card, pulled from the sign-in service. For now Prima assigns slot names in prompts. Models punch in and out, and each pack becomes a return tied to that slot. Later he authorizes or revokes from this board (Q4). The same small VPS should serve the clock and this board.

Card 2 (Q2, Q3, Q9) is still open.

---

## 8. Status

| When (EST) | Who | What |
|---|---|---|
| Mon Nov 30, 2026, about 2:30 PM | Prima | Wrote the first work order from t705u and t706u. |
| Mon Nov 30, 2026, 2:40 PM | Matthew (t707u) | Approved, with a sharper scope: sign-in in the core, a work card for each model, compute starts work, check the punch clock before any assignment. |
| Mon Nov 30, 2026, 2:41 PM | Matthew (t708u) | Added scope: first true interconnection; host and run the clock so it holds work for us, not only GitHub and local. |
| Mon Nov 30, 2026, 2:42 PM | Prima | Revised this page for t707u and t708u. Phase 1 is research and design. |
| Mon Nov 30, 2026, 2:45 PM | Matthew (t709u), Codex | Codex reviewed the work order. Matthew asked Prima to fold the five points into the page and the Claude prompt. |
| Mon Nov 30, 2026, 2:46 PM | Prima | Folded t709u into this page. Claude issue still pending Matthew's paste of §9. |
| Mon Nov 30, 2026, about 3:28 PM | Claude | Phase 1 returned on `claude-build/signin-core-2026-11-30`, tip `f5627346`, from `35cc5d31`. Five files under `docs/spec/drafts/signin/`. |
| Mon Nov 30, 2026, 3:31 PM | Prima | Prime review **PASS** (with notes): `docs/checks/SIGNIN-PHASE1-PRIME-REVIEW.md`. Catch 65 (git author is Mathias). QUESTIONS.md Q1–Q9 are ready for Matthew. No host, no spend. |
| Mon Nov 30, 2026, 3:36 PM | Matthew (t717s3210) | Card 1: Q7 A; Q4 Prima may register and revoke for testing, later from the shop software; Q5 B (builders see their own); Q6 A; Q8 A. Q1 not picked: he has a whc.ca account and idle sites, and asked what we need and for the options. |
| Mon Nov 30, 2026, 3:39 PM | Matthew (t718u) | Shop management is a Kanban shop board of pages and work orders, showing the signed-in model from the sign-in service. For now Prima assigns slot names in prompts; packs become returns tied to the slot. Later he authorizes or revokes from the board (Q4). |
| Mon Nov 30, 2026, 3:40 PM | Prima | Recorded the rulings and Q1 hosting research (including WHC) in `docs/checks/SIGNIN-PHASE1-RULINGS.md`. Recommended default: DigitalOcean Toronto, one small VPS for the clock and later the shop board. Q1 still his pick. No host, no spend. |
| Mon Nov 30, 2026, 3:41–3:49 PM | Matthew (t719u–t722u) | Prefers a VPS (clock, shop board later, wf tools, backups, repo mirror). Chose to prep for the WHC self-managed VPS 2G (about C$18.99/mo, CAD). He will talk with his wife and set up hosting himself later this week. A local home server may come later. Nothing bought. DigitalOcean Toronto kept as fallback. |
| Mon Nov 30, 2026, 3:51 PM | Prima | Recorded the Q1 ruling. Wrote `docs/plan/hosting/WHC-VPS-SETUP-PREP.md` (checkout picks, what to hand Prima, setup checklist). No signup, no keys, no spend. |

---

## 9. Claude prompt (paste as one block)

```
Builder: Claude (Matthew's PC, D:\Git\claude)

Claude, this is Prima, Matthew's chief engineer. Phase 1 is research and design only. Do not run wf, create or edit wf pages, or edit any file already on prima/build, returns, or packs. Do not stand up a host, sign up for a service, or spend money.

Matthew's words:

t705u (Mon Nov 30 2026, 2:22 PM EST): set up a sign-in system for our models, so they register and sign in before they use wf, and the compute can track who is working and on what. They punch in and out on each task. When they are done with the return, record where and when. He wants to view it live.

t707u (2:40 PM EST): "Lets get claude to start researching and designing the signin for the core so we have a work card for the models. So compute is how work is started and models are registered, so before you assign work you check the punch clock for who is working and where."

t708u (2:41 PM EST): "This is our first form of true interconnection. We'll want to actually host and run this so it starts to hold work for us not just github and local."

t709u (2:45 PM EST): Matthew relayed Codex's review. Fold it in. Keep the hosted service as the source of live work-card state, and wf as the authority for claims, filed returns, checks, and close.

The work order that governs this pass:
https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md
Read it end to end. Follow its Phase 1 scope, out of scope, acceptance tests, and the §7 defaults unless Matthew has changed them.

Workspace: D:\Git\claude is not its own repo (catch 13). Use a separate worktree, for example D:\Git\claude\signin-core, so the returns checkout at D:\Git\claude\wf-run\work stays clean.

Setup:
  git fetch origin
  Confirm a clean tree. If not, stop and report to Prima.
  Branch from origin/prima/build as claude-build/signin-core-2026-11-30.
  If that branch already exists on origin, stop and report. Do not check out prima/build, returns, or packs to write.
  Record the prima/build SHA you branched from (this is the base commit).
  You may git show other origin branches listed below. Do not write on them.

Read first, in this order (these files exist on origin today). Cite them. Do not silently override a ruling.

Work order, roster, pin, and the gap:
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/repack-2026-11-29/PIN-MOVE-CHECKLIST.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/CORE-RUN.md
  https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0400/08.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/quality/CATCH-LOG.md

How wf works today:
  https://github.com/Amalgamour/Workshop/blob/returns/src/lib.rs
  https://github.com/Amalgamour/Workshop/blob/returns/src/page.rs
  https://github.com/Amalgamour/Workshop/blob/returns/tests/wf.rs
  https://github.com/Amalgamour/Workshop/blob/returns/README.md
  https://github.com/Amalgamour/Workshop/blob/bench/bench/README.md

Axioms, addresses, and related designs (do not redo them; say how core sign-in and the work card fit, and flag conflicts):
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/Axioms.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/seqAddr.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/format.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/WF-SUBLEAD-PYRAMID.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/TEAM-ROLES-PROPOSAL.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROLES.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/drafts/GUARDIAN-LAYER.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/drafts/TEMPLATE-FIELDS.md
  https://github.com/Amalgamour/Workshop/blob/claude-build/template-fields-2026-11-29/docs/spec/template-fields/IDENTITY.md
  https://github.com/Amalgamour/Workshop/blob/claude-build/template-fields-2026-11-29/docs/spec/template-fields/KINDS.md
  https://github.com/Amalgamour/Workshop/blob/claude-build/project-management-design-2026-11-28/docs/spec/PROJECT-MANAGEMENT-DESIGN.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/crates/compute/src/identity.rs
  https://github.com/Amalgamour/Workshop/blob/prima/build/app/components/WhoAmI.tsx

Facts you must not treat as already solved:
- Sign-in is part of the core (the compute), not a side tool. Models register with the compute. The compute is how work is started.
- The hosted service is the source of live work-card state. wf is the authority for claims, filed returns, checks, and close (t709u, Codex).
- Each model has a work card that moves through assigned, working, paused or stopped, return reported, and ready for check. Punch-out is not a return. A builder can stop without filing a return. A pushed commit alone is not a filed return.
- Before any work is assigned, the assigner checks the punch clock for who is working and where. The check must work if two assigners act at once. A stale clock record must never release a wf claim by itself.
- wf today trusts a typed name (`--as` / WF_AS). It does not verify the folder, the wf binary SHA, the branch, or the git author, and it does not check a punch clock before assign.
- Client-reported machine, folder, binary hash, and Git identity are not the same as independently verified facts. Today's folder check is why: Grok-4 used Grok-3's wf.exe; Grok-5 ran a Nov 19 cargo-installed wf; Grok-3's BUILT-FROM named the pin while its source was still a823. Mark each field reported or independently verified.
- The reader-app WhoAmI sign-in uses secret tokens in books/.identities. Do not put tokens, passwords, or keys in any log, work card, or board. Name how auth works without those secrets appearing there, and how a lost credential is revoked.
- docs/spec/template-fields/IDENTITY.md is about a template's SeqAddr and title, not a worker session. Do not mix the two. Templates are field-based (t657u, t660u): each field has an owner lead, a data kind, choices, and who fills it; a template's id is its SeqAddr plus title. Fit the work card to that shape.
- GUARDIAN-LAYER.md and TEMPLATE-FIELDS.md are drafts. The project-management design is on claude-build/project-management-design-2026-11-28 and is not merged to prima/build.
- The live wf pin is 3a88c649, on door 0400 face 08, entry 7. Faces in wf today are 00-08. The log pages/<addr>/log.jsonl is wf's authority on disk; the hosted clock is the live work-card source and must not override a wf claim.
- Catch 13: D:\Git\claude is not its own repo. Catch 11, and prima/build at 601ec387 authored t <t@t> (catch 63 pending): git identity can be wrong even when the trailer is right. Pin-move checklist step 4 is still open.

Job: write only under docs/spec/drafts/signin/ on claude-build/signin-core-2026-11-30. Touch no other paths. No optional prototype is required in this phase (the live board is the hosted service, to be stood up after Matthew reviews). A paper walkthrough of the board is enough. Do not edit wf src or crates. Do not stand up a host.

Write these (plain words, short lines, one idea at a time; cite file and section or line; label every guess UNKNOWN). Where a design decision needs Matthew, give two or three options, a recommended default, and the reason.

1. docs/spec/drafts/signin/RESEARCH.md
   Prior art for punch clocks, leases, and agent registries: what we should take or leave, with cites.
   Hosting options for an always-on service that holds the punch clock and work cards. Rough monthly cost for each option, on a tight budget. How a model reaches it. Auth without leaking tokens, and how a lost credential is revoked. Durability, backup, and host restart. How hosted work-card state links to wf logs and SeqAddr pages (GitHub and local as mirrors or records). Propose one option as (default), with a why, for Matthew to pick later. Do not sign up.

2. docs/spec/drafts/signin/DESIGN.md
   Core sign-in and the work card, in SeqAddr / page / face terms, with field-based templates (t657u, t660u).
   Register and sign-in. Separate the authenticated builder slot and server-recorded time from client-reported machine, folder, binary hash, and Git identity. Mark each field as reported or independently verified. Say how stronger verification could work, who can see local paths and Git identities, and how a lost credential is revoked. No secrets in records or views.
   The work card states: assigned, working, paused or stopped, return reported, and ready for check.
   Punch-in at the start of a pass, with server time (not typed). Punch-out / stop is separate from a filed return. A builder can stop without filing a return. A pushed commit alone is not a filed return.
   Evidence that moves a card to ready for check: the matching wf return, page, pass, pack hash, branch, and commit SHA. What the board says while that evidence is pending.
   The assigner's punch-clock check before any work is assigned, including two assigners acting at once. Which conflicts warn in the first build, and which would refuse later (work order Q5). For refusal mode, the conflict check and the reservation are one operation. What happens if a worker disconnects, an assignment goes stale, or the host restarts. A stale clock record must never release a wf claim by itself.
   How the hosted service (live work-card state) and wf (authority for claims, filed returns, checks, and close) stay in one append-only lineage (axiom 6). A record must never claim more than it shows.
   Later-phase notes only: scaffolding first (Q2); a local page may mirror the board (Q3). Do not treat those as this pass's deliverable.

3. docs/spec/drafts/signin/TEST-PLAN.md
   How we will prove it, once built. Must include:
   - The punch-clock check: assign when the clock is clear; warn or refuse on a named conflict; two assigners acting at once; a stale clock record must not release a wf claim.
   - A complete handoff: a cloud builder punches in, stops, and files a return; a lead on Matthew's PC sees the activity and opens the exact filed return without anyone relaying a SHA or copying page files.
   - Pass/fail for delay, duplicate requests, and a delayed or mismatched wf return. A retry must not create a second work interval or return record.
   Say what is measured, the pass/fail line, and the exact commands or steps on Windows and Linux. Every claim of "live" must come from a measurement in a later phase, or be labelled ESTIMATE in this phase.

4. Why-first, in each doc or in QUESTIONS.md
   For each section, say why it exists against the axioms. End with Matthew-facing questions. Each question has two or three options, a recommended default, and a why (t189u), including the host pick and who may see local paths and Git identities.

5. docs/spec/drafts/signin/RETURN.md
   Cite the base commit (the prima/build SHA you branched from) and the branch name claude-build/signin-core-2026-11-30. Do not put the final pushed SHA of this work inside RETURN.md, so the file does not have to name the commit that contains it. In your reply after the push, give the final commit SHA and immutable GitHub file links (blob links that include that SHA). Also in the return file: what you proposed, what you marked UNKNOWN, files touched, and the hosting option you recommend as (default) with its rough monthly cost.

Stop if you would create a wf page, run wf, edit a file already on prima/build, push to any other branch, put a secret in a log, stand up a host, spend money, or edit wf source.

Security (verbatim): stage files by path only (never add -A/./commit -a). push only to the granted branch, never merge into main, never force push. never print, copy or commit a token/password/key; report where without its value.

Commit with trailer:
  Builder: Claude
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
If the running model is not Opus 5.5, keep Builder: Claude and put the current model name in the same Co-Authored-By form.

Push only: git push origin HEAD:claude-build/signin-core-2026-11-30
Never force. Never merge into main, prima/build, returns, or packs. Never touch the protected claude branch.

Finish: reply with the final commit SHA, the output of
  git ls-remote origin refs/heads/claude-build/signin-core-2026-11-30
and immutable GitHub blob links (the SHA plus each file path) to the files you wrote.

End.
```

End of work order.
