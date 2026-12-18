# Supplements beside the core designs: proposal

**Prepared by:** Prima's executor, Wed Dec 16, 2026 (CST)
**For:** the Director's review. Nothing was written into the repo, and nothing was pushed.
**Companion:** LI-UPDATE-LIST.md

## 1. What you asked

"We also need supplimentals to live by the core designs so we can drop our notes before a new version is made to incorporate it." (t1018u, Dec 16)

This builds on your standing rule (t958u, Dec 15): when an important lesson finds a hole in a core design or the core template, write it as a supplement that lives beside that design; once enough lessons build up, create a new version, push a new public version, and retire the old one. And t990u: check whether a new version is needed first; small lessons go in a supplement.

## 2. What already exists (build on this, do not invent a new pattern)

Supplements already live **in the design's own folder**, named after the design:

| Design | Supplement files on prima/recovery | Status written on the file |
| --- | --- | --- |
| Core template | core-template/core-template - Supplement 01.md; core-template - Supplement 02.md | open |
| Prime | prime/Prime Core Design - Supplement 02.md (+ " - Public.md" twin) | "RETIRED into Prime Core Design v1.2 ... Keep this file for lineage only." |
| Redraft | redraft/Redraft Core Design - Supplement 01.md, Supplement 02.md (+ Public twins) | "Superseded by Draft 03 body ... retained for audit; do not delete." |
| Redraft Draft 03 | redraft/Redraft Core Design - Draft 03 - Supplement 01.md | public-safe, three items, names the Draft 03 sections it amends |
| Layered intelligence | none | INDEX.md lists "—" under supplements |

What the existing supplements share:
- A header: **Beside** (which design and version), **Date**, **Author**, **Status**, and where the lesson came from.
- Numbered entries (S01…, RS01…, RD03-S01…). Each entry gives the hole, where it was found, the lesson or rule, the evidence, and the proposed change.
- Private and public twins for some (Prime Supplement 02, Redraft Supplements 01–02).
- When consumed, the file stays in place with a retired or superseded line. Nothing is deleted (axiom 6).
- INDEX.md has a "Supplements & notes" column.

Known snag: the core designer noted that redraft "Supplement 01" and "Draft 03 - Supplement 01" are different packs with similar names (designer transcript JSONL L6539, reflection). Numbering should be clear per design version.

The template lesson for the cycle is core template Supplement 01, S05: "Write a supplement beside the design → accumulate lessons → new private version → new public version → retire old public with version/retired-by note."

## 3. Proposed layout

Keep the existing pattern: the supplement sits in the design's folder, named after the design.

    docs/design/cores/<design>/
      <Design> Core Design.html                      private working version
      <Design> Core Design - Public.md / .html       public scrubbed version
      <Design> Core Design - Supplement 01.md        private supplement
      <Design> Core Design - Supplement 01 - Public.md   public twin, only if the supplement is shared
      README.md                                      lists the design version and its open supplements

For Layered intelligence:

    docs/design/cores/layered-intelligence/
      Layered Intelligence Core Design.html
      README.md
      Layered Intelligence Core Design - Supplement 01.md

Alternative (ruling R7 in LI-UPDATE-LIST.md): a supplements/ subfolder, for example docs/design/cores/<design>/supplements/01-<topic>.md. It keeps folders tidy, but it breaks from the five supplements already in place and from their names. My lean is the existing pattern, but this is your call.

Numbering: count up per design (01, 02, …). If a supplement is tied to one design version, put the version in the name, as "Draft 03 - Supplement 01" did.

Where they live for you: prima/build is where you look first (t1016u). Today prima/build holds only the Layered Intelligence design and README. Whether supplements and the other core designs are copied there too is your call; nothing is proposed to be pushed.

## 4. Short supplement template

    # <Design name> — Supplement NN

    Date: YYYY-MM-DD
    Beside: <design file>, version <vN> (private / public)
    Author: <role>
    Status: OPEN | CONSUMED into <vN+1> on <date> | RETIRED (kept for lineage)
    Source of lessons: <test, review, ruling, or report, in plain words>

    ## <ID> — <short title>
    | Field | Text |
    | --- | --- |
    | Hole | What the design is missing or gets wrong |
    | Where found | Section or line of the design, and the test or review |
    | Lesson | What we learned, in plain words |
    | Evidence | The result, quote, or ruling that shows it |
    | Proposed change | What the next version should say, and in which section |
    | Kind | Design text / lab proposal / feature request (backlog) |
    | Needs Director ruling | Yes / no; if yes, both options |

