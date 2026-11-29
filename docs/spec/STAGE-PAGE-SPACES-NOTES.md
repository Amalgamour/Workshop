# Notes: Stage page spaces (Director answers, t634u)

Date: Sunday Nov 29, 2026.
These notes record Matthew's answers on the Stage 2+ page-spaces design. They are the record used to build v2 of `docs/spec/STAGE-PAGE-SPACES.md`.

They do not seat pages. They do not edit `docs/spec/seqAddr.md`. That amendment is listed as a follow-up at the end.

Source of the five Reply lines: v1 of the design at `cloud/stage-page-spaces` commit `a9c351a` ("Director responses."), also copied onto `prima/build` as `14629106787e2c8a9d38b7c77ea32b6160aed8f9`.
Source of the widget answer: Matthew, Nov 29, 2026, 12:57 PM EST.

His words below are quoted verbatim.

---

## Note 1 — The register is compute-controlled and templated

**His words (Reply 1, under v1 §1.1):**

> The register should be controlled by the compute, the compute is the heart of the system.  A prime can create a band for work.  But it should all be templated.  So we need the templates done up.

**What it decides:** The register (NN00) is controlled by the compute. A Prime can create a band for work. Every band of this kind is created from templates.

**What in the design it replaces:** The UNKNOWN in v1 §1.1 (whether the register is written only by hand, only by compute, or both).

**Follow-up:** Build the NN00 and NN01 templates, so a Prime can create a band from them. See Follow-up A.

---

## Note 2 — Door means the two sentinels, NN00 and NN99

**His words (Reply 2, under v1 §1.4):**

> Door is a symbol of the band's sentinels that is the NN00 and NN99 on a band.  The 00 is the registry with different field types.  Each field type has properties to control it. We might need research to solve what we should have for our starting properties for a 00 registry page.  This band registries are a sub of the 00 registry of the books/shelfs/desks.  If a sentinel exists in book on a page it's a NN00 or NN99 for the next piece.  NN00 is the door into the location. NN99 points to the continuation.  Which is a NN00<>NN99<>NN00... and so on.

**What it decides:**

- "Door" stands for the band's two sentinels: NN00 and NN99.
- NN00 is the way in. It is the registry. It has field types, and each field type has properties that control it.
- NN99 points to the continuation.
- The chain runs NN00, then NN99, then the next NN00, and so on.
- A band's 00 registry is a sub of the 00 registry of the book, shelf, and desk.

**What in the design it replaces:** The UNKNOWN in v1 §1.4 (whether "door" is retired for Stage 2+, or kept as a synonym of register / band head). "Door" is kept, and its meaning is the sentinel pair, not only the band-head page.

**Follow-up:** A research job on the first set of field types and properties for a 00 registry page. See Follow-up B.

---

## Note 3 — First wording of the Stage 2 layout (later partly superseded)

**His words (Reply 3, under v1 §2.2):**

> Yes the 2nd stage workflow should start at 1100-1900 with 1000-1099 being the stage dev plan and any additional pages.  Stage 3 would start at 2000 stage 4 3000 and so on.

**What it decided at the time:**

- 1000-1099 holds the Stage 2 plan and its extra pages, not the workflow jobs.
- The workflow was named as 1100-1900.
- Stage 3 starts at 2000, Stage 4 at 3000, and so on.

**What in the design it replaces:** The v1 plan that put Stage 2's primary workflow, and its job pages, on 1000-1099 (register 1000, master 1001, jobs 1002-1098). Also the UNKNOWN in v1 §2.2 about whether later Stage 2 work should open a second band inside 1100-1900, or stay in 1000-1099 and overflow through 1099.

**Later change:** Prima raised that "1100-1900" clashes with labs at 1700 (Note 5). Matthew then answered with the N-digit rule in Note 6. **Note 6 supersedes the "1100-1900" wording in this reply.** The part that still stands is: 1000-1099 is the stage plan and its extra pages; Stage 3 starts at 2000, Stage 4 at 3000, and so on.

---

## Note 4 — End of the book, and what the thousands digit means

**His words (Reply 4, under v1 §4):**

> If we reach the end of the book at 9998, then 9999 would point to the next point in the series which would start it's work at 0100 and go in 1000 stage spaces.  We don't use thousands as a location to take meaning that is held at the hundreds with a NN00 entry sentinel.

