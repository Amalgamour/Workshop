# DRAFT — Template identity (t660u)

**DRAFT. Not seated.** Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.

Matthew (t660u, TF:63): "We also need what kind of face a template can be, and what kind of pages it can be used with. The id address needs to include its SeqAddr and title."

## 1. The id address

- A template's id is its **full SeqAddr plus its title**, for example `90.50.10.<page>` + `why-first return`.
- Once an address is given a title, the pairing is fixed forever. Even a retired page keeps it (R31 item 1).
- A title may be reused on another address. A retired page does not block its title (R34 item 3). So the **title alone is never the id**. The address is the anchor (SEQ §2.1).
- A link to a template is a link to the page (address plus title). Following it gives the current page, not a frozen wording (R32 item 1; R30).
- **Field identity:** `<template address>.02.<card-key>`, for example `90.50.10.NNNN.02.job-why`. This is SeqAddr's own card address, not a new form: `face-part = face [ "." counter ] [ "." tail ] [ "." card [ "." brand ] ]` (seqAddr.md §8). The card key is the heading in title form, unique on face 02 (SEQ §5.3). A field has no id of its own outside its page.

## 2. Allowed faces (what a template can be)

Each template's face 00 registry names the work-page faces its values land on (`allowed-faces`). Each field card names its own one face (`lands-on:`).

| Template | allowed-faces | Why |
|---|---|---|
| return | 05 | a return lives on the work page's 05.NN (KD §2, §5) |
| pack | 05, 01 | the pack is on 05.NN; the agents card prints from face 01 (KD §2) |
| grant | 00 (and 05 for a builder's grant ask) | the grant sits on the stamp (KD §2 face 00 "grant") |
| face 00 registry | 00 | R19 |
| agents card | 01 | KD §2 |
| dev / goals | 04 | KD §2 |

- The compute refuses a value whose card's `lands-on:` is not in the template's `allowed-faces` (KINDS.md §4, check 8).

## 3. Page types (what pages a template can be used with)

- Each template's registry names `page-types`, taken only from the named types: `general`, `system`, `code`, `workflow`, `band`, `pointer` (F00 §2; SEQ §5.6).
- A type already "carries rules: required or forbidden faces, allowed page ranges, who may write" (SEQ:193). So `page-types` on a template only narrows what the type already allows. It never widens it (axiom 2: write only the difference).
- **Fields:** a card may also carry `page-types:` when it applies to fewer types than its template. R19 already does this for registry fields ("Each page type can have a different set of registry fields").

| Template | page-types |
|---|---|
| return, pack | `workflow` (today every wf work page) |
| grant | any type with a grant on face 00 |
| face 00 registry | every type, with extra cards per type (R19; F00 §3.2) |

## 4. The template page's own registry (face 00)

| Registry field | Kind | Owner | Note |
|---|---|---|---|
| `address`, `title`, `type` | locked stamp fields | compute (address); person (title, type) | R36: these never change |
| `state` | person ruling | Prime | `draft`, `live`, `retired` (F00 §1 state) |
| `allowed-faces` | person ruling, list of face numbers | Prime, at seat | §2 |
| `page-types` | person ruling, list of choice | Prime, at seat | §3 |
| `is-template` | person ruling, yes-no | Prime | stands in for a `template` type until Q10 is ruled |
| `template-seat` | compute-filled | compute | the seated 05 counter, for example `05.03` (R23, R24) |
| `faces` | compute-filled | compute | derived (F00 §3.1) |

The exact layout is still F9 (F00:47). The rows are fields. The layout is not chosen here.

## 5. Q9: where template pages live (proposed default, not seated)

- **Default:** a **templates band** inside the stage map of the same book. It has a normal NN00 register and NN99 continuation. **Where job pages sit inside a new band is open.** SPS §1.3 marks the earlier NN02-NN98 proposal DROPPED and says where job pages sit is "not closed in this doc" (STAGE-PAGE-SPACES.md lines 64 and 66). seqAddr.md §10.1 rule 4 says job pages sit on NN01-NN98. This design picks neither. **The hundreds digit is left open** until Matthew names it.
- **Why:**
  - Templates must live in a band like any other page (t661u).
  - Only N0 (plan and docs), N4 (dev) and N7 (labs) are named. Everything else is TBD (SPS §2).
  - Meaning sits at the hundreds, never the thousands (SPSN Note 4). So no new thousand is proposed.
- **Option not chosen:** structural pages `0050-0099`. SEQ §6 says that range is "mostly in the kernel or templates". But t413u rule 3 says 0020-0099 are system only and never job work (SEQ §10.1 rule 3). A template page needs passes (05.CC) to grow. That is job work, so the two clash. It is raised as QUESTIONS.md Q13, not chosen.
- Worked templates show the address as `DD.SS.BB.?NNN`, with the hundreds digit open (WORKED-*.md).

## 6. Q10: a `template` page type (proposed default, not seated)

- **Default:** no new type yet. A template page is type **`workflow`**, with `is-template: yes` in its registry.
- **Why `workflow` and not `system`:**
  - R34 item 1 freezes system pages once linked (faces 00-04). A template's field cards are on face 02, so a frozen 02 could never be reseated.
  - R32 says a general page's face wording may change, while the address-title pair stays fixed.
  - `workflow` is the type wf pages already use (F00 §2).
- **Why not `template` now:** types are kernel cards (F00 §2; SEQ §5.6). F00 invents no types. A new type needs a person's ruling (axiom 1).