Rules for entries:
- Quote the Director's words where a ruling is the source; do not paraphrase level definitions (F-005).
- Record conflicts as "Needs Director ruling", with both options. Do not settle them in the supplement.
- A public twin has no message ids, SHAs, private paths or personal facts, and keeps any layout it has.
- A feature request is marked backlog while feature work is paused.

## 5. How a new version consumes supplements (redraft)

1. Check whether a new version is needed. Write both cases and the why (t990u). If not needed, keep adding supplements.
2. Copy the current design forward into the new version file, in full. Never write it from memory (t960u, t962u).
3. Turn every OPEN supplement entry into a note placed in the copy, at the section it amends. Add your review notes the same way.
4. Integrate the notes one by one, and strike each note when it is done.
5. Reread the whole draft. Run the deleted-line check: every line missing from the new version must be covered by a note (Redraft Draft 03 Supplement 01, RD03-S01).
6. Add more notes if needed, integrate and strike them, and reread again.
7. Make the clean copy. If the design has a public version, make the public twin from it, keeping layouts (F-007), and run the use test (t956u).
8. Add a "Changes by version" card that names the supplements consumed.
9. You review. Nothing is seated without you.

## 6. How consumed supplements are retired

- Keep the file where it is. Add a top line: "CONSUMED into <design> vN+1 on <date>. Kept for lineage; do not delete." This follows the Prime and Redraft files.
- Mark each entry CONSUMED, or say which were not taken and why.
- Update the design README and the INDEX.md "Supplements & notes" column.
- The old design version moves to docs/design/cores/archive/<design>/ with a retired-by note, as the Prime and Redraft archives already do.
- A supplement entry that you reject is marked REJECTED with your reason, and kept.

## 7. First Layered Intelligence supplement(s)

Proposed: one supplement now, **Layered Intelligence Core Design - Supplement 01**, holding the lessons and your Dec 16 instructions. A second one only if you want Codex's research ideas kept apart.

**Supplement 01 — Levels, authority and currency (proposed entries)**

| ID | Entry | From |
| --- | --- | --- |
| LI-S01 | L0 (the Director) holds authority and responsibility for outcomes; add it to the L0 row and box | LI-UPDATE-LIST 1.1; t956u; F-005 |
| LI-S02 | Why the person is 0 | 1.2; t919u–t922u |
| LI-S03 | Authority is granted down; capability is not permission; accountability stays with L0 | 1.3; PR-61 |
| LI-S04 | Renumber L1–L5 to L0–L4, with the 27-place list and the old-to-new map | Section 2; t913u–t914u; Codex C1 |
| LI-S05 | Cheapest level first, primary/second/third, climb toward 0 | 2.3; PR-58, PR-59 |
| LI-S06 | Level, role and authority are separate; roles: Director (L0), Prime, sub-primes, builders, checkers, researchers (L1) | 4.5; Codex C3 adapted |
| LI-S07 | Keep the clay center; model-proposed relationships stay distinct from human recognition | Codex C10 |
| LI-S08 | Promotion is deliberate and made by people under the Director's authority | 1.4; Draft 02 §4 |
| LI-S09 | Lead why on the pack item; worker why only in requests or gaps | 3.3; D162–D167 |
| LI-S10 | §7 lab cards: LI-LAB-03 and template grammar; stale FOLD note; demo-era label; unproven claims | 3.1, 3.4–3.6 |
| LI-S11 | Stale facts: version labels, CLI, wf, v2.2, loop step names, "tonight", "Do not wait on Matthew" | 1.5, 5.1–5.5, 5.9 |
| LI-S12 | Missing Dec 14–15 ideas: shared intelligence across the levels, helpmeet, apprenticeship | 5.8 |
| LI-S13 | Private and public versions, use test, supplements line, README | 5.7 |
| LI-S14 | Open rulings R1–R9, each with both options | "Needs your ruling" |

**Supplement 02 — Research proposals (optional, only if you pick R9 option A)**

| ID | Entry | Kind |
| --- | --- | --- |
| LI-S15 | Rejection inheritance lab with a control group (Codex C7) | Lab proposal |
| LI-S16 | Knowledge lifecycle and record fields (Codex C4) | Deferred design text |
| LI-S17 | Prime attention metrics (Codex C2, C11) | Lab proposal |
| LI-S18 | Research question: workers improving without retraining (Codex C12) | Research proposal |
| LI-S19 | Returns carry failed approaches and outcomes apart from disposition (Codex C5, C9) | Design text, small |
| LI-S20 | Backlog: worker startup context command; automatic routing of routine work (Codex C6, C8) | Feature request, paused |

If you prefer one file, LI-S15 to LI-S20 can go at the end of Supplement 01 under a heading "Research proposals and backlog".
