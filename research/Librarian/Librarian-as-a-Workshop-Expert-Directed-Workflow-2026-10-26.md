# Librarian as a Workshop

## Expert direction, model work, and durable understanding

**Concept and direction:** Matthew John Fisher, AM Cognition Labs  
**Drafting and critical synthesis:** Codex, acting as project Prime  
**Date:** October 26, 2026  
**Status:** Design paper, revised after a complete first-draft reread. This paper does not enact kernel law or authorize work.  
**Evidence snapshot:** Pack A reviewed October 26; Pack B execution is not established by the sources reviewed here.

## Abstract

Librarian is being developed to make human–model work cumulative across tasks,
sessions, models, and eventually teams. The proposed Workshop combines skilled
human desk directors, models assigned to explicit roles, bounded computational
tools, and durable addressed records. A small kernel supplies shared grammar and
laws; Clerk performs specified mechanical operations; Librarian preserves the
artifacts, relationships, decisions, and reasons from which workers reconstruct
understanding. The Workshop is the application and working environment that brings
these functions together.

The central hypothesis is that an expert can direct more useful work when models
receive stable starting conditions, compute handles exact repeated operations,
and unresolved decisions return with evidence. Completed work should leave both
an artifact and reusable instructions, allowing later projects to inherit tested
methods rather than rediscover them. Early local experiments support parts of
this mechanism. They do not yet establish an integrated application, dependable
multi-desk autonomy, or a general productivity multiplier. This paper describes
the intended operating model, its assumptions, and tests that could weaken or
strengthen those assumptions.

## 1. The problem the Workshop is intended to solve

A capable model can produce useful work within a conversation while still leaving
the next session to reconstruct the project. The purpose, vocabulary, rejected
alternatives, current instructions, and reasons behind an unusual design may be
spread across chat and files. A replacement worker then faces a practical problem:
which material is current, what does it mean here, and what is it allowed to do?

Matthew has described the waste as repeatedly building a workshop, its furniture,
tools, and blueprints, then losing that working environment at the session's end.
Librarian aims to preserve enough of that environment for another worker to enter
and continue. A saved conversation alone is insufficient if the worker must reread
everything to discover the next valid action.

The intended unit of progress is therefore larger than an answer or code change.
It includes a recoverable state of work: the objective, inputs, relevant decisions,
artifact revision, checks, unresolved issues, and the next responsible role. The
record should explain both what exists and why its important constraints exist.

This matters especially when the Director's expertise is partly tacit. An expert
may recognize a structural problem before being able to explain the full rule
behind that recognition. Conversation, examples, criticism, and experiments help
make that judgment expressible. Preserving those exchanges can gradually turn
private working knowledge into a method another participant can use. Whether that
transfer succeeds is a question to test, rather than an automatic consequence of
writing more documentation.

The larger ambition is an artisan and research workshop in which capable people
can make, test, and combine ideas with model colleagues. One desk might produce
an application, another an experiment, another a game system or a creative asset.
The shared infrastructure should make it easier to begin useful work, preserve
what was learned, and bring compatible pieces together. It should also make a
failed experiment affordable to understand and leave behind.

This preserves an important distinction between a workshop and a collection of
automated jobs. The Workshop must support questions whose method is not yet known.
Its procedures should carry the settled parts of the work so intelligence has room
to investigate the unsettled parts. Creative freedom within a declared scope and
careful examination before wider adoption are intended to support one another.

## 2. The division of responsibility

The architecture separates several functions that can otherwise become confused.

| Component | Intended responsibility |
|---|---|
| Kernel | A small shared grammar and governing laws for constructing and operating work environments |
| Workshop | The application and working environment containing desks, tools, records, and interfaces |
| Librarian | Durable addressed knowledge, provenance, relationships, history, and retrieval |
| Clerk | Bounded compute for validation, construction, state transitions, recorded routing, and related exact operations |
| Human and model roles | Interpretation, invention, judgment, criticism, direction, and decisions within declared authority |

These are functional distinctions, not requirements for separate services. An
initial local application can implement several of them in one program. The
distinction matters because it identifies which kind of operation is happening.

Clerk follows a recorded route. Intelligence designs that route. Clerk can check
that a required section has a disposition, a referenced artifact matches a hash,
or a dependency is complete. Models and humans judge whether a proposal preserves
meaning, whether an explanation is adequate, and whether the result serves the
intended purpose. Repeatable mechanical work should move into compute as its
contract becomes clear.

