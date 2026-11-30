# Work order: model sign-in for wf

state: work order. Not a pack. Not law.
made: Mon Nov 30, 2026, about 2:30 PM EST, by Prima.
source: Matthew, t705u (2:22 PM EST), t706u (2:23 PM EST).
lead: Prima. Design pass: Claude, after Matthew reviews this page.

This folder is new. There was no `docs/plan/workorders/` on prima/build.
The shape follows Prima's earlier briefs and frames: why, goals, MVP, who does each step, decisions, and the prompt to order the work.

---

## 1. Why (the gap)

Matthew's words (t705u):

> So I realized we need to set up a signin system for our models. So they can register with a signin before they start using WF. So the compute can track for you who is working and on what. They punch in and out in each task when they start and what is running. When they are done with the return they did where and when. This is a gap I am seeing. I want to be able to have it launched so I can view it live. We need to plan this out. Perhaps we can have claude work on it?

Today, wf only knows a typed name (`--as` or `WF_AS`).
It does not record which folder, which wf binary, which branch, or which git author was actually in use.
A model can start work, or a person can type that model's name, and the log will believe it.
That is the gap.

### Evidence from today, Mon Nov 30

These are why a session should record the wf binary SHA, the folder, the branch, and the git identity at punch-in.

1. **Wrong git author (catch 63 pending).**
   Catch 11 already recorded eight Prima commits authored `t <t@t>` on Nov 25, from a test setting left on in the shell.
   The same author is back on the current prima/build tip.
   Four commits, all with the right Prima trailer, went out as `t <t@t>`:
   `21cdfd56`, `54217200`, `e6550f6c`, and the tip `601ec387` (roster: live pin 3a88c649).
   Catch 11 said the setting was removed and the author would be confirmed Prima before later commits.
   That did not hold.
   Lineage does not show who acted (axiom 6).
   Cite: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/quality/CATCH-LOG.md (row 11); `git log origin/prima/build -4 --format='%h %an <%ae> %s'`.

