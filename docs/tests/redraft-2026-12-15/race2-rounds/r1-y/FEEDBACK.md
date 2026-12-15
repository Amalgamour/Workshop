# Writer Y — Round 1 feedback (race 2)

## Were the notes and brief clear?

Mostly yes. Each note had **kind**, **anchor**, **instruction**, **scope**, **length**, and **done when**—that made the packet executable without a second spec. The brief (one branch, two outputs, do not touch base files) was unambiguous.

**Unclear or guessed:**

- **R1-12** asks for a practice table including **P11** before R1-14 defines P11 in Theory Propositions. I treated P11 as a named claim in §15 and then formalized it in §16; the done-when did not say which wording must match between the two.
- **R1-12** “week-one practice instances” are not named in the notes file; without incident write-ups on this branch I had to invent plausible desk scenarios (WANT/NEED, `A+tooth`, hostile packs) that fit the instruction themes. Fidelity to real logs is unknown to me.
- **R1-03** “seventh paragraph” — the abstract had six paragraphs before the anchor sentence; I added a seventh after the anchor. Word band 80–120 was clear; I did not count words to the integer before moving on.
- **R1-19** “inventory sentence … up to ~120 words” — packing six named elements into one sentence while keeping the opening clause unchanged was tight; I used semicolons and may have exceeded a strict word cap.

## Were they useful?

**Helped:** exact anchors; **done when** lines; explicit word bands for new subsections; **replace-whole** on Clerk (no ambiguity about partial edits); renumber note listing target section numbers.

**Slowed me down:** dependency order (insert §15 practice, renumber, then add P11 and 17.9–17.10 in new numbers). Doing renumber last with search-replace risked missing a heading; I renumbered in one pass after inserting §15. R1-13 said update in-text references—I found none in draft-01, so that was quick.

## How I worked

Copied `FAP-draft-01.md` to `FAP-draft-02.md`, then patched section by section. I did not rewrite from scratch. I left unchanged blocks alone unless a note targeted them or renumbering required a heading change.

## Notes I resolved by judgment

| Note | Resolution |
| --- | --- |
| R1-12 practice rows | Filled table from note themes + Workshop-shaped examples; marked preliminary throughout. |
| R1-10 length | Aimed for ~280 words in Clerk block; included maxim and bounded-compute bullets as required. |
| R1-08 closing | Added explicit sentence on flexibility vs protected shape per done-when. |

## Skipped notes

None. All R1-01 … R1-19 attempted.

## Three changes I would ask for next round

1. **Ship incident snippets on-base** (redacted log lines or a one-page “week-one facts” appendix writers may cite) so practice evidence is not invented.
2. **Order notes topologically** (renumber first, or numbered “apply after step 12”) to cut heading churn errors.
3. **For table/new-claim notes**, say whether forward references (P11 in §15 before §16 definition) must use identical proposition titles.

Model: Cursor (writer Y)