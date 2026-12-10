# Causal Lineage
## Repo-Native Intellectual Property, Public Provenance, Independent Development, and an Early Empirical Test of Recoverable Design History

**Author:** Matthew John Fisher  
**Drafting support:** ChatGPT  
**Original paper:** September 20, 2026  
**Integrated research revision:** September 26, 2026  
**Status:** Working research paper — technical, evidentiary, and policy proposal  
**Revision:** 03 — lead synthesis

---

## Abstract

Generative models are rapidly reducing the marginal cost of reproducing the visible form of creative and technical work. As artifacts become easier to imitate, regenerate, translate, fork, or independently reproduce, systems of intellectual property that rely heavily on surface similarity, publication timing, or possession of the final artifact face increasing pressure. The scarcer asset may increasingly be the **causal history of intelligent work**: how a design came into being, which alternatives were rejected, who contributed, which decisions were authorized, which failures changed the design, and whether later works descend from or merely resemble earlier ones.

This paper proposes **causal lineage** as a repo-native framework for preserving and evaluating that history. The technical core is intentionally separable from the policy proposals built around it. The core consists of a canonical repository, cryptographically committed and externally timestamped repository states, signed authorship and authorization relationships, selective disclosure, and machine-readable lineage among releases and derivatives. Policy extensions considered in this paper include an Independent Inventor Right, provenance-linked commercial licensing, source-association rules, and a time-limited cultural-commons proposal.

This revision adds an early empirical specimen produced unintentionally during development of the Librarian / Sequence Addressing project. A preserved repository snapshot dated September 18, 2026 was compared with a substantially reworked kernel state on September 26. The intervening work was not required for the comparison. From the two repository states, a reviewer recovered multiple plausible developmental lineages: unknown-as-state becoming missing-as-topology; orthogonal axes becoming page/face geometry; bounded retrieval becoming Sequence Addressing terrain; `.brand` identity becoming semantic disambiguation; repeated fractal procedure becoming repeated environmental law; and software-encoded policy moving toward repository-native structural law.

This result does not prove authorship, legal ownership, independent invention, or the broader policy framework. It constitutes a narrower **proof-of-possibility**: structured repository states can preserve recoverable information about conceptual development that is not available from the final artifact alone.

The paper therefore proposes a proof ladder for future work, a blinded lineage-reconstruction experiment, adversarial tests against synthetic histories, and a distinction between technical provenance evidence and legal sufficiency. Historical computing examples including MapReduce, Git, and SQLite are used only to calibrate the difference between rapid proof-of-possibility and the much longer process of establishing robustness, generality, and institutional trust.

---

## 1. Introduction

A finished artifact answers a surprisingly small number of questions about the intelligence that created it.

A program can show what code exists now. A novel can show what was published. A game can show the mechanics that survived development. A product can show the final design.

They generally cannot show:

- Why a particular choice was made.
- Which alternatives were considered and rejected.
- Which mechanisms were independently discovered.
- Which apparent similarities are inherited and which are convergent.
- Which contributor introduced an idea.
- Which reviewer found a failure.
- Which authority approved a change.
- Which later work is an authorized descendant.
- Which future directions existed before a competing work became public.
- Whether a polished narrative of invention was written before or after a dispute.

These questions become more important as generative systems reduce the cost of producing finished output.

When a model can produce multiple competent implementations, continuations, visual variants, or product designs quickly, the final artifact becomes a weaker proxy for the underlying intelligent work.

This paper explores a different evidentiary object:

> **the authenticated causal lineage of the work.**

The central proposal is not that repositories should automatically determine ownership.

It is that sufficiently structured, continuously anchored repositories may become unusually rich evidence about:
- development chronology,
- causal relationships,
- independent creation,
- authorization,
- licensing,
- continuity,
- and provenance.

The repository is therefore treated not merely as storage or source control, but as a potential **record of intelligent development**.

---

## 2. The central distinction: resemblance is not descent

Two works can resemble one another for many reasons.

One may copy the other.

Both may descend from a common source.

Both may solve the same constrained problem.

Both may use conventions common to a field.

Both may independently discover similar solutions.

A later creator may have begun earlier but taken longer to release.

An earlier filer may have produced only a thin claim while another party developed a much richer solution independently.

A generative model may also produce resemblance without a simple human-readable causal path.

Surface comparison alone therefore cannot answer the central provenance question:

> **Did this work descend from that work?**

Causal lineage reframes the inquiry.

Similarity can justify investigation.

It should not, by itself, be treated as proof of descent.

A lineage inquiry instead asks:
- What existed when?
- At what level of specificity?
- Through what intermediate states?
- With what external temporal anchors?
- What access was plausible?
- Which structures appear before and after that access?
- Who contributed?
- Which states correspond to the released work?
- Which changes were independently reviewed or challenged?
- Which later works have signed authorization from which earlier states?

