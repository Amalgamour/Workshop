# The Clay of Experience and Layered Intelligence

## A theory of human direction, model exploration, and cumulative learning

**Document class** `theory.paper`  
**Status** Draft 03 from Director review notes on Draft 02. Design theory with preliminary Workshop observations.  
**Date** 2026-12-15  
**Origin of the ideas** Matthew John Fisher  
**Drafted with** Codex, from Matthew’s design journals and discussion, with supplemental review by Gemini  
**Companion to** *The Clay of Mind* and *Sequence Addressing, Fractal Autonomy, and Protected Promotion*

## Abstract

People often sense that something matters before they have the words, training, or means to follow it. Matthew calls the accumulated traces that support this recognition the **clay of experience**—the same material his journal *The Clay of Mind* names from the inside, where recognition outruns articulation. A model can help a person hold the question open, compare possibilities, and make a version of an idea concrete enough to test.

This paper proposes a five-level system for turning that process into cumulative work. Basic compute supplies exact operations. A small search model uses Sequence Addressing to find the relevant work. Refined compute carries out repeatable procedures. A larger AI model explores and constructs. A person gives direction and judges whether the outcome is worth pursuing. SeqAddr lets each level act on the same work at the right detail. Protected promotion determines which findings can become dependencies for future work. Promotion is **scope-specific** (experimental finding, reusable template, or shared rule), and the scopes themselves come from the companion FA&P paper (*Sequence Addressing, Fractal Autonomy, and Protected Promotion*).

The hypothesis is that the system improves when each cycle leaves behind both a result and a reason that can be found, challenged, and reused. A concrete failure in the Workshop would be a returned pass whose `why` lines look complete in the UI but whose linked grant check and return-file path cannot be reconstructed from `pages/<page>/log.jsonl` alone—meaning the next worker inherits polish without inspectable lineage. The education proposal follows from that hypothesis. Give more people a chance to develop their attention and craft, explore a question deeply, and leave what they learn accessible to others.

### Place in the paper series

| Paper | Question it addresses |
| --- | --- |
| *Sequence Addressing, Fractal Autonomy, and Protected Promotion* | How local work can diverge and what allows its results to become shared dependencies. |
| *Sequence Addressing as a Structural Interoperability Kernel* | How address grammar and faces support interoperability. |
| *Causal Lineage* | How work preserves provenance and establishes its descent from earlier work. |
| *The Clay of Experience and Layered Intelligence* | How human direction, models, and compute can accumulate learning across work and education. |

## 1. The clay of experience

In *The Clay of Mind* (`clay-of-the-mind-journal.md`), Matthew describes retaining the shape of an experience after many of its details have faded. A game, a building problem, or a phrase in a conversation can wake a relationship that was hard to name. His journal treats recognition as a **candidate address that routes attention**—it does **not** grant authority or proof. The result still has to earn confidence through reconstruction, evidence, or practice: reconstruction is rereading the log or replaying the test; proof is accepting a summary or green check without that trace. This is a design analogy drawn from Matthew’s own experience.

A model adds a responsive surface. It can hold several partial interpretations in view, bring in distant parallels, and turn an intuition into a sketch, prototype, or question. Those outputs give the person something new to react to. The person may then be able to say what felt wrong or see a possibility that none of the initial proposals captured.

