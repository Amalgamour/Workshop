# Work order: core sign-in, work cards, and punch clock

state: work order. Not a pack. Not law.
made: Mon Nov 30, 2026, about 2:30 PM EST, by Prima.
source: Matthew, t705u (2:22 PM EST), t706u (2:23 PM EST), t707u (2:40 PM EST), t708u (2:41 PM EST).
updated: Mon Nov 30, 2026, 2:42 PM EST, by Prima: Matthew's go-ahead (t707u) with a sharper scope, plus t708u (hosted interconnection).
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
Each model has a **work card**: what it holds, where, since when, punch in and out per task, and the return where and when.
Before any work is assigned, the assigner (Prima or the compute) checks the punch clock for who is working and where.
Assignment refuses or warns on a conflict.

The punch clock and the work cards live in a **hosted, always-running service**.
That service is the source of live state.
GitHub and local folders become mirrors or records, not the live clock.
This is our first form of true interconnection: work is held for us, not only in a repo or on one machine.

Today, wf only knows a typed name (`--as` or `WF_AS`).
It does not record which folder, which wf binary, which branch, or which git author was actually in use.
A model can start work, or a person can type that model's name, and the log will believe it.
Nothing checks the clock before a new assignment.
That is the gap.

### Evidence from today, Mon Nov 30

These are why a session should record the wf binary SHA, the folder, the branch, and the git identity at punch-in.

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
   The log of any work those binaries did would not show that.
   Cite: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md ; https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/repack-2026-11-29/PIN-MOVE-CHECKLIST.md (step 4 still open).

3. **Wrong folders are already a known catch.**
   Catch 13: a Claude prompt said `cd D:\Git\claude`, which is not its own repo.
   The roster still lists more than one folder for some builders (for example Grok-3: `C:\Users\misg\workshop\grok3` and `D:\Git\grok3`).
   Without a punch-in that records the real folder, we cannot tell which one ran.
   Cite: CATCH-LOG row 13; WORKER-ROSTER.md.

4. **What wf records today.**
   Live pin: `3a88c649a3a83b3612286597b095be50fa5fa5c8`, okayed by Matthew at 1:18 PM EST (t701s3132), on door 0400 face 08, entry 7.
   Writes need `--as` or `WF_AS`. Claim, return, check, signoff, close, grant, publish-pack, and withdraw already exist.
   The log `pages/<addr>/log.jsonl` is the truth on disk. Faces are 00-08.
   That is a work log on GitHub or a local folder. It is not a live punch clock.
   Cite: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0400/08.md ; https://github.com/Amalgamour/Workshop/blob/returns/src/lib.rs (WF_AS).

A related sign-in already exists on the reader app: WhoAmI pastes a secret token from `books/.identities`.
That must not be copied into logs, work cards, or the hosted board.
Cite: https://github.com/Amalgamour/Workshop/blob/prima/build/crates/compute/src/identity.rs ; https://github.com/Amalgamour/Workshop/blob/prima/build/app/components/WhoAmI.tsx

---

## 2. Goals

1. Sign-in lives in the **core**. Models register with the compute. The compute is how work is started.
2. Each model has a **work card**: what it holds, where it is, since when, punch in and out per task, and the return where and when.
3. Before any work is assigned, the assigner (Prima or the compute) **checks the punch clock** for who is working and where. Assignment refuses or warns on a conflict.
4. The punch clock and the work cards are held by a **hosted, always-running service**. That service is the source of live state. GitHub and local are mirrors or records.
5. Models can reach the service from more than one machine, with auth that does not leak tokens. The live board shows a punch-in from another machine.
6. The record is append-only and honest (axiom 6). A record must never claim more than it shows. Work cards and SeqAddr/wf records stay linked.
7. Phase 1 is research and design only. Building and standing up the host come after Matthew reviews the design.

---

## 3. Phase 1 (this Claude pass): research and design

Claude researches, then designs. It does not build wf, and it does not stand up or pay for a host.

Research must cover:

- Prior art for punch clocks, leases, and agent registries, and what we should take or leave.
- Hosting options for an always-on service, with a rough monthly cost, on a tight budget.
- How a model reaches the service, and how auth works without leaking tokens.
- Durability and backup of the live clock and work cards.
- How the hosted state links to wf logs and SeqAddr pages (GitHub and local as mirrors or records, not the live source).

