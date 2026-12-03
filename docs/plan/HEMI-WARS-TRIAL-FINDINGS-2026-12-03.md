# Hemi Wars Workshop trial findings

Recorded by Prima, Thu Dec 3, 2026, 10:34 AM CST (11:34 AM EST), from Matthew's t770u and Codex's report.

**Status:** a design record. The seated-05 template is still a **proposal, not seated**.

**Approval:** Matthew, Thu Dec 3, 2026, 10:39 AM CST (11:39 AM EST), widget answer to t770s3475: "Yes, make the four changes." That yes applies C1-C4 to the adjusted template below. It is recorded as D130 in `docs/design/DECISIONS-INDEX.md`. It does not seat the template or the candidate master.

**Source report:** Codex, throwaway trial lead, commit [`7b209541e23f27654ff3b3a68d3a659ae82aa0bb`](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/reports/WORKSHOP-MODEL-REPORT-FOR-PRIMA.md) (Thu Dec 3, 2026, 10:09 AM CST / 11:09 AM EST), on `throwaway/model-pong/lead`. Paths below are at that commit unless a later SHA is named.

Matthew also said (t770u): all this work was done with about **20% of weekly usage** by the Grok builders. It is cheap, and it seems to work very well. I did not re-measure usage. That is his note.

---

## 1. What the live trial proved

The throwaway Workshop carried a real game from an offline Pong prototype to playable Hemi Wars Classic. It supported repeatable assignment, scoped returns, independent checks, and follow-up packs from exact commits. Matthew's play-tests drove the change from a first-to-seven match to continuous ball play, three timed rounds, guard recovery, and Space-to-rematch. The strong part was the chain of decisions from player feedback to a checked candidate. The expensive part was moving that chain between local builder sessions, the lead checkout, and the published page. (Report, "Verdict".)

| Area | What was proved | Evidence |
| --- | --- | --- |
| Workflow | A return adapter filed a real in-space return and kept the original sealed pack bytes. Four disposable trials rejected a missing pack field, a second claimant, a wrong pack hash, and an out-of-grant change. Two of those refusals appeared only in the terminal (no log entry). Page 1701.05.01 closed passed: claim, return, independent check, and close all ran. | [Adapter check](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/reports/1701-05.01-CANDIDATE-CHECK.md) (live filing `9a8af272`, check at entry 42, close at entry 45). [Break log](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/BREAK-LOG.md) (page 1702, four expected refusals). |
| Original Classic (page 1701) | The page ran through 05.12. The first-to-seven offline release passed 42 Node tests and was checked in Edge at 480 × 720 and 900 × 720. Later timed-match work belongs to page 1704. | [Release check](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/reports/1701-05.12-CHECK.md), return `d62a4ecd`. |
| Timed Classic (page 1704) | 1704.05.05 passed at `03ea23f191473777abefb0bfebfd7c173c85ee7f`. Softer round starts, a speed cap in Dev Mode, guard, and keyboard rematch were checked. The production cap is still a play-test decision. | [Guard and pace check](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/reports/1704-05.05-CHECK.md) (54 tests; closed passed at entry 50). |
| Media inputs | 1703.05.04 supplied checked connected boxer poses and a glove anchor (`c4f2a47a`, 15 tests). 1705.05.03 supplied the four sounds after a mute/unmute regression was repaired (`120dd54e`, 13 tests). Integration verified winner-cue order in Edge. The overall audio mix has not yet been judged by listening in a game play-test. | [Animation check](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/reports/1703-05.04-CHECK.md). [Sound check](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/reports/1705-05.03-CHECK.md). |
| Latest game state | 1704.05.07 removed the extra court border and a phantom horn punch. All 57 tests passed. Codex closed it **failed** on visible victory-sprite fragments. At the report cutoff, 05.08 is sealed and unclaimed. Public release is still pending. | [05.07 check](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/reports/1704-05.07-CHECK.md), return `97def040`. [05.08 pack](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/pages/90.50.10.1704/05.08/PACK.md). |

