# DRAFT — Open questions

**DRAFT. Not seated. No default here is a ruling** until Matthew says so. Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.

## Kept from TF §12 (Q1-Q10)

| # | Question | Proposed default | Why | Change from TF |
|---|---|---|---|---|
| Q1 | Where do field records live? | As **face 02 cards** on the template page, with face 04 whys and registry entries on face 00. No sidecar file is authority | t661u; SEQ §5.1 names 02 for templates; SEQ §5.3 cards | narrowed: TF said "keys on named faces"; this names face 02 |
| Q2 | How do v4 and v5 kit files relate to template pages? | Byte-for-byte until a migration pack. Then the page is the source and the files are frozen views. Lineage is 05.CC (R24) | axiom 6; MIGRATION.md | none |
| Q3 | Who may change a template page? | Only a wf-issued pack on that page, closed after a trial, then a person's yes. A change is a new 05 step | t227u; R24; R31 | none |
| Q4 | Should `wf return` fill compute-owned SHAs and times, and refuse typed values there? | Yes, including `pack` | ends the SHA chase (TF §5); `pack` is already compared with the hash (cmd.rs `parse_return`) | adds `pack` |
| Q5 | Is a new `wf show-template` needed? | Not as a new object. A later view command only (PRESENT.md) | t661u; t643u | none |
| Q6 | What is seated first? | The design, then the return work template, then grants, then face 00 | v5 in flight; F9 open | none |
| Q7 | May a model propose a value for a person-owned field? | Yes, only in a question-to-lead card | axioms 1 and 3 | none |
| Q8 | Which clock zone is stamped? | America/Toronto, zone named | standing rule (TF Q8) | none |
| Q9 | Where do template pages live? | A templates band in the same book, with the **hundreds digit left open**. No new thousand | t661u; SPS §2 (only N0, N4 and N7 named); SPSN Note 4 | none; Q13 adds the 0050-0099 option |
| Q10 | Is `template` a new page type? | Not yet. Use **`workflow`** with `is-template: yes` | R34 freezes system pages once linked, which blocks reseats; F00 §2 invents no types | narrowed: TF allowed `system` |

## New questions

| # | Question | Proposed default | Why |
|---|---|---|---|
| Q11 | Two face tables differ. SEQ §5.1 has 02 schema, 07 reserved, 09 reserved. KD §2 has 02 pseudo code, 07 labs. Which governs a template page's face 02? | SEQ §5.1: face 02 holds the field cards | SeqAddr is the geometry (`docs/spec/AGENTS.md`). The wf table is its child (axiom 2). "Pseudo code" and "exact processes" are close in meaning |
| Q12 | SEQ §5.1 says face 09 is "reserved, unassigned". R28 says 09 is the log. Should SEQ get a versioned note? | Yes, a versioned note in the style of SEQ §10 and §11. Not done here | DR header: rulings govern over older spec wording. A note keeps lineage (axiom 6) |
| Q13 | Could template pages sit in `0050-0099` ("mostly in the kernel or templates", SEQ §6)? | No, not while t413u rule 3 says 0020-0099 are never job work | templates grow by passes (05.CC). That is job work (SEQ §10.1 rule 3) |
| Q14 | How does a page record a version (v1-v3) that existed before the page? | A later pack records each one as an earlier lineage step, with its file path and hash. It is not seated | R24; axiom 6. The exact log kind is `7` |
| Q15 | Should the pack template check that `branch` can be pushed? | Yes, as a compute check at pack | 05.01 of this page named an unpushable `claude/...` branch and was withdrawn unclaimed (PACK.md overview) |
| Q16 | Should `side: record` exist beside `hand-out` and `hand-back`, for templates that hand nothing to a model (grant, face 00)? | Yes | t662u's pair applies to **work** templates. Grant and registry templates are records (WORKED-GRANT.md, WORKED-FACE00.md) |
