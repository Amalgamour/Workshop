# DRAFT — Template fields: the full design

**DRAFT. Not seated. Not law.** Lab 90.50.10.0706.05.03. Builder: Claude. Checker: Grok-Check.
Start: `67726e03` on `prima/build`. Nothing here is promoted until another view tries to break it and Matthew says yes (axiom 9).

## Purpose (t662u)

Matthew's words (TF:20):

> Our templates should be very strong in time. It's the main work the compute will do. When a model has a task or work its to be doing. Templates of how work should be able to be handed so it know what it needs to hand back so it can do the work correctly.

- A template is the compute's **main way of handing work to a model**.
- Every work template is a **pair**: a **hand-out** (instructions, inputs, authority, Done-when) and a **hand-back** (the exact fields to return, their data kinds, and the checks the compute runs). See HAND-OUT-HAND-BACK.md.
- **Strong in time** means a template grows by lineage on face 05 (climb 05.CC, seat, reseat). It is never rewritten (R24; axiom 6).

## Governing rule (t661u)

Matthew's words (TF:40):

> It needs to work as a child and functional part of the seqaddr design working with the concept as a whole, not a breakaway fork.

- **A template is a SeqAddr page.** A field is a **card** on that page. Neither one is a new kind of object.
- There is no separate store, no file format, and no id scheme outside SeqAddr. See SEQADDR-FIT.md and FORK-CHECK.md.

## 0. Cite keys (used in every file in this folder)

| Key | Source | Pin |
|---|---|---|
| TF | `docs/spec/drafts/TEMPLATE-FIELDS.md` | `prima/build` `67726e03` |
| WFY | `docs/spec/WF-WHY-FIRST.md` | `origin/cloud/wf-why-first` `41049da9` |
| SEQ | `docs/spec/seqAddr.md` | `67726e03` |
| DR | `docs/spec/DIRECTOR-RULINGS.md` (R-numbers) | `67726e03` |
| F00 | `docs/spec/face00.md` | `67726e03` |
| SPS / SPSN | `docs/spec/STAGE-PAGE-SPACES.md` v2 and `STAGE-PAGE-SPACES-NOTES.md` | `67726e03` |
| NN00T | `docs/spec/templates/NN00-REGISTER-TEMPLATE.md` | `67726e03` |
| AX | `docs/spec/Axioms.md` (and kit `docs/AXIOMS.md`, same nine, hash `552014964d27`) | `67726e03`; `returns` |
| KD | kit `docs/DESIGN.md` (hash `46be27fa22a7`) | `origin/returns` `fe81ba2f` |
| render.rs, cmd.rs | kit `src/render.rs`, `src/cmd.rs` | `origin/returns` `fe81ba2f` |
| v4 / v5 | `templates/v4/return.txt` / `templates/v5/return.txt` | `returns` `fe81ba2f` / `grok3/wf-why-first-impl-2026-11-29` `2d288532` |

## 1. The design in one page

1. **Template = page.** A template has a full SeqAddr address and a title. The pairing is fixed forever (R31 item 1). Titles may be reused (R34 item 3). It has faces, a face 00 stamp and registry (R19, R36), a log (R28; KD §3), and the normal wf pass life (KD §5). → IDENTITY.md, SEQADDR-FIT.md.
2. **Field = card.**
   - Each field definition is a SeqAddr card on the template page's **face 02** (SEQ §5.1: "schema ... templates, formats, exact processes"; SEQ §5.3: a card is a `##` heading, then `name: value` field lines).
   - Its key is the card key, the heading in title form, unique on the face (SEQ §5.3). It is not a homemade id.
   - Each card has a face 04 twin with the same key, explaining the field for a person (SEQ §5.4).
