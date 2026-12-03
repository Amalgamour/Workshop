# Workshop model: Pong (brief for Codex)

state: brief. Not a pack. Not law.
made: Sun Nov 29, 2026, about 9:00 PM EST, by Prima.
source: Matthew, t684u (8:55 PM EST), t685u (8:57 PM EST), t686u (8:58 PM EST).
updated: Sun Nov 29, 2026, about 9:00 PM EST, by Prima: added the throwaway branch, the handed-in files, wf, and hand steps.
updated: Mon Nov 30, 2026, about 11:16 AM EST, by Prima: Q1-Q5 answered by Matthew's 👍 (11:15 AM EST); grant record added.
updated: Mon Nov 30, 2026, 6:37 PM EST, by Prima: current Hemi Wars design filed (t748u, t749u). See hemi-wars-design-2026-11-30.html.
updated: Thu Dec 3, 2026, 10:34 AM CST (11:34 AM EST), by Prima: live trial findings recorded from Codex's report at 7b209541 (t770u). See HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md. The proposed seated-05 template is a proposal, not seated.
lead: Codex. Builders: Grok only.
rule t676u: Prima gives the MVP, the links and the points to think about. Codex designs and writes the packs.

---

## 0. Matthew's added words

t685u:

> New throw away branch we can use. You'll need inside it the best design we have. Mark every file handed to it. Then lets see what it can do. We give it it's own space to work in. It's work must be inspecable, it must use the workshop management system so I can see work move along. It must then complete builds it's pong game I can run on my pc.

t686u:

> It must also state where compute wasn't possible and it did it by hand. So we can see gaps and it not just break.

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

### The branch (made by Prima, t685u)

- Branch: `throwaway/model-pong/base`: https://github.com/Amalgamour/Workshop/tree/throwaway/model-pong/base
- Read me: https://github.com/Amalgamour/Workshop/blob/throwaway/model-pong/base/README.md
- Handed-in manifest: https://github.com/Amalgamour/Workshop/blob/throwaway/model-pong/base/HANDED-IN.md
- Hand-steps log: https://github.com/Amalgamour/Workshop/blob/throwaway/model-pong/base/space/HAND-STEPS.md

What is in it:
- `handed-in/`: the best design we have, copied byte for byte. Read only.
  It holds the axioms, the template design, SeqAddr and pages, the pack shape and the workflow loop from prima/build.
  It also holds the wf source at the a823 pin and one real closed wf page (0408) as an example.
- `HANDED-IN.md`: marks every handed-in file: its source branch, commit, path and blob, so anyone can check that nothing was changed.
- `space/`: the model's own work space. All its work goes here.

The branch is an orphan: it shares no history with prima/build.
So git refuses to merge it into prima/build or main by mistake.
Its lineage is written in `HANDED-IN.md` (axiom 6).

### Hard rules from Matthew

1. **Use wf** (the Workshop management system) for the work (t685u).
   Push its pages and logs to the branch, so Matthew can watch work move on GitHub.
2. **Record every hand step** (t686u).
   When the compute cannot do a step and it is done by hand, add a row to `space/HAND-STEPS.md`: what was done, why the compute could not do it, who did it, and a link.
   Also tag the same step in the wf log, so each points at the other.
   A hand step with no row is a mistake and gets a catch-log row.
   Why: we want to see the gaps in the compute, not just the breaks.

### Done when

- Pong is **one HTML file** with no installs and no internet needed.
- Two paddles, one ball, a score, and keys to play.
- Matthew can play it **without running any code commands**.
  He opens the file's GitHub link, clicks "Download raw file", and double-clicks the file to open it in his browser.
- Every piece of Pong came through the model's loop: template, pack, return, record, using wf.
- Matthew can see each step move on GitHub (wf pages and logs in `space/`).
- Every hand step is in `space/HAND-STEPS.md` and tagged in the wf log.
- The record shows each pack, each return, who did it, and why.
- A short lessons file says what worked and what broke.

### Current Hemi Wars design (t748u, t749u)

Matthew judged the current game design good on Mon Nov 30, 2026 at 6:37 PM EST (t748u) and said to file it (t749u).
The file is `hemi-wars-design-2026-11-30.html` in this folder (title inside: Paddle Rally). A short note is in `hemi-wars-design-2026-11-30.md`.
Earlier Pong builds on the throwaway model-pong branches are kept.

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
   wf plus a few files may be enough.
2. **Who leads each part?** (axiom 3)
   Which steps are compute, which are model, and which are person?
   The compute should check and record as much as it can.
   The person (Matthew) should only decide and play-test.