The purpose is not to abolish similarity analysis.

It is to place similarity inside a richer causal record.

---

## 3. The canonical repository of intent

The proposal begins with a claim about the changing location of value.

In a model-rich environment, the most important intellectual asset may increasingly be not only the finished artifact but the **canonical repository of intent** behind it.

Such a repository may contain:

- Governing theory.
- Design structure.
- Source code or creative material.
- Decision records.
- Rejected alternatives.
- Experiments.
- Failures.
- Hostile review.
- Tests and fixtures.
- Model and human contributions.
- Authority states.
- Signed approvals.
- Retirement and successor relationships.
- Release manifests.
- Licence relationships.
- Future directions.
- Historical snapshots.

The public artifact may be understood as one compiled result of this larger system.

The repository can preserve the conditions that generated the result.

This does not mean every creator must use Git, software-development conventions, or highly technical tooling.

The research target is the **function**, not a particular interface.

A writer might preserve manuscript states and editorial decisions.

An engineer might preserve notebooks, simulations, test results, and code.

An artist might preserve sketch sequences, selections, and revisions.

A filmmaker might preserve production bibles, edits, and approval states.

The evidentiary structure should be able to serve all of them.

---

## 4. Infrastructure first, policy second

A central revision in this paper is the separation of the **technical provenance substrate** from the **policy rules that might use it**.

The technical substrate could be useful even if every policy proposal in this paper were rejected.

### 4.1 Technical provenance substrate

The core infrastructure consists of:

1. A canonical private repository or equivalent structured body of work.
2. Periodic collision-resistant cryptographic commitments.
3. External timestamping.
4. Signed identity or pseudonymous identity.
5. Authenticated contributor and authorization records.
6. Public release manifests.
7. Parent/child relationships among repository states and derivatives.
8. Selective disclosure when proof is required.
9. Open verification.

### 4.2 Policy modules

Possible policy applications include:

- Independent Inventor Rights.
- Provenance-linked commercial licensing.
- Source-association and trademark verification.
- Defensive publication.
- Prior-use defenses.
- Evidentiary presumptions.
- A time-limited cultural commons.
- Rules for authorized and unauthorized derivatives.

Separating these layers matters.

A critic might reject a ten-year exclusivity term while still finding repository-native provenance valuable.

A jurisdiction might retain its current patent system while using lineage evidence in derivation disputes.

A company might adopt signed licensing descent without any legal reform.

The technical proposition should therefore stand or fall on its own evidence.

---

## 5. Public provenance notary

The proposed external anchor is a content-blind public provenance notary.

The notary need not store private work.

It witnesses cryptographic commitments.

A simple model is:

1. A creator prepares a file or repository state.
2. A hash or Merkle root is generated.
3. The creator signs the commitment.
4. An external service timestamps it.
5. The commitment is entered into an append-only or otherwise independently auditable record.
6. The creator later reveals only the material necessary to prove a claim.

Existing timestamp standards demonstrate the underlying technical primitive. The research problem is not whether hashes can be timestamped.

The larger question is whether such commitments can be organized into trustworthy, accessible, long-lived provenance infrastructure.

### 5.1 What a timestamp can support

A properly implemented timestamp may support evidence that:

- A data commitment existed by a given time.
- A particular key submitted or signed that commitment.
- A later-revealed file belonged to an earlier committed state.
- A public release corresponds to an earlier repository state.
- A licence or authorization existed before a derivative release.

### 5.2 What it cannot establish alone

It cannot prove that:

- The submitter conceived the material.
- The material was not stolen immediately before submission.
- The work is novel.
- The work is true.
- The work is legally protectable.
- The signer owns all represented rights.
- Similarity means copying.

A timestamp is evidence of sequence and possession.

It is not an oracle of justice.

---

## 6. Public chain of authorship and authorization

Timestamped states become more useful when relationships among them are explicit.

A **Public Chain of Authorship** could record:

- Creator or organization identity.
- Registered pseudonym where appropriate.
- Canonical repository identifier.
- Parent repository commitment.
- Contributor signatures.
- Employment or assignment relationships.
- Approval states.
- Release manifests.
- Commercial licences.
- Authorized derivative repositories.
- Transfers.
- Revocations.
- Retirements.

The public chain need not expose private content.

It can expose commitments and relationships.

Private material can remain private until selective disclosure is necessary.

This model converts provenance from a collection of isolated dates into a causal graph.

---

## 7. Commercial licensing as signed descent

Commercial licensing becomes especially natural under a lineage model.

Rather than treating a licence as an unrelated contract stored elsewhere, a licence can be represented as a signed relationship between:

