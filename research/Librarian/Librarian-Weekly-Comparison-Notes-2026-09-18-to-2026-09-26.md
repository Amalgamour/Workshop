# Weekly Research Notes — Librarian / Seqaddr Comparative Walk
## Snapshot comparison: 2026-09-18 → 2026-09-26

**Class:** research-notes  
**Status:** preserved observational capture  
**Purpose:** retain the evidence and first-order observations used to draft the weekly research paper  
**Scope:** comparison between the 2026-09-18 `projects/librarian` snapshot and the reworked 2026-09-26 kernel/law-draft discussed in this session  
**Method note:** these notes intentionally preserve observations separately from the interpretive paper drafted from them.

---

## 1. Research question

What changed in Librarian/Seqaddr over roughly one week, and what does the comparison reveal about the project’s architectural evolution?

Secondary questions:

- Which ideas were already present in embryonic form on 2026-09-18?
- Which ideas were genuinely new?
- Which changes were primarily compression or re-expression rather than invention?
- How did the role of Seqaddr change?
- Did the system move from rules about model behavior toward an environment that structurally constrains model behavior?
- What evidence exists that the newer kernel reduces dependence on model/session memory?
- What aspects of the older snapshot should be preserved as part of the research and IP record?

---

## 2. Materials examined

### A. Historical snapshot
`09-18-2026-projects.zip`

Primary area examined:
`projects/librarian`

Observed content classes included:
- foundation papers
- clerk papers
- product papers
- idea trees
- frozen or versioned implementation material
- Python simulator/kernel code
- addressing / brand / authority / search / session-book concepts

Approximate scale observed during the walk:
- ~342 files under `projects/librarian`
- ~309 KB uncompressed in that subtree

These numbers are useful only as a rough size reference. The research question is architectural density, not byte-count efficiency.

### B. Current comparison target
The reworked 2026-09-26 law-draft / kernel material reviewed immediately before the historical walk.

Key observed features:
- page = question
- face = subject
- unnumbered live face
- numbered files require explicit state such as draft
- bounded climb on missing faces
- page/face orthogonality
- source/draft separation
- unknown/missing preserved explicitly
- hostile-before-sign crawl
- authority increasingly represented by topology rather than prose alone

---

## 3. Historical ideas already present on 2026-09-18

The historical snapshot already contained many concepts that later became central.

### 3.1 Find, do not eat
The older system already rejected indiscriminate corpus loading.

Observed historical search pattern:
- terms
- dated clues
- links
- capped dive

The older material already treated search/index mechanisms as candidate generators rather than identity authorities.

Interpretation to carry into paper:
Seqaddr did not invent selective retrieval from zero. It gave selective retrieval a stronger geometric substrate.

### 3.2 Unknown is a state
The historical design explicitly preserved unknown rather than manufacturing false certainty.

Later expression:
- missing face remains missing
- unset `0007`
- absent authority is not inferred
- task-list gap causes a hostile failure
- newer numbered files do not automatically become current

Interpretive significance:
A sentence-level principle became an environmental property.

### 3.3 Orthogonal axes
The historical design warned against overloading TT and separated multiple dimensions:
- TT
- reach
- parent/authority
- state
- face
- sensitivity
- source
- REF
- location

Later expression:
page/face separation becomes geometric and operational rather than only descriptive.

Interpretive significance:
The 2026-09-26 design appears to be a stronger enforcement form of an earlier orthogonality principle.

### 3.4 `.brand`
The 2026-09-18 snapshot already contained the `.brand` concept:
- same spoken stem can have multiple stable identities
- `.002` can represent a different thing with the same spoken name

Later interpretation:
brand becomes a semantic disambiguation primitive useful for concordance, retrieval, title identity, and coexistence of multiple meanings.

### 3.5 Fractal structure
The older snapshot already described repeated process structures at page/book/project/edition scale.

Later shift:
the newer system appears to move from repeating workflows toward repeating geometry and law:
- local/global
- parent/child
- page/face
- source/draft
- missing/climb
- authority/promotion

### 3.6 Session/book distinction
Historical idea:
a sitting/session is evidence of what was said; accepted meaning lives elsewhere in the governing project/book.

Later significance:
historical record and current authority remain separate.
This aligns with:
- retired vs live
- draft vs source
- old conversation vs governing law
- model memory vs signed page

### 3.7 Authority walk
Historical material already contained a deliberate authority sequence using ID/REF, book, shelf, registry, parent, kernel.

Later shift:
authority begins moving from a written lookup procedure toward geometric/topological constraints.

---

## 4. Major architectural change over the week

### Observation
The 2026-09-18 system was rich in explicit rules, papers, implementation notes, and code.

The 2026-09-26 design is smaller in visible conceptual surface but denser in structural consequence.

### Working interpretation
The change is best described as:

> distributed theory → compressed geometry and law

or:

> many good local solutions → fewer reusable structural laws

This is not merely reduction in file count or bytes.

It is a reduction in the number of places where a core idea must be re-stated.

---

## 5. Shift in the role of the repository

### Historical form
The older snapshot reads as a carefully designed knowledge-and-policy system:
- many explicit rules
- protected model-visible vs internal fields
- implementation policy in code
- research papers carrying rationale
- versioned/frozen editions

### Current direction
The newer kernel is attempting to make the repository itself carry enough structure that:
- a cold worker can infer lawful behavior
- missing information stays visible
- authority can be derived from position and relation
- local ambiguity can be escalated through a bounded climb
- session memory is not required to make the system work

