# DRAFT — How templates fit SeqAddr (t661u)

**DRAFT. Not seated.** Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.

Rule (t661u, TF:40): "a child and functional part of the seqaddr design ... not a breakaway fork."

Every piece below reuses an existing design. If a row has no existing design to cite, it is marked `7` and is not built.

## 1. Piece by piece

| Template piece | Existing design it reuses | Rule cite |
|---|---|---|
| **Identity** | The page's full address (`DD.SS.BB.PPPP`) plus its title. Once given, the pairing is fixed forever. Titles may be reused | SEQ §1; R31 item 1; R34 item 3; R30 (links use address and title) |
| **The page itself** | A page with a stamp and at least one content face. A template has 00, 02, 04 and 05 at least | SEQ §5.2 |
| **Face 00** | Stamp (address, title, state, axioms, lineage), type, and a registry whose fields depend on the type. Locked fields (address, title, type) never change | R19; R25; R36; F00 §1-§3 |
| **Face 01** | Agents card: the template's goal and Done-when, for the model that works on the template page | SEQ §5.1 ("law"); KD §2 |
| **Face 02** | **The field cards.** "schema: model or compute: templates, formats, exact processes" | SEQ §5.1; SEQ §5.3 (cards) |
| **Face 03** | Menu, derived by wf from the cards | SEQ §5.1; KD §2 ("wf only") |
| **Face 04** | The why of each field, long form, for a person. One 04 card per 02 card, same key | SEQ §5.1, §5.4; R27 (only 04 must be human-readable) |
| **Face 05** | The template's own passes. The seated 05 is its live version. A change climbs 05.CC and reseats | SEQ §5.1 ("tasks ... as counters"); R22; R23; R24 |
| **Face 06** | Prime notes before each draft | KD §2, §5 step 1 |
| **Face 07** | Not used by templates (labs link by face 08 instead) | SEQ §5.1 ("reserved"); SEQ §11.1 rule 3 |
| **Face 08** | Links: which work pages use this template, both ways; the template's lab | SEQ §5.1 ("map"), §7 (a one-way link is invalid); axiom 8 |
| **Face 09 / log** | The page's log, one line per change, never rewritten. wf v0 keeps it as `log.jsonl` | R28; KD §3 |
| **Cards and keys** | A field is a card: a `##` heading, its key in title form, unique on the face, then `name: value` lines | SEQ §5.3 |
| **Card type** | The face default: `schema` on 02, `why` on 04. No new card type | SEQ §5.3 ("Card types are defined in the kernel") |
| **Page type** | A named type from the six. Default `workflow`. A `template` type is proposed only | SEQ §5.6; F00 §2 ("This draft invents no new types"); IDENTITY.md §3 |
| **What a type governs** | "required or forbidden faces, allowed page ranges, who may write" (SEQ:193). That is where a template's **allowed faces** and **page types** already belong | SEQ §5.6 |
| **Band** | A template page lives in a band with a NN00 register and an NN99 continuation, and work on NN01-NN98 | SEQ §6.1; SEQ §10.1 rules 4, 6; SPS §1; NN00T |
| **Meaning by hundreds, not thousands** | The thousands digit has no meaning of its own. Meaning sits at the hundreds, behind a NN00 sentinel | SPSN Note 4 |
| **Lifecycle** | draft > pack > open > return > review > closed; seat; reseat | KD §5; R22-R24 |
| **Views** | Every face file is printed from the log. A hand-edited view is refused | KD §3; t227u |
| **Authority** | Person grants (face 00 grant). Compute enforces. Model works within it | axiom 1; KD §4 |
| **Leads** | Every field names its owner lead. A lead is not authority | axiom 3 |
| **Use by a work page** | A written link on face 08 of both pages: the work page names the template page, and the template page lists the work page | axiom 8; R32 item 1; SEQ §7 |
| **Trial** | A template is promoted only after a hostile pass from another view | axiom 9; R2; R20 |

## 2. What the design does not add

- **No schema store.** The field list is the face 02 cards of the template page, and those are printed from its log (KD §3). No TOML, JSON or other file is authority.
- **No file format.** Cards use the SeqAddr card form (SEQ §5.3). wf v0 still stores faces as markdown views of `log.jsonl` (KD §3). That is today's page store, not a new one.
- **No id scheme.** A template is named by address plus title. A field is named by its card key on that page. Together they read as `<address>.02.<card-key>`, for example `90.50.10.NNNN.02.job-why`. That is SeqAddr's own card address, the `face-part` of the grammar (seqAddr.md §8), not a second pointer form. The card key is SeqAddr's too (SEQ §5.3: "The same key on two faces is the same card").
- **No new version store.** Versions are the template page's 05 line (R24). The kit's `templates/vN/` folders stay until migration and then become views (MIGRATION.md).
- **No new thousands meaning.** Q9 leaves the hundreds digit open and assigns no thousand (SPSN Note 4).

## 3. Where fields map

| Field lives as | When |
|---|---|
| a **face 02 card** on the template page | the definition of any field |
| a **face 04 card** on the template page, same key | the person-readable why of that field |
| a **face 00 registry entry** on the template page | the template's own registry: allowed faces, page types, template seat (IDENTITY.md §4) |
| a **value on the work page**, on the face its card names in `lands-on:` | every filled value: a return on 05.NN, a grant on 00, a stamp field on 00 |

Definition and value never share a place. A value is a log step on the work page. Filling a value never edits the template.