- a parent repository state,
- a licensor,
- a licensee,
- a defined scope of rights.

A licence might describe:

- Medium.
- Market.
- Territory.
- Duration.
- Exclusivity.
- Canonical status.
- Authorized characters, mechanisms, assets, or claims.
- Attribution.
- Revenue obligations.
- Modification.
- Sublicensing.
- Termination.

A derivative can publish its own commitment and reference the parent authorization.

Revocation would not erase past authorization.

It would append a new state.

This preserves what was legally or commercially authorized at the time an action occurred.

---

## 8. Source association and trademark

Trademark doctrine already treats source association as central.

A repo-native provenance system could make those relationships easier to verify by linking:

- mark,
- controlling identity,
- repository lineage,
- goods or service classes,
- licensees,
- official descendants,
- historical status.

The conceptual distinction is important:

> a party does not own language in general; it protects a defined source association.

A provenance graph can potentially clarify that association without requiring ownership of every unrelated use of the same word or phrase.

---

## 9. Independent Inventor Rights

The most substantial policy departure in this paper is an **Independent Inventor Right**.

The proposal is:

> A creator or inventor who demonstrates sufficiently specific, continuous, independently anchored development before plausible exposure to a competing work should retain defined rights to practice and commercialize that independently developed work, even where another party filed or released first.

This is not current U.S. patent law.

It is a policy proposal.

The aim is to prevent priority mechanisms from suppressing genuinely independent development where causal independence can be demonstrated.

### 9.1 Minimum showing

A claimant should need to establish more than a single early timestamp.

Relevant factors might include:

1. **Specificity** — concrete mechanisms, expressions, designs, or causal structure.
2. **Temporal anchoring** — external commitments predating relevant exposure.
3. **Continuity** — multiple development states rather than one isolated deposit.
4. **Correspondence** — a meaningful relationship between early states and the later work.
5. **Independent causation** — no evidence that claimed elements were imported from the competing work.
6. **Contributor clarity** — documented human and organizational roles.
7. **Good faith** — no deliberately vague or machine-generated land grab over an undeveloped possibility space.

### 9.2 Possible effect

A successful showing might create:

- A right to continue practicing independently developed work.
- A defense against suppression by an earlier filer.
- Ownership of the claimant's own repository lineage.
- No right to claim official association with a competing lineage.
- No right to use confidential information obtained from another party.
- No monopoly over an abstract problem or theme.

The appropriate legal scope remains an open research problem.

---

## 10. Preventing repository land grabs

Any provenance system can itself be abused.

A party might deposit:
- thousands of broad ideas,
- large numbers of machine-generated inventions,
- every obvious variation of a story,
- vague future product descriptions,

and later claim priority over genuine independent development.

A workable framework must reject this.

Protection should depend on **developed lineage**, not merely deposited possibility.

Relevant safeguards may include:

- Enablement.
- Specificity.
- Human accountability.
- Demonstrated selection.
- Continuous development.
- Correspondence to the later work.
- Proportionality between claimed scope and actual repository contents.
- Limits on dormant speculative claims.

The system should reward development.

It should not create ownership of unexplored possibility space.

---

## 11. Fraud and adversarial history

Generative systems create a new provenance problem:

a plausible development history can itself be generated.

Therefore a rich repository produced after a dispute should not automatically be persuasive.

The framework must depend heavily on **contemporaneous external anchoring**.

Potential attacks include:

- Theft followed by immediate timestamping.
- Synthetic backfilled history.
- Compromised signing keys.
- False contributor identities.
- Colluding witnesses.
- Manipulated repository hosts.
- Automated claim flooding.
- Strategic secrecy.
- Sparse authentic checkpoints filled later with fabricated detail.

Potential mitigations include:

- Frequent external commitments.
- Independent witnesses.
- Key rotation.
- Hardware-backed keys where appropriate.
- Contributor signatures.
- Employment and assignment records.
- Public release anchors.
- Algorithm agility.
- Rate limits.
- Selective disclosure.
- Fraud sanctions.

No provenance system can prove that a creator never encountered another work.

The goal is to improve the evidentiary record, not manufacture perfect certainty.

---

# Part II — The September 2026 empirical specimen

## 12. The theory unexpectedly produced a test

The original version of this paper was written on September 20, 2026.

It was a conceptual proposal.

Two days earlier, on September 18, a full repository snapshot of the Librarian project had been preserved.

By September 26, Librarian's kernel had undergone substantial architectural change.

The historical snapshot was then compared with the new kernel state.

The comparison created an unexpected research opportunity.

The reviewer did not need the missing intermediate week of development to identify several plausible concept lineages.

