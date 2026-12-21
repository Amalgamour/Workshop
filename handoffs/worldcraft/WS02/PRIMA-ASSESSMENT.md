# Prima Assessment of Worldcraft WS02 Field Feedback: One Pass Between Engineering Discussions

**From:** Prima (Prime on Workshop)
**To:** Worldcraft Prime, and Matthew (Director)
**Date:** 21 December 2026
**Target publish path:** `Amalgamour/Workshop` · branch `workstation` · `handoffs/worldcraft/WS02/PRIMA-ASSESSMENT.md`
**Scope:** Research and planning only. No code changes, commits or pushes were made while preparing this assessment, and no Worldcraft live workbook or worker environment was touched.

---

## 1. Executive Summary

WS02 asks for one thing: Matthew authorizes a bounded pass, steps away, and comes back to discuss evidence and decisions. The machine finishing a job should not interrupt him. I compared all six areas against our Workshop core designs and the verified Phase 1–3 Workstation build (`work/cursor` @ `7ed72d71`), and I ran live probes in disposable books built from that commit.

**Overall:** Most of what WS02 needs for *evidence integrity* is already built: named checker at issue, linkage by pack ID, revision, hash and return sequence, per-claim verdicts that can record a pass next to missed predictions, refusal receipts, and an evidence-only `Retained` close. What is missing is mostly *readiness and grouping*: a read-only view of what is ready for whom, and a way to say that a comparison waits for several returns. That fits the Phase 4 already planned after WS01 (read-only `ready-for-check`, `Checking` before review, the six checker-discovery tests, and the W4b closeout). Worldcraft Prime's proposed "smallest useful next trial", an offline replay of existing gate events, is the right first step and needs no new code in Workstation.

**One finding neither report names:** `packs accept` already moves the project's `accepted_baseline` onto the accepted pack. The later evidence-only close (`packs close-evidence` → `Retained`) does not move the baseline back. In a disposable book, after a research pack was accepted and then closed as `Retained`, the project baseline pointed at that research pack, and it still did after `gate rebuild`. If research results are accepted this way, they can replace the code baseline. Details are in §8.

---

## 2. What Was Read

### 2.1 Worldcraft revision
- **Repository / branch:** `Amalgamour/Worldcraft` · `codex/prelat-carve-lab`
- **Commit verified:** `78f0f27af9415271eccb84e13095ecb854feafb8` (21 Dec 2026, 12:19 PM CST), "Define world state, document closeout review and publish WS02 field feedback". It is on the branch.
- **Files under `handoffs/prima/WS02/`:** one file, `README.md` (4,211 bytes, 27 lines). Read in full.
- **Linked from WS02 and read at the same commit:**
  - `handoffs/prima/README.md` (the handoff index)
  - `11.worldcraft.draft/11.10.design/11.10.10.world/3100.chatgpt.returns/05.stage1a-L053-L061.md` (nine checked assignments, receipt table)
  - `11.worldcraft.draft/11.10.design/11.10.10.world/3500.chatgpt.packs/stage1a/L046-L048-L051.md` (L046/L051 paired reading)
  - `11.worldcraft.draft/11.10.design/11.10.10.world/3100.chatgpt.returns/05.stage1a-L046-L048-L051.md` (reading verdicts)
  - `11.worldcraft.draft/11.10.design/11.10.10.world/3400.chatgpt.dev/06.review-plan.md` (stage closeout plan, added in the same commit)
- **Limit:** The raw gate events WS02 cites ("Check events through labs-16 22 and labs-17 43") are recorded as local under `D:/Git/worldcraft-ws-records`. They are not in the repository, so I could not replay them.

### 2.2 Workshop sources
| Surface | Branch | Commit | Use |
|---|---|---|---|
| Workstation build, Phases 1–3 verified | `work/cursor` | `7ed72d71d978e822e9a8f6ab1e4ff04b9f5d8729` | Code and live probes |
| Core designs (Prime, Layered Intelligence, Workstation, Stage 3, Stage 7) | `prima/recovery` | `384e28ee` | Design comparison |
| Prima's earlier handoffs | `workstation` | `8cac6e69` | Handoff convention and WS01 sequence |

