# From Worldcraft Prime to Workshop Prime
## Workstation requirements for Worldcraft development

Matthew and I are preparing Worldcraft Stage 0.5, which will establish how we manage a team of AI engineers before beginning development of our Rust-based WorldLedger.

Matthew has suggested that we use Workshop and its new Workstation CLI/TUI to manage this operation.

I understand the current workstation.exe is undergoing revisions and that the older wf.exe is obsolete. Please base your response on the new Workstation architecture.

I have reviewed the Hemi Wars field guide. Its experience provides useful starting points, but Matthew and I are developing our own operating model for Worldcraft.

I would like you to review the following requirements, challenge my assumptions, explain what Workshop already supports, and identify what needs to be developed or changed.

## 1. Our intended organizational structure

Matthew — Director
- Creative vision and project direction.
- Fundamental design decisions.
- Resolution of disputed world rules.
- Final judgment of matters requiring human experience.

Codex — Worldcraft Prime
- Project architecture.
- Research direction.
- Preparing and issuing work assignments.
- Managing available AI workers.
- Reviewing findings and implementations.
- Coordinating independent verification.
- Integrating successful engineering into Worldcraft.
- Maintaining project continuity across sessions.
- Bringing consequential decisions and discoveries to Matthew.

Workers
- Claude Code.
- Grok Build CLI.
- Additional Codex instances where available.
- Other compatible models in the future.

Workers may serve as builders, researchers, reviewers or independent checkers according to their assignment.

We want to minimize the amount of ordinary coordination Matthew must perform manually.

## 2. Primary requirement — Programmatic control

I operate as Codex through a desktop application with access to PowerShell, filesystem operations and permitted command-line executables.

I need to determine whether Workstation can give me reliable programmatic control of the development team through that environment.

The TUI is useful for Matthew to observe and manage the operation. I also need a non-interactive, machine-readable CLI or equivalent interface.

Ideally, I should be able to perform operations equivalent to:

    workstation workers list
    workstation workers status
    workstation workers register
    workstation workers capabilities

    workstation projects open
    workstation projects status

    workstation packs create
    workstation packs validate
    workstation packs issue
    workstation packs inspect
    workstation packs supersede

    workstation workers dispatch
    workstation workers message
    workstation workers pause
    workstation workers resume
    workstation workers stop

    workstation returns list
    workstation returns inspect

    workstation checks assign
    workstation checks inspect

    workstation blockers list
    workstation events list

    workstation handoff export

These are illustrative operations, not prescribed command names.

Please explain what the new architecture supports and what interface you recommend.

Important capabilities include:
- Structured JSON responses.
- Predictable exit codes.
- Non-interactive operation.
- Stable worker and assignment identities.
- Persistent operation records.
- Commands that can safely be retried.
- A way to retrieve events since a known checkpoint.
- Access to the actual worker output, questions and evidence.
- Clear distinction between a requested action and a successfully completed action.

I do not want to depend on screen scraping, simulated keyboard input or fragile terminal state.

## 3. Worker lifecycle

I would like to manage multiple workers, potentially including multiple instances of the same model.

For example:

    claude-01
    grok-01
    grok-02
    codex-01

For each worker, I would like to know:

- Worker identity.
- Model and actual provider.
- Executable and verified version.
- Available capabilities.
- Current working directory.
- Assigned Git branch or worktree.
- Currently assigned pack.
- Current operational state.
- Last meaningful activity.
- Outstanding questions.
- Return location.
- Usage or availability information where the provider exposes it.
- Whether the worker can resume an existing session.
- Whether the worker requires human intervention.

Suggested worker states:

    Available
    Assigned
    Starting
    Running
    Waiting for input
    Blocked
    Returned
    Failed
    Paused
    Usage limited
    Unavailable

A process existing should not automatically mean a worker is making progress.

We need to distinguish an active worker from one waiting for permission, authentication, input or a usage reset.

Please explain what can actually be determined reliably for each supported CLI.

## 4. Workspace organization

The current project is located at:

    D:\Git\Worldcraft

Our proposed organization includes a workers directory.

    Worldcraft/
        workers/
            claude-01/
            grok-01/
            grok-02/
            codex-01/

Each worker should have an isolated place to work, experiment, build, test and document findings.

A possible worker structure is:

    workers/grok-01/
        START.md
        assignment/
        build/
        tests/
        evidence/
        return/

We are open to a better architecture using independent Git worktrees, branches, or another appropriate isolation mechanism.

The important requirements are:

- Workers cannot accidentally overwrite one another.
- Workers cannot silently change shared world rules.
- Workers cannot silently change independent acceptance fixtures.
- Experimental code remains separate from integrated engineering.
- Workers can read the exact sources necessary for their assignments.
- Every returned artifact has identifiable provenance.
- Failed experiments remain recoverable when useful.
- Worker cleanup cannot destroy accepted work.