---

## 2. Claude's cold-start, and how it diverged

Matthew reports that Claude produced a playable cold-start HTML in about ten minutes. The outlined glove paddles (rounded, with a bright inner highlight and a warm yellow ball) were good enough to inform later polish. Pause was put in plain view. Codex treated that file as a **read-only visual reference**, not as a rules source. The later polish pack started from the checked 1704 return, not from Claude's file. ([Visual polish draft](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/packs/HEMI-WARS-VISUAL-POLISH-DRAFT.md).)

It still diverged from the checked rules:

- Claude's 1701 cold-start implements the old first-to-seven release, not the later timed match.
- Its source marks Timed Rally targets and launch angles as **guesses** (draft lines 139-140).
- It **compounds speed on saves** by multiplication (draft line 425). The checked game uses a **fixed additive gain based on base speed**.
- Claude's full trial report and the exact input bundle are still pending. We have the artifact and Matthew's elapsed-time estimate.

Local path named in the draft: `D:/Git/Workshop/labs/hemi-wars-test-build.html`, SHA-256 `db5a522a1864e13f5f577b65d7c6b8f840bf5288bf4ca14086d57b70682463f8`. That file is not on `prima/build`. I did not re-open it.

This is why a cold start can be fast and still be wrong: missing exact values were filled in (axiom 7: do not invent what is missing). The visual ideas can be used. The guessed rules cannot be seated.

---

## 3. The proposed seated-05 template (proposal, not seated)