The design must cover, in SeqAddr / page / face terms, and with templates as field-based (t657u, t660u: each field has an owner lead, a data kind, choices, and who fills it; a template's id is its SeqAddr plus title):

- Register and sign-in (name, model family, builder slot such as Grok-3, machine and folder, wf binary SHA, git identity), verified without secrets in the log or on the board.
- The work card: what it holds, where, since when, punch in and out per task, return where and when.
- Punch-in at the start of a pass, with the clock (not a typed time). Punch-out on the return (where, when, return file, commit SHA). Idle and abandoned work.
- The assigner's punch-clock check, and what counts as a conflict (same model already in, same page already held, stale card, and so on).
- How a later build would warn or refuse an assignment that conflicts.
- How the hosted service, the wf log, and SeqAddr records stay in one lineage.

Later-phase notes (not this pass; defaults kept from the first draft):

- Scaffolding first, under construction, when we build. wf does not yet refuse a claim that has no active session.
- A local static page may be a mirror of the board. The live source is the hosted service.
- A Grok Bot Page/Canvas may show the same board later.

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
   How: He asked Claude to start researching and designing core sign-in and the work card, with a hosted clock that holds work for us. This revision is that go-ahead, with the sharper scope written down.

2. **Issue the Claude prompt.**
   Who: Matthew pastes the prompt in §9.
   How: One code box, on his PC. Claude uses a worktree under `D:\Git\claude`, not `D:\Git\claude` itself (catch 13).
   Status: pending his paste.

3. **Claude researches and designs (Phase 1).**
   Who: Claude, under Prima.
   How: Branch `claude-build/signin-core-2026-11-30` from `origin/prima/build`. Write only under `docs/spec/drafts/signin/`. No wf source edits. No host signup. Push only that branch. Return the SHA and file links.

4. **Prima reviews the return.**
   Who: Prima.
   How: Check that the design is core-shaped, has work cards, has the punch-clock check before assign, covers hosting with cost, keeps the log honest, and has no secrets. Report to Matthew in plain words.

5. **Matthew reviews the design and picks a host from the costed options.**
   Who: Matthew.
   How: Rule on Claude's questions, or accept the defaults. Then we may pack a build and stand the service up. Not before.

6. **Later build and hosting (not this phase).**
   Who: Prima packs a wf pass after Matthew's go. A Grok builder implements. A checker who did not build it checks it (axiom 9). Hosting follows the option he picked.
   How: Follow the accepted design. Scaffolding first, unless he already chose otherwise. The hosted service becomes the live clock; GitHub and local stay mirrors or records.

---

## 6. Acceptance tests (for the Phase 1 design)

The design pass is done when all of these hold:

1. The branch `claude-build/signin-core-2026-11-30` is on origin, with a return note and full GitHub links. No force push. No files outside `docs/spec/drafts/signin/`.
2. Sign-in, the work card, punch-in, and punch-out are designed in SeqAddr / page / face terms, with field-based templates (t657u, t660u). Clock time is taken from the clock, not typed. Verification does not put secrets in the log or on the board.
3. The design says that before any work is assigned, the assigner checks the punch clock for who is working and where, and that assignment refuses or warns on a conflict. It names what a conflict is, with a worked example.
4. Hosting is designed, not stood up: options with a rough monthly cost (tight budget), how models reach it, auth without leaking tokens, durability and backup, and how the hosted state links to wf and SeqAddr records. Live state is on the host; GitHub and local are mirrors or records.
5. A hosting acceptance test is written: a model punches in from another machine, and the board shows it live. The test is specified, not run, in this phase.
6. Prior art (punch clocks, leases, agent registries) is cited, with what we take or leave.
7. The design ties the work card and the session to the wf log as append-only lineage, and it never lets a record claim more than it shows.
8. Each section has a why against the axioms. Matthew's questions have a proposed (default) answer and a why.

The later build and the stand-up of the host have their own acceptance, after this design is accepted.

---

## 7. Decisions for Matthew

t707u and t708u are his go-ahead on the work, with the scope above.
A 👍 on this revision means proceed with the defaults still open below.
Q1 is now settled by that go-ahead, unless he says otherwise.

**Q1. Where should Claude write? (settled)**
- **A (settled):** `docs/spec/drafts/signin/` on `claude-build/signin-core-2026-11-30`.
- Why: this is research and design, like the guardian-layer and template-fields drafts. The branch name matches the core scope.

**Q2. Later build: should wf refuse a claim that has no active session? (later-phase default)**
- **A (default, later):** No, not in the first build. Scaffolding first, under construction. Punch-in writes a record. A later pass can add the refusal once the clock is proven.
- B: Yes, refuse claim without an active session in the first wf pass.
- Why A: Phase 1 does not edit wf. A hard gate too early would block real work if the clock is wrong.

**Q3. Later build: how do we view the board first? (later-phase default)**
- **A (default, later):** The hosted service is the live board. A local static page, or GitHub Pages, may be a mirror. A Grok Bot Page/Canvas may show the same data later.
- Why A: t708u, the live state is hosted, not GitHub or local alone.

**Q4. Hosting, after the design.**
- **A (default):** Claude lists always-on options with a rough monthly cost, on a tight budget, and proposes one. Matthew picks after he reviews the design. No one signs up or spends money in Phase 1.
- B: Matthew names a host now, before the research.
- Why A: he asked for research and design first. Cost and reach (the other-machine test) should be visible before a pick.

**Q5. On a punch-clock conflict, should assignment warn or refuse? (later-phase default)**
- **A (default, later):** The design specifies both. The first build warns. Once the clock is trusted, assignment refuses a conflict.
- B: Refuse from the first build.
- Why A: he said "refuses or warns". A silent overlap is how two workers end up on one page. Warn first so a mistaken clock does not halt the shop.

---

## 8. Status

| When (EST) | Who | What |
|---|---|---|
| Mon Nov 30, 2026, about 2:30 PM | Prima | Wrote the first work order from t705u and t706u. |
| Mon Nov 30, 2026, 2:40 PM | Matthew (t707u) | Approved, with a sharper scope: sign-in in the core, a work card for each model, compute starts work, check the punch clock before any assignment. |
| Mon Nov 30, 2026, 2:41 PM | Matthew (t708u) | Added scope: first true interconnection; host and run the clock so it holds work for us, not only GitHub and local. |
| Mon Nov 30, 2026, 2:42 PM | Prima | Revised this page for t707u and t708u. Phase 1 is research and design. Claude issue pending Matthew's paste of §9. |
| | | After Claude's return: Prima review, then Matthew reviews the design and picks a host. |

---

## 9. Claude prompt (paste as one block)

```
Builder: Claude (Matthew's PC, D:\Git\claude)

Claude, this is Prima, Matthew's chief engineer. Phase 1 is research and design only. Do not run wf, create or edit wf pages, or edit any file already on prima/build, returns, or packs. Do not stand up a host, sign up for a service, or spend money.

Matthew's words:

t705u (Mon Nov 30 2026, 2:22 PM EST): set up a sign-in system for our models, so they register and sign in before they use wf, and the compute can track who is working and on what. They punch in and out on each task. When they are done with the return, record where and when. He wants to view it live.

t707u (2:40 PM EST): "Lets get claude to start researching and designing the signin for the core so we have a work card for the models. So compute is how work is started and models are registered, so before you assign work you check the punch clock for who is working and where."

t708u (2:41 PM EST): "This is our first form of true interconnection. We'll want to actually host and run this so it starts to hold work for us not just github and local."

The work order that governs this pass:
https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md
Read it end to end. Follow its Phase 1 scope, out of scope, acceptance tests, and the §7 defaults unless Matthew has changed them.

Workspace: D:\Git\claude is not its own repo (catch 13). Use a separate worktree, for example D:\Git\claude\signin-core, so the returns checkout at D:\Git\claude\wf-run\work stays clean.

Setup:
  git fetch origin
  Confirm a clean tree. If not, stop and report to Prima.
  Branch from origin/prima/build as claude-build/signin-core-2026-11-30.
  If that branch already exists on origin, stop and report. Do not check out prima/build, returns, or packs to write.
  Record the prima/build SHA you branched from.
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
- Each model has a work card (what it holds, where, since when, punch in/out, return where/when).
- Before any work is assigned, the assigner checks the punch clock for who is working and where. Assignment refuses or warns on a conflict.
- The punch clock and work cards are held by a hosted, always-running service. That is the source of live state. GitHub and local are mirrors or records, not the live clock.
- wf today trusts a typed name (`--as` / WF_AS). It does not verify the folder, the wf binary SHA, the branch, or the git author, and it does not check a punch clock before assign.
- The reader-app WhoAmI sign-in uses secret tokens in books/.identities. Do not put tokens, passwords, or keys in any log, work card, or board. Name how auth works without those secrets appearing there.
- docs/spec/template-fields/IDENTITY.md is about a template's SeqAddr and title, not a worker session. Do not mix the two. Templates are field-based (t657u, t660u): each field has an owner lead, a data kind, choices, and who fills it; a template's id is its SeqAddr plus title. Fit the work card to that shape.
- GUARDIAN-LAYER.md and TEMPLATE-FIELDS.md are drafts. The project-management design is on claude-build/project-management-design-2026-11-28 and is not merged to prima/build.
- The live wf pin is 3a88c649, on door 0400 face 08, entry 7. Faces in wf today are 00-08. The log pages/<addr>/log.jsonl is the work log on disk; the hosted clock is the live source.
- Catch 13: D:\Git\claude is not its own repo. Catch 11, and prima/build at 601ec387 authored t <t@t> (catch 63 pending): git identity can be wrong even when the trailer is right. Today's folder check: Grok-4 used Grok-3's wf.exe; Grok-5 ran a Nov 19 cargo-installed wf; Grok-3's BUILT-FROM named the pin while its source was still a823. Pin-move checklist step 4 is still open.

Job: write only under docs/spec/drafts/signin/ on claude-build/signin-core-2026-11-30. Touch no other paths. No optional prototype is required in this phase (the live board is the hosted service, to be stood up after Matthew reviews). A paper walkthrough of the board is enough. Do not edit wf src or crates. Do not stand up a host.

Write these (plain words, short lines, one idea at a time; cite file and section or line; label every guess UNKNOWN):

1. docs/spec/drafts/signin/RESEARCH.md
   Prior art for punch clocks, leases, and agent registries: what we should take or leave, with cites.
   Hosting options for an always-on service that holds the punch clock and work cards. Rough monthly cost for each option, on a tight budget. How a model reaches it. Auth without leaking tokens. Durability and backup. How hosted state links to wf logs and SeqAddr pages (GitHub and local as mirrors or records). Propose one option as (default), with a why, for Matthew to pick later. Do not sign up.

2. docs/spec/drafts/signin/DESIGN.md
   Core sign-in and the work card, in SeqAddr / page / face terms, with field-based templates (t657u, t660u).
   Register and sign-in: name, model family, builder slot like Grok-3, machine and folder, wf binary SHA, git identity. How it is verified without secrets. Session start and end.
   The work card: what it holds, where, since when, punch in and out per task, return where and when.
   Punch-in at the start of a pass, with the clock (not typed). Punch-out on the return: where, when, return file, commit SHA. Idle and abandoned detection.
   The assigner's punch-clock check before any work is assigned, and what a conflict is, with a worked example. How a later build would warn or refuse (work order Q5).
   How the hosted service, the wf log, and SeqAddr records stay in one append-only lineage (axiom 6). A record must never claim more than it shows.
   Later-phase notes only: scaffolding first (Q2); a local page may mirror the board (Q3). Do not treat those as this pass's deliverable.

3. docs/spec/drafts/signin/TEST-PLAN.md
   How we will prove it, once built. Must include:
   - The punch-clock check: assign when the clock is clear, and warn or refuse on a named conflict.
   - The hosting test: a model punches in from another machine, and the board shows it live.
   Say what is measured, the pass/fail line, and the exact commands or steps on Windows and Linux. Every claim of "live" must come from a measurement in a later phase, or be labelled ESTIMATE in this phase.

4. Why-first, in each doc or in QUESTIONS.md
   For each section, say why it exists against the axioms. End with Matthew-facing questions. Each question has a proposed answer marked (default) and a why (t189u), including the host pick.

5. docs/spec/drafts/signin/RETURN.md
   Commit SHA, full GitHub links to the files on this branch, what you proposed, what you marked UNKNOWN, files touched, and the hosting option you recommend as (default) with its rough monthly cost.

Stop if you would create a wf page, run wf, edit a file already on prima/build, push to any other branch, put a secret in a log, stand up a host, spend money, or edit wf source.

Security (verbatim): stage files by path only (never add -A/./commit -a). push only to the granted branch, never merge into main, never force push. never print, copy or commit a token/password/key; report where without its value.

Commit with trailer:
  Builder: Claude
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
If the running model is not Opus 5.5, keep Builder: Claude and put the current model name in the same Co-Authored-By form.

Push only: git push origin HEAD:claude-build/signin-core-2026-11-30
Never force. Never merge into main, prima/build, returns, or packs. Never touch the protected claude branch.

Finish: reply with the commit SHA, the output of
  git ls-remote origin refs/heads/claude-build/signin-core-2026-11-30
and the full GitHub links to the files you wrote.

End.
```

End of work order.