3. **Where does it live?**
   On the throwaway branch, in `space/` only.
   It must not touch the real wf run folders, the real `packs` or `returns` branches, or prima/build code.
   Careful: wf at a823 pushes `publish-pack` to `packs` and fetches `returns` by default.
   Do not run `publish-pack` or `intake` in the model. Always pass `--branch` with a `throwaway/model-pong/...` branch.
   How then do wf's pages and logs reach GitHub? That is Codex's to design. Each step it cannot do with wf is a hand step.
4. **How do Grok builders get work?**
   Short packs on GitHub, each with a Done-when.
   Ask the builder for its why. Do not hand it one (catch row 55).
5. **How are returns checked?**
   Prima checks returns for now.
   Each test must be shown to fail when the code is broken (catch row 54).
   Codex does not check or close its own work.
6. **How does Matthew see work move?**
   Which wf files, pushed when, and which links does he open?
7. **Which steps can't the compute do yet?**
   Expect some. Record each one in `space/HAND-STEPS.md` and tag it in the wf log. Do not hide a gap by doing it quietly.
8. **What gets recorded?**
   Enough that the lessons carry to the real Workshop.
   For example: what the template looked like, what the model got, what it gave back, what the compute caught, and what it missed.
9. **What does "break it" mean?**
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
- Every hand step goes in `space/HAND-STEPS.md` and is tagged in the wf log (t686u).
- Use wf (t685u). Never run wf against the real `packs` or `returns` branches.
- Never edit `handed-in/`. Copy into `space/` and write the lineage.

---

## 6. Questions for Matthew: ANSWERED

**ANSWERED by Matthew (👍, Mon Nov 30, 2026, 11:15 AM EST).** A 👍 takes every proposed answer.
So Q1-Q5 below are rulings. Each answer is the proposed answer word for word, now marked "Ruled" (earlier text: prima/build 45361042).
Codex may start. There is no hold on this section.

### Grant record

**Under construction (t641u):** Prima recorded this grant as Matthew's proxy. There is no wf page for it yet, so it is written here.
Granted by Matthew's 👍 on Q1 (Mon Nov 30, 2026, 11:15 AM EST). Push only to these branches, never forced:

| Branch | Who pushes | What for |
|---|---|---|
| `throwaway/model-pong/lead` | Codex (lead) | Design, packs, wf pages and logs, checks of the record |
| `throwaway/model-pong/grok1` | Grok-1 (`D:\Git\grok1`) | Its returns |
| `throwaway/model-pong/grok2` | Grok-2 (`D:\Git\grok2`) | Its returns |
| `throwaway/model-pong/base` | Prima only | The seed, handed-in files and this kind of record |

No other branch is granted. Never prima/build, main, `packs` or `returns`.

**Q1. What address do the model's wf pages use?**
Ruled (proposed, then taken by 👍): one lab page, 90.50.10.1701, title model-pong, in the Stage 2 lab band (1700-1799). Codex adds more pages after it if needed (1702, 1703, ...).
Builders push to `throwaway/model-pong/<builder>`; Codex to `throwaway/model-pong/lead`. Matthew grants those branches. (Granted: see the grant record above.)
Why: it is a lab, not Stage 1 work, so it stays out of the Stage 1 bands. The pages live only on the throwaway branch, so nothing collides with the real 1700 band later.
Axioms: 8 (it joins by a written link to this brief), 6 (its lineage starts at HANDED-IN.md). 7: the 1700 register page does not exist; the model does not make it in the real Workshop.

**Q2. How does Matthew test Pong?**
Ruled (proposed, then taken by 👍): open the file's GitHub link, click "Download raw file", double-click it.
Why: no code commands and no repo settings to change.
GitHub Pages could come later, but it needs a settings change on the repo.
Axiom: 3 (the person leads the play-test, nothing else).

**Q3. Which Groks?**
Ruled (proposed, then taken by 👍): Grok-1 and Grok-2, which already belong to Codex.
Why: Grok-3, 4 and 5 stay free for the real Workshop.
Axiom: 1 (Codex works inside the builders it was granted, t645u).

**Q4. Which wf does the model run?**
Ruled (proposed, then taken by 👍): the a823 wf that builders already run. If wf must change for the model (for example where it publishes), Codex changes its own copy in `space/`, never the handed-in copy or the real wf. Each change is recorded, with its why.
Why: Matthew wants the Workshop management system used (t685u). a823 is the pin builders already have. Changes to a copy stay throwaway.
Axioms: 2 (inherit, write only the difference), 6 (the change is a new step, visible), 3C (the compute leads the record).

**Q5. Who records hand steps that happen before wf runs?**
Ruled (proposed, then taken by 👍): whoever did the step, in the same log. Prima's seed step is row H00.
Why: t686u wants every gap seen, including the first ones.
Axiom: 7 (a gap is marked, not hidden).