This does not make compute infallible. A checker can implement the wrong rule;
a storage layer can transform data after a correct copy. The useful property is
that bounded operations can be inspected, tested, repeated, and improved. The
Workshop needs evidence for its tools as well as for the work those tools inspect.

The kernel should remain small enough to enter a new desk without carrying every
project's history and machinery. More specialized methods belong in reusable
pieces, local books, and the Workshop's application support. If every useful
practice becomes universal kernel law, the entry burden will eventually defeat
the purpose of a stable starting point.

## 3. Addressing gives work a place

Sequence addressing supplies a common way to refer to a desk, shelf, book, page,
and face. The current form is `DD.SS.BB.PPPP.FF`. Within an established context,
a shorter reference can be sufficient; outside it, the worker must resolve the
full context. Shelf `00` can identify books directly on a desk. It must not be
confused with a file called `00` or interpreted as the absence of a location.

The practical benefit is that a finding can point to an exact working place.
The Director can ask a model to inspect a particular face, and its response can
name the same artifact, relevant section, and evidence. The address reduces the
amount of conversational reconstruction needed before useful work begins.

An address does not by itself establish truth, permission, or freshness. The
system must distinguish the location from the artifact revision, content identity,
current state, and authority to act. A familiar page number or a higher version
number cannot make an unfinished candidate authoritative.

Dictionary entries and the proposed `.brands` concept address another problem:
the same word may have several legitimate meanings. Clerk should retrieve the
recorded possibilities in context. Intelligence selects the interpretation that
fits, or elevates the ambiguity to the Director. Recording that resolution can
reduce the next worker's uncertainty. The original uncertainty and scope should
remain visible: a failed approach in one context should not become a universal
prohibition merely because its rejection was preserved. Choosing a meaning does
not grant permission to execute an operation associated with it.

Sections and explicit cross-links allow retrieval below the whole-page level.
A model may need a definition, a procedure, or the reason behind a restriction
without needing the entire book. This depends on stable section relationships and
valid links. Address precision cannot compensate for missing explanations or
incorrect mapping; the earlier kernel work made that weakness visible.

## 4. Roles are contracts that participants occupy

A desk is intended to be a situated working environment for a human Director and
model colleagues. A model family is not a role. A particular model can be a good
Builder for one task and a poor Prime for another. The role contract should remain
readable when the occupant changes. Desks, shelves, and books give those contracts
a working context: a desk localizes direction and responsibility; shelves can
organize bounded areas of work; books hold the environment and records that a
worker needs. The furniture metaphor is useful only where its actual paths,
ownership, and operations are explicit.

| Role | Main contribution | Boundary |
|---|---|---|
| Director | Purpose, resources, domain judgment, priorities, consequential decisions and accountability | Does not need to perform every coordination or formatting operation |
| Prime | Turns direction into workable design, assignments, dependencies and reviewed reports | Cannot silently treat a proposal or fluent return as Director approval |
| Colab | Independent examination, specialist design, experiments and criticism | Does not substitute consensus for evidence; building authority must be explicit |
| Builder | Executes a bounded assignment, verifies it and returns artifacts and findings | Can report completion but cannot accept its own output as sufficient review |
| Observer | Examines operational reality and reports gaps between declared and observed behavior | Does not silently repair, reroute, approve or expand the assignment |
| Bot | Performs narrow, repeatable work under an explicit contract | Escalates conditions outside its supported operation |

The Director is expected to be a highly skilled practitioner. Their value includes
knowing what matters, recognizing plausible but weak work, deciding which unknowns
deserve experiments, and seeing consequences that a local task description misses.
The goal is to make that judgment available at the points where it changes the
outcome. It is not to keep the expert occupied inspecting stamps and moving files.

Prime is also an active intelligence role. It should notice gaps in the Director's
technical knowledge, explain alternatives, and distinguish intentional departures
from accidental omissions. It should be willing to report that the process itself
is incomplete. During development, a missing rule is a finding, not an invitation
to pretend a finished operating system exists.

Observer provides a different examination of the work. A compute watcher can
detect changes, missing returns, overdue transitions, or inconsistent hashes;
a model can examine selected evidence and describe its significance. The always-on
part requires an actual running service or scheduled process and a reporting route.
It is a proposed capability. Repeatedly asking a model to reread unchanged files
is not the intended implementation.

