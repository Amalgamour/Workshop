# Outline — SeqAddr paper (draft 01)

Target: ~3,200 words clean. Audience: reader who needs the addressing scheme, not implementation proof.

## 1. Introduction (~350 words)

- Problem: distributed work needs stable location, type, and state without one global rewrite.
- SeqAddr as Workshop page addressing: multi-face pages under `DD.SS.BB.PPPP`.
- Scope: spec-level description; design-plan storage ideas labeled as proposals.
- Sources: eight pinned files (see research-notes).

## 2. What a addressed page is (~400 words)

- One logical page, many faces (agents, compute, users).
- Relation to axioms: cite carries concept; address is lineage written down (axiom 6, 8).
- Contrast with “rename the file and hope.”

## 3. The address grammar (~550 words)

- Five axes + optional counter; reserved `00` and `99`.
- Owner rule and identity pages `0000`.
- Reading: page anchor, inference, leading dot, short vs full form.
- Finding chain to kernel; elevation when missing.
- Formal grammar summary (high level, from seqAddr §8).

## 4. Titles, tails, and workflow state (~350 words)

- Titles as labels; stamp truth; card keys vs titles.
- Tails on pages/faces/counters; counters carry pack/open/return workflow.

## 5. Faces and cards (~500 words)

- Table of face roles 00–08 (and reserved).
- Minimum face set; cards, types, 04 explanation pairing.
- Face 05: counters vs seat; face 06 notes board.
- Counted faces and boards `FF.00`.

## 6. Books, bands, and kernel layout (~400 words)

- Page ranges `0000–0999` template vs `1000+` user space.
- Bands `NDNN`, heads, continuation `PP99`.
- Dictionary page reference (0012) brief.

## 7. Continuation, pointers, and links (~300 words)

- `99` at each level; face 08; bidirectional links.
- Overflow rules (counters, bands).

## 8. How addresses meet files (~450 words)

- `.seq` file: one page, registry-first, derived lines, import as proposal (seqpage, SEQ-GUIDE).
- Face 00 stamp/registry (face00 draft).
- Kernel `.md` filenames with embedded titles (KERNEL-FILE-TITLES).
- SEQ-FILE-PLAN plain summary: small-file store vs export (explicitly draft plan).

## 9. Work placement notes (versioned) (~300 words)

- seqAddr §10–11 versioned notes: work bands, lab band, linking labs to work pages.
- Frame as Director-step additions atop unchanged earlier lines.

## 10. Open edges (~200 words)

- seqAddr §9 not designed; draft/`9`/`7` status on specs and plan.
- What readers should not assume (kernel lock, finished compute enforcement).

## Closing (~100 words)

- SeqAddr as grammar of containment: where, what face, what state, what links—before promotion and judgment.