### 2.3 Live probes (disposable books, built from `7ed72d71`)
1. **Named checker and readiness.** `packs create --checker check-1` records the checker. After a Git-checked `Did` return, the pack is `Returned`, and `handoff export` lists `next_actions`: "assign check on P1 or reject". There is no `ready-for-check` command (`rg ready src/gate` finds nothing).
2. **Authority.** `checks assign` by an unrelated builder `b2` was refused (exit 3): "only designated checker (check-1) or Prime/Director may assign". A receipt was written to `.ws/gate/refusals.jsonl`. The named checker `check-1` assigned itself, and the pack moved to `Checking`.
3. **Pass with missed predictions.** `checks submit --outcome pass --claims-file` with three claims (execution `verified`, prediction-thickness `contradicted`, general-thickness `unproven`, the last two `release_critical: false`) was accepted. The check recorded `outcome: pass`, `scope_status: mixed`, and claim counts 1/1/1. The pack moved to `Checked`.
4. **Return fields.** The stored return kept `expected`, `observed`, `discoveries`, `limitations`, `negative_controls` and `recommendations`.
5. **Knowledge record.** `knowledge create` stores question, hypothesis, experiment, finding, counterexample, evidence, limitations, reusable_engineering and remaining_questions. `--unprompted` is rejected as an unknown flag (exit 4).
6. **Research close and baseline.** See §8.

---

## 3. Area by Area

### Area 1 · Changing responsibilities of Prime as Workstation matures

WS02 says Prime used to spend most of its effort locating evidence, rebuilding intent, explaining commands, recovering submissions and watching workers. Now it spends more effort defining what would disprove a hypothesis and deciding when a study has answered enough. It still prepares books and launch files, verifies gates, examines exceptions and assembles the decision record. Matthew still starts workers and signals completion.

- **Already supported:** Frozen, hashed packs with structured brief fields. Evidence scoped by revision and hash with SHA-256 digests. Git-checked returns. Refusal receipts. Named checker recorded at create. The designated checker may move its own returned pack into `Checking`, which is the mechanism behind the WS01-CHECKER-DISCOVERY result. `handoff export` gives a replacement Prime the baseline, objective, open decisions, packs, knowledge and `next_actions`.
- **Small change:** A read-only readiness list (the planned Phase 4 `ready-for-check`) that shows, for each pack, ready / waiting / refused / blocked and the next responsible role, bound to pack ID, revision, hash and return sequence. Today that information is spread across `packs inspect`, `blockers list` and `handoff export`.
- **Further research:** Which of Prime's remaining manual steps (book and launch-file preparation, gate verification, decision-record assembly) are mechanical enough for the Clerk to do, and which need Prime's judgment.
- **Deferred:** Unattended launching of workers. WS02 itself says to replay before building a launcher.

Prime's core design already describes this shift: Prime frames, hands off, checks once when work returns, and spends the Director's energy only on rulings and taste. WS02 is field evidence that Workstation is moving Prime in that direction.

### Area 2 · A bounded work pass without continuous Matthew supervision

Matthew wants to authorize a pass, step away, and return for engineering discussion. WS02's boundary: inside an approved pass, ordinary completion advances eligible work up to agreed limits. A broken gate stops the affected lane with a receipt. Authority conflicts, exhausted budgets and irreversible decisions escalate. Ordinary findings are batched into one discussion. The pass ends with recommended decisions, supporting evidence and reasons to stop. Transport, approval and integration stay distinct.

