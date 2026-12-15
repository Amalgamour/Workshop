# Merge notes — Workstation v3.1-draft

**Job:** `jobs/2026-12-15-ws-design-merge/`  
**Base:** A `workstation` @ `28f7ec4aec08c4d02e41ac527a98adea459aa3b6` (v2.3)  
**Other:** B `prima/recovery` @ `ad206772563a8621d7ebf7e06a9535058445d3de` (v3.0)  
**Also cited:** `docs/design/cores/INDEX.md`, Prime, Pack, Layered Intelligence, core-template, `docs/plans/PLAN-ws-local-loop-mvp.md` @ `853339327ea6f4ed3030bced52b8d1b403e0315a`

## Redraft notes (integrate → strike)

| ID | Note | Status |
| --- | --- | --- |
| MN-001 | Copy entire A HTML to merged draft; retitle v3.1-draft. | ~~done~~ |
| MN-002 | Add §0a Director rulings (3 quotes verbatim). | ~~done~~ |
| MN-003 | Insert B §0 turn as §0b (full section). | ~~done~~ |
| MN-004 | Insert B §4 Design proposal (WS-P*) after A §4 Built now. | ~~done~~ |
| MN-005 | Insert B §5b Conflicts recorded before §6 Pointers. | ~~done~~ |
| MN-006 | Insert B §6 Minimum demo after §6 Pointers. | ~~done~~ |
| MN-007 | Add OP-WS-1…3 cards from B into §5 assumptions. | ~~done~~ |
| MN-008 | Add §2d Workbook private/public + `workstation book` (plan step 5 + ruling 2). | ~~done~~ |
| MN-009 | §1 note: plain-text session, not full-screen board (ruling 1 + plan risk 3). | ~~done~~ |
| MN-010 | §2 merge note pointer to CONFLICTS C-WS-M03 (B screen not duplicated in body). | ~~done~~ |
| MN-011 | Fold B “Changes by version” v3.0–v2.1 into Document history. | ~~done~~ |
| MN-012 | Level 0 authority: ruling 3 in §0a; override framing remains in §2c (Prime/Director). | ~~done~~ |
| MN-013 | Second pass: confirm A §2b/§2c absent in B → kept from base only. | ~~done~~ |
| MN-014 | Second pass: confirm A §4 WS-B* absent in B → kept; B WS-P* added alongside. | ~~done~~ |
| MN-015 | Second pass: §3 A superset (D162–D169, t918u/t939u/t944u) includes B WS-D1–D11 substance. | ~~done~~ |

## Section map — A (`workstation` v2.3)

| A section | Merged location |
| --- | --- |
| Header + lead (v2.3) | Header; lead unchanged; version labels updated |
| 0 · How to test | §0 · How to test (unchanged) |
| 1 · One guided loop | §1 + MN-009 note |
| 2 · On screen (grammar walk) | §2 + C-WS-M03 note |
| 2b · Pack and return | §2b (unchanged) |
| 2c · Worker report | §2c (unchanged) |
| 3 · Decided so far | §3 (unchanged) |
| 4 · Built now WS-B* | §4 Built now (unchanged) |
| 5 · Build assumptions WS-O* | §5 (A cards + OP-WS-1…3 from B) |
| 6 · Pointers | §6 Pointers (unchanged) |
| Document history | Document history + v3.1 entry + B lineage rows |

## Section map — B (`prima/recovery` v3.0)

| B section | Merged location |
| --- | --- |
| 0 · The turn | §0b · The turn (inserted after §0) |
| 1 · One guided loop | **Not copied** — diagram/text differ; see CONFLICTS C-WS-M04–M08; A §1 kept |
| 2 · On screen (job-why proposal) | **Appendix below** + CONFLICTS C-WS-M03; A §2 kept in body |
| 3 · Decided so far | **Absorbed** — A §3 superset; B WS-D1 quote variant → CONFLICTS C-WS-M01 |
| 4 · Design proposal WS-P* | §4 · Design proposal (after A §4) |
| 5 · Build assumptions | **Partial** — OP-WS-* merged into A §5; WS-O6 text differs → CONFLICTS C-WS-M09 |
| 5b · Conflicts recorded | §5b (verbatim from B) |
| 6 · Minimum demo | §6 Minimum demo (after Pointers) |
| Changes by version | Rows merged into Document history |

## Appendix — B §2 screen text (preserved; not in merged body)

Source: B @ `ad206772`, section `2 · On screen`, lines ~290–318.

```
$ ws
ws: You are Grok-3, builder, in D:\Git\grok3. Right? yes / no
> yes

ws: Pack ready. Page 10.10.10.9091 · pass 2 · hand: full pack
     Goal: …
     Done when: …
     May touch: … · Must not: … · Stop if: …
     Job 1 of 2: …  (why first for every job)
     Links: PROMPT.md — why it matters · AGENTS.md — …
     Hand-back (RETURN-TEMPLATE fields):
       pack compute · worker compute · filed_at compute
       w01 status + did · w02 status + did · each with why in session
       did · issues · overflow optional
     Commands: help · show pack · show links · show job · answers · stop

ws: Job 1 — why are you taking this job?
> …
(between jobs, line starting with a command word is a command—e.g. stop—not a why)
> stop
ws: Stopped. Session saved.

ws: Resume. Page 10.10.10.9091 · pass 05.01 · hand: full pack
     Jobs done: w01 (done)
     Next: Job 2 of 2 w02 — …
     Goal / done-when / grant: one line each
     Commands: help · show pack · show links · show job · answers · stop
ws: Job 2 — why are you taking this job?
> …
```

## Plan / sibling cores check (what was read)

- **PLAN-ws-local-loop-mvp.md** @ `853339327`: steps 1–5 (README, guided core design, stage/job assign, worker loop, `workstation book`); assumes plain-text not ratatui; cites cores list.
- **INDEX.md** @ `853339327`: Workstation OPEN row (recovery vs workstation branch); Prime, Redraft, Pack, template, LI paths.
- **Prime** @ `3667847d` (INDEX): public/private twins, assign/close authority — workbook §2d defers public strip to redraft cycle.
- **Pack** @ INDEX “seated on recovery”: pack seal/issue/claim/return chain — aligns §2b and worker loop.
- **Layered intelligence** @ recovery HEAD per INDEX: pool/levels language — workbook §2d cross-ref.
- **core-template** @ recovery: guided core-design step 2 in PLAN follows redraft copy-forward rule.