This matters because one of the central propositions of causal lineage is that a repository may preserve enough structure for later investigators to reconstruct parts of development history.

Here, that proposition became testable through ordinary project work.

---

## 13. The two states

### 13.1 September 18

The inspected historical location was:

`projects/librarian`

It contained approximately:
- 342 files,
- roughly 309 KB of uncompressed material.

The repository included:
- foundation papers,
- clerk papers,
- product papers,
- idea trees,
- implementation notes,
- frozen/versioned designs,
- Python simulator and kernel logic.

Several later-important ideas were already present.

### 13.2 September 26

The later kernel had moved toward:

- Page as question.
- Face as subject.
- Unnumbered live faces.
- Explicit draft state.
- Bounded climb.
- Missing as a legal state.
- Source/draft separation.
- Hostile-before-sign review.
- Geometric authority.
- Stronger prevention of model/session memory substituting for written law.

The later system was not simply "more complete."

It was structurally different.

---

## 14. Recovered concept lineages

### 14.1 Unknown as state → missing as topology

The earlier system explicitly treated unknown as a legitimate state.

The later system gave this principle structural consequences:

- a missing face remains missing,
- missing information triggers climb,
- reserved unknown locations may remain unset,
- a new-looking file cannot silently become current,
- a reviewer may not fill a structural gap from session memory.

The idea did not merely survive.

It moved from a statement about desired behavior into the topology of the environment.

### 14.2 Orthogonal axes → page/face geometry

The earlier repository explicitly warned against overloading conceptual axes.

It separated dimensions including:
- type,
- reach,
- state,
- authority,
- face,
- source,
- location.

The later kernel expressed this pressure geometrically:

> page = question  
> face = subject

This produces meaningful asymmetric coordinates.

`0008.01` and `0001.08` can use the same integers while asking different questions.

The later design therefore appears to be a stronger realization of the earlier orthogonality principle.

### 14.3 Bounded retrieval → Sequence Addressing terrain

The earlier system already used the rule:

> find, do not eat.

Search was intentionally bounded.

Candidate generation did not automatically establish identity.

The later Sequence Addressing model adds more structure to the same idea.

Retrieval can be narrowed through:
- address region,
- TT,
- title,
- face,
- `.brand`,
- parent/authority,
- local map,
- bounded climb.

The later system does not replace bounded search.

It gives bounded search geometric terrain.

### 14.4 `.brand` → semantic identity

`.brand` already existed in the earlier repository to distinguish different objects sharing the same spoken name.

In the later theory it becomes more significant.

A term such as "ham" could represent:
- a food,
- a person,
- a book,
- a local shorthand.

Stable brand identity allows these meanings to coexist.

Combined with concordance, titles, addresses, and locality, `.brand` becomes part of semantic triangulation.

The language may remain ambiguous.

The addressed meaning does not have to.

### 14.5 Fractal procedure → fractal environmental law

Earlier material used fractal design primarily to describe repeated workflows across:
- pages,
- books,
- projects,
- editions.

Later work increasingly applies the fractal idea to repeated environmental relationships:

- parent / child,
- local / global,
- source / draft,
- page / face,
- missing / climb,
- authorized / unauthorized,
- promote / retire.

This is a substantial conceptual shift.

Different domains no longer need to perform identical procedures.

They can remain compatible by obeying the same environmental physics.

### 14.6 Authority walk → geometric authority

The earlier repository already contained deliberate authority traversal.

The later design embeds more authority information in:
- depth,
- locality,
- source relationships,
- page/face position,
- state,
- climb direction.

Authority therefore becomes increasingly **geometric**.

A deeply localized source can be recognized as weak or narrow authority before all surrounding prose is read.

### 14.7 Code-enforced policy → repository-native law

The September 18 implementation contained ordinary software logic for states such as:

- SELECT,
- CONFER,
- ASK,
- PROBE,
- DROP,
- DEFER.

This was coherent software engineering.

The later kernel asks whether more of the underlying state can be expressed in the repository itself before executable logic acts.

The movement is:

> policy implemented by code  
> toward  
> environment expressing the physics that code executes within.

This does not eliminate software.

It reduces how much institutional meaning each implementation must reconstruct independently.

---

## 15. Conceptual compression

The comparison produced a central observation:

> the week's progress was not mainly feature accumulation; it was conceptual compression.

The earlier repository contained many strong local solutions.

The later kernel increasingly seeks shared structural laws from which those local solutions can follow.

This matters because repeated law creates repeated drift risk.

If the same concept is restated in thirty places, there are thirty opportunities for disagreement.

If the concept can instead be represented once in:
- topology,
- state,
- coordinate relationship,
- inheritance,
- authority direction,

future work may inherit the rule without restating it.

Conceptual compression should therefore not be measured simply in bytes or file count.

