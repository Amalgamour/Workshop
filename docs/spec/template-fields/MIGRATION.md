# DRAFT — Migration of today's kit templates

**DRAFT. Not seated.** Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.

## 1. What exists today (read on `returns` `fe81ba2f`)

| Version | Files | Picked when the pack's `templates` field is | Cite |
|---|---|---|---|
| v1 | `templates/v1/agents.txt`, `prompt.txt`, `return.txt` | missing or `"1"` | render.rs:20-22, :39 |
| v2 | `templates/agents.txt`, `prompt.txt`, `return.txt` (the root files; there is no `v2/` folder) | `"2"` | render.rs:14-17, :50 |
| v3 | `templates/v3/agents.txt`, `prompt.txt`, `builder.txt`, with the root `return.txt` | `"3"` | render.rs:25-28, :51 |
| **v4 (live)** | v3 agents and prompt, plus `templates/v4/return.txt` | `"4"` | render.rs:30, :32 (`TEMPLATE_VER = "4"`), :52 |
| v5 (candidate, not promoted) | `templates/v5/agents.txt`, `prompt.txt`, `return.txt` | not on `returns` | branch `grok3/wf-why-first-impl-2026-11-29` `2d288532`; pack 0404.05.03 |
| shared | `templates/pack.txt`, `close.txt` | every version | render.rs:14, :18 |

The files are compiled into wf (`include_str!`, render.rs:14-30). So the bytes are part of the binary, and every past pack is printed from them.

## 2. Rule: byte-for-byte until a migration pack

- **No byte of v1-v5 changes** in this lab, or in any pack before the migration pack (stop-if of this pack; TF Q2).
- **Why:**
  - Each closed pass recorded its pack, prompt and AGENTS hashes, and its `templates` version (KD §5; AGENTS.md connections).
  - Changing a template file would make an old printed view differ from its recorded hash. That rewrites the past (axiom 6) and breaks the trail (axiom 8).
- v4 stays live. v5 stays a candidate until its own trial and a person's yes (axiom 9; WFY §10).

## 3. How a later pack migrates (not done here)

1. **Seat the template page.** For example the return work template: a page in the templates band (Q9). Face 02 holds field cards that describe v4 exactly, face 04 holds their whys, and the seated 05 holds the v4 text as its first seat (R22, R23).
2. **Prove equality.** A test prints the return template from the page and compares it byte-for-byte with `templates/v4/return.txt`. If any byte differs, the seat is refused (axiom 9).
3. **Point wf at the page.** Only after that check passes may a later pack change render.rs to print v4 from the page. The `templates/vN/` files stay in the repo, unchanged, so old packs still print and verify.
4. **Record older versions as lineage.**
   - v1, v2 and v3 become **earlier steps** on the same page's 05 line, recorded by later packs as history. They are not seated over v4. The 05 line keeps the order v1, v2, v3, v4 (R24: "the older seated 05 stays in the line").
   - How a page records a version that existed before the page did is `7` (QUESTIONS.md Q14).
5. **v5, if promoted, is a reseat.** It climbs 05.CC on the same page from the v4 seat. It is tried, then reseated as an update (R24). It does not become a new folder.

## 4. After migration: one version store

- The template page's **05 line is the only version store** (R24). `templates/vN/` folders become frozen views of earlier seats. They are kept for old packs and never edited.
- A pack records which seat it was printed from (`template-seat`, compute-filled; WORKED-PACK.md). Today it records the `templates` field. Both name a version. Neither is a second store, because the seat points at the page's own 05.
- There is no parallel kit, no copy, and no sidecar (FORK-CHECK.md R4).
