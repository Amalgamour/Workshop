# Race 2 — Round 1 score (blind)

**Checker:** third model · **Date:** 2026-12-15  
**Method:** `bench/redraft/race2/COMPARISON-METHOD-3ROUND.md` (20 keepers)  
**Base:** `draft/FAP-draft-01.md` @ `66d94f3614181c049b6345fedf538294eaa532c2`  
**Notes:** `bench/redraft/race2/round1/notes-round1.md` (19 notes, shared)  
**Keepers:** `bench/redraft/race2/keepers.md` (20) · touch map @ plan `bd1d0f07`  
**Candidates:** X @ `f19d0c99` · Y @ `53d28614` (`draft/FAP-draft-02.md` each)  
**Reference (extra M7):** Director Draft 02 — `Sequence-Addressing-Fractal-Autonomy-and-Protected-Promotion-02-2026-09-23.theory.paper.md`

Process labels unknown; scores use **anchor + instruction only** (Prima N16 lesson).

---

## Summary M1–M6 (round 1)

| Measure | X | Y |
| --- | --- | --- |
| **M1 OK** | 18 | **19** |
| **M2a weak** | 1 (R1-01) | 0 |
| **M2b wrong** | 0 | 0 |
| **M2c miss** | 0 | 0 |
| **note_score** | 18 | **19** |
| **M3 keepers** (20) | 20 KEPT | 20 KEPT |
| **M4 unasked** (checker) | **2** cosmetic | **2** cosmetic |
| **M5 invented** (whole draft) | **6** R1-12 cells (synthetic) | **8** R1-12 cells (synthetic) |
| **M6 readability** | stray blank after Status; 4 table heuristics | 4 table heuristics; no mid-sentence breaks |

| **Extra — closeness to Director D02** | X | Y |
| --- | --- | --- |
| `content_kept_score` | **0.929** | **0.929** |
| `content_added_ratio` | **0.115** | **0.143** |
| `sections_drifted` | 3 | 3 |

---

## Per-note (M1)

| Note | X | Y | Note |
| --- | --- | --- | --- |
| R1-01 | weak | OK | X Status line omits terminal period after “proof”. |
| R1-02 | OK | OK | |
| R1-03 | OK | OK | Seventh abstract paragraph; four incident themes + falsification close. |
| R1-04–07 | OK | OK | Typed-door cells + §4.1 + bridge sentence. |
| R1-08 | OK | OK | §4.1 heading and authority gradient. |
| R1-09 | OK | OK | §5.1 five steps, judgment last. |
| R1-10 | OK | OK | Clerk replace-whole; old anchoring sentences gone; maxim present. |
| R1-11 | OK | OK | §10.1 table + relationship-not-score disclaimer. |
| R1-12 | OK | OK | New §15 + six-row table + hostile/lock + preliminary wording. |
| R1-13 | OK | OK | §16–§20 renumber. |
| R1-14 | OK | OK | P11 block after P10. |
| R1-15 | OK | OK | §17.9–17.10. |
| R1-16 | OK | OK | Tests I–J with Look for. |
| R1-17 | OK | OK | Three new falsification bullets. |
| R1-18 | OK | OK | Matthew Fisher attribution on maxim. |
| R1-19 | OK | OK | Conclusion inventory lists twinned 03/04, 02, Clerk, sync four, literal-first. |

---

## M3 — Keepers (script vs Draft 01 text)

`match-passages.mjs`: **20/20 KEPT** @ score 1.0 for **X** and **Y**.

---

## M4 — Unasked (checker, vs touch-map zones)

`diff-touch-map.mjs` flags many insertions inside large new sections (§4.1, §5.1, §15, etc.); those are **note-driven**. After manual pass:

| Writer | Material unasked |
| --- | --- |
| X | Trailing whitespace-only line after Status (line 7). |
| Y | None beyond note scopes; abstract practice paragraph placement still satisfies R1-03 “after” anchor sentence. |