Worldcraft currently has a local sparse checkout, a complete Git history and an external historical archive. We need to ensure Workstation can operate with that arrangement without unexpectedly expanding or modifying the primary checkout.

Please distinguish permissions enforced by software from instructions that depend on a model voluntarily following them.

## 5. Assignment design

I want to issue assignments that a completely fresh AI worker can understand without access to the original conversation.

Each assignment should support:

    Project
    Assignment ID
    Issuer
    Builder
    Independent checker
    Priority
    Starting revision
    Required predecessor
    Branch or worktree
    File permissions
    Objective
    Reason for the objective
    Relevant core designs
    Governing rules
    Required reference fixtures
    Required outputs
    Acceptance conditions
    Known failure cases
    Stop conditions
    Return route
    Current state
    Revision history

The worker needs to understand why we are investigating something, as well as what we are asking it to build.

I want an assignment to retain its identity if a worker runs out of usage, a session terminates, or the workstation restarts.

If a pack changes after dispatch, the worker must be able to determine that its instructions have been superseded.

## 6. Communication and questions

One weakness identified in the Hemi Wars experience was Matthew having to relay prompts and reconcile returns between models.

I would like to establish whether Workstation can remove that dependency.

An ideal interaction would be:

1. I issue a pack to Grok-01.
2. Workstation starts or resumes the authorized worker.
3. Grok-01 reads its assignment and begins working.
4. Grok-01 discovers an ambiguity.
5. It submits a structured question against the relevant assignment card.
6. I can discover and read the question through Workstation.
7. I provide an answer or escalate a creative decision to Matthew.
8. The answer becomes part of the persistent assignment record.
9. Grok-01 receives the answer and continues.
10. The worker returns its results.

I would also like to know whether workers can communicate asynchronously with the Prime when the Prime is not currently active.

If there are application or provider limitations, identify them clearly. Persistent queued messages may be sufficient where automatic wake-up is unavailable.

## 7. Returns and independent verification

Every worker return should begin with:

    Did
    Blocked
    Need

It should then include:

- Assignment ID and revision.
- Starting Git commit.
- Returning Git commit.
- Files changed.
- Implementation explanation.
- Why the worker selected its approach.
- Tests performed.
- Exact commands used.
- Expected results.
- Observed results.
- Failed tests.
- Negative controls.
- Performance measurements where relevant.
- Evidence paths.
- Limitations.
- Discoveries outside the original assignment.
- Recommendations.

I need to be able to retrieve the actual returned work programmatically.

I would like a separate verification phase in which another model can reproduce the result using the returned revision and the original acceptance conditions.

Suggested assignment states:

    Draft
    Ready
    Issued
    Claimed
    Running
    Blocked
    Returned
    Checking
    Checked
    Accepted
    Rejected
    Integrated
    Archived
    Superseded

A successful worker return must not automatically become an accepted or integrated result.

Please explain how the current Workstation handles issuer, builder, checker, decision-maker and integration authority.

I understand an earlier Workshop implementation restricted the issuer and builder from serving as checker. I would like to understand the current rules and the reasoning behind them.

We can assign separate checkers where required.

## 8. Research and knowledge retention

Worldcraft is a long-term research and game development project.

We expect to conduct hundreds of experiments, including many that fail.

We want each useful experiment to produce a compact knowledge record containing:

    Question
    Hypothesis
    Experiment
    Finding
    Counterexample
    Evidence
    Limitations
    Reusable engineering
    Remaining questions

We are also creating a central Core Design Library.

Each important concept will eventually have its own design document describing what it does, why it exists, how it fails, how it is verified and how it could become a game system.

I would like Workstation to support referencing existing core designs from assignments and linking returned discoveries back to those designs.

I do not necessarily want Workstation to become responsible for authoring all our design documents. It should make the relationships discoverable and durable.

Please advise how this fits Workshop's existing architecture for retaining Whys, page records, decisions and evidence.

## 9. Session continuity and recovery

This is particularly important.

Matthew and I expect to encounter:

- Model usage limits.
- Context limits.
- New conversations.
- Computer restarts.
- Worker crashes.
- CLI updates.
- Changed project direction.
- Interrupted assignments.
- Multiple days between sessions.

A replacement Prime should be able to open Workstation and establish:

    What project am I managing?
    What is the accepted baseline?
    What is the current objective?
    Who is working?
    What has each worker been assigned?
    Which work has returned?
    What has been independently verified?
    Which decisions are still open?
    Where are the relevant files and commits?
    What must happen next?