A more useful future metric may be:

> how many independent descriptions are required for a cold worker to recover the intended behavior?

---

## 16. What was recoverable without the missing week

The paired repositories allowed a reviewer to distinguish between two very different claims.

### Weak claim

> "This feature exists in the current kernel."

### Stronger historical claim

> "Several identifiable precursor structures already existed in the earlier repository and plausibly converged into the later feature."

The second claim is not complete historical proof.

But it materially narrows plausible narratives.

For example, if a later system contains page/face geometry and an earlier timestamped repository already contains:
- orthogonal axes,
- face separation,
- authority separation,
- local/global distinctions,

then a claim that the later geometry appeared wholly from nowhere becomes less plausible.

The repository does not reconstruct every missing conversation.

It constrains the space of plausible developmental histories.

That is the core empirical significance of this case.

---

## 17. Why the timing matters

The original causal-lineage paper is dated September 20.

The historical snapshot is dated September 18.

The later comparison occurred September 26.

This sequence matters.

The earlier repository existed before the paper articulated the causal-lineage theory.

It was therefore not created retrospectively to satisfy the theory's evidentiary requirements.

Within six days of the paper, ordinary continued development created a materially different later state.

This produced an unusually rapid loop:

> theory → naturally arising specimen → comparison → revised theory

The correct claim is not:

> "Causal lineage was proved in six days."

The stronger and more defensible formulation is:

> **Within six days of the conceptual paper, normal project work generated an unplanned empirical specimen that exercised one of the paper's central technical premises.**

That is a meaningful research result.

---

# Part III — How unusual is that speed?

## 18. Proof-of-possibility is not maturity

Computing history contains important systems that became testable quickly but required much longer periods to establish robustness and generality.

There is no meaningful universal "industry norm" for how long a major theory should take to prove.

Different stages must be separated.

A research mechanism may become testable in days or weeks.

A reliable tool may take months.

A field-validated architecture may take years.

A legal or institutional standard may take much longer.

The relevant comparison for the September 2026 specimen is therefore not mature deployment.

It is **time from theory to falsifiable specimen**.

---

## 19. MapReduce: early mechanism, long validation

Google's MapReduce work is a useful calibration example.

Dean and Ghemawat report that the first MapReduce library was developed in February 2003, with significant enhancements later that year. By the time the system was published at OSDI 2004, hundreds of MapReduce programs had been implemented and Google was running large production workloads across large clusters.

The important methodological point is:

> the core mechanism existed substantially earlier than the evidence base that justified confidence in its broader usefulness.

MapReduce became more convincing through:
- repeated use,
- diverse workloads,
- scale,
- failure experience,
- production deployment.

The analogy to causal lineage is limited.

The systems solve entirely different problems.

But the timeline illustrates an important research pattern:

> early technical plausibility and mature validation are different milestones.

---

## 20. Git: foundational infrastructure under urgent constraint

Git offers another calibration.

The official Git history records that the Linux community began developing Git in 2005 after the BitKeeper relationship broke down.

The initial requirements were already demanding:

- speed,
- simple design,
- distributed operation,
- nonlinear development,
- Linux-scale performance.

Git is useful here not because its architecture resembles Librarian.

It shows that foundational infrastructure can emerge surprisingly quickly when:
- the problem is sharply understood,
- the constraints are immediate,
- the designers have deep domain experience,
- the system is exercised immediately by real work.

Its later universality was established through continued use, adaptation, and refinement.

Rapid origin did not remove the need for maturation.

---

## 21. SQLite: working early, becoming dependable through failure

SQLite provides a complementary example.

The official SQLite release history records an initial public alpha on May 29, 2000.

Within days, releases added features, fixed bugs, expanded testing, and changed locking behavior. By June 2, the project described the code as appearing stable enough to call beta, while continued releases documented more fixes, testing, APIs, portability work, and incompatible changes.

This example illustrates a familiar engineering pattern:

> viability can appear very early; reliability is accumulated through encounter with failure.

That pattern is especially relevant to Librarian because its current development method deliberately treats:
- hostile tests,
- broken assumptions,
- coldboot failures,
- authority leaks,

as inputs to architectural refinement.

The important achievement is not avoiding early failure.

It is turning failure into structure.

---

## 22. Interpreting the six-day specimen

Against these examples, the remarkable part of the September 20–26 sequence is not that a complete system matured in six days.

It did not.

The notable fact is:

> a broad conceptual proposition generated a real, inspectable, partially falsifiable specimen almost immediately.

That is fast.

It likely reflects several conditions:

1. The underlying project was already active.
2. The historical snapshot already existed.
3. Many precursor concepts predated the paper.
4. Continued development naturally generated a divergent state.
5. Frontier models made comparison inexpensive.
6. The repository itself was structured enough to expose lineage.