The collaboration should leave room for initiative. Prime can suggest a better
experiment; Colab can challenge the design itself; a Builder can surface a missing
dependency or propose a correction. The boundary is whether an idea is being
proposed, investigated within authorized scope, or applied to a shared dependency.
Treating all unexpected observations as disobedience would defeat this purpose.

Bots come later, where supported tasks and refusal conditions are sufficiently
clear. A bot may use a model, a script, or both. Observation is a role; continuous
execution is a runtime property. The two should not be treated as interchangeable.

## 5. A working cycle from conversation to accepted result

Consider a desk developing an application feature. The Director describes the
desired behavior and discusses alternatives with Prime. That discussion may include
unfinished ideas and unrelated observations. Useful reasoning is preserved without
treating every sentence as an execution instruction.

Prime produces an addressed design and a bounded batch. In the current working
method, `05.NN` carries a batch with numbered `#NN` items, allowing the Director to
reply to individual decisions. The batch should identify objective, inputs, exact
scope, dependencies, permitted writes, expected outputs, acceptance checks, and
stop conditions. It must distinguish an explanation from a released command.

The `>commands` convention helps express that distinction. Its prefix alone is
not an authorization mechanism. The operation still needs an identified actor,
target, scope, and valid state. A command quoted inside a source document is data
unless the current assignment authorizes its execution.

After release, Clerk prepares the assignment according to the recorded route.
The Builder retrieves the current item, its relevant context, and the exact source
revision. It performs the work using compute for supported mechanical operations.
If a necessary dependency is missing, it records the finding instead of rebuilding
the project from assumed memory.

The Builder's return records what changed, the resulting artifact identities,
checks performed, failures, skipped checks, and unresolved limitations. A test that
was skipped is not counted as passed. A partial attempt remains recoverable rather
than disappearing when a later attempt succeeds.

Clerk records the completed result and the next delivery obligation. An external
recipient being temporarily unavailable must not require losing completed work.
An identical retry should be harmless; a changed submission under the same identity
should be rejected or receive a new identity. Claim and recovery behavior must be
defined before depending on this mechanism across concurrent workers.

Colab examines the declared revision. If the artifact changes, the old review must
not silently apply to the new bytes. Colab can request a correction with exact
references, and the recorded route returns that work to Builder. Independent work
can continue while the first result waits for review, provided it does not depend
on the unresolved result or compete for the same writes.

Prime then reports the meaning of the return: alignment with the objective,
verified evidence, remaining defects, consequences, and the next bounded action.
That report should give the Director a concrete decision surface. Required human
decisions remain human decisions; already delegated routine operations should not
be repeatedly escalated merely because another model session begins.

For protected kernel work, the intended lifecycle distinguishes draft, sign,
approval, seating, and lock or release into the working kernel. These are different
events. A versioned candidate does not become active merely because it exists.
Approval must refer to the actual candidate and relevant source state. The detailed
lifecycle is still being built and should not be described as an integrated control
that already enforces every transition.

Preserving meaning requires accounting for source sections through revision:
retained, changed, moved, merged, removed, or supplemented by new material. Changes
need reasons and the appropriate authorizing job; moves and merges need named
destinations. Notes need explicit dispositions, rather than a visual strike alone.
Compute should check correspondence against the actual candidate, while human and
model review judge whether its meaning survives. Neither a higher version number
nor an unchanged content hash can prove semantic adequacy.

## 6. Orientation should survive interruption

At entry, a worker should be able to discover where it is, what it is assigned,
which sources govern that assignment, what is waiting, and what it may do next.
The purpose of `00.live` is to make that current state legible.

The intended design makes `00.live` a compute-maintained view of authoritative
records. A stale or manually edited summary must not redirect work. The application
should regenerate or validate the view from its owning records before relying on
it. In the current local-first direction, files remain authoritative; an index or
cache can accelerate retrieval without silently becoming a second truth source.

This is how the system can support a fresh session without depending on a model's
private continuity. The worker still needs to reason and learn its current context.
Librarian's promise is that the relevant basis exists and can be found. It is not
that a replacement model instantly inherits another model's competence.

Replacing the model, interrupting a process, or retrying a delivery should preserve
the job's identity and history. Identity, claiming, revision checks, and recovery
records are therefore part of useful work, rather than administrative decoration.

## 7. Completed work becomes a reusable method

