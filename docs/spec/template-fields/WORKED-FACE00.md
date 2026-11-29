# DRAFT — Worked template: the face 00 registry

**DRAFT. Not seated.** Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.
Builds on TF §9.1, R19, R36 and F00.

## F9 stays open

**F9: the exact layout of face 00 is not settled** (F00:47, :475). This template defines **fields**, not layout. It does not choose front matter or a `## Registry` card. When F9 is ruled, the cards below map onto that layout. Until then, any printed layout is a view, and no layout is law.

## Identity (proposed)

- Address: `DD.SS.BB.?NNN` in the templates band, with the hundreds digit open (Q9). Title: `face 00 registry`.
- Type: `workflow`, with `is-template: yes` (Q10).
- allowed-faces: `00`. page-types: all six named types, each with its own extra cards (R19: "Each page type can have a different set of registry fields").

## Not a work template

A record template (`side: record`). It is filled when a page or band opens, not handed to a model.

## Cards (common)

| card key | owner | kind | data | locked (R36) | when | checks |
|---|---|---|---|---|---|---|
| `stamp-address` | compute | compute-filled | SeqAddr | locked | page open | matches the real address |
| `stamp-title` | person | person ruling | text | locked | page open | required on 1000+ pages; the pairing is then fixed (R31 item 1) |
| `stamp-type` | person | person ruling | choice: the six named types | locked | page open | a type outside the list is a finding (F00 §2) |
| `stamp-state` | person | person ruling | choice: `live`, `draft`, `retired` | open | open, retire | |
| `stamp-axioms` | person | person ruling | text | open | open | cite form only |
| `registry-faces` | compute | compute-filled | text | open | when a face changes | derived (F00 §3.1) |

## Cards by type (example: `band`)

| card key | page-types | owner | kind | data | when |
|---|---|---|---|---|---|
| `registry-contents` | `band` | compute | compute-filled | list of SeqAddr | band open, then when pages are added |
| `registry-lead` | `band` | person | person ruling | text, axiom-3 letters | band open |
| `registry-role` | `band` | person | person ruling | choice: N0 plan and docs, N4 dev, N7 labs, or TBD (SPS §2) | band open |
| `registry-default-type` | `band` | person | person ruling | choice | band open |

- The NN00 register template already splits "what the compute fills" from "what a Prime fills" (NN00T §2, §3). This template reuses that split card for card. It does not redo it.
- A compute-only field written by hand and not matching what the compute derives is a finding (F00 "Compute-only fields").
