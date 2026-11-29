# DRAFT — NN00 register template

**DRAFT.** Not seated. Not law.
For Matthew and Prima to read.
Pack P4. Branch `cloud/stage2-spec-kit-2026-11-29`.

Fields come from:
`docs/research/00-REGISTRY-FIELDS-2026-11-29.md` (DRAFT).

Why this template exists:
Note 1 (`docs/spec/STAGE-PAGE-SPACES-NOTES.md` lines 15-25).
The register is controlled by the compute.
A Prime can create a band for work.
Every band of this kind is created from templates.
Follow-up A (same file, lines 139-141).

Q2 cite (`docs/spec/STAGE-PAGE-SPACES.md` lines 15-16; `docs/plan/STAGE-PAGE-SPACES-FRAME.md` lines 20-22):
NN00 is the register of the work.

Both-way link:
This register points at NN01.
NN01 points back here.
See `docs/spec/templates/NN01-MASTER-TEMPLATE.md`.
Axiom 8.

---

## 1. What this page is

- Address form: `DD.SS.BB.NN00` (example Stage 2 N4: `90.50.10.1400`).
- Page type: `band`.
- Role: register / entry sentinel / door into the band (Note 2).
- Not a job page.
- Does not draft job packs on itself (`STAGE-PAGE-SPACES.md` §1.1).

---

## 2. What the compute fills (at band open)

Cite: Note 1; research file §3.3.

| Field | Value source |
| --- | --- |
| `address` | the NN00 page address |
| `type` | `band` |
| `state` | `live` (or `draft` if the open is still a draft — UNKNOWN which default) |
| `faces` | derived from faces present |
| `lineage` | derived from address |
| `master` | `DD.SS.BB.NN01` (same hundred) |
| `contents` | derived list of pages in `NN00-NN99` |
| `continues` | empty until NN99 has a target; then the next NN00 |
| `parent-registry` | book page `0000` (and up the shelf/desk chain) |
| `template` | path of this file |
| `band-state` | derived summary — UNKNOWN exact words |

The compute owns these writes.
A person does not hand-edit them as authority.

---

## 3. What a Prime fills when it opens a band

Cite: Note 1; Q2; research §3.3.

| Field | Prime sets |
| --- | --- |
| `title` | short band title (required for pages 1000+) |
| `role` | `plan-docs` (N0) / `dev` (N4) / `labs` (N7) / other TBD |
| `default-type` | usually `workflow` for an N4 band |
| `lead` | axiom-3 letters for the band default, e.g. `3MPC` |
| `axioms` | chain this band cites |

Prime may also name the first why for opening the band
(on the page notes or on NN01 — UNKNOWN which face holds that sentence).

---

## 4. Face 00 shape (proposal)

Plain ASCII (R4).
Stamp then one Registry card (`face00.md` §0; D396).

```
---
address: DD.SS.BB.NN00
title: <band-title>
type: band
state: live
axioms: <chain>
---

## Registry
role: <plan-docs|dev|labs|tbd>
default-type: workflow
lead: <3MPC or other>
master: DD.SS.BB.NN01
parent-registry: DD.SS.BB.0000
template: docs/spec/templates/NN00-REGISTER-TEMPLATE.md
contents: (compute fills)
continues: (compute fills when set)
band-state: (compute fills)
```

Derived views the compute may show (`:=`), not stored as authority:
`faces`, `lineage`.

---

## 5. Door and sentinel pair

Note 2 (`STAGE-PAGE-SPACES-NOTES.md` lines 33-40):

- NN00 is the door into the location.
- NN99 points to the continuation.
- The chain is NN00, then NN99, then the next NN00.

"Door" names the pair NN00 and NN99, not only this page
(`STAGE-PAGE-SPACES.md` §1.4).

---

## 6. Links

| Direction | Address | Why |
| --- | --- | --- |
| Out to master | NN01 | Q2 master authority, lead, frame |
| Out to continuation | NN99 | Note 2 |
| Up to parent registry | book `0000` (then shelf, desk) | Note 2 nesting |
| Back from NN01 | this NN00 | axiom 8 |

---

## 7. Stage 1 note

Stage 1 keeps `0400` as register (and Q2 fallback for master).
`0401` and `0402` are used and must not be reused
(`PROJECT-MANAGEMENT-DESIGN-FRAME.md` near line 38;
`STAGE-PAGE-SPACES.md` §6).
Do not retrofit Stage 1 in this draft.

---

## 8. Open / UNKNOWN

1. Default `state` at first open — UNKNOWN.
2. Where the open-why sentence lives — UNKNOWN.
3. Exact `band-state` words — UNKNOWN.
4. Job range inside the band — proposed `NN02-NN98` for Matthew; not seated
   (`STAGE-PAGE-SPACES-NOTES.md` Prima note 1; pack Context).

End of draft.