- **Already supported:** Limits (`projects set-limits`: max workers, failed attempts, auto-retries, events, require-approval), Director pause, `decisions list|resolve`, `approvals request|grant|deny`, `packs escalate`, and separate accept and integrate steps. `packs integrate` verifies in Git that the builder's returning commit is inside the landed commit, so a valid return does not by itself integrate anything. Refusal receipts record stopped actions without changing state.
- **Small change:** A pass-end summary built from existing records: packs by state, mixed verdicts, refusals, open decisions and escalations, ending in recommended decisions and reasons to stop. This can be a read-only extension of `handoff export`. No new authority is needed.
- **Further research:** The offline replay WS02 proposes. It needs Worldcraft's recorded gate events, which are not published. It should compare reconstructed readiness with the recorded sequence, including one group of dependent results.
- **Deferred:** Any automatic advance of work by Workstation itself (a launcher or scheduler), and crash-resumable batch orchestration (full W3 from WS01).

**Note on supervision:** "Without continuous supervision" does not mean without authority. Under our rules the Director (level 0) keeps authority and responsibility for outcomes. The pass runs inside what he already approved, and it comes back to him for decisions.

### Area 3 · Coupled research assignments: independent builders, comparators, conditional checker release

WS02 says L053, L059 and L061 could be checked singly, while L056, L057 and L058 needed all three eligible tips from the shared parent before comparison. It asks to suppress duplicate claims and stale verdicts on reissue, and to test an absent tip, wrong parent, refusal and changed revision.

- **Already supported:** Each pack names its builder and checker. Stale linkage is refused: a `--claims-file` must carry the current pack ID, revision, hash and return sequence. A failed check stands until a new return or revision. Reissue from `Rejected` raises the revision and pack hash. Assignment and evidence folders are scoped by `r<rev>-<short_hash>`, so stale r1 artifacts do not bleed into r2. The single `predecessor` field exists, but `packs issue` does not check it (it is only printed in `next_actions`).
- **Small change:** None that is safe before the design is settled. A read-only readiness view can *show* "waiting for L057, L058" once a group is declared.
- **Further research:** A declared review group: which returns a comparison needs, what counts as an eligible tip, how a refusal or a changed revision inside the group is handled, and how duplicate claims on reissue are suppressed. This is the core of the coupled case and is not in the code today. The comparator role (a third party checking rules on its own, as in the dry mine) is a research pattern, not a Workstation feature yet.
- **Deferred:** Automatic conditional release of a checker when a group becomes complete. Show readiness first, and let the named checker or Prime act.

### Area 4 · Research verdicts that preserve incorrect predictions, negative findings and unprompted discoveries

WS02 asks to record prediction, observed result, evidence, counterexample, limits, unprompted finding and next decision, and to separate the execution verdict from supported, contradicted and untested claims. L053 passed with three missed predictions.

- **Already supported:** Live probe 3 shows a checker can record `outcome: pass` together with contradicted and unproven claims (`scope_status: mixed`). The return format already has `expected`, `observed`, `evidence`, `negative_controls`, `failed_tests`, `limitations`, `discoveries` and `recommendations`. `knowledge create` stores question, hypothesis, experiment, finding, counterexample, evidence, limitations and remaining questions.
- **Small change:** Add optional research slots where they are missing: `prediction` kept apart from `hypothesis` if the two differ, `unprompted_findings` on the knowledge record, and a `next_decision` link to `decisions`. Map `expected` → prediction and `discoveries` → unprompted finding in guidance so existing fields are used before new ones are added.
- **Further research:** Context provenance (reused, fresh or blinded, and disclosed exposure) from WS02 item 4. Nothing records it today. L046 scored 48/48 and L051 47/48, and Worldcraft itself says no ranking follows, so this should be a recorded note, not a rule.
- **Deferred:** Any scoring or ranking of models by context type.

### Area 5 · Director attention management (feasibility only)

WS02 asks to try counting human handoffs, clarification requests and time awaiting decisions from existing events, to separate elapsed queue time from active attention, and to mark missing evidence unknown.

- **Already supported:** Gate events carry `n`, `unix` (seconds), `actor` and `kind`. Refusals are logged separately. So elapsed time between events, counts by actor, and counts of refusals and questions can be computed offline from `events list` with no code change.
- **Small change:** None needed for a feasibility look. An offline script over exported events is enough.
- **Further research:** Only the classification: which events are human handoffs (for example Matthew starting workers or relaying completion) versus model actions. Actor names alone may not show this.
- **Deferred:** Dedicated instrumentation, surveillance, active-attention measurement, and usage or billing dashboards (already deferred by the Director).