In Hemi Wars, Matthew reported—after his own play sessions and player tests—that stopping the ball after every point broke the rhythm of a boxing match. That observation moved the target. The work became a continuous exchange with punches scored on misses and rounds bounded by a clock. Testing the resulting game gave him something concrete to judge. The first why was a recognition about rhythm. The choice of continuous play gave it an engineering form. A later play-test could refine the reason or call the choice back into question. [Hemi Wars trial report, lead snapshot](https://github.com/Amalgamour/Workshop/blob/a7d5122ecc2ffaba2c18ff133e8219bb13e678ec/space/reports/WORKSHOP-MODEL-REPORT-FOR-PRIMA.md)

A person may discover a stronger goal through contact with the work. That takeaway closes the section: recognition starts vague, but the work itself can sharpen what is worth pursuing next.

## 2. Five levels of intelligence

The levels describe a widening range of work. Refined compute coordinates more of a procedure while still following designed rules. The larger model can generate and compare possible approaches. The person can redirect the aim when the work reveals something worth pursuing. Authority comes from the Workshop’s grants and rulings, recorded in the live page log—not in model memory. A system’s capability and its permission to act are separate facts.

| Level | Contribution | What it hands on |
| --- | --- | --- |
| 1. Basic compute | Resolves exact addresses, compares values, validates a field, or records an event by a fixed rule. | A result another participant can repeat and verify. |
| 2. Small SeqAddr search model | Recognizes a likely neighborhood, follows links, and retrieves relevant work and governing context. | Candidate or resolved addresses, source evidence, and unresolved ambiguity. |
| 3. Refined compute | Runs a designed procedure, such as finding issued work, opening the right workspace, guiding a template, or preparing a return—the **workstation (ws)** is the current framing example, not final law. | A repeatable operation with a recoverable state and traceable outcome. |
| 4. Larger AI model | Brings perspectives together, explores alternatives, reasons about tradeoffs, builds candidates, and critiques results. | Proposals, changes, explanations, and testable evidence. |
| 5. Person | Supplies purpose, lived experience, taste, responsibility, and creative judgment. Can change the goal after seeing what the work reveals. | Direction, decisions with a why, and a judgment about what is worth pursuing or sharing. |

These levels can work in several orders. A search model may surface a past experiment before a person has settled the question. A larger model may build a prototype that sends the person back to redefine the aim. A verifier may discover that two outcomes being compared came from different starts. The value is in moving each question to the kind of intelligence that can handle it well.

The search model and guardian can be twins: the search model asks where to look and what context belongs with the work; the guardian applies **shape and grant checks in compute**, and routes **meaning judgment** (evidence sufficiency, creative quality) to the designated checker or person.

| Step | What it hands on | What the next actor can infer |
| --- | --- | --- |
| Search within the assigned scope | Candidate or resolved addresses, source refs, relevant rulings, prior forks or rejections with their whys, and explicit missing or ambiguous context. | Where to look and how the links were found. A candidate gives no grant of authority; a **resolved** address still needs grant and template checks before write. |
| Guardian applies the rules in scope | The governing rule and exact ref, check outcomes for the template and grant, and the field or condition that needs attention with its next valid action. | Which requirements were checked and where work must wait. Creative quality and evidence sufficiency remain matters for the designated reviewer. |

The guardian should be able to resolve the rule that governs a consequential action. A source omitted by search can still leave the overall context incomplete. When something appears missing, the worker or checker can ask for a wider search. Keep the resulting uncertainty visible. A tidy evidence packet is evidence of its own contents only.

An early test of SeqAddr with a data store could measure how quickly a fresh model reaches relevant evidence and distinguishes local examples from governing decisions. Storage and query machinery can retrieve records. The SeqAddr grammar can give those results structure, scope, type, state, and useful paths to follow. Whether that improves search or coordination over other approaches is an empirical question; a minimal baseline is **folder scan only** (no SeqAddr links) or **grep on the repo** without address grammar.

## 3. The workstation as a working example

The workstation gives the five levels a place to meet. A worker opens its assigned workspace. Search locates the relevant issued pack and its links. Compute verifies the identity of the pack and presents the work and return fields. The **lead why** lives on the pack; the larger model brings **evidence and field-level responses**; **worker why** appears only in requests, gaps, or corrections—not as a substitute for the pack framing. A checker exercises independent judgment. The person directs or rules when the work requires it.

The same template can appear as a whole pack, a few coherent chunks, or a line-by-line manual view for testing. The unit of delivery can change as the available context changes. The card and field identities stay stable. **Per-field partial accept** is a design requirement: one missing evidence ref must not discard the rest of the batch—the three-card example below shows a single field held for correction while accepted fields stay filed.

This is a concrete form of the fractal idea. A book view can show a wait. A page view points to the pass. A card view exposes the exact question and evidence. If a batch leaves one field missing, the workstation keeps the accepted fields and asks for that one field again. The manual view can open directly on it and show the same reason and next action. A real blocker is a recorded outcome that can be routed for a decision. A correction that changes a dependency brings the affected cards back into view. The full design would preserve the same work through a restart, a change of model, or a switch from the model view to manual inspection (work order, 2026-12-10).

Consider a batch with three cards. The second card claims that a check ran but lacks an evidence ref required by the template. The model sees a request for that field alone. The manual view opens the same field with the rule and the worker’s submitted answer. Once a valid ref is supplied, the field can be accepted for filing. In the checker view, the very same link sits beside the Done-when item so the checker can judge whether the check actually exercised it. Each view reads the same record and exposes a different decision about it.

## 4. How the loop accumulates intelligence

1. **Recognize.** A person or model notices a pattern worth investigating.
2. **Locate.** Search follows the relevant addresses and preserves any competing paths or missing context.
3. **Explore.** A person and model develop alternatives inside a bounded workspace.
4. **Make and check.** The team builds something the world can answer back to. A test, a play session, a physical trial, or an independent reading can give that answer.
5. **Record.** Attach the exact work, the **lead why on the pack**, **worker whys on requests or gaps**, the result, the uncertainty, and any rejected paths worth preserving.
6. **Promote deliberately.** Review what wider use would depend on. Admit only the claims and procedures supported at that scope.
7. **Inherit.** A fresh person or model retrieves the result and reason, adds new experience, and starts the next cycle further ahead.

The short why matters at every turn. In the `wf` rewrite report, the return-path exception was explained by a prior failure in a handful of words. A fresh reviewer can go directly to the grant check, trace the official return file, and verify that sibling out-of-grant files are still refused. That is a useful starting hypothesis when reading the code. Reading the code can find a narrower or better reason, which the next return can preserve—and that correction should **link to the earlier why** so lineage stays visible, matching the promotion paragraph below. [Review, return-file exception](https://github.com/Amalgamour/Workshop/blob/f8ae386366dd5f06c3e5e0380594bd5c77d6dccb/docs/plan/cursor-wf-build/REVIEW.md)

A why can direct attention, explain a design choice, or justify a judgment about reuse. Preserve each reason with the observation or decision it belongs to. When later evidence narrows an earlier explanation, link the correction to that explanation so a future worker can reconstruct what changed.

Promotion makes this cycle cumulative. A local trial can be shared with its evidence while it still carries experimental status. A dependable pattern can become a template or a procedure after review. A rule used across many desks needs stronger evidence and a clear way to recover or revise it. A rejected proposal can still teach something if its why is retrievable. A second team’s different route to the same conclusion should retain its own provenance. See source B, sections 12 and 14.

The [W3C PROV Data Model](https://www.w3.org/TR/prov-dm/) offers a useful comparison. It distinguishes the entity, the activity that produced or used it, and the responsible agent. A Workshop return can similarly keep the artifact, the operation, and the people or models involved distinct. The why and the promotion decision answer further questions about the reason for the work and the authority it gained.

**Compounding institutional capability** is the long-run possibility—the informal “singularity” Matthew sometimes names when software improves its own search, templates, and checking through the same loop. The Workshop can use these methods to improve search, templates, checking, and the workstation itself. Better methods can help people discover the next useful improvements. The rate would depend on how much verified work survives handoff, how much coordination it costs, and how well the institution catches mistakes before they spread. To learn from failure, record the **failed expectation** (what you believed would hold, whether axiom-backed or a trial guess), the conditions of the trial, and the consequence. A fresh worker should be able to use that result in a comparable case and reassess it when the conditions differ.

## 5. Education and opportunity

The educational proposal begins with command of attention. A learner should be able to stay with a question, read a demanding source, reconstruct an argument, practice a skill, and change their mind when the evidence changes. These are practices that a well-designed model tutor can help exercise. The tutor can give a hint, offer a rival explanation, or ask the learner to predict a result before showing it.

### Direct reading, writing, and scrutiny

Let these habits develop alongside the craft. Read the argument or inspect the material directly. When a claim is vague, ask the learner what they mean and which part of the source or material supports it. Ask them to reconstruct the reasoning in their own words and revise it under critique. In cognitive apprenticeship, Collins, Brown, and Holum describe making expert and learner thinking visible, supporting early attempts, and gradually handing responsibility back to the learner. That is a useful instructional model for this desk. [Cognitive Apprenticeship](https://www.aft.org/ae/winter1991/collins_brown_holum)

A study desk could give the learner the relevant primary source, a notebook linked by SeqAddr, and a tutor that asks questions or offers a worked example when needed. The learner owns the principal synthesis and its why. Keep the first attempt, the feedback, and the revision connected so the next sitting can see how the understanding changed. Fade help over time and ask the learner to reconstruct the reasoning later. Roediger and Karpicke found that active recall of prose improved delayed retention relative to restudy in their experiments. Recall and applying an idea to an unfamiliar problem deserve separate checks. [Roediger and Karpicke, original experiments](https://psychnet.wustl.edu/memory/wp-content/uploads/2018/04/Roediger-Karpicke-2006_PsychSci.pdf)

State the purpose of a task up front. On a study task, the learner makes the initial synthesis when that is the skill being practiced. On a production task, shared drafting may be appropriate. When assessing independent judgment, reduce the help that supplies the reasoning being assessed and retain the tools that make the task accessible.

Test assisted performance and later unaided learning separately. In Bastani and colleagues’ high-school math field experiment, both AI groups did better on assisted practice. On the unaided exam, the general-interface group scored lower than the control group. The group using a tutor with teacher-designed hints had scores statistically indistinguishable from controls. This is evidence from one setting about why the two measures matter. On a Workshop study desk, pair **assisted pack completion time** with **delayed unaided reconstruction of the same whys from log and folder alone**. [Bastani et al., published field experiment](https://www.pnas.org/doi/10.1073/pnas.2422633122)

Matthew’s opportunity hypothesis is that exceptional potential may be more common than its visible historical expression. Many people can bring an unusual question or aptitude to a subject. How far they develop it depends in part on time, access to mentors, tools, material resources, and room to try. Model access can lower the cost of sustained explanation, exploration, and simulation. Physical practice, good teaching, peer work, and the learner’s own decisions still matter.

Take stonecutting. A learner can study arches, compare joint shapes, model an idea, and try it under a craftsperson’s eye. The cut and the material give feedback the simulation cannot supply. An apprentice historian can ask for help locating competing accounts, trace them to original documents, and decide what the evidence supports. A game designer can build a cooperative challenge and watch people find a strategy the designer never intended. Each craft has its own meaning of good work and its own way of checking it.

The collective gain comes when more learners reach the point of making a contribution and can leave something others inherit. A demonstration, a failed joint, a design fork, a corrected source reading, or a short why can each be useful. An education built for maximum expression should give learners room to find their own questions. The shared record lets what they learn benefit others without requiring everybody to pursue the same craft or arrive at the same answer.

## 6. Early evidence and what it establishes

| Observation | What it supports | What remains open |
| --- | --- | --- |
| The Hemi Wars trial brought a real game through multiple passes. Player feedback changed the design and visual checks exposed issues that a green test suite did not settle. | A person can redirect model work through practice and concrete feedback. Different claims require different evidence. | How much of that handoff can the guided workstation carry without a person relaying instructions? |
| The `wf` rewrite scratch trial reported a green full check while a blocking pack typo left a job at `need`. Passed signoff was refused. | Compute can preserve a distinction between successful checks and acceptance. The recorded why helps a fresh reviewer explain the decision. | How well the same separation works across many real packs and between independent checkouts. |
| The practice workstation loop completed a return with two jobs. The brief records roughly 22 questions and a hard-to-answer pack-typo prompt. | A first skeleton loop exists. Prompt count and refusal quality are concrete design signals. | Whether full-piece delivery and targeted correction improve handoff and resume with equivalent evidence. |

The first two observations come from the linked trial reports. The third comes from the practice transcript and work order, source C. The cited education studies support specific design choices and measurements in their own settings. **Workshop classroom outcomes** remain observational outside this paper’s claims; **software improving itself without human direction** was never claimed here—only compounding capability under grants, review, and promotion.

## 7. Proposed tests and what would weaken the theory

| Test | Look for |
| --- | --- |
| Fresh worker, same pack | Give a fresh model an assigned name and folder. Check whether it can find the relevant work and linked evidence without chat or a prompt relay. Count outside explanations and time to the first valid action. |
| View equivalence and recovery | Replay the same missing field on the same sealed pack in batch and line-by-line views. Compare accepted fields and valid next actions. Then switch views during a live run and compare recovery position and return evidence. |
| Handoff with the why | Give independent reviewers the same artifact, task, governing refs, and time budget. Give one group the card whys and their provenance. Compare what they inspect first, which constraints they identify, and what they miss. |
| Transfer across desks | Offer an experiment from one desk to another. Check whether the receiver finds its provenance, evaluates the new setting, and preserves the original scope. An attractive local success should remain available without gaining unearned authority. |
| Attention and learning | Measure assisted practice, delayed unaided reconstruction, and transfer to an unfamiliar task separately. Check whether learners can form a question, sustain inquiry, explain their reasoning, and use it in the new setting. Record when they need model help and what kind. |
| Repeated improvement | Run several comparable cycles. Measure how much prior work is recovered, how much rework is avoided, and whether checks or approvals grow slower than the gains. Follow any recurring mistake back to the template or decision that propagated it. |
| Learning from failure | Give independent workers the same related job with and without the prior rejection and its evidence. Compare their decisions. Give both a second case with different conditions and check whether they reconsider the original reason at the right scope. |

### Failure signals at the handoffs

| Failure | Signal to look for |
| --- | --- |
| Borrowed intuition | A person adopts a persuasive model-generated why that **bypasses clay and recognition**—changing direction without returning to the source, test, play session, or material that could support it. |
| Too little or too much context | The worker misses a governing ruling, spends time sorting tangential pages, or repeatedly runs into scope errors that the hand-out could have prevented. |
| Guardian overreach or rubber-stamping | Workers repeatedly reformat sound answers, or an admissible field is treated as accepted work before a reviewer examines its meaning and evidence. |
| Loss of independent attention | Artifacts improve during assisted practice while the learner has more difficulty sustaining or framing an unfamiliar task unaided. |

The theory weakens if addressing and filing take more effort than they save, if models retrieve the wrong prior work with persuasive reasons, or if promotion becomes ceremonial. It also weakens if learners produce more polished artifacts while becoming less able to pursue a new question independently. A healthy loop should make genuine disagreement easier to examine and make people more capable of exercising their own judgment.

## Conclusion

The clay of experience gives the system unexpected starting points. Models explore them. Compute makes procedures dependable. SeqAddr and protected promotion let conclusions travel with their reasons and limits. People can then use what they encounter to reshape the direction of the work.

The ultimate test is whether a fresh person or model can inherit this shared work and go somewhere its authors did not foresee. **Inherit** here means the assigned folder, sealed pack, recorded whys, and log—not a replay of chat. If they can find the right evidence, question an old decision, offer a better explanation, and leave that learning available to the next person, the Workshop has accumulated more than output. It has accumulated a better way to learn.

## Internal source locator

Share the following source copies alongside the paper when the reader lacks access to the internal collection. Titles, dates, and sections identify the consulted text.

| Source | Document and location in the text |
| --- | --- |
| A | Matthew John Fisher, *The Clay of Mind*, 2026-09-21, `clay-of-the-mind-journal.md`. Personal observation, structural analogy, and the Librarian implementation ideas. |
| B | Matthew John Fisher, *Sequence Addressing, Fractal Autonomy, and Protected Promotion*, Draft 02, 2026-09-23. Sections 4, 12, 14, 18, and 19. |
| C | *Workstation Collaboration Work Order*, 2026-12-10, `WORKSTATION-COLLAB-2026-12-10.md`. Sections 7, 9–11, and 15–20. |
| D | Gemini, *Operationalizing Layered Intelligence, Classical Attention, and Anti-Fragile Inheritance*, 2026-12-10. Sections 2–5. |