The result therefore says more about the **research loop** than about mature validation.

It suggests that repo-native systems may allow unusually short cycles between:
- hypothesis,
- implementation,
- preservation,
- comparison,
- revision.

That possibility deserves direct study.

---

# Part IV — A proof ladder

## 23. Why "proved" needs levels

The word "proof" is too coarse for this research.

This paper therefore proposes a provisional validation ladder.

### Level 0 — Conceptual proposal

A coherent theory exists.

**Current state:** achieved by the September 20 paper.

### Level 1 — Proof-of-possibility

A real specimen demonstrates the predicted property at least once.

**Current state:** the September 18 → September 26 comparison provides early evidence for recoverable architectural lineage.

### Level 2 — Repeatable reconstruction

Independent reviewers receive the same blinded repository states and recover substantially similar developmental relationships.

**Current state:** not tested.

### Level 3 — Adversarial robustness

The method survives:
- synthetic histories,
- sparse histories,
- copied works,
- parallel independent works,
- misleading files,
- decoys,
- intentionally backfilled narratives.

**Current state:** not tested.

### Level 4 — Field validation

Multiple projects, domains, organizations, and time horizons show useful causal reconstruction.

**Current state:** not tested.

### Level 5 — Evidentiary and institutional validation

Legal scholars, courts, archivists, standards organizations, creators, economists, and practitioners determine how much weight such evidence deserves and under what rules.

**Current state:** not tested.

This ladder protects the research from both exaggeration and unnecessary caution.

A Level 1 result is meaningful.

It simply is not Level 5.

---

# Part V — A direct experiment

## 24. Blinded repository-lineage reconstruction

The next experiment follows directly from the case study.

### 24.1 Inputs

Prepare:
- Snapshot A.
- Snapshot B.
- No intervening conversation.
- No summary of expected development.
- A separately preserved ground-truth development record.

### 24.2 Independent reviewers

Use:
- multiple frontier models,
- human software architects,
- researchers,
- where useful, domain specialists.

### 24.3 Task

Ask each reviewer to identify:

- concepts that clearly persist,
- concepts that transform,
- concepts that appear genuinely new,
- mechanisms that disappear,
- likely precursor/descendant relationships,
- uncertainty for every causal claim.

### 24.4 Measurements

Possible metrics:

- agreement among reviewers,
- precision against known development history,
- recall of known lineage,
- false causal links,
- confidence calibration,
- amount of missing history recoverable,
- sensitivity to snapshot interval.

### 24.5 Adversarial extensions

Later trials should include:
- synthetic backfilled histories,
- copied repositories,
- deliberate decoys,
- independent parallel development,
- sparse checkpoints,
- false notes,
- correct notes attached to wrong states.

The key research question becomes:

> **Does structured repository evidence constrain reconstruction enough that truthful developmental histories are distinguishable from plausible stories?**

That is testable.

---

## 25. Quality of lineage evidence

The September case study suggests that commit count should not be treated as a proxy for evidentiary quality.

A convincing repository history may contain:

- contemporaneous external anchors,
- multiple states,
- identifiable precursor concepts,
- failed branches,
- independently recorded criticism,
- hostile testing,
- retirement relationships,
- correspondence between earlier problems and later solutions,
- contributor clarity,
- signed authority changes.

A fabricated history could contain thousands of generated commits and still lack meaningful causal structure.

Future evaluation should therefore focus on:

- **specificity**
- **continuity**
- **correspondence**
- **independent anchoring**
- **causal coherence**
- **accountability**
- **adversarial resistance**

Volume is not lineage.

---

## 26. Repository snapshots as research artifacts

The September 18 snapshot demonstrated value beyond backup.

It preserved a fixed pre-synthesis state.

That made it possible to observe:
- concepts before consolidation,
- mechanisms later discarded,
- independent precursor ideas,
- earlier implementations,
- the structure from which later compression emerged.

Without the snapshot, much of this history would have survived only as:
- memory,
- chat logs,
- retrospective explanation.

A snapshot therefore acts as a historical research specimen.

Periodic snapshots may become useful for:

- reproducibility,
- architectural history,
- provenance,
- research memoir,
- model evaluation,
- independent-invention analysis.

This is a separate value from source control alone.

---

# Part VI — Policy implications if the technical premise survives

## 27. Dispute resolution by causal evidence

If repository-lineage reconstruction proves reliable enough, an adjudicator could ask questions such as:

- What exact element is disputed?
- When did each lineage first contain a sufficiently specific form?
- Were those states externally anchored?
- Does the history show continuity?
- Is there evidence of access?
- Do unexplained similarities appear only after access?
- Are similarities necessary consequences of solving the same constrained problem?
- Which releases descend from which states?
- Were contributor and licence relationships documented?

