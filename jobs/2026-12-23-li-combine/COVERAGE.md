# COVERAGE — LI v2.1 combine

**Clean artifact:** `Layered Intelligence Core Design v2.1.html`  
**Parent A:** `792daf2b632f7e8bb2f246df3c24d9f563ba6bc3` → `jobs/2026-12-16-li-update/Layered Intelligence Core Design v2.html`  
**Parent B:** `9c56d30d5fb4533e1dd5b9a04673501c2d87d413` → `docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html` (v1.3)  
**B vs v1.2 diff:** `redraft-trail/v1.2-v1.3.diff` (script: `diff -u` on `prima/build` archive vs seated file)

## Parent A — section / artifact coverage

| ID | Parent A unit | v2.1 location |
| --- | --- | --- |
| HDR | Header eyebrow, title, lead (Workshop-wide) | Header (v2.1 label + status updated) |
| TBL-A | Titleblock spans | Titleblock (dates/status updated) |
| §0 | *(absent in A)* | **§0** added from B + rulings (see B table) |
| §1-SVG | Guided-loop matrix SVG | §1 figure (unchanged structure; labels already L0–L4 in A) |
| §1-FIG | Figcaption | §1 figcaption |
| CLAY | CLAY · Center card | §1 (authority sentence retained) |
| LI-P1 | Five levels summary | §1 LI-P1 (merged B closeout/Clerk lines) |
| LI-P1-TBL | Director L0–L4 \| Paper L1–L5 table | §1 migration table |
| LI-P0 | AUTHORITY card | §1 LI-P0 |
| LI-P3 | ROUTING card | §1 LI-P3 |
| LI-P6 | ROLES table | §1 LI-P6 table |
| §2 | Search/guardian screen + paras | §2 (Parent A guardian-at-L3 wording) |
| §3 | LI-D1…LI-D4 | §3 |
| §4 | Accumulation para + LI-P4 + LI-P2 | §4 |
| §5 | LI-O1…LI-O7 | §5 |
| §6 | C-LI1…C-LI8 | §6 |
| §7 | LI-LAB-01…05 + Supp 02 advisory | §7 |
| §8-old | LI-Q1…LI-Q3 open | §10 LI-Q2–Q3 only; LI-Q1 → §9 LI-R1 |
| §9-old | Change record table | §11 (+ merge rows) |
| §10-old | Changes by version | §12 (+ v2.1 + v1.3 entries) |
| SUP-01 | Supplement 01 (external) | Lineage cited in §12 v2 private; not duplicated in HTML |
| SUP-02 | Supplement 02 advisory | §7 backlog para; LI-Q3 |
| REMOVED | REMOVED-PASSAGES.md (external) | No re-removal; A text kept unless B/ruling superseded |

## Parent B (v1.2→v1.3 diff) — each change

| Diff / changelog item | v2.1 location or disposition |
| --- | --- |
| Eyebrow v1.3 seated | **Not copied** — v2.1 uses combined-draft status (A process) |
| Lead `L0`–`L4` code spans | Lead already had L0–L4 (A); no change |
| Status seated 2026-12-23 | **Not copied** — combined draft for Checker |
| New **§0 level-scale** fixnote + climb rule | **§0** (SLM/guardian text from Dec 16, not B search-only L3) |
| Eyebrow §1 “L0–L4 in ws” | §1 eyebrow kept “Five levels (L0–L4)” + Workshop-wide |
| SVG label remap L5→L0 … L1→L4 | **Already in Parent A** SVG |
| Figcaption level descriptions | §1 figcaption (A wording + LI-P3 reorder note) |
| LI-P1 done card + seated scale text | **§1 LI-P1** (merged; SLM scope from A) |
| §2 pre L3/L4/L2 guardian annotations | **Rejected** — R6; see OPEN-CONFLICTS |
| Clay L0/L3/L2/L4 guardian sentence | **§2** kept A clay + L3 guardian + L4 hash |
| LI-P2 failure mode level arrows | Already L0–L4 in A |
| LI-O1–O7 level number refresh | **§5** already L0–L4 in A; LI-O2 keeps A SLM guardian |
| C-LI1 L0–L4 qualification | §6 |
| LI-LAB level tags | §7 (A kept LI-LAB-03 PARTIAL vs B FAIL) |
| Workshop core map para | **Dropped** — stale branch pin; not in A scope for combine |
| New **§8 stage-closeout** | **§8** (+ research baseline sentence from Dec 21 WS03) |
| v1.3 version history card | **§12** |
| B renumber §8 open questions | N/A — A had LI-Q block; renumbered to §9–§10 |

## Director rulings (Dec 16–21)

| Ruling | Carrying section(s) |
| --- | --- |
| L0–L4, no hyphen; Workshop-wide scope | §0, §1, lead, LI-P1, LI-P3, migration table |
| L0 = Director; authority & accountability stated | §0, CLAY card, LI-P1, LI-P0, §8 |
| L1 = LLM | §0, LI-P1, LI-P6, §2 screen |
| L3 = SLM (search, guardian, assistant); guardian at L3 | §0, LI-P1, §2, LI-O2, LI-O3, twin-loop SVG caption |
| L4 = basic compute | §0, LI-P1, LI-P6, §2 L4 hash |
| Dec 21: L2 refined deterministic compute + Clerk validation | §0, LI-P1, §8, LI-R1 |
| Dec 21: L1 intelligent curation at stage closeout | §0, LI-P1, §8, LI-R1 |
| Dec 21: LI-Q1 Option B resolved | §9 LI-R1 (both readings in history) |
| History never rewritten (closeout manifest) | §8 |
| Research packs never move code baseline | §8 (product rule; not in v1.3 HTML body) |
| Supplement 02 advisory; LI-Q2/LI-Q3 open | §7, §10 |

## Scripts (read-only)

| Script / command | Purpose |
| --- | --- |
| `diff -u v1.2.html v1.3.html` | Produced `redraft-trail/v1.2-v1.3.diff` |
| `rg '>>> NOTE' v2.1.html` | RS05 note-free check |
| `rg 'L5' v2.1.html` | Legacy level scan (allowed in migration table / C-LI1 history only) |

---

Model: Cursor (researcher)