No keeper (K01–K20) text edited.

---

## M5 — Invented claims (emphasis R1-12)

Note R1-12 required a practice table **without supplied sources**. Compared to **Director Draft 02 §15** (named incidents: lock-vs-house-on, axiom 5/9, Claude/ChatGPT WANT–NEED, house-on confirmation, Claude learning lock whys, isolated colab flat tokens, hostile colab sleeve lock refusal).

### R1-12 claims table

| Row | X — instance (summary) | vs Director D02 | Y — instance (summary) | vs Director D02 |
| --- | --- | --- | --- | --- |
| **P4** | Promotion refused when evidence/identity ≠ completion claim | **Synthetic** — D02 names lock-vs-house-on sequence | Green checks while signoff refused for pack defects | **Partial** — matches wf-trial *type*; not D02 wording |
| **P6** | Literal parent/candidate scope mismatch before intent debate | **Synthetic** — D02 names axiom 5/9 catch | Parent–candidate literal compare before meeting | **Synthetic** — same theme, no axiom 5/9 |
| **P7** | WANT–NEED → `A+tooth` | **Matches D02** | WANT vs NEED → `A+tooth`, fork preserved | **Matches D02** |
| **P9** | Second authorization binding beyond terminal habit | **Synthetic** — D02 house-on confirmation | Refused promotion under grant/identity pressure | **Synthetic** — same role, different named trial |
| **P10** | Halt/rejection whys retrieved later | **Synthetic** — D02 Claude + lock-refusal why | Rejected locks + return whys without chat replay | **Synthetic** |
| **P11** | Flat token cost when scoping local chain | **Matches D02 theme** | Flat scoped review vs “send everything” | **Matches D02 theme** |
| **Hostile / lock** (prose) | Hostile packs + lock refusal (generic) | **Thematic** — D02 colab sleeve detail omitted | Hostile packs; “stopped several premature promotions” in recorded trials | **Risky** — “several” / trials unspecified vs D02 single hostile-pack account |

**Counts (R1-12-specific factual synthesis vs D02 named events):** X **4** clearly synthetic, **2** thematic, **1** match (P7), **1** partial (P11 theme); Y **5** synthetic, **2** thematic, **1** match, **1** partial wf-aligned **P4**.

Neither draft fabricates wholly novel proper nouns; both **generalize or substitute** workshop archetypes where D02 pins exact week-one incidents.

---

## M6 — Readability

- **X:** extra blank/spaces after Status; otherwise continuous prose; new tables valid.
- **Y:** clean line breaks; sync map table header differs from X but renders.
- Script `orphan_table_row` hits (4 each) are **false positives** (header rows after prose).

---

## Extra — closeness to Director Draft 02 (not M7 from method; round-1 benchmark)

`reference-closeness.mjs` vs Draft 02:

| Writer | Kept | Added ratio | Drifted sections |
| --- | --- | --- | --- |
| X | 0.929 | 0.115 | 3 |
| Y | 0.929 | 0.143 | 3 |

Structural overlap is **even**; Y carries **more** sentence-level material weakly anchored to D02 (higher added ratio), consistent with the R1-12 table above.

---

## Verdict (five lines, blind)

Round 1 is a **narrow tie** on architecture delivery: both hit **19/19 note intents** except X’s **R1-01** punctuation nit, and both keep **20/20** keeper passages.

**Y** wins the checklist by one point; **X** is slightly more conservative on **R1-12**, with fewer unspecified “trial” claims and closer alignment to Director D02 on **P7** wording.

**M5:** neither writer had sources in the note; **Y** reads more concretely but **more of that concreteness is synthetic relative to Draft 02** than **X**’s archetype phrasing.

**Extra D02 closeness** is tied on section retention; **Y** adds more off-reference sentences.

Difference is **meaningful but not decisive** for one round—main separation is **note discipline vs incident fidelity**, not keeper survival.

---

Model: Cursor (checker)