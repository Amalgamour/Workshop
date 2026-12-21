# Core design cleanup · 2026-12-21

**Source pin:** `prima/build` @ `4909b3ee1dfc47851256e59628e808f99ffc745d`  
**Method:** Copy-forward full HTML (Redraft Draft 03 rule); inline integration; tables/diagrams/SVG/code blocks preserved.  
**Untouched for Checker diff:**  
`docs/design/cores/workstation/Workstation Core Design.html`  
`docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html` on `prima/build` (and seated tree paths — not edited in this commit).

**Context read:** `handoffs/worldcraft/WS02/PRIMA-ASSESSMENT.md` @ `workstation` `80f6d0098f3cb5f94f080a457c9915aa6aaf0567`; `docs/design/cores/INDEX.md` + Redraft Draft 03 on source commit.

---

## Layered Intelligence Core Design.html (candidate v1.3-draft)

| Change | Detail |
| --- | --- |
| §0 **Intelligence scale** | New section: `L0`–`L4` definitions, climb rule, explicit `L0` authority, no `L-2`. |
| §1 diagram + LI-P1 | Remapped rows/labels from legacy `L1`–`L5` to `L0`–`L4`; LI-P1 card rewritten to seated scale. |
| §2–§7 prose | Level references remapped (`L0` person, `L1` LLM, `L2` Clerk/ws, `L3` SeqAddr search, `L4` basic). LI-O/C-LI card ids unchanged. |
| §8 **Stage closeout** | New: `L2` Clerk validation + `L1` intelligent curation → closeout manifest linked to workbook; no rewriting history. |
| Header / status | Candidate cleanup label; version history `v1.3-draft · 2026-12-21`. |
| C-LI1 | Intelligence scale wording updated to `L0`–`L4`. |

**Preserved:** Full CSS, SVG matrix layout, screen example, LI-O1…LI-O7, conflicts §6, labs §7, clay card.

---

## Workstation Core Design.html (candidate v3.1-draft)

| Change | Detail |
| --- | --- |
| §0a **Gate rulings** | Research pack flag at create; `packs accept` must not move code baseline; `Retained` + rebuild; transport chain spelled; stage closeout; `L0` authority. |
| §0 LAYERS card | `L0`–`L4` labels aligned with Layered Intelligence scale. |
| §4b **Gate transport** | New table: issue · pull · return · check · accept · integrate; WS-G2 research baseline; WS-G3 closeout manifest. |
| Header / status | Candidate cleanup label; version `v3.1-draft · 2026-12-21`. |

**Preserved:** §0 turn, §1 loop SVG, §2 screen block, §3 decisions, §4 proposal cards, §5 assumptions, §5b conflicts, §6 demo, document history (plus new version row).

**Stale markers left intentional (Checker):** v3.0-era demo/wf-turn text (OP-WS-2, `ws.py`) retained from source where not contradicted by Dec 21 gate-book rulings — may need a follow-on redraft if Checker seats gate-era workstation binary as canonical.

---

## Surgical fix pass · 2026-12-21 (Checker re-verify)

**Layered Intelligence:** §1 SVG row labels (`L1` LLM, `L2` Clerk/ws, `L3` SeqAddr, `L4` basic — unique); figcaption; §2 screen footer (`L2` hand → `L1` walk); guardian line `L4`+`L2`; LI-O2/O3/LI-LAB-02; LI-P2 failure arrows. All SVG `<text class="t-title">` nodes rechecked against §0 + LI-P1.

**Workstation:** §0 + §6 `fixnote` banners (pre-gate Dec 10 context); §4b split `check` into Clerk `L2` vs Checker `L1`; §0a + WS-G2 research close-evidence / integrate refusal / accept baseline.

---

## Reread checklist (done)

- [x] No `L5` intelligence rows in LI diagram after remap  
- [x] No `L-2` hyphen labels introduced  
- [x] LI §1 SVG `t-title` rows: L0, L1, L2, L3, L4 (no duplicate level numbers on rows)  
- [x] WS transport steps distinct from integrate  
- [x] Research baseline + Retained close + integrate refusal in WS §0a / WS-G2  
- [x] Stage closeout split in LI §8 and WS §0a / WS-G3  
- [x] Original seated paths not modified in this branch commit  