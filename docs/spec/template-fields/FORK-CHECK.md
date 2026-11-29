# DRAFT — Fork-risk check (t661u)

**DRAFT. Not seated.** Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.
Read: every file in `docs/spec/template-fields/` as written in this pack, and TF at `67726e03`.
I looked for five kinds of fork: a sidecar store, a homemade id scheme, a new object type, a version store besides 05.CC, and a new thousands meaning. I also looked for anything else that would sit beside SeqAddr instead of inside it.

This check was made by the builder. It is not proof (axiom 9). Grok-Check, or another view, should try to break it.

| # | Risk | Where | Why it would fork | Fix | State |
|---|---|---|---|---|---|
| R1 | **Sidecar field list** (TOML or JSON beside the template, hashed as the store) | TF first draft `6e834364` (TF §1 fork 1) | A second store of fields outside the page and its log | Fields are face 02 cards on the template page (SEQADDR-FIT.md §1) | fixed in TF; none in this folder |
| R2 | **Homemade short id** (`job.why`) as identity | TF first draft (TF §1 fork 2) | An id scheme beside SeqAddr | Template id = address plus title (R31); field = `<address>.02.<card-key>`, the seqAddr.md §8 card address (IDENTITY.md §1) | fixed in TF; none here |
| R3 | **`wf show-template` opens a new object** | TF first draft (TF §1 fork 3) | A new object type | Showing = opening the page; any command is a view (PRESENT.md) | fixed in TF; none here |
| R4 | **v1-v5 kit as the long-term version system** | TF first draft (TF §1 fork 4) | A second version store beside 05.CC | Files frozen; 05 line is the only store after migration (MIGRATION.md §4) | fixed in TF; none here |
| R5 | **Dotted keys** `job.why`, `stamp.address`, `changed.files` used as field keys | TF §8-§9 (still in the corrected draft) | A key grammar that is not SeqAddr's card key (heading in title form, SEQ §5.3). Two key grammars would drift (axiom 2) | Card keys in SEQ form: `job-why`, `stamp-address`, `changed-files` (KINDS.md §1; WORKED-*.md) | **found in TF, fixed in this design** |
| R6 | **Definition and value on the same "face" column** | TF §4 `face` column (05, 00, 01) | Unclear whether the template page or the work page holds the field. That invites a copy of definitions onto every work page, a hidden second store | The definition is on template face 02. The value lands on the work page at `lands-on:` (SEQADDR-FIT.md §3) | **found in TF, fixed** |
| R7 | **A new card type** `field` | my first idea for KINDS.md | Card types are kernel cards (SEQ §5.3). Inventing one is a new object type | Use face 02's default card type `schema`; no `type:` line (KINDS.md §1) | **found in my draft, fixed before writing** |
| R8 | **Page type `system`** for templates | TF §3 ("likely `workflow` or `system`") | Not a fork, but R34 freezes system faces 00-04 once linked. That would force template changes onto new pages: a parallel line instead of 05 lineage | `workflow` until a type is ruled (IDENTITY.md §6) | **narrowed** |
| R9 | **`template-seat` on a pack** as a second version record | WORKED-PACK.md | It could read as a version store | It is a compute-filled pointer to the template page's own 05 counter. It holds no template text (MIGRATION.md §4) | none: a pointer, not a store (axiom 8) |
| R10 | **Field lines** (`side`, `owner`, `kind`, `lands-on`...) as a new format | KINDS.md §1 | Could look like a schema language | They are SeqAddr `name: value` field lines on a card (SEQ §5.3). The names are proposals for the kernel to seat | none: SeqAddr form; names `7` |
| R11 | **New thousands meaning** for a templates band | Q9 | Meaning must sit at the hundreds (SPSN Note 4) | Q9 leaves the hundreds digit open and names no thousand | none found |
| R12 | **`0050-0099` as the templates home** | SEQ §6 hint | Would put job work on system-only pages (SEQ §10.1 rule 3) | Not chosen; Q13 | none: raised, not used |
| R13 | **Printed PACK, PROMPT and RETURN-TEMPLATE as a source** | PRESENT.md | A second source of truth | They stay views (KD §3) | none found |
| R14 | **`side: record`** as a new kind | QUESTIONS.md Q16 | Could split templates into two systems | It is a value on the same `side` line, on the same card, on the same page | none: one shape (axiom 2) |
| R15 | **Space-separated field pointer**: the template address, the face number and the card key written with spaces between them | IDENTITY.md §1, SEQADDR-FIT.md §2 and R2 of this table, as written in 05.03 (found in the 05.03 check, catch 46) | A second pointer grammar beside SeqAddr's own card address (seqAddr.md §8 `face-part`). Two forms for one address would drift (axioms 2 and 8; t661u) | The dotted form `<address>.02.<card-key>`, citing seqAddr.md §8 (IDENTITY.md §1; SEQADDR-FIT.md §2; R2) | **found in my 05.03 design, fixed in 05.04** |

## Result

- **No sidecar store, no homemade id scheme, no new object type, no second version store, no new thousands meaning** remains in this design.
- Two fork risks still in TF (R5, R6) are fixed here. TF is not edited (axiom 6; outside the grant).
- One risk from my own draft (R7) was fixed before it was written.
- Nothing was declined.
