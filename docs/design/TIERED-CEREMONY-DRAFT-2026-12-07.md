# Tiered ceremony: draft

**PROPOSAL, not seated.** Prima, Mon Dec 7, 2026, CST.
Matthew adopted Gemini's tiered-ceremony idea on Dec 7, 2026, about 1:50 PM CST (card t776s3502), after Prima flagged tension with axiom 9. This draft says how tiers can work **without** breaking axiom 9. Recorded as D135.

**Source honesty:** Gemini's review file is not on the box. This draft uses my Dec 3 notes: Gemini recommended "blast-radius gating" (ceremony scaled to how much a change can break). I could not re-read its exact words.

## The one rule that does not bend

**Never zero check.** Axiom 9 says work is not right because its maker made it. Every tier gets a check by a view that is not the maker. Tiers change how much check, not whether.

## Blast radius, in plain words

Blast radius = how much can break if this change is wrong, and how hard it is to undo.

| Tier | Blast radius | Examples | Check (always a separate view) | Who closes |
|---|---|---|---|---|
| 1 Light | Small. Own branch. Docs, notes, reports, one test file inside the grant. Easy to undo. Touches no shared record, rule, or tool. | A 06.NN note. A report file. A typo fix in a plan doc. | One different view reads the diff against the job's why and "may touch" list. It can be a fresh session of another model. No throwaway rerun unless code is touched. | Prime, may close several light passes in one sitting. |
| 2 Standard | Medium. Code or pages other work depends on. This is how a pass works today. | A new board line. A new test suite. A pack for a builder. | Independent checker, throwaway copy at the exact returned commit, test result and verdict recorded as two facts. | Prime. |
| 3 Heavy | Large. Hard to undo, or it changes the judge, the record, or authority. | Any change to wf itself, the clerk's writer, faces 00-04, templates, seats, keys, secrets, close or publish rules. | Standard check plus a second checker from a different model, a hostile trial, and an independent look at the rendered or running result. A rule change also needs Matthew (only he approves rules). | Prime, and Matthew for rules. |

## How the tier is set

- Prime sets the tier when writing the pack. It is written in the pack's overview line, with a one-line why (axiom 4).
- A builder, checker or sub-prime may **raise** a tier. Nobody may lower it mid-pass.
- Unknown blast radius counts as heavy (axiom 7: do not invent what is missing).
- Matthew can set any tier.
- Changing the tier table itself is a rule. Only Matthew approves it.

## How this fits the axioms

- **9 Trial:** never zero check; a different view at every tier.
- **1 Authority:** Prime sets tiers; Matthew owns the table.
- **4 Why:** every tier choice has a recorded why.
- **6 Lineage:** the tier is on the record. A change of tier is a new entry, not a rewrite.
- **7 Missing:** unknown means heavy.
- **5 Frame:** a tier can never widen a grant.

## Open choices, with proposed answers

| # | Question | Proposed answer | Why |
|---|---|---|---|
| 1 | May a fresh session of the same model do the Tier 1 check? | Yes, for Tier 1 only. | R20 already counts a fresh session as a different view. Tier 2 and 3 need a different checker. |
| 2 | Where is the tier recorded before wf has a field for it? | In the pack's overview line. Add a real field later. | wf change is a later pack. Axiom 6: record now, tool later. |
| 3 | Which jobs are Tier 1? | Only the examples above. Anything else is Tier 2. | Small list is easy to audit. |
| 4 | Does Tier 1 skip the independent throwaway rerun? | Yes, when no code is touched. | The change cannot break code. |
| 5 | Who may close Tier 1 in a batch? | Prime only. | Close stays Prime-only (D-rule; wf does not enforce yet, pack 0423.05.08). |
| 6 | When does this become a rule? | After a trial: run it on 3 real passes, one per tier, each checked by someone other than the maker, then Matthew approves. | Axiom 9: promotion is hard. |
| 7 | What about Gemini's other ideas (freeze the narrow waist first, domain shelf templates, lineage snapshots)? | Keep them separate. Each needs its own proposal. | Not part of this adoption. |

Until this is seated, every pass keeps today's ceremony. Nobody lightens a step on their own.

Model: Grok Bot (Prima)