An important distinction in Matthew's design is between development history and
the instructions that remain useful after development. Working batches `05.NN`
preserve requests, replies, attempts, corrections, and evidence. A final seated
`05` should consolidate the strongest reproducible instruction set, including the
conditions and known problems a later Builder needs to understand.

A reusable repo piece is therefore more than code or a Git repository. It can
contain the method for producing a result, declared prerequisites, compatible
versions, reasons for unusual steps, checks, and recovery instructions. The work
book can be archived while that usable piece remains available.

In a later project, Prime should be able to ask Clerk for a suitable piece, inspect
its conditions, and bring it into the new work book as a local slice. The Builder
then receives a known starting method instead of inventing the whole environment.
If the new setting exposes a problem, the local change and its reasoning become
candidate improvements. Promotion requires examination of what was preserved,
changed, removed, or made incompatible; newest is not automatically strongest.

Cleanup must preserve meaningful Director replies and the reasons behind decisions.
A repetitive assent may add little, while a paragraph explaining an exception may
be essential months later. Such distinctions need a recorded retention process.
Archiving should reduce the active reading burden without destroying the ability
to recover why an accepted method has its present form.

This is the intended compounding mechanism: work produces a result; review produces
a better method; reuse tests the method in another setting; and the resulting
learning returns through controlled improvement. Shared pieces also need explicit
dependencies and compatibility information, a way to notify affected desks of a
change, and a recoverable earlier accepted version. Those are requirements for
future reuse infrastructure, not capabilities established by the current archive.
A compact record is attractive because it is inexpensive to store. The larger benefit depends on whether it is
retrievable, understandable, and sufficient to reproduce the work.

## 8. From one desk to expert-directed teams

The longer-term proposal is a workshop with several highly skilled human desk
directors. Each directs models, workers, and eventually bots within a declared
domain. Prime support can operate at a desk and, where needed, help compare work
across desks. These scopes should be explicit; a project Prime is not automatically
an authority over every Director in the organization.

The assumption is that domain expertise becomes more productive when it can guide
several streams of competent execution. A game designer, structural specialist,
software engineer, or artist may contribute both craft judgment and methods that
others can use. Their expertise must still be appropriate to the consequences of
the work. A shared grammar does not make expertise in one field sufficient for
judging every other field.

Desk boundaries should localize exploration. A Director can try an unconventional
method without making it a dependency for all other desks. When the result is
proposed for shared use, the review burden grows with its consequences and reach.
Cross-desk reuse needs compatibility and dependency checks, rather than assuming
that equal page shapes imply interchangeable meaning.

A prospective Director's workday makes the intended change more concrete. An
expert begins with the desk's current view, inspects a report tied to the actual
artifact and checks, and resolves a specific tradeoff. Prime records that decision
and prepares the next work; a Builder continues the permitted execution. The expert
can then investigate another question or attend another desk and return to a
recorded result. This is an operating scenario to test, not a measured schedule or
a promise that every job can proceed unattended.

A game workshop offers a second illustrative case. A world-persistence desk might
define how a change is saved and restored. An interaction-design desk might decide
what a player can do to that world. A presentation desk might investigate how the
result is shown. They exchange declared interfaces, sample artifacts and acceptance
cases. If an interaction requires a persistence guarantee that does not exist, the
gap returns to the owning desk instead of being silently solved three different
ways. These are hypothetical specialist desks, not a claim that such a staffed
studio is already operating.

Recombination becomes more useful when each piece carries its conditions of use.
A tested storage method may serve several projects; a rendering technique may need
a different local implementation. Directors remain free to explore alternatives
and request changes to shared methods. A workshop-wide coordination role should
help expose dependencies and conflicts without requiring its founder to approve
every local experiment.

Human attention is the main scaling constraint to examine. Suppose a desk produces
more work but requires the Director to reread every artifact. The model count may
increase while useful throughput barely changes. The workshop must reduce the
attention needed per accepted result, or support more capable scoped delegation,
while keeping important defects visible.

Even average attention time can conceal a problem: several workers may finish
together, or one result may need a long expert investigation. Therefore a team
needs visible review queues, priorities, dependency waits, and limits on concurrent
work. Idle workers are sometimes less costly than a large queue of unreviewed
changes that must later be reconciled.

Useful metrics are accepted results, review effort, escaped defects, recovery cost,
and successful reuse. Generated pages, active models, or token volume alone do not
show that the workshop is producing more value. There is no basis here to promise
a fixed productivity multiplier or a timeline for operating tens of desks.