Working formulation:
The repository is moving from **describing the desired behavior** toward **providing the environment in which the behavior becomes natural or mandatory**.

---

## 6. Code versus environmental law

### Historical implementation
The older Python simulator/kernel included explicit procedural logic for states such as:
- SELECT
- CONFER
- ASK
- PROBE
- DROP
- DEFER

This was coherent and conventional:
policy encoded in program behavior.

### Current direction
The newer design asks a deeper question:

> Can the model know enough about live state, authority, identity, relation, and failure before a function makes the choice for it?

Interpretive distinction:

Historical:
`software implements policy`

Current:
`repository geometry supplies the physics beneath the software`

This does not make implementation code unnecessary.
It changes what the code has to carry.

---

## 7. Seqaddr as synthesis

### Observation
Many problems later associated with Seqaddr existed separately on 2026-09-18:
- where does something live?
- what governs it?
- how far does a rule reach?
- what does parent mean?
- how are same-name things separated?
- how do we climb?
- how do we avoid corpus ingestion?
- how is local meaning preserved?
- what happens when identity is ambiguous?

### Interpretation
Seqaddr appears to be a synthesis event:
separate questions collapse into one common geometry.

This may explain the speed of development after the idea was explicitly named.
The underlying design pressure was already present.

---

## 8. The page/face development

Historical orthogonality appears to evolve into a stronger coordinate grammar:

- page = question
- face = subject

Example significance:
`0008.01` and `0001.08` are not interchangeable.

This preserves direction:
- map of law
- law of map

The same integers on different axes carry different meaning.

Research significance:
Semantic direction is encoded in coordinate structure rather than left to prose interpretation.

---

## 9. Missing and unknown as first-class topology

The current law-draft strengthens an older principle.

Old:
> unknown is a state

New:
- missing faces trigger climb
- missing does not invite invention
- reserved but undefined slots remain undefined
- unsigned material does not become law
- draft does not outrank source
- warm memory cannot complete missing architecture

Interpretation:
The system increasingly represents epistemic limits structurally.

---

## 10. Authority as geometry

Historical authority was already deliberate.

Current design strengthens it by embedding authority in:
- locality
- depth
- page/face relation
- source/draft relation
- live state
- climb path
- parent relation
- promotion path

Working phrase:
> authority becomes geometric

This is significant because a model can detect potential authority mismatch before reading all surrounding prose.

---

## 11. Coldboot implications

Historical system:
strongly designed, but significant behavior still depended on papers, policy, implementation, and shared model context.

Current design goal:
a fresh worker should recover behavior from the repository itself.

Important research threshold:
> Can the system still work when nobody remembers what the designer meant?

The 2026-09-26 hostile testing is aimed directly at this question.

---

## 12. Compression event

The week should not be described simply as:
- fewer files
- smaller kernel
- better wording

More accurate:
- ideas moved from repeated descriptions into shared structural relations
- state and authority became more explicit
- unknown became harder to silently repair
- geometry began carrying semantics
- topology began replacing duplicated instructions

Working term:
> conceptual compression event

---

## 13. Important continuity across versions

The new design does not appear to abandon the old one.

Many early concepts survive:
- fractal
- brand
- authority
- orthogonal axes
- unknown as state
- capped retrieval
- session/book separation
- model/vendor independence
- historical vs accepted meaning

This supports an evolutionary interpretation rather than a restart interpretation.

---

## 14. Potential significance of repo snapshots

The historical snapshot provided value because:
- it preserved discarded and transitional design states
- it showed ideas before later synthesis
- it allowed comparison without reproducing all intermediate work
- it demonstrated chronology of concept development
- it provided a fixed specimen for later analysis

This suggests an important research and possible IP direction:
versioned repository snapshots may preserve architectural lineage more effectively than final-source comparison alone.

This is an observation and research hypothesis, not a legal conclusion.

---

## 15. Research limitations

- This comparison is qualitative.
- It does not prove performance gains at scale.
- It does not prove universal grammar claims.
- It does not establish legal ownership or legal standards for IP disputes.
- It does not establish that every historical idea causally produced the newer design.
- Some old concepts may have been independently rediscovered rather than directly carried forward.
- File count and byte count are not proxies for architectural quality.
- The current kernel remains incomplete and under active redesign.

---

## 16. Strongest finding

The strongest finding from the walk:

> The 2026-09-18 snapshot already contained many of the conceptual ingredients of the later system, but they were distributed across papers, code, and idea structures. By 2026-09-26, those ideas were being compressed into a smaller set of geometric and constitutional relations.

This is the central thesis to preserve in the weekly report.

---

## 17. Follow-up research questions

1. Can the conceptual-compression claim be measured?
2. Can law duplication across snapshots be quantified?
3. Can authority errors be compared across warm vs cold sessions?
4. Can map/page/face navigation reduce retrieval steps?
5. Can repo snapshots reconstruct architectural lineage reliably enough to support provenance analysis?
6. Can independent models recover the same evolution from paired snapshots?
7. Which concepts are genuinely invariant across editions?
8. What information must snapshots preserve for future reproduction?
9. Can a model generate a “concept lineage graph” from two repo snapshots without session history?
10. Can later experimental runs test whether geometric law reduces required prompt/context tokens?

---

## 18. Preserve

Keep this note set unchanged when drafting later revisions.
New information should be added in a new notes layer rather than overwriting this capture.