Grok-2 consolidated 1701.05.01 through 05.12 into an 11-card candidate master, with a trace row for each pass. Codex verified the returned scope and the master and sprite hashes. The worker log records the candidate return at **entry 167** for commit [`95ad5b4bd08fca096f140b75e94e98fcd8cca9d2`](https://github.com/Amalgamour/Workshop/blob/95ad5b4bd08fca096f140b75e94e98fcd8cca9d2/space/reports/hemi-wars-rebuild/BUILD-AND-VERIFY.md). The published lead page still ends at **entry 165**. The candidate has **no approved seat**. ([Published face 05](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/pages/90.50.10.1701/05.md).)

Codex's notes on that candidate, which block seat approval:

- It sends the builder to companion files (`SPEC.md`, `DESIGN.md`) for required values, instead of putting those values on the cards.
- One test gives a wrong Timed Rally transition.
- The 7-6 fixture is left ambiguous.

I did not independently re-prove those last two bugs. They are Codex's findings in the report. The companion-file issue is visible in the candidate itself ("Use the sizes in DESIGN.md", "Implement SPEC.md and paint DESIGN.md", "Implement the contract in SPEC section 10").

### Codex's original template (kept for lineage)

**For the future template**, Codex asks (report, "Seated 05 cold-start result"). Recorded here as the original proposal, unchanged:

1. Put an immutable restart link at the top of generated face 05, with status, commit, checksum, and previous seat.
2. Put exact rules and inputs where the work cards use them.
3. Pin required companions and assets as one trial input set.
4. Every card needs the setup, expected state, and an intended failure.
5. Record build time and behavioral fidelity separately.
6. Require a fresh builder's evidence and a check before approval.
7. Keep three steps distinct: sealing 05.13 to *commission* a master, *receiving* that master, and *seating* it after a cold trial.

Section 5 checked this list against recorded rulings and the axioms. C1-C4 are the adjustments. Matthew approved those four changes (t770s3475). The adjusted template follows. The original list above is kept for lineage and is not the version to use.

### Adjusted seated-05 template (proposal, not seated)

Approved by Matthew, Thu Dec 3, 2026, 10:39 AM CST (11:39 AM EST), widget answer to t770s3475: "Yes, make the four changes." Recorded as **D130**. This is still a proposal. It is not seated. The current candidate master is still not seated.

1. **Seat record (C1, R25).** The authoritative seat record and fingerprint list live on face 00 and `00.counter`. The face 05 header may show a derived, printed pointer to the current seated pack (status, commit, checksum, previous seat). That header is not the authoritative list, and it is not a substitute for `00.counter`.
2. **No in-place rewrite (C2, R24, axiom 6).** The 05 header is printed from the log, the way wf already prints face 05. Each new seat is a new `05.NN` (or a new log entry on that line). The older seated pack stays. "Immutable" means the seated pack's bytes do not change. Do not edit a seated pack in place.
3. **Exact rules on the cards.** Put exact rules and inputs where the work cards use them. Pin required companions and assets as one trial input set. Every card needs the setup, expected state, and an intended failure. (Unchanged from Codex's items 2-4. These had no ruling conflict.)
4. **Commission, receive, and seat (C3, N17).** Keep the three steps distinct: sealing a later `05.NN` (for example 05.13) to *commission* a master, *receiving* that master, and *seating* it after a cold trial. All three are entries on the 05 line (the same `05.NN` or the next one). Do not invent a new face or a counter per run.
5. **Build time and fidelity (C4, N16).** Exact rules and cards stay on face 05. Build-time and fidelity notes are `06.NN` entries, marked note or session. A pack is not "good" just because it was fast, and a slow pack is not wrong if the behavior matches.
6. **Fresh trial before approval.** Require a fresh builder's evidence and a check before seat approval. (Unchanged from Codex's item 6. This matches axiom 9, R2 and R20.)

---

## 4. Unprompted findings from the build

These are Codex's findings (report, "Unprompted findings"). Each one showed up in the game work and also says something about Workshop itself.

1. **A tool check can pass while the work fails acceptance.** The extra court border followed a broad canvas style, even though pose and anchor tests passed ([1704.05.06 check](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/reports/1704-05.06-CHECK.md)). A fast wall hit before the horn was dropped because collision substeps counted time twice, even though the exact-tie test passed ([1704.05.01 check](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/reports/1704-05.01-CHECK.md)). Record test execution and the independent verdict as separate facts. For visual work, require the rendered surface at the real sizes and at the actual game event. For timing work, run the same fixture across more than one frame split.

2. **Delayed effects need a cancellation test across state changes.** Muting during the glove lift and unmuting before it ended revived a scheduled winner cue. The test that held mute through the result missed it ([1705.05.02 check](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/reports/1705-05.02-CHECK.md); later repaired in 05.03). Test mute, unmute, reset, and replay while work is still queued. This also applies to delayed Workshop notifications and return retries.

3. **A sealed job needs a visible way to stop being dispatchable.** Matthew held sound while animation was repaired. The old sound seal then had a stale start SHA. Codex recorded the hold and sealed a replacement using the overlap flag, while the old pass stayed unclaimed in the log ([Hand step H74](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/HAND-STEPS.md#h74)). A supported hold-and-supersede action should take an old job off dispatch and keep its evidence.

4. **The person watching the board can be behind the worker.** Matthew relayed prompts into SH. Codex then found the worker's filed return in a separate checkout, verified the exact commit and log prefix, reconciled the generated views, and published them. Terminal-only refusals and stale local refs made the gap worse. Claim and return identity, source branch, commit, and verification evidence should be reachable in one place. Measure filing-to-checkable delay and manual steps on the next two jobs. ([Hand steps](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/HAND-STEPS.md), [Break log](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/BREAK-LOG.md).)

5. **The generated handoff has to describe the real lane.** The stock builder prompt offered setup and return steps that conflicted with the throwaway model's branch rules. They supplied a separate handoff and checked the pinned binary and exact bytes. Generate instructions from the sealed pack and the actual environment together. On a late scope change, log the revision and make the builder acknowledge the effective instructions. ([Trial design](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/DESIGN.md), [Hand step H43](https://github.com/Amalgamour/Workshop/blob/7b209541e23f27654ff3b3a68d3a659ae82aa0bb/space/HAND-STEPS.md#h43).)

---

## 5. Check against recorded decisions and the axioms

I compared the proposed template and the findings with R22-R24, R25, N16-N18 (recorded as core-design D8-D10, t750u), `DECISIONS-INDEX.md`, the v17 "recorded rulings win" note, and the axioms.

Matthew approved C1-C4 on Thu Dec 3, 2026, 10:39 AM CST (11:39 AM EST), widget t770s3475. Those four answers are applied in the adjusted template in §3. They are recorded as D130. C5-C8 were not part of that yes and are not applied as law.

Where v17 wording differs from a recorded ruling, **the recorded ruling wins** (`docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`). The adjusted template is still a proposal. It does not change v17 and it is not seated.

### C1. Where the seat record and "previous seat" live

- **What:** The proposal puts an immutable restart link at the top of generated face 05, with status, commit, checksum, and previous seat.
- **Against:** R25: face 00 is the registry root; a `00.counter` holds the list of fingerprints from just before each change, so writing the list does not change 00 itself. R22-R23: the seated 05 is the best pack for that page.
- **Kind:** open question, not a hard conflict.
- **Proposed answer:** Face 00 and `00.counter` stay the registry and the fingerprint history. The face 05 restart link may be a *derived, printed* pointer to the current seated pack. It is not the authoritative list, and it is not a substitute for `00.counter`.
- **Why:** R25 was written so that recording a change does not rewrite the thing being recorded. A pointer on 05 is useful for a cold start. The lasting record of seats belongs with the registry.
- **Approval:** Matthew, Dec 3 10:39 AM CST, t770s3475. Applied in the adjusted template. Recorded as D130.

### C2. An "immutable" header must not rewrite a seated pack

- **What:** If the restart link at the top of face 05 is edited in place when a new pack is seated, the old seated 05 is rewritten.
- **Against:** Axiom 6 (the past is not rewritten; add the new step after it) and R24 (climb `05.CC`, then reseat an update; the older seated 05 stays in the line).
- **Kind:** conflict if applied as an in-place edit; no conflict if the header is only a view printed from the log.
- **Proposed answer:** Print the header from the log, the way wf already prints face 05. Each new seat is a new `05.NN` (or a new log entry on that line). The older seated pack stays. "Immutable" means the seated pack's bytes do not change.
- **Why:** That is R24 and axiom 6. Do not apply an in-place rewrite.
- **Approval:** Matthew, Dec 3 10:39 AM CST, t770s3475. Applied in the adjusted template. Recorded as D130.

### C3. Commission, receive, and seat are not new counter types

- **What:** The proposal keeps three steps distinct: seal 05.13 to commission a master, receive that master, and seat it after a cold trial.
- **Against:** N17 / D9: every run (hand-in, verdict, release, re-open) is an entry on the pass counter `05.NN`. There is no counter per run. N16 / D8: assignment stays on `05.NN`; notes and sessions stay on `06.NN`.
- **Kind:** aligned, if the three steps stay on the 05 line. Conflict if "seat" or "receive" becomes a new face or a per-run counter.
- **Proposed answer:** Keep all three as entries on the 05 line (the same `05.NN` or the next one). Do not invent a new face or a counter per run. Notes about the trial session go on `06.NN`, marked note or session.
- **Why:** N17 and N16 already say where runs and sessions live. The three-step split itself is good: packing a master, getting it back, and seating it after a trial are not the same act (this also fits D102: pack accepted, MVP done, and promotion are three separate things).
- **Approval:** Matthew, Dec 3 10:39 AM CST, t770s3475. Applied in the adjusted template. Recorded as D130.

### C4. Build time and fidelity belong in two places, not one mixed score

- **What:** Record build time and behavioral fidelity separately.
- **Against:** N16 / D8, if those observations were stored as if they were the pack itself, or stuffed into Prime's single 06 note.
- **Kind:** no conflict if placed correctly.
- **Proposed answer:** Exact rules and cards stay on face 05. Build-time and fidelity notes are `06.NN` entries (note or session). A pack is not "good" just because it was fast, and a slow pack is not wrong if the behavior matches.
- **Why:** Claude's ten-minute file was fast and still diverged. The report already separates those two measures. D8 says each note and session is its own counter.
- **Approval:** Matthew, Dec 3 10:39 AM CST, t770s3475. Applied in the adjusted template. Recorded as D130.

### C5. A fresh builder and a check before seat

- **What:** Require a fresh builder's evidence and a check before approval. The candidate has no approved seat.
- **Against:** None. This matches axiom 9 (trial from another view), R2 and R20 (a fresh session of the same model counts; the maker's own session does not), and R22-R23 (the seated 05 is the best pack, after that trial).
- **Kind:** alignment, not a conflict.
- **Proposed answer:** Do not seat the current candidate. Wait for the fidelity fixes and a fresh check, as the report says.
- **Why:** Seating now would skip the trial the axioms require.

### C6. Exact rules on the cards, companions pinned as one set

- **What:** Put exact rules where the cards use them, and pin required companions and assets as one trial input set. Every card needs setup, expected state, and an intended failure.
- **Against:** No ruling forbids this. The current candidate is weak on the first point (it sends the builder to `SPEC.md` and `DESIGN.md` for required values). Claude's cold start is weak on axiom 7 (guessed targets and angles).
- **Kind:** a fidelity gap, not a ruling conflict.
- **Proposed answer:** Adopt these three template rules for the next master. Do not seat until the values are on the cards, the companions are pinned, and the Timed Rally and 7-6 fixtures are unambiguous.
- **Why:** Axiom 7: do not invent a missing value. Axiom 8: a connection is lawful only when it is written; a pointer is not the source. Axiom 9: an intended failure is how a trial proves the check is real.

### C7. Hold and supersede a sealed job without erasing it

- **What:** A sealed job should be able to leave dispatch while its evidence stays (finding 3).
- **Against:** Axiom 6 if the old seal were deleted or rewritten. N17 if the hold were a new kind of counter instead of an entry on `05.NN`.
- **Kind:** open question on the exact command; no conflict if the old evidence is kept.
- **Proposed answer:** Add a hold or supersede *entry* on that `05.NN`. The old seal stays in the log and is no longer dispatchable. wf already has a "withdrawn" tail for an unclaimed packed pass; this is the same idea after a late hold, including when a start SHA has gone stale.
- **Why:** The past stays readable (axiom 6). The board can tell a live job from a held one (finding 4).

### C8. A passing tool check is not a seat and not a release

- **What:** Finding 1: a tool check can pass while the work fails acceptance.
- **Against:** None. It supports D102 (pack accepted, MVP done, and promotion are three separate things) and axiom 9 (the maker is the easiest one to convince).
- **Kind:** alignment. No ruling to change.
- **Proposed answer:** Keep test execution and the independent verdict as separate facts, as the report says. Do not treat a green suite as a seat or a public release.
- **Why:** 1704.05.07 is the example: 57 tests passed, and the pass still closed failed on visible sprite fragments.

---

## 6. Two open outcomes

These are still open at the report cutoff. They are work, not new Director A/B questions. They are also noted in `docs/design/OPEN.md`.

1. **The game** (page 1704) awaits its final visual repair and a release review. 05.07 closed failed on victory-sprite fragments. 05.08 is sealed and was unclaimed at the report cutoff, starting from `97def040`.
2. **The master pack** (page 1701 candidate at `95ad5b4`) awaits fidelity fixes and a fresh check before seat approval. Do not seat it in this record.

Codex's next-Workshop priorities (not applied here): branch-aware return intake; a live activity view that distinguishes a builder's progress from a filed, checkable return; and an independent checker who can reach the exact artifact from the live card without a person relaying a SHA.

---

## 7. What this file does not do

- It does not seat the candidate master.
- The adjusted template is still a proposal, not seated. Its C1-C4 shape is a recorded design decision (D130). That is not a seat of the template, and it does not rewrite R25, R24, N16 or N17.
- It does not merge throwaway `space/` files onto `prima/build`.
- It does not treat Claude's cold-start as a rules source.