**What it decides:**

- When a book runs to 9998, page 9999 points to the next book in the series.
- That next book starts its work at 0100, and goes in 1000-page stage spaces, the same way this book does.
- The thousands digit carries no meaning of its own. Meaning lives at the hundreds, behind each NN00 entry sentinel.

**What in the design it replaces:** The four open questions in v1 §4 about 9000-9998 (what that range is for; whether a tenth stage would take it; whether to continue through 9999 into another book; and whether Stage 8 at 7000 clashes with labs at 0700). Those questions are answered here. 7000 is Stage 8's N0 band, not a lab band. Labs for that stage would sit at 7700 (N7). Stage 1 labs stay at 0700. The numbers are distinct because meaning sits at the hundreds, not at the thousands digit.

---

## Note 5 — Labs go in N7, and Prima's answer

**His words (Reply 5, under v1 §5.3):**

>  Labs should normally go in the N7 space so where should a lab for stage 2 start?  Answer for before reading my reply and ask with the why.
> Answer: It should live at 1700-1799.  1000-1999 is stage 2 N7 is the normal place for labs.  So labs band would be 1700-1799

**What it decides:** Labs normally go in the N7 space of the stage's thousand. For Stage 2, that is 1700-1799.

**What in the design it replaces:** The v1 default that Stage 2+ labs stay in the shared band 0700-0799. That default is dropped for Stage 2+. Stage 1 labs stay at 0700-0799.

**Honesty about Prima's answer:** His answer was already written under the question, so Prima saw it before she could answer on her own. She records that here. On her own, her answer was still 1700-1799, for the same reason he gave: inside Stage 2's thousand (1000-1999), N7 is the normal place for labs.

---

## Note 6 — The N-digit rule (widget answer)

**His words (widget, Nov 29, 2026, 12:57 PM EST), verbatim:**

> N4 is the dev space we start with.  N0 is the location the MPV, specs, design, docs,  N7 is the labs space, everything else is TBD.  We don't have work for them yet.

**The ruling that follows:** Inside every stage's thousand, the hundreds follow the same N-digit roles.

Stage 2:

| Hundred | Role |
| --- | --- |
| 1000-1099 (N0) | MVP, specs, design, docs |
| 1400-1499 (N4) | The dev or workflow space we start with |
| 1700-1799 (N7) | Labs |
| Every other hundred | TBD. There is no work for them yet. |

Stage 3 follows the same pattern at 2000-2099 (N0), 2400-2499 (N4), and 2700-2799 (N7). Later stages follow it the same way (Stage 4 at 3000, 3400, 3700, and so on).

**What it supersedes:** The "1100-1900" wording in Reply 3 (Note 3). Prima raised that 1100-1900 clashed with labs at 1700. He answered with this N-digit rule. The workflow we start with is N4 (1400-1499 for Stage 2), not the whole span 1100-1900.

**What in the design it also replaces:** The v1 reading that treated 1400 and 2400 as unused reserved room, because the old Q12 default (one D=4 band per thousand as the whole stage) had been superseded by the Nov 28 words (stage starts at 1000, 2000, and so on). Those Nov 28 words still stand: the stage thousand starts at 1000, 2000, and so on. This rule then places N0, N4, and N7 inside that thousand. 1400 is back as the starting dev space, not as the whole of Stage 2.

**Name note (for the SeqAddr amendment):** In these answers, "N0", "N4", and "N7" mean the hundreds roles (0 = plan and docs, 4 = dev / workflow, 7 = labs). In `docs/spec/seqAddr.md` §6.1, that second digit is called `D`, and the first digit (the thousands) is called `N`. The amendment should make that naming clear so the two uses of "N" are not mixed up. The same N4 / N7 speech already appears in `docs/spec/workflow-loop.003.md` §2.

---

## Prima's notes

1. **Jobs on NN02-NN98 is DROPPED.** Prima's earlier call was that, in the new bands, jobs go on pages NN02 to NN98 (in v1, that meant 1002-1098). Reply 3 already moved the workflow off 1000-1099. Note 6 then placed the starting dev space at N4. So that call is dropped. The Q2 template still stands when a workflow band is set up: NN00 is the register, NN01 is the master authority, lead, and frame, and NN99 is continuation. SeqAddr §10.1 rule 4 still says job pages sit on NN01-NN98. That tension is not closed here. It belongs in the SeqAddr amendment (Follow-up C).