The earliest timestamp would not automatically win.

Nor would the largest repository.

The inquiry would be about the **quality of causal evidence**.

---

## 28. Parallel creation

Parallel creation is one of the strongest use cases.

If two creators can show:

```text
Creator A → independent development A → release A
Creator B → independent development B → release B
```

then similarity need not imply descent.

Repository history may help distinguish:

- copying,
- common-source inheritance,
- convergence,
- genuine independence.

The Dennis the Menace example remains a useful cultural illustration: separate creators produced unrelated works with the same title in essentially the same historical window.

A future provenance framework would investigate lineage rather than assuming the first visible release tells the entire story.

---

## 29. A limited cultural commons proposal

The original paper proposed:

> ten years of exclusive commercial control for public creative releases, followed by entry of the released work into a provenance-preserving cultural commons.

That proposal remains explicitly speculative.

The exact number is not supported by the current research.

Future economic work should compare:
- ten years,
- alternative periods,
- industry-specific periods,
- creator-selected terms,
- no mandatory commons transition.

The causal-lineage infrastructure does not depend on adopting this policy.

If such a commons existed:
- public released work could eventually be forked,
- private unreleased repository material would remain private,
- canonical lineage would remain attributable,
- forks could not falsely claim official authorization,
- derivative repositories could establish their own lineage.

---

## 30. Why this could reduce some forms of lawfare

Large organizations already possess:
- document retention systems,
- legal departments,
- contract archives,
- controlled source systems,
- employment records.

Independent creators often possess:
- scattered notebooks,
- personal devices,
- emails,
- inconsistent backups,
- memory.

Low-cost public provenance infrastructure could reduce that evidentiary inequality.

It would not eliminate litigation.

Disputes would remain over:
- access,
- similarity,
- legal scope,
- validity,
- damages,
- identity,
- employment,
- fraud.

But stronger objective lineage evidence could narrow some disputes earlier.

That proposition requires empirical testing.

---

# Part VII — Research propositions

## 31. Propositions

**P1 — Evidentiary clarity.**  
Continuously timestamped repositories will reduce factual uncertainty concerning development chronology and licence scope.

**P2 — Parallel-creation protection.**  
A carefully bounded Independent Inventor Right could reduce wrongful suppression of separately developed works if specificity, continuity, and independent-causation requirements are enforced.

**P3 — Small-creator leverage.**  
Accessible public provenance infrastructure may improve the evidentiary position of independent creators relative to organizations with mature recordkeeping.

**P4 — Reduced dispute cost.**  
Signed lineage and licence relationships may resolve some ownership and authorization disputes before full litigation.

**P5 — Commons innovation.**  
A time-limited commercial period followed by a provenance-preserving commons may increase derivative innovation, but the appropriate term remains unproven.

**P6 — Fraud resistance through continuity.**  
Multiple contemporaneous external checkpoints should provide stronger resistance to post hoc synthetic history than a single deposit date.

**P7 — Source association.**  
Binding marks and commercial descendants to canonical lineage may reduce false association without converting ordinary language into property.

**P8 — Lineage recoverability.**  
Structured, periodically preserved repository states will allow independent reviewers to reconstruct materially more of a project's conceptual development than final-artifact comparison alone.

**P9 — Structural lineage quality.**  
Reviewer agreement should increase where repositories preserve explicit state, authority, retirement, parentage, failures, and externally anchored intermediate states.

**P10 — Adversarial distinguishability.**  
Authentic continuous development histories will be distinguishable from many synthetic post hoc histories when independent checkpoints and causal correspondence are sufficiently dense.

---

# Part VIII — Limitations

## 32. Current limitations

This paper does not establish:

- legal admissibility,
- patentability,
- copyright ownership,
- universal applicability,
- correctness of the Independent Inventor Right,
- correctness of any commons term,
- absence of fraud,
- enterprise scalability,
- reliability of model-based historical reconstruction.

The September case study has additional limitations:

- only two principal snapshots were compared,
- the project designer participated in later interpretation,
- the reviewer was not fully blinded,
- no independent reviewer replication has yet occurred,
- no adversarial history was introduced,
- the project itself is highly structured and may be unusually favorable to reconstruction.

These limitations are not reasons to dismiss the result.

They define the next experiment.

---

# Part IX — If We Are Right

## 33. Explicitly speculative

If the technical premise survives replication and adversarial testing, repository structure may become more important to intellectual property than it is today.

The valuable asset would not be only:
- the artifact,
- the source code,
- the publication date,
- the patent filing.

It could also be:

> the authenticated developmental lineage demonstrating how intelligent work came into being.