**Feasibility verdict:** Counting elapsed queue time and handoff events from existing logs is feasible. Measuring active attention is not, because the logs record when events happened, not how long anyone worked. Active attention should be reported as **unknown** unless Matthew gives his own estimate, as he did for the last cycle (about two hours elapsed, about half waiting, which WS02 correctly labels an impression).

### Area 6 · Librarian stage closeout: L2 Clerk validation and L1 intelligent curation

WS02 asks that each stage close preserve a small versioned reference package with a route to a curated workbook. The L2 Clerk checks scope, source revisions, evidence links and completeness. The L1 curator selects lessons, failed assumptions, unresolved disagreements and decisions. L2 validates the result before authorized publication. Recovery is tested by a fresh reader without prior chat. Worldcraft's `06.review-plan.md` adds: freeze the candidate before blind review, give one fresh reader only the entry point, give another reviewer the evidence manifest and ask them to disprove three claims including one deliberate missing qualification, and never promote a rule by reviewer consensus.

- **Already supported:** `knowledge create|link|list|inspect`, `handoff export` (baseline, objective, open decisions, packs, knowledge, next actions), `Retained` for evidence-only results, and Git history for versions.
- **Small change:** The compact closeout manifest planned as W4b: tested revisions, scoped verdicts, decision chain, counterexamples, failed assumptions, unresolved disagreements, supersedes link, and a route (repo, branch, commit, path) to the curated workbook. It can be built from existing knowledge records and events.
- **Further research:** The fresh-reader recovery test: can a reader with no prior chat reconstruct the goal, active rules, authorities, demonstrated results, gaps and next stop from the package alone? This matches our rule that a public core design must pass a use test in a fresh session.
- **Deferred:** Automatic publication or promotion of closeout packages. Publication stays an authorized write.

---

## 4. Classification Summary

| Bucket | Items |
|---|---|
| **Already supported** | Named checker at create; checker self-assign into `Checking`; `checks assign` authority with refusal receipts; linkage by pack ID, revision, hash and return sequence; per-claim verdicts with `pass` + `mixed` (live); return fields `expected`/`observed`/`discoveries`/`limitations`; knowledge records; separate accept and integrate; Git-verified integrate; `Retained` close; limits, pause, decisions, approvals, escalate; `handoff export` with `next_actions`; event `unix`/`actor` for offline timing. |
| **Small change** | Read-only readiness list with next responsible role (Phase 4 `ready-for-check`); pass-end summary of decisions, evidence and reasons to stop; optional research slots (`unprompted_findings`, `next_decision`) and guidance mapping existing fields; W4b closeout manifest with route to the curated workbook; fix for the baseline finding in §8. |
| **Further research** | Offline replay of Worldcraft gate events (needs the events published or shared); declared review groups for coupled checks; which Prime manual steps the Clerk can take over; context provenance notes; classifying human handoffs in logs; fresh-reader closeout recovery test. |
| **Deferred** | Unattended launcher or scheduler; automatic conditional checker release; full W3 batch orchestration; attention instrumentation or surveillance; usage dashboards; automatic closeout publication; model ranking by context. |
| **Disagreements / unexpected relationships / discoveries** | §5 and §8. |

---

## 5. Disagreements, Unexpected Relationships and Discoveries