3. **Definition and value are kept apart.**
   - The template page holds the field **definitions**.
   - A work page holds the field **values**, on the face the card names (for example a return on the work page's 05.NN).
   - A value is a log step on the work page. It is never an edit of the template. → KINDS.md.
4. **Every field names an owner lead** (person, model or compute; axiom 3). It also names who may fill it, when, its data kind, and its checks. The compute checks shape. It never grades a why (WFY Q5). → KINDS.md.
5. **Hand-out, then hand-back.** A work template's cards each say `side: hand-out` or `side: hand-back`. The compute shows the hand-out first (t662u). → HAND-OUT-HAND-BACK.md, PRESENT.md.
6. **Showing a template = opening its page.** Any later command is only a view, under construction (t643u). Today's printed PACK, PROMPT and RETURN-TEMPLATE stay views (KD §3). → PRESENT.md.
7. **Versions = lineage on 05.**
   - The template's live form is its seated 05 (R22, R23). A change climbs 05.CC and reseats (R24).
   - Kit files v1-v5 stay byte-for-byte until a later migration pack. v4 is live (render.rs:32). v5 is a candidate. → MIGRATION.md.
8. **Where template pages live.** In a band of the same book. The hundreds digit stays open (Q9). The page type stays a named type, `workflow`, until a `template` type is seated (Q10). → IDENTITY.md, QUESTIONS.md.
9. **Worked templates:** return, pack, grant, face 00 → WORKED-*.md.
10. **How it gets built:** future wf packs only. None is issued here. → IMPLEMENTATION.md.

## 2. What changed from TF (the draft this lab started from)

| TF | This design | Why |
|---|---|---|
| A field is "a card key or registry key on a named face" (TF §4), with a `face` column naming 05, 00 or 01 | The field **definition** is a face 02 card on the template page. Its `lands-on:` line names the face on the **work** page where the value goes | TF mixed up where the definition lives with where the value lands. SEQ §5.1 already names 02 as the schema face for templates |
| Dotted keys like `job.why`, `stamp.address` (TF §8-9) | Card keys in SeqAddr form: `job-why`, `stamp-address` (SEQ §5.3, heading in title form) | A dotted key syntax would be a second key grammar beside SeqAddr cards. See FORK-CHECK.md R5 |
| Page type "likely `workflow` or `system`" (TF §3) | `workflow` only, until a type is seated | R34 freezes system pages once linked (faces 00-04). That would block reseating a template |
| Face 09 "planned name for the log" (TF §1) | Kept, with the clash named. R28 says 09 is the log; SEQ §5.1 still says 09 is "reserved, unassigned" | DR header: rulings govern over older spec wording. It is listed as QUESTIONS.md Q12 |

Everything else in TF stands: purpose, rule, kinds, data kinds, checks, examples, Q1-Q10.

## 3. Tensions named, not settled

- **Two face tables.** SEQ §5.1 says 02 is schema, 07 is reserved, 09 is reserved. KD §2 says 02 is pseudo code and 07 is labs. This design uses SEQ's meaning for 02, because SeqAddr is the geometry (`docs/spec/AGENTS.md` "Fractal Design"). The wf face table is a child of it. → Q11.
- **Face 00 layout** is still open (F00 F9; F00:47). WORKED-FACE00.md keeps F9 visible.
- **Templates band digit** is TBD (SPS §2; Q9).

## 4. Files in this folder

| File | Job |
|---|---|
| HAND-OUT-HAND-BACK.md | w03: purpose and the pair, worked on a pack and a return |
| SEQADDR-FIT.md | w04: each piece, and the SeqAddr design it reuses |
| FORK-CHECK.md | w05: the fork-risk check of this whole folder and TF |
| IDENTITY.md | w06: address plus title, allowed faces, page types; Q9 and Q10 defaults |
| KINDS.md | w07: field kinds, owners, data kinds, checks |
| PRESENT.md | w08: how the compute shows a template to each lead |
| MIGRATION.md | w09: v1-v5 stay; lineage after migration |
| WORKED-RETURN.md, WORKED-PACK.md, WORKED-GRANT.md, WORKED-FACE00.md | w10 |
| IMPLEMENTATION.md | w11: future packs (not issued) |
| QUESTIONS.md | w12: Q1-Q10 kept, plus new ones |