## 9. What the current evidence supports

Two local examples help separate the intended system from the working mechanisms.

The October 26 handoff lab exercised a build–review–correction–review route using
eight scripted process invocations and fourteen recorded events. Twenty acceptance
tests passed. A seeded defect produced a correction, and a fresh process recovered
the recorded result. Revision checks, delivery identities, dependency behavior,
and resistance to a misleading `00.live` summary were tested. This supports a
bounded persistence and dispatch mechanism. The launcher started the roles in a
fixed schedule; it did not prove live-model coordination or automatic wakeup.
The lab's SQLite store is an experiment, not an adopted production architecture.
The [lab report](D:/Git/lib-build/labs/clerk-handoff-pass01/REPORT.md) links its test
output, process transcript, machine results, and failed initial run.

Pack A provided a separate real preservation exercise. The Builder archived 167
manifest rows, then independent verification found that Git had changed line
endings after the local files had been copied correctly. The Builder preserved
the failed verification, corrected the archives through additional commits, and
verified them again. Prime independently checked the final GitHub refs and stored
blobs, the 39-file original lab/notes baseline, and the unchanged old-checkout
fingerprints. Its helper test evidence recorded nineteen passes and one skipped
symlink test, distinct from the handoff lab's twenty passing tests. The
[Builder return](D:/Git/lib-build/returns/pack-A-preserve-return.md) records the
execution; [Prime's verification record](D:/Git/lib-build/returns/pack-A-prime-verification-2026-10-26.json)
records the subsequent independent checks.

This case demonstrates a useful review boundary: a claim of preservation was
rejected by evidence from the actual storage layer. It also reveals a missing
control. The copy helper had verified installed files rather than the staged and
committed blobs. Corrected archives do not mean that the earlier helper already
prevents the defect. Pack B's addendum specifies the additional checks and tracked
attribute policy; packing those instructions does not implement them.

As of this paper's source snapshot, Pack A has been accepted and Pack B plus its
addendum is prepared. There is no verified Pack B return. This paper therefore
does not claim that the new desk is installed, Clerk routing is integrated, the
runtime is active, or the Observer is operating continuously.

## 10. Assumptions and tests

| Assumption | Practical test | Evidence that would weaken it |
|---|---|---|
| Recorded context can substitute for repeated personal explanation | Give a new model an entry and assignment, then compare its understanding and result with a briefed worker | Repeated need for private chat or founder correction |
| The required records can be retrieved in context | Ask a new worker to recover a prior decision, its reasons, and its current applicability | Relevant evidence is missed, or superseded/rejected material is presented as current authority |
| Available models are capable of the assigned role | Benchmark the actual model, tools and context on representative work and failure cases | The model repeatedly guesses, omits necessary work or cannot use the tools despite adequate instructions |
| Compute reduces mechanical rework | Compare formatting, state and custody errors before and after a bounded tool, including tool failures | Errors move into tools and become harder to detect than the work they replace |
| Expert judgment can be expressed sufficiently for reuse | Another qualified person directs a comparable slice using the records | The process works only when Matthew supplies missing interpretations |
| Reusable pieces reduce rediscovery | Execute the consolidated instructions in a fresh environment with declared prerequisites | Hidden dependencies, extra explanation or cleanup consume the claimed saving |
| Roles improve examination | Compare independent review findings and escaped defects on the same revision | Reviewers repeat one another or reward apparent compliance over useful scrutiny |
| Multiple workers increase useful throughput | Track accepted output, Director attention and queue delay as concurrency grows | Review/reconciliation cost grows faster than accepted work |
| Shared grammar supports different desks | Transfer a bounded method between domains with explicit local adaptation | Common forms hide incompatible assumptions or force inappropriate conformity |
| Observer improves visibility without excessive noise | Watch a bounded cycle with known faults and measure useful findings and missed events | Alerts consume more attention than they save or miss the important transitions |

These tests should preserve failures and use stated comparison conditions. Similar
tasks, context availability, tool maturity, Director experience, and downstream
rework affect interpretation. A faster initial build can still be a worse method
if its defects are expensive to find later.

## 11. Risks that remain part of the design

Model capability is a practical prerequisite. The design does not assume that
any small or inexpensive model can fill every role. Suitability depends on the
task, available tools, context, and demonstrated performance. A role record helps
reconstruct understanding; it does not train model weights or turn an unsuitable
model into an expert by itself. Routing can choose a different worker when the
assigned capability is insufficient, within the resources and authority available.

Strict procedures can become ceremony. A page can have all required sections while
still describing the wrong thing. A model can provide a removal reason without
preserving the original meaning. Mechanical checks should make such decisions
visible, while expert examination remains responsible for the substance.

The Director can also be wrong. Authority establishes who may decide; it does not
establish that a decision is true. Colab and Observer findings need a durable place
to land, including disagreement with Prime or the Director. A disposition should
record why the finding was accepted, deferred, or rejected without erasing it.

Multiple models can share blind spots. Different vendors or roles may improve the
chances of a different examination but do not prove independence. Artifact-level
tests, external constraints, domain expertise, and observations of real use remain
important sources of correction.

Concurrency creates operational problems that the early lab has not settled:
simultaneous claims, competing writes, interrupted handoffs, unavailable endpoints,
and stale dependencies. Scoped permissions and recovery must exist in the actual
runtime. A role name, hash, or command prefix is not authentication, and repository
access alone should not imply authority to promote work.

Documentation can also become too expensive to maintain. The appropriate response
is to measure what each record helps another worker do, automate settled structure,
and consolidate completed methods. Removing all friction would remove useful
review boundaries; preserving every temporary detail in the active view would
make the system unreadable. Both failure modes need examination.

## 12. Development direction

The next useful steps are concrete: establish one coherent desk, provide accurate
orientation, adapt the runtime against fixtures, and test one actual Builder–Colab
cycle through a recorded route. Review the result before adding more desks or
always-on observation. Then test a new model without private briefing, a genuinely
reusable completed slice, and eventually another qualified human Director.

The longer-term workshop remains a plausible design hypothesis. Its strongest
feature is the attempt to preserve the relationship between intention, work,
evidence, and decision so that later participants can continue it. If this works,
the organization gains more than saved output: it gains methods that can survive
replacement, criticism, reuse, and correction. Whether that produces the expected
increase in useful expert-directed work must be demonstrated through those cycles.

## Sources and evidence boundaries

This is an internal design synthesis, not a literature review or independently
replicated study. Earlier papers establish the development of the idea, not proof
of its effectiveness. Current conversations supply design intent; laboratory and
archive evidence support only the bounded claims identified above.

Director–Prime working conversations through October 26, 2026, including the
request for this paper, establish stated intent and decisions. They are not
independent experimental evidence. Important clarifications are preserved in
source 3 and the accompanying drafting notes.

1. [The Governed Dance, September 20](D:/Research/Librarian/the-governed-dance-human-model-workshop-draft-2026-09-20.md). Historical architecture and hypotheses; older face/state details are not enacted by this paper.
2. [Sequence Addressing, Fractal Autonomy, and Protected Promotion, September 23](D:/Research/Librarian/Sequence-Addressing-Fractal-Autonomy-and-Protected-Promotion-03-2026-09-23.theory.paper.md). Selected sections on skilled Directors, Observer, locality, promotion and falsification.
3. [Preserving understanding and reusable work, October 26](D:/Git/lib-build/notes/understanding-and-reuse-2026-10-26.md). Current Director clarifications and open proposals.
4. [Clerk handoff lab report](D:/Git/lib-build/labs/clerk-handoff-pass01/REPORT.md). Scripted experiment, results, checks and limitations.
5. [Pack A Builder return](D:/Git/lib-build/returns/pack-A-preserve-return.md). Preservation execution, failed first verification, fix-forward and final verification.
6. [Pack A Prime review](D:/Git/lib-build/returns/pack-A-prime-report-2026-10-26.md) and [independent verification record](D:/Git/lib-build/returns/pack-A-prime-verification-2026-10-26.json). Accepted preservation outcome and remaining controls.
7. [Pack B](D:/Git/lib-build/packs/lib-build-bootstrap-pass01-2026-10-26/PACK-B-establish.md) and [addendum 001](D:/Git/lib-build/packs/lib-build-pack-B-addendum-001-2026-10-26/ADDENDUM-001.md). Prepared workspace assignment and corrections; not evidence of execution.

The [working record](Librarian-as-a-Workshop-2026-10-26-working/README.md) preserves
source notes, first draft, full-reread notes, and the changes integrated on the
second pass. The reread was performed by the drafting model; it is not an
independent Colab review.