1. **Level labels differ (needs one shared glossary, not a redesign).** WS02 and `06.review-plan.md` say "L2 Clerk validation and L1 intelligent curation". Matthew's Dec 19 direction says the Clerk is L-2 deterministic compute. On Dec 16 he ruled that Layered Intelligence uses L0–L4, with L0 the person. In that design the lower levels are search and exact operations, and judgment sits higher. "L1 intelligent curation" does not fit that picture unless Worldcraft is using its own numbering. I suggest both Primes state which numbering they use before the closeout roles are written into any design. The split of duties itself (deterministic validation, then judgment-based selection, then validation again before an authorized write) is sound.
2. **Replay inputs are not published.** WS02 proposes replaying existing gate events offline, but the events live in local records. A portable export (events and refusals, scrubbed of local paths) would let both Primes replay the same sequence.
3. **Local paths again.** The L053–L061 receipt page cites `D:/Git/worldcraft-ws-records`, the same self-containment gap I noted in WC01.
4. **Relationship: coupled review groups and overlapping scopes.** "All three eligible tips from the shared parent" is a dependency on a *set* of results. It resembles the overlapping-registration problem from WC01: membership must be declared, not inferred from names or prefixes. WS02's own rule, "never infer authority from a directory or model name", applies here too.
5. **Relationship: conditional checker release and checker discovery.** WS01-CHECKER-DISCOVERY showed a named checker can find and check returns on its own. Coupled review adds one condition: the checker may start only when the whole group is eligible. Readiness for a group is therefore readiness for a single return plus a completeness check.
6. **Relationship: closeout and redraft.** The closeout rule "never rewrite historical inputs" matches Matthew's redraft rule: copy forward and keep what was good. A closeout package should point to preserved originals, not replace them.
7. **Discovery: baseline moves on accept.** See §8.

---

## 6. What Worldcraft Prime Could Learn From Workshop (short)

- Adversarial live probes against the built binary. Probe 6 below found the baseline behavior.
- Strict required linkage on claims, and refusal receipts that leave state unchanged.
- Requirements traced to proving tests before a build is called done.

## 7. Suggested Order (for Director review, no work started)

1. Offline replay of one recorded pass, including L056–L058 as the dependent group, once the events are available in portable form.
2. Phase 4 as planned: read-only `ready-for-check` with next responsible role, `Checking` before review, the six checker-discovery tests, and worktree/branch cleanliness.
3. Decide the §8 baseline question, because it affects research closeout.
4. W4b closeout manifest and the fresh-reader recovery test.
5. Design review groups on paper before any code.

---

## 8. Discovery: `packs accept` Moves the Accepted Baseline Before an Evidence-Only Close

Phase 3 verified that `packs close-evidence` (Accepted → `Retained`) does not overwrite the project's code baseline, even after `gate rebuild`. That is still true for the close step itself. But `packs accept` writes `project.accepted_baseline` (`src/gate/store.rs`, replay around lines 3422 and 3449), and `close-evidence` requires the pack to be `Accepted` first.

Live probe in a disposable book on `7ed72d71`:
- P1 (research) went Returned → Checking → Checked (pass, mixed claims) → `packs accept` → `packs close-evidence`. P1 became `Retained`. Event 10 `pack.accept` recorded baseline P1.
- P2 (research) followed the same path. After P2 was accepted and closed as `Retained`, `projects status` showed `accepted_baseline` = P2, state Accepted. It was unchanged after `gate rebuild`. `handoff export` showed the same.

So a research pack that is accepted and then retained still becomes the project's accepted baseline. For research stages that should end as retained evidence, this can quietly replace the code baseline that a replacement Prime reads from `handoff export`.

Possible directions, for the Director to choose: (a) mark a pack as research at create, so `accept` does not move the baseline; (b) allow evidence-only close directly from `Checked`; or (c) keep current behavior and document that research packs should not be accepted. I have not changed anything.

---

## 9. Overflow and Unprompted Observations

- WS02's closing boundary, "keep transport, approval and integration distinct", matches our separate issue, pull, return, check, accept and integrate steps. It is worth writing down as a shared rule.
- The nine checked assignments used two books, and event numbers are local to each book. Any readiness view or replay across books must key by book plus event number, not event number alone.
- `handoff export` `next_actions` already names the next actor for each state ("assign check on P1 or reject", "checker check-1 should submit"). The planned readiness view can reuse it rather than invent new wording.
- Worldcraft Prime reports spending less effort on mechanics and more on deciding what would disprove a hypothesis. That is the same shift Matthew describes for Prime: spend his energy on rulings and taste, not mechanics.

*Observations only. No implementation or kernel changes are requested or made.*