2. **Stale or borrowed wf binaries (folder check today).**
   After the pin moved to `3a88c649`, each Grok folder was asked to rebuild wf there (roster; pin-move checklist step 4, still waiting on Checker-1's confirm).
   In today's folder check: Grok-4 used Grok-3's `wf.exe`; Grok-5 ran a Nov 19 cargo-installed wf; Grok-3's `BUILT-FROM` named the pin while its source was still a823.
   The log of any work those binaries did would not show that.
   Cite: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md (live pin; rebuild row); https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/repack-2026-11-29/PIN-MOVE-CHECKLIST.md (step 4 still open).

3. **Wrong folders are already a known catch.**
   Catch 13: a Claude prompt said `cd D:\Git\claude`, which is not its own repo.
   The roster still lists more than one folder for some builders (for example Grok-3: `C:\Users\misg\workshop\grok3` and `D:\Git\grok3`).
   Without a punch-in that records the real folder, we cannot tell which one ran.
   Cite: CATCH-LOG row 13; WORKER-ROSTER.md.

4. **What wf records today.**
   Live pin: `3a88c649a3a83b3612286597b095be50fa5fa5c8`, okayed by Matthew at 1:18 PM EST (t701s3132), on door 0400 face 08, entry 7.
   Writes need `--as` or `WF_AS`. Claim, return, check, signoff, close, grant, publish-pack, and withdraw already exist.
   The log `pages/<addr>/log.jsonl` is the truth. Faces are 00-08.
   That is a work log, not a session log.
   Cite: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0400/08.md ; https://github.com/Amalgamour/Workshop/blob/returns/src/lib.rs (WF_AS).

A related sign-in already exists on the reader app: WhoAmI pastes a secret token from `books/.identities`.
That must not be copied into wf logs.
Cite: https://github.com/Amalgamour/Workshop/blob/prima/build/crates/compute/src/identity.rs ; https://github.com/Amalgamour/Workshop/blob/prima/build/app/components/WhoAmI.tsx

---

## 2. Goals

1. A model registers and signs in before it uses wf, so the compute can tell Prima who is working and on what.
2. The worker punches in at the start of each task or pass (who, page and pass, what is running, clock time, branch, folder, wf SHA, git identity) and punches out on the return (where, when, return file, commit SHA).
3. Matthew can watch this live: who is in, on what, for how long, and which returns have landed.
4. The record is append-only and honest (axiom 6). A record must never claim more than it shows. No tokens or keys in logs.
5. Plan first, then a small MVP we can launch. Do not change wf source in this pass.

---

## 3. MVP

For this work order, Claude delivers a design and an MVP spec, plus an optional live-view prototype, on its own branch.

The MVP, when later built, should do these five things:

1. **Register and sign in** a model (name, model family, builder slot such as Grok-3, machine and folder, wf binary SHA, git identity), verified without secrets in the log.
2. **Punch in** at the start of a pass, with the clock (not a typed time) and the session fields above.
3. **Punch out** on the return: where, when, return file, and commit SHA. Say what happens if the worker goes idle or abandons the task.
4. **A live view** Matthew can open: who is in, on what, for how long, and returns landed.
5. **A test plan** that proves it: for example, five builders punch in and out, and the view updates within a named number of seconds (default proposal: 5 seconds).

Scaffolding first, under construction (t641u style).
wf does not yet refuse a claim that has no active session.
That refusal can be a later pass, after the view is proven.

---

## 4. Out of scope

- Editing wf `src/` or any crate in this pass.
- Seating the design as law, or opening a wf page, until Matthew says go.
- Refusing `wf claim` without a session, unless Matthew overrides the default in §7.
- Putting tokens, passwords, or keys in any log or view.
- Rewriting the old `t <t@t>` commits. No force push. Catch 63 stays a new row; it does not rewrite the past.
- Starting Stage 2, or mixing this up with template-page identity (that's a different "identity").

---

## 5. Steps (who and how)

1. **Matthew reviews this work order.**
   Who: Matthew.
   How: Read the goals, the MVP, and the three decisions in §7. A 👍 on the defaults is enough. Or name a different default.
   Done when: the decisions are settled, or he asks for a change before Claude runs.

2. **Issue the Claude prompt.**
   Who: Matthew pastes the prompt in §9, or Prima issues it after his okay.
   How: One code box, on his PC. Claude uses a worktree under `D:\Git\claude`, not `D:\Git\claude` itself (catch 13).

3. **Claude writes the design and MVP spec.**
   Who: Claude, under Prima.
   How: Branch `claude-build/model-signin-2026-11-30` from `origin/prima/build`. Write only under `docs/spec/drafts/signin/` (see §7, Q1). Optional live-view prototype in that same folder. No wf source edits. Push only that branch. Return the SHA and file links.

4. **Prima reviews the return.**
   Who: Prima.
   How: Check that the design cites the links, keeps the log honest, has no secrets, and that the MVP can actually be launched. Report to Matthew in plain words.

5. **Matthew looks at the live view, if a prototype is there, and answers Claude's questions.**
   Who: Matthew.
   How: Open the view the way the spec says. Rule on the questions, or accept the defaults.

6. **Later build (not this order).**
   Who: Prima packs a wf pass after Matthew's go. A Grok builder implements. A checker who did not build it checks it (axiom 9).
   How: Follow the accepted MVP. Scaffolding first, unless he already chose enforcement.

---

## 6. Acceptance tests (for the design pass)

The design pass is done when all of these hold:

1. The branch `claude-build/model-signin-2026-11-30` is on origin, with a return note and full GitHub links. No force push. No files outside the granted folder.
2. Sign-in, punch-in, and punch-out fields are named. Clock time is taken from the clock, not typed. Verification does not put secrets in the log.
3. The design says how a session ties to the wf log as append-only lineage, and it never lets a record claim more than it shows.
4. A live view is proposed, with one option marked fastest to launch, and a test plan for five builders and an update bound in seconds.
5. Each section has a why against the axioms. Matthew's questions have a proposed (default) answer and a why.
6. If a prototype is included, Matthew can open it from the instructions in the return, on Windows and on Linux.

The later build has its own acceptance, after this design is accepted.

---

## 7. Decisions for Matthew

Each question has a proposed answer marked **(default)** and a why (t189u).
A 👍 means proceed with these defaults.

**Q1. Where should Claude write?**
- **A (default):** `docs/spec/drafts/signin/` on `claude-build/model-signin-2026-11-30`.
- B: `labs/signin/`.
- Why A: this is a design and MVP spec, like the guardian-layer and template-fields drafts. `docs/spec/drafts/` already exists on prima/build. A labs folder would look like a wf lab band (0700s), and we have not opened a sign-in lab page.

**Q2. Should wf refuse a claim that has no active session, in the first build?**
- **A (default):** No. Scaffolding first, under construction. Punch-in writes a record. Claim still works without it. A later pass can add the refusal once the view is proven.
- B: Yes, refuse claim without an active session in the first wf pass.
- Why A: we still have to launch a view Matthew can watch. A hard gate now would block real work if sign-in is wrong, and this pass is not allowed to edit wf source anyway.

**Q3. What live view should we launch first?**
- **A (default):** A static page regenerated from the session log, opened locally (`file://` or a tiny local server). Fastest to launch. GitHub Pages can wait. A Grok Bot Page/Canvas can show the same data later, as an option, once the log exists.
- B: GitHub Pages first, so there is a URL.
- C: A Grok Bot Page/Canvas first.
- Why A: Matthew asked to have it launched so he can view it live. A local static page needs no new host and no chat dependency. Canvas and Pages stay open as next steps.

---

## 8. Status

| When (EST) | Who | What |
|---|---|---|
| Mon Nov 30, 2026, about 2:30 PM | Prima | Wrote this work order from t705u and t706u. Waiting on Matthew's review of §7. The Claude prompt is not yet issued. |
| | | After his okay: paste §9, then track Claude's SHA here. |
| | | After Claude's return: Prima review, then Matthew's look at the view. |

---

## 9. Claude prompt (paste as one block after Matthew's okay)

```
Builder: Claude (Matthew's PC, D:\Git\claude)

Claude, this is Prima, Matthew's chief engineer. Design and an MVP spec only. Do not run wf, create or edit wf pages, or edit any file already on prima/build, returns, or packs.

Matthew's ask (t705u, Mon Nov 30 2026, 2:22 PM EST): set up a sign-in system for our models, so they register and sign in before they use wf, and the compute can track who is working and on what. They punch in and out on each task when they start and what is running. When they are done with the return, record where and when. This is a gap he is seeing. He wants it launched so he can view it live. Plan it first.

The work order that governs this pass:
https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md
Read it end to end. Follow its MVP, out of scope, and the §7 defaults unless Matthew has changed them.

Workspace: D:\Git\claude is not its own repo (catch 13). Use a separate worktree, for example D:\Git\claude\model-signin, so the returns checkout at D:\Git\claude\wf-run\work stays clean.

Setup:
  git fetch origin
  Confirm a clean tree. If not, stop and report to Prima.
  Branch from origin/prima/build as claude-build/model-signin-2026-11-30.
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

Identity, roles, and related designs (do not redo them; say how sign-in fits, and flag conflicts):
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/Axioms.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/WF-SUBLEAD-PYRAMID.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/TEAM-ROLES-PROPOSAL.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROLES.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/drafts/GUARDIAN-LAYER.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/drafts/TEMPLATE-FIELDS.md
  https://github.com/Amalgamour/Workshop/blob/claude-build/template-fields-2026-11-29/docs/spec/template-fields/IDENTITY.md
  https://github.com/Amalgamour/Workshop/blob/claude-build/project-management-design-2026-11-28/docs/spec/PROJECT-MANAGEMENT-DESIGN.md
  https://github.com/Amalgamour/Workshop/blob/prima/build/crates/compute/src/identity.rs
  https://github.com/Amalgamour/Workshop/blob/prima/build/app/components/WhoAmI.tsx

Facts you must not treat as already solved:
- wf today trusts a typed name (`--as` / WF_AS). It does not verify the folder, the wf binary SHA, the branch, or the git author.
- The reader-app WhoAmI sign-in uses secret tokens in books/.identities. Do not put tokens, passwords, or keys in any log or view. Name how sign-in is verified without those secrets.
- docs/spec/template-fields/IDENTITY.md is about a template's SeqAddr and title, not a worker session. Do not mix the two.
- GUARDIAN-LAYER.md and TEMPLATE-FIELDS.md are drafts. The project-management design is on claude-build/project-management-design-2026-11-28 and is not merged to prima/build.
- The live wf pin is 3a88c649, on door 0400 face 08, entry 7. Faces in wf today are 00-08. The log pages/<addr>/log.jsonl is the work log; you may propose a session record that points at it, but the work log stays append-only.
- Catch 13: D:\Git\claude is not its own repo. Catch 11, and the current prima/build tip authored t <t@t> (catch 63 pending): git identity can be wrong even when the trailer is right. Today's folder check: Grok-4 used Grok-3's wf.exe; Grok-5 ran a Nov 19 cargo-installed wf; Grok-3's BUILT-FROM named the pin while its source was still a823. Pin-move checklist step 4 is still open.

Job: write only under docs/spec/drafts/signin/ on claude-build/model-signin-2026-11-30 (Q1 default). Touch no other paths. You may add an optional live-view prototype in that folder. Do not edit wf src or crates.

Write these (plain words, short lines, one idea at a time; cite file and section or line; label every guess UNKNOWN):

1. docs/spec/drafts/signin/DESIGN.md
   Sign-in and register: model identity (name, model family, builder slot like Grok-3, machine and folder, wf binary SHA, git identity). How it is verified without secrets. Session start and end.

2. Punch-in and punch-out, in DESIGN.md or PUNCH.md
   Event fields: who, page and pass, what is running, start time from the clock (not typed), branch, folder, wf SHA. Punch-out on return: where, when, return file, commit SHA. Idle and abandoned detection. How this ties into the wf log as append-only lineage (axiom 6). A record must never claim more than it shows.

3. docs/spec/drafts/signin/LIVE-VIEW.md, and you may also add a prototype under docs/spec/drafts/signin/view/
   A live view Matthew can watch: who is in, on what, for how long, and returns landed. Propose the simplest real option (a static page regenerated from the session log, served locally or via GitHub Pages, or a small local web server) and say which is fastest to launch. Our team's existing Grok Bot Page/Canvas could show the same data later; name that as an option, not the only path. Default to launch first: a local static page (work order Q3). If you include a prototype, give exact open steps for Windows and Linux.

4. How wf should enforce it later, versus scaffolding first
   Scaffolding first, under construction (work order Q2). Do not make this pass refuse claim. Say what a later wf pass would check (for example, refuse claim without an active session), and the MVP order to get there.

5. Why-first, in each doc or in QUESTIONS.md
   For each section, say why it exists against the axioms. End with Matthew-facing questions. Each question has a proposed answer marked (default) and a why (t189u).

6. docs/spec/drafts/signin/TEST-PLAN.md
   How we prove it works. Include a run with five builders punching in and out, and the view updating within a named bound (default proposal: 5 seconds). Say what is measured, the pass/fail line, and the exact commands on Windows and Linux. Every claim of "live" must come from a measurement, or be labelled ESTIMATE.

7. docs/spec/drafts/signin/RETURN.md
   Commit SHA, full GitHub links to the files on this branch, what you proposed, what you marked UNKNOWN, files touched, and whether a prototype is included and was opened.

Stop if you would create a wf page, run wf, edit a file already on prima/build, push to any other branch, put a secret in a log, or refuse claim in wf source.

Security (verbatim): stage files by path only (never add -A/./commit -a). push only to the granted branch, never merge into main, never force push. never print, copy or commit a token/password/key; report where without its value.

Commit with trailer:
  Builder: Claude
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
If the running model is not Opus 5.5, keep Builder: Claude and put the current model name in the same Co-Authored-By form.

Push only: git push origin HEAD:claude-build/model-signin-2026-11-30
Never force. Never merge into main, prima/build, returns, or packs. Never touch the protected claude branch.

Finish: reply with the commit SHA, the output of
  git ls-remote origin refs/heads/claude-build/model-signin-2026-11-30
and the full GitHub links to the files you wrote.

End.
```

End of work order.