2. **The shared 0700 lab default is DROPPED for Stage 2+.** Stage 2+ labs go in that stage's N7 band (1700-1799, 2700-2799, and so on). Stage 1 labs stay at 0700-0799.

3. **The 9000-9998 questions are answered by Reply 4 (Note 4).** They are not open any more.

4. **On Reply 5:** Prima saw his answer before answering, as recorded in Note 5. Her own answer was still 1700-1799, by the N7 rule.

---

## Follow-ups

### A. NN00 and NN01 templates

The compute controls the register, and a Prime creates bands from templates (Note 1). Those templates are not written yet. They need to be built before a Prime can open a Stage 2 band this way.

### B. Research job on the 00 registry

A research job on the starting field types and properties for a 00 registry page (Note 2). Band registries are subs of the book / shelf / desk 00 registry.

### C. SeqAddr amendment (do not edit that file in this pass)

`docs/spec/seqAddr.md` still states the older rules. A later amendment must match these answers. The lines that would need to change, as they stand on `prima/build` at the time of these notes, are:

**§6.1 (bands), lines 238-247.**

- Line 238: "A page number reads as `NDNN`. `D`, the second digit, is the band." The amendment should say what the hundreds roles are (0 = plan and docs, 4 = dev / workflow we start with, 7 = labs; the rest TBD), and should clear up the "N" vs `D` naming (Note 6).
- Lines 240-243: the worked example treats `D = 4` as the dev band. That still fits N4, but it should be read inside a stage thousand that also has N0 and N7, not as the only stage band in that thousand.
- Line 246: "Every page at or above `0100` ending in `00` is a band head, holding the band's definition and contents." Keep the band-head grammar, and add that NN00 is the register / entry sentinel, compute-controlled and templated (Notes 1 and 2).
- Line 247: "`PP99` is the band's continuation." Add that NN99 is the other sentinel, and that the chain is NN00, then NN99, then the next NN00 (Note 2).

**§10.1, rule 4, line 328.**

Current text: "For now, work starts in band 0400. The band head, the page ending in 00, is the band's door." And: "Job pages sit on `NN01-NN98` (the head is the door, and `PP99` is the continuation)."

This line would need to change in two ways. First, "door" is now the sentinel pair NN00 and NN99, not only the band-head page (Note 2): NN00 is the door into the location, and NN99 points to the continuation. Second, the job range `NN01-NN98` clashes with the Q2 template, which puts the master authority, lead, and frame on NN01. The amendment must resolve that clash. This pass does not invent a new seated job range; Prima's NN02-NN98 call is dropped, as recorded above.

Related lines that point at the same rule, and would need to move with it:

- Line 338 (§10.2): "rule 4 adds that the band head is also the band's door."
- Line 339 (§10.2): "rule 4's job range `NN01-NN98` follows from them."

**§11.1, rule 4, line 359.**

Current text: "Stage bands are one per thousand, second digit 4: `0400, 1400, 2400 ... 9400`. Each is a dev band (line 237)."

This is the main stage-map line to amend. Stage 2's thousand starts at 1000 (N0: MVP, specs, design, docs). The dev or workflow space we start with is 1400 (N4). Labs for that stage are 1700 (N7). Stage 3 is 2000, 2400, and 2700, and so on. Stage 1 stays at 0400-0499, with labs at 0700-0799. The old "one D=4 band per thousand is the whole stage" reading does not match these answers.

Related lines that would need to move with rule 4:

- Line 356 (§11.1 rule 1): labs are stated as one shared band, `0700-0799`. That remains true for Stage 1. For Stage 2+ it is replaced by the per-stage N7 band (Note 5).
- Line 357 (§11.1 rule 2): "One lab serves many work pages, across stage bands." Reuse by links can still hold. The "one shared lab band for every stage" part does not hold for Stage 2+.
- Line 363 (§11.2): the reading that only `1400-9400` are the later stage bands inside user space.

No other file is edited for this follow-up in this pass.

---

End of notes.
