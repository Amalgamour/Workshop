# Writer X — Race 2 Round 1 feedback

**Instructions:** `Redraft Core Design - Draft 02 - Public.md` @ 8578663 (via `git show` only).  
**Deliverables:** `draft/FAP-draft-02-working.md`, `draft/FAP-draft-02.md`.

## Were the instructions clear?

**Yes, materially clearer than race 1.** §1b hand steps, RS02 placement (“after the whole paragraph, table row, or section—never inside a sentence or cell”), RS05/RS06 two-file hand-off, and explicit note kinds (**move**, **renumber**, **replace**) matched what I needed without guessing whether passage markers were mandatory.

Still had to interpret a few items:

- **Note `id` format:** Round notes use `R1-01`; the design example uses `R003`. I kept the pack ids and treated them as unique in the draft folder.
- **`replace-whole` vs `replace`:** R1-10 is labeled `replace-whole` in the pack; Draft 02 lists kind `replace`. I used `replace` in struck blocks and replaced the whole Clerk subsection as instructed.
- **Renumber scope (R1-13):** “Update every in-text reference to those section numbers” — the base draft has almost no prose citations of §15–§19, only headings and `### 16.x` failure labels. I renumbered headings and failure subheads; I did not invent cross-refs that were not in draft-01.
- **Table-row notes:** RS02 allows a note “after the whole table row.” For three cell edits in one table, putting three multiline blocks between rows would break Markdown tables in the working file. I integrated all three cell changes, then placed three struck notes immediately after the `09` Archive row (still before the impersonation bullet list).

## Were they useful?

**Helpful**

- Copy-first + integrate/strike prevented rewriting the ~6k-word paper from memory.
- RS05 checklist (note-free, single-line table rows, list continuity) caught a real defect I introduced (see below).
- Round brief fields (**anchor**, **done when**, **scope**) made placement auditable; structural round goal in §1c matched the note pack.
- Keeping **working** and **clean** separate made it obvious what readers get vs what reviewers audit.

**Overhead / friction**

- The public page is long; for a hand-only race, the shelved CLI appendix and Clay benchmark §6 are skimmable but add scroll before §1b.
- Composing six large **add** sections (4.1, 5.1, 10.1, new §15, Clerk replace, tests) in one sitting is heavy; the process does not say whether to draft new prose in a scratch buffer then integrate once (I integrated directly).
- **R1-12** asks for a practice table including **P11** while **R1-14** adds P11 later in Theory Propositions—I treated the table row as retrospective labeling and added the formal P11 block at R1-14.

## What was confusing or slowed you down?

1. **Order dependency:** R1-12 (insert §15) and R1-13 (renumber) must precede notes that anchor on “§16 / §17 after renumber.” The pack order is mostly fine, but I reordered mentally (e.g. R1-18 before renumber because it anchors on §7).
2. **Practice-evidence content:** R1-12 names specific incidents (WANT/NEED → `A+tooth`, hostile packs, lock refusal) that are not spelled out in draft-01. I wrote careful **preliminary** mappings without inventing detailed logs—slightly slower because I had to keep claims obviously non-falsifying.
3. **RS05 repair:** R1-07 inserted a sentence after the first sentence of a long paragraph and left the struck note between sentences in working; stripping notes split “validated.” / “It tells…” across lines in the first clean pass. I fixed that in `FAP-draft-02.md` with a single-paragraph merge during the final-read gate.

## What would you change?

1. **One-line rule for edits inside multi-sentence paragraphs:** “When the anchor is a substring, edit the **full paragraph** as one unit before striking the note” (would have blocked my R1-07 line break).
2. **Table edits:** “For multiple notes on one Markdown table, place struck notes **after the closing row of the table**, in note-id order, without rows between note blocks.”
3. **Round brief pointer:** Link or repeat RS05 in the writer brief so the final read is unavoidable without opening the full core design.

## Were any notes unclear? How resolved?

| Note | Issue | Resolution |
| --- | --- | --- |
| R1-12 | Practice table references P11 before R1-14 defines it | Table uses P11 as claim label; formal ### P11 added at R1-14 |
| R1-10 | `replace-whole` vs design kind `replace` | Treated as full subsection **replace**; removed both anchored Clerk sentences entirely |
| R1-08 | Anchor is table row `09` but instruction says insert §4.1 after type-firewall bullets | Used instruction scope: subsection after impersonation bullets, before §5 `---` |
| R1-13 | Sparse in-text section references in base | Renumbered all `## 15–19` and `### 16.x` → `### 17.x` only |

**Skipped notes:** none (19/19 struck).

Model: Cursor (writer X)