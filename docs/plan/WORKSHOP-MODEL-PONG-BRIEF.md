# Workshop model: Pong (brief for Codex)

state: brief. Not a pack. Not law.
made: Sun Nov 29, 2026, about 9:00 PM EST, by Prima.
source: Matthew, t684u (8:55 PM EST).
lead: Codex. Builders: Grok only.
rule t676u: Prima gives the MVP, the links and the points to think about. Codex designs and writes the packs.

---

## 1. Goal and why

Matthew's words (t684u):

> We are trying to build a cathedral and we need to build a model first.

> So we can get something working then break it.

The real Workshop is the cathedral.
This is the small model of it.

The model is **throwaway**.
It may be thrown out when we have learned from it.

Why build it:
- We now have cheap builders (Grok).
- A small model shows if the core loop works end to end.
- Breaking a small model is cheap. Breaking the cathedral is not.
- What we learn carries to the real Workshop (axiom 9: trial before promotion).

---

## 2. The MVP

A bare-bones Workshop model that does five things:

1. **Holds templates.** At least one work template.
2. **Hands out work.** The compute takes a template plus data and hands it to a model.
3. **Gets a pack and a return.** The model gets a pack-shaped task and hands back a return.
4. **Records it.** The compute records the pack and the return.
5. **Builds Pong.** Grok builders use this loop to build a Pong game that works.

### Done when

- Pong is **one HTML file** with no installs and no internet needed.
- Two paddles, one ball, a score, and keys to play.
- Matthew can play it **without running any code commands**.
  He opens the file's GitHub link, clicks "Download raw file", and double-clicks the file to open it in his browser.
- Every piece of Pong came through the model's loop: template, pack, return, record.
- The record shows each pack, each return, who did it, and why.
- A short lessons file says what worked and what broke.

---

## 3. Linking material (reference, not requirements)

These are the real Workshop's docs.
Read them to know the shape of the cathedral.
The model **may simplify** any of it. Say what you simplified and why.

- Axioms (the nine): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/Axioms.md
- Templates as fields, owned by leads (draft): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/drafts/TEMPLATE-FIELDS.md
  - Each field has a lead (compute, person or model), a data kind, choices, and who fills it.
  - A template id is its SeqAddr plus its title.
  - Every work template is a pair: a hand-out and a hand-back.
- Workflow loop (packs, work cards, return shape): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/workflow-loop.003.md
- Pack template (the fixed shape the compute fills): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/design/PACK-TEMPLATE.md
- Manual return (when the compute fails): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/MANUAL-RETURN.md
- Design, condensed: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/design/DESIGN.md
- Page spaces and lab bands: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/STAGE-PAGE-SPACES.md
- The cathedral's MVP goal: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/MVP-GOAL-PROPOSAL.md
- Codex's last lead frame (a shape to compare with): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/CODEX-SUBLEAD-FRAME-0701-LAB-0408.md
- Grok builder setup: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/GROK-BUILDER-QUEUE.md
- Worker roster: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md
- Catch log: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/quality/CATCH-LOG.md
- Round 3 review (a test that cannot fail proves nothing): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/ROUND3-CHECKER1-REVIEW.md

---

## 4. What Codex must think about

This is not a plan. These are the questions. Codex answers them in its design.

1. **How bare can the bones be?**
   What is the smallest thing that still holds templates, hands out work, and records returns?
   A few files and one small script may be enough.
2. **Who leads each part?** (axiom 3)
   Which steps are compute, which are model, and which are person?
   The compute should check and record as much as it can.
   The person (Matthew) should only decide and play-test.
3. **Where does it live?**
   It must be clearly throwaway.
   It must not touch wf, the wf run folders, or prima/build code.
   See question Q1 below for Prima's proposal.
4. **How do Grok builders get work?**
   Short packs on GitHub, each with a Done-when.
   Ask the builder for its why. Do not hand it one (catch row 55).
5. **How are returns checked?**
   Prima checks returns for now.
   Each test must be shown to fail when the code is broken (catch row 54).
   Codex does not check or close its own work.
6. **What gets recorded?**
   Enough that the lessons carry to the real Workshop.
   For example: what the template looked like, what the model got, what it gave back, what the compute caught, and what it missed.
7. **What does "break it" mean?**
   Once Pong works, try to break the model on purpose.
   For example: a bad template, a missing field, a wrong return, two builders on one job.
   Record each break: what you did, what happened, what the compute caught, and what it should have caught.

---

## 5. Rules

- Grok builders only. Codex is lead.
- Codex does not check, sign off or close its own work. Prima checks for now.
- Stage files by path only. Never use `git add -A`, `git add .` or `git commit -a`.
- Push only to the granted branch. Never merge into main. Never force push.
- Never print, copy or commit a token, password or key. Report where it is, never its value.
- Trailers: Codex uses `Builder: Codex` (as on its 0701 lab branch). Grok builders use `Builder: <name>`. Prima uses `Model: Grok Bot (Prima)`.
- Mistakes against these rules get a row in the catch log (written by the checker or Prime).
- Breaks found on purpose go in the model's own break log, not the catch log.

---

## 6. Open questions for Matthew

Each has Prima's proposed answer. A 👍 takes the proposed answer.

**Q1. Where does the model live?**
Proposed: lab page 90.50.10.1701, title model-pong, in the Stage 2 lab band (1700-1799).
The code lives in a folder `model-pong/` on its own branches, `codex/model-pong/lead` and `codex/model-pong/<builder>`.
It never merges into prima/build.
Why: it is a lab, not Stage 1 work, so it stays out of the Stage 1 bands. Its own branches keep it throwaway and away from wf.
Axioms: 8 (it joins by a written link to this brief), 6 (its lineage starts here). 7: the 1700 register page does not exist yet; Prime records it, Codex does not make it.

**Q2. How does Matthew test Pong?**
Proposed: open the file's GitHub link, click "Download raw file", double-click it.
Why: no code commands and no repo settings to change.
GitHub Pages could come later, but it needs a settings change on the repo.
Axiom: 3 (the person leads the play-test, nothing else).

**Q3. Which Groks?**
Proposed: Grok-1 and Grok-2, which already belong to Codex.
Why: Grok-3, 4 and 5 stay free for the real Workshop.
Axiom: 1 (Codex works inside the builders it was granted, t645u).

**Q4. Does the model use wf?**
Proposed: no. The model has its own tiny compute.
Why: so it is truly throwaway, and so it tests the idea, not wf. What it teaches can then be compared with wf.
Axioms: 2 (it inherits the ideas, not the code), 9 (a second view tests the first).