A repository might function simultaneously as:

- source,
- history,
- design record,
- authorization graph,
- licensing substrate,
- research record,
- provenance evidence.

In a world where surface artifacts can be generated cheaply, authentic development history may become comparatively scarce.

If causal lineage can be reconstructed reliably enough, this may allow legal and commercial systems to distinguish more accurately among:
- copying,
- inheritance,
- convergence,
- independent invention,
- authorized descent.

The September snapshot comparison provides only a small first specimen.

But it changes the status of the idea.

The question is no longer only:

> "Could repository history theoretically contain useful causal evidence?"

It is now:

> "How reliably can independent investigators recover that evidence, under what repository conditions, and against what adversaries?"

That is an empirical research program.

---

## 34. Conclusion

Generative models make visible artifacts easier to reproduce.

That increases the importance of provenance.

This paper proposes causal lineage as a repo-native framework for preserving the developmental history behind creative and technical work.

Its technical core consists of:
- canonical repositories,
- cryptographic commitments,
- external timestamping,
- signed relationships,
- selective disclosure,
- lineage among releases and derivatives.

Its policy modules include:
- Independent Inventor Rights,
- provenance-linked licensing,
- source-association rules,
- possible time-limited commons structures.

The September 18–26 Librarian comparison adds an early empirical observation.

A preserved pre-synthesis repository and a later kernel allowed substantial portions of architectural evolution to be recovered without replaying the missing week of work.

Several later concepts had identifiable earlier precursors.

The repository constrained plausible developmental narratives.

This is not proof of ownership.

It is not proof of the legal proposal.

It is not mature validation.

It is an early **proof-of-possibility for recoverable causal lineage**.

Historical computing examples provide useful calibration. Systems such as MapReduce, Git, and SQLite demonstrate that meaningful mechanisms can become operational rapidly while reliability, generality, and trust accumulate through much longer periods of real use and failure.

The next research step is therefore not to make the claim larger.

It is to make the test harder.

Blind the reviewers.

Preserve the ground truth.

Compare independent models and humans.

Insert synthetic histories.

Create parallel inventions.

Measure false lineage.

If the signal survives those tests, repo-native causal lineage will move from an interesting theory toward a defensible technical substrate for provenance.

---

## References

### Primary project materials

- Fisher, Matthew John. *Causal Lineage: Repo-Native Intellectual Property, a Public Provenance Notary, and Independent Inventor Rights*. Working research paper, September 20, 2026.
- Fisher, Matthew John. *Librarian / Sequence Addressing Repository Snapshot*. September 18, 2026.
- Fisher, Matthew John. *Librarian / Sequence Addressing Kernel and Law-Draft Materials*. September 26, 2026.
- Fisher, Matthew John. *Weekly Comparative Research Notes: September 18–26, 2026*. Unpublished working notes.

### Technical and legal grounding

- Adams, C., Cain, P., Pinkas, D., & Zuccherato, R. *RFC 3161: Internet X.509 Public Key Infrastructure Time-Stamp Protocol*. IETF, 2001.
- Dean, Jeffrey, & Ghemawat, Sanjay. “MapReduce: Simplified Data Processing on Large Clusters.” *6th Symposium on Operating Systems Design & Implementation (OSDI 04)*, USENIX Association, 2004.
- Chacon, Scott, & Straub, Ben. *Pro Git*, “A Short History of Git.” Git SCM.
- SQLite Project. *Release History of SQLite*.
- U.S. Copyright Office. *What Does Copyright Protect?*
- U.S. Patent and Trademark Office. *What Is a Trademark?*
- U.S. Patent and Trademark Office. *America Invents Act Highlights*.

---

## Revision and experiment agenda

1. Run blinded lineage reconstruction with multiple frontier models.
2. Preserve every independent reconstruction before revealing known history.
3. Develop a causal-lineage scoring rubric.
4. Compare model and human reviewers.
5. Repeat with multiple snapshot intervals.
6. Insert decoys and synthetic backfilled histories.
7. Create a controlled independent-parallel-invention experiment.
8. Add cryptographically anchored snapshots to future project development.
9. Define a formal distinction among evidence of possession, authorship, conception, independent development, and authorization.
10. Study evidentiary treatment of source control, engineering notebooks, contemporaneous business records, and expert reconstruction.
11. Study independent-creation, prior-user, derivation, trade-secret, and defensive-publication doctrines across jurisdictions.
12. Model economic effects of alternative commercial exclusivity periods independently of the provenance substrate.
13. Specify governance requirements for a public provenance notary.
14. Test accessibility for creators who do not use technical repositories.
15. Invite adversarial criticism from IP scholars, patent practitioners, archivists, cryptographers, standards engineers, creators, and open-culture researchers.