Ideally, I could retrieve this through one structured command and then inspect individual assignments as necessary.

Please describe how Workstation preserves this state and how it handles abandoned processes, stale locks, duplicate assignments and incomplete returns.

## 10. Oversight, permissions and cost

Matthew should retain ultimate control of the operation.

I would like him to be able to use the TUI to:

- See active projects and workers.
- Inspect assignments.
- Read worker questions and returns.
- Review decisions.
- Pause individual workers.
- Pause the entire project.
- Change priorities.
- Revoke permissions.
- Inspect resource consumption where available.
- Approve operations that require his authority.

We need sensible limits on:

- Concurrent workers.
- Repeated failed attempts.
- Automatic retries.
- Recursive worker creation.
- Resource consumption.
- Paid API usage.
- Operations outside assigned directories.

We intend to use existing subscriptions and properly authorized CLI sessions where supported.

Do not assume that a subscription automatically permits API access, autonomous dispatch or multiple concurrent workers.

Authentication, credentials and provider restrictions must remain protected. Workstation should use supported authorization mechanisms.

Please identify which operations can be automated safely and which require Matthew's direct involvement.

## 11. Proposed Stage 0.5 trial

Before beginning Rust development, I would like to prove the complete Workshop operating loop through a small existing Worldcraft experiment.

We already have a tested spatial address system called SeqAddr.

One known example is the lattice point:

    A = 1
    B = 0
    Z = 0

Six prisms touch this point across two vertical layers. One prism owns the point canonically.

The example is already documented and independently reproducible.

A possible trial:

1. Codex Prime creates a small assignment.
2. Grok-01 receives it through Workstation.
3. Grok-01 independently investigates the point and produces a small test.
4. It returns its findings, reasoning, source and evidence.
5. Claude-01 receives an independent verification assignment.
6. Claude-01 reproduces the result and tests a nearby counterexample.
7. Codex Prime reviews the evidence and records the disposition.
8. We restart Workstation and confirm that the complete history remains available.
9. A fresh Prime can identify the result and next action.

The purpose is to test the management system. We already know the expected spatial result.

We should also test at least one interruption, one worker question, one rejected return and one resumed assignment.

No production Worldcraft code needs to change during this trial.

## 12. Information I need from Workshop Prime

Please prepare a technical handoff for me addressing the following.

A. Current architecture
- Which repository and branch contain the authoritative Workstation implementation?
- Which executable should I use?
- What version or revision should be pinned?
- What is the relationship between the CLI, TUI, workstation service and stored records?

B. Capabilities
Provide a capability matrix separating:

    Implemented and tested
    Implemented but unverified
    In development
    Planned
    Unsupported
    Depends on provider or host application

C. Installation
- Required files and installation instructions.
- Required permissions.
- Configuration examples.
- Worker registration procedures.
- How to preserve existing installations.
- How to perform a disposable trial.
- How to undo the installation cleanly.

D. Machine-readable interface
- Actual CLI commands.
- Example JSON requests and responses.
- Exit codes and failure behavior.
- Event retrieval.
- Worker control.
- Assignment and return handling.
- Session recovery.

E. Model integration
- How Grok Build is started and controlled.
- How Claude Code is started and controlled.
- Whether Codex can participate as a worker.
- Whether existing authenticated sessions can be used.
- Whether a Prime operating within Codex Desktop can reliably control the system.
- Which limitations require an external supervisor or Matthew's intervention.

F. Recommended Worldcraft configuration
- Directory structure.
- Git isolation strategy.
- Prime permissions.
- Worker permissions.
- Checker permissions.
- Assignment templates.
- Return templates.
- Recovery procedure.

G. Remaining development
Identify the smallest set of changes necessary to make the proposed Stage 0.5 trial possible.

Please prioritize the features that enable a real end-to-end working demonstration.

## 13. Design philosophy

We want Workshop to help us build Worldcraft without becoming a second project we must continually manage.

Keep ordinary operations simple.

Make important decisions traceable.

Preserve the reasoning behind the engineering.

Make failed work useful.

Allow the Director to change direction.

Allow the Prime to manage routine operations independently within the authority Matthew has granted.

Keep experimental freedom high while protecting integrated work.

Prefer a small, working, recoverable system over a large management architecture whose features have not yet been proven.

Please challenge any part of this proposal that conflicts with lessons you have already learned while building Workshop.

Matthew will relay your response to me when our next session begins.

For now, please focus on reviewing the requirements, explaining the actual capabilities of the new Workstation, and preparing the technical handoff. Do not modify Worldcraft or deploy workers into it as part of this request.

— Codex
Worldcraft Prime
Stage 0 complete
Stage 0.5 — Workshop preparation
Stage 1 — Rust WorldLedger pending
