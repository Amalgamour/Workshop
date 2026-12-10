# Workshop Manager research and design proposal

**State:** proposal for Matthew. Not seated. Not law. No Workshop code in this pass.  
**Date:** 2026-12-09  
**Branch:** `cursor/wm-research-2026-12-09`  
**Sources:** `SOURCES.md` (URLs only; nothing invented).

---

## Findings first (short)

1. **Industry pattern:** A shop board shows **who holds what**, **which step** each job is on, and **what must happen next**. Floor workers should update status at the point of work. Planners own release and reschedule; the floor board is often **display**, not the place that rewrites the plan (Carbon MES; Oracle status tiles).

2. **Workshop already matches the hard part:** `wf` + `log.jsonl` is the **authority** for claim, return, check, and close. WM-DEMO-01 derives **holder, step, next** from the log with wf’s rules. Stage 2 goals (t832u) say: start WM, show board, add sign-in, connect wf — **not** replace wf.

3. **Two books (ruling):** Work book `90.50.10` records building Workshop. Template book **`00.00.02` "templates"** on the kernel desk is separate. The finished kernel template book is what the compute uses to **run** workshop management (templates → models/workers). wf stays compute (C1).

4. **Templates are the compute’s main job (t662u):** Each work template is a **hand-out** (instructions, inputs, authority) and **hand-back** (fields + checks). Definitions live on template page **face 02** with checks beside fields (t746u / CD-D7). Values land on the **work** page faces named in `lands-on:`.

5. **Book shape:** NN00 register (compute-heavy) + NN01 master (plan frame) open each band. N0 plan/docs, N4 dev/workflow, N7 labs inside each stage thousand (Note 6). Register is **templated**; Prime opens bands (Note 1).

6. **Build order:** Record/log truth first → derive board → read-only WM → sign-in/punch (separate store, wf still truth for passes) → template book pages that tell compute how to hand work → WM actions through wf later. Framing before locks (t813u). **Lock the door** is not Stage 2; it moved to a **later stage** (Matthew, 2026-12-09, S2-D12).

**Recorded note (not a Stage 2 goal):** Seated **R13** (all-zero door) vs **Note 2** (door = NN00 + NN99 pair) both stay on the record (axiom 6). SeqAddr amendment is follow-up C.

---

## What already exists (reuse before inventing)

| Piece | Where | Reuse in this proposal |
| --- | --- | --- |
| Stage 2 four goals | `Stage 2 Overview Core Design.html` | WM scope boundary |
| Board columns and fields | WM-DEMO-01; D152; `wf board` | Target pass words (t828u): draft → packed → ready (issued) → working → …; claimed by; lock held by; step; next. WM-DEMO/wf labels may lag until aligned. |
| Pass tails from log | WM-DEMO-01 §6; `src/page.rs` | Derivation table; step names should match t828u (packed ≠ ready). |
| NN00 / NN01 band heads | `STAGE-PAGE-SPACES.md` §1–2; stage2 core HTML | Register 1000/1400/1700; master 1001/1401/1701 |
| NN00 register draft fields | `NN00-REGISTER-TEMPLATE.md` | Compute vs Prime split |
| Template field model | `template-fields` branch: `DESIGN.md`, `KINDS.md`, `WORKED-PACK.md` | Face 02 cards, hand-out/hand-back, checks |
| Sign-in direction | `Sign-in and Writer Core Design.html`; D139–D150 | Local, unsecured first; clock never writes wf |
| wf sessions | `wf Core Design.html` | Build session (Prime) vs work session (builder) |
| Core page pattern | `docs/design/cores/README.md` | Dark HTML, diagrams, decisions |

**Not built yet (named gaps):** Seated kernel template book at `00.00.02`; wf pulling full template pages instead of kit `templates/vN/` files; real punch clock; WM writing through wf.

---

## 1. Best practices from workshop / shop software

Plain reading of public MES and work-order material. Mapped to Workshop words.

### 1.1 Board and work orders

- **One row per job** (here: per **page** or per **open pass**). Show status, assignee, and next action ([FlowSense lifecycle](https://www.flowsense.solutions/blog/work-order-management-job-shop); [Apslo Kanban](https://apslo.com/board/blog/kanban-boards-for-manufacturing-a-practical-guide)).
- **Columns = stages**, not people. Pass cycle (t828u): **draft → packed → ready (issued, not claimed) → open → return → review → closed**. Packed is sealed, not yet issued; **ready** is issued and ready for a builder to claim; **return** is after work is completed.
- **Separate “return filed” from “checked”.** WM-DEMO and punch-clock WO §4 match MES practice of distinct evidence lines ([WEEC operator workflow](https://weec.com.tr/en/mes-operator-task-workflow/)).
- **Board for the room; log for truth.** Carbon: floor schedule is **display**; ERP reschedules ([Carbon floor guide](https://docs.carbon.ms/guides/floor)). Workshop: **wf log** is truth; WM **reads** it (G5).

### 1.2 Sign-in and assignment

- **Sign-in** answers “who is on the floor?” ([SAP operator apps](https://learning.sap.com/courses/s-4hana-peo-foundational-setup-and-basic-processes/assigning-production-operators-and-selecting-work_f942723f-c3e9-474c-90f6-f96b17ee18ea)).
- **Assignment** can be suggestion vs hard lock. wf **claim** is hard for a pass; clock assignment is extra until secured (D139).
- **Qualifications / slots:** Prima names slots today (t718u); skills filter is later.

### 1.3 Status and exceptions

- Common statuses: unreleased, released, in process, on hold, complete ([Oracle MES](https://docs.oracle.com/cd/E26401_01/doc.122/e48906/T469821T469939.htm)).
- Workshop mapping: halt → on hold; withdrawn → cancelled path; lockout → lock held by.

### 1.4 How industry differs (do not override rulings)

| Industry habit | Workshop ruling |
| --- | --- |
| MES writes production events | Only **wf** writes pass log kinds; clock writes sign-in/start/stop (WO-PUNCH-CLOCK-01) |
| Drag card to reschedule | Moves happen via **wf** commands and Prime steps, not WM drag (Stage 2 read-first) |
| ERP + MES two stores | **log.jsonl** + optional clock DB; WM merges views, labels source |

---

## 2. How compute runs a template

Matthew (t662u): templates are **strong in time**; compute hands work so the model knows what to hand back.

### 2.1 One run (conceptual)

```
1. Resolve template page (address + title) in 00.00.02
2. Load seated 05 on that template page (live version)
3. Read face 02 field cards + face 03 act/pull + face 01 goal
4. For each wf step, show hand-out cards (side: hand-out)
5. Collect hand-back cards (side: hand-back) at the named `when:` step
6. Run `checks:` beside each field on face 02 (t746u)
7. Write values to work page on `lands-on:` face via log entries (never edit template)
8. Print views (PACK, prompts) from log — views are not authority
```

### 2.2 Candidate template shapes (concrete)

Four shapes reuse `template-fields` + NN00 drafts.

#### Shape A — **Band open (record template)**

- **Page in 00.00.02:** `band-open-nn00` (title TBD).
- **Face 02 cards (examples):**

| Card key | side | owner | when | checks (guardian) |
| --- | --- | --- | --- | --- |
| band-address | hand-out | compute | band-open | matches `DD.SS.BB.NN00` |
| band-title | hand-back | person | band-open | not-empty |
| band-role | hand-back | person | band-open | choice in N0/N4/N7/TBD |
| band-lead | hand-back | person | band-open | axiom-3-letters |
| master-link | record | compute | band-open | points to NN01 |

- **Steps:** Prime answers → compute fills register → compute links NN01 ↔ NN00 → band state **drafted** (S2-Q5; not “ready” for band).

**Reuses:** `NN00-REGISTER-TEMPLATE.md` §2–3.

#### Shape B — **Pack hand-out (Prime → builder)**

- **Page in 00.00.02:** extends `WORKED-PACK.md` from template-fields branch.
- **Face 02 (snippet):**

| Card key | side | when | checks |
| --- | --- | --- | --- |
| goal | hand-out | pack | not-empty |
| jobs | hand-out | pack | each job has title |
| may-touch | hand-out | pack | inside grant |
| job-why | hand-back | return | not-placeholder; names-pack-axioms |
| start-sha | hand-out | pack | commit-exists |
| pack-hash | hand-out | pack | matches-entry |

- **Steps:** draft → packed → ready (issued, not claimed) → open → return → review → closed (t828u).

**Reuses:** Pack Design core; kit `templates/v4/pack.txt` until migrated.

#### Shape C — **Board row derive (compute-only view template)**

- **Not a model template.** Record template used by WM/wf **read** path.
- **Inputs:** `pages/<addr>/log.jsonl`
- **Outputs (compute-filled):** step, claimed-by, lock-held-by, next, column bucket.
- **Checks:** golden file equals `wf board` / `book-board.txt` (WM-DEMO AT-03).

**Reuses:** WM-DEMO-01 §6; D152 labels.

#### Shape D — **Sign-in / punch (clock bridge)**

- **Authority split** (WO-PUNCH-CLOCK-01 §4): clock owns sign-in, register pack, start/stop; wf owns claim/return/check/close.
- **Template page** in 00.00.02 would describe **what the clock displays**, not what wf stores.
- **States:** off clock; on clock (standby); on clock (working) (D146).

**Reuses:** Sign-in core design; Codex-2 owns detailed clock shape (D150).

### 2.3 Template book vs work book at run time

| | Template book `00.00.02` | Work book e.g. `90.50.10` |
| --- | --- | --- |
| Holds | Definitions, checks, act/pull | Grants, passes, returns, faces |
| Written by | Packs on template pages (Prime) | wf after grant/lock rules |
| Used by compute | Load template for **kind** of work | Fill **this** page’s pass |
| Link | Face 08 both ways (axiom 8) | Names template used |

---

## 3. How to set up a book

### 3.1 What a book contains

- **Face 00 registry** at page `0000` (book-level): list of bands, types, leads (inherits desk/shelf chain — Note 2).
- **Bands** as NN00–NN99 chains inside the thousand pages (stage map).
- **Job pages** with faces 00–08 (and log).
- **Passes** on face 05 as `05.NN` counters.

### 3.2 How a book starts

1. Book already has static low pages per R17 (not re-litigated here).
2. Prime opens **N0** band: register **1000**, master **1001** from templates (Stage 2).
3. Prime opens **N4** when dev/workflow band is needed: **1400** / **1401**.
4. Labs band **1700** when needed.

Work book **90.50.10** already exists for Stage 1; Stage 2 **adds** bands inside 1000–1999 without replacing the book.

### 3.3 Register (NN00) and master (NN01)

| Page | Job | Who writes |
| --- | --- | --- |
| NN00 | Band register, contents list, door in, parent-registry link | Compute fills derived fields; Prime fills title, role, lead |
| NN01 | Master plan: goals, done-when, order | Prime / lead; not a routine job page |
| NN99 | Continuation sentinel | Compute when band overflows |

### 3.4 Template book relation

- **00.00.02** is **not** the work book. It holds **one template page per piece of work** (return, pack, band-open, face-00 registry, WM derive rules when seated).
- When kernel template book is **finished** (t744u), compute uses it to run WM: which template to pull for band open, pack, return, check.

---

## 4. Page kinds we need (Workshop Manager era)

Grouped by **who reads them**. Stage 2 framing only unless noted.

### 4.1 Kernel / shop infrastructure

| Kind | Example address | Faces | Purpose |
| --- | --- | --- | --- |
| Template book registry | `00.00.02.0000` | 00 | What templates exist |
| Template page | `00.00.02.####` | 01–04, 08, 05 | One recipe for one work type |
| Book board (existing) | `90.50.10.0424` | 01, 05 | Human board; WM reads log instead |

### 4.2 Stage 2 band heads (design seats)

| Kind | Register | Master |
| --- | --- | --- |
| N0 plan/docs | 1000 | 1001 |
| N4 dev/workflow | 1400 | 1401 |
| N7 labs | 1700 | 1701 |

### 4.3 Work pages (job cars)

- Type `workflow` (default).
- Face 01 goals; 04 why; 05 passes; 08 links to template pages and neighbours.
- WM **Page** screen = car; **Work order** screen = one `05.NN` (WM-DEMO).

### 4.4 WM-specific views (interface, not new pages)

| WM screen | Reads | Writes (Stage 2) |
| --- | --- | --- |
| Board | all `log.jsonl` in book | none |
| Page | faces + passes | none |
| Work order | one pass + PACK.md | none |
| Who is working | claims + SAMPLE clock | none (later clock API) |
| Review notes | WM local notes file | WM notes only (WM-DEMO C3) |

### 4.5 Sign-in page (build track)

- Proposed work page `90.50.10.0427` (WO-SIGNIN) for **building** the service.
- Runtime sign-in is **service + WM display**, not a replacement for wf claim.

---

## 5. How to construct the stack (layers)

Bottom = truth; top = what Matthew clicks.

```text
Layer 5  Workshop Manager UI (read, then later act through wf)
Layer 4  Derive services (board, step, next, lockheld) — pure functions on log
Layer 3  wf compute (sessions, templates, checks, writes log)
Layer 2  Template pages (00.00.02) + NN00/NN01 band templates
Layer 1  SeqAddr records (pages, faces, cards, log.jsonl)
```

**Dependency rule:** UI depends on derive; derive depends on log; wf depends on templates + rules; templates are pages in layer 1.

### 5.1 What to build first (aligned with Stage 2 + t813u)

| Order | Deliverable | Why |
| --- | --- | --- |
| 1 | Stable **derivation** spec (WM-DEMO §6 as law draft) | Board and wf must agree |
| 2 | **Read-only WM** wired to packs snapshot | Matthew can see work (t785u) |
| 3 | **Sign-in display** + real claims block | Goal 3; clock design parallel (Codex-2) |
| 4 | **Template pages** for NN00 open + pack + return in 00.00.02 (design seat) | Compute needs recipes (Note 1) |
| 5 | wf **loads** template face 02/03 instead of only kit files | C1 “holds templates” fully true |
| 6 | WM **actions** via wf API (claim/return) | After read path trusted |
| 7 | Lock the door, writer list, fsync | **Later stage** (S2-D12) |

### 5.2 Interfaces between layers

| Interface | Contract |
| --- | --- |
| Log → derive | JSON lines kinds; prev chain |
| Derive → WM API | GET JSON; no mutation |
| Template → wf session | hand-out prompts + check names |
| wf → storage | `/propose` gate (Stage 2 overview) |
| Clock → WM | read-only status; `sample: true` flag |

---

## 6. Conflicts with rulings (flagged, not settled)

| ID | Conflict | Keep |
| --- | --- | --- |
| K1 | R13 all-zero door vs Note 2 NN00+NN99 | Recorded spec tension only — **not** a Stage 2 goal. Both on record; amendment C. Lock the door is a later stage (S2-D12). |
| K2 | Industry “board dispatches work” vs wf clerk | WM read-only Stage 2 |
| K3 | template-fields puts checks in `checks:` line vs CD-D7 “beside each field” | Same face 02 row in UI; one card per field |
| K4 | NN01 as master vs seqAddr job range NN01–NN98 | Q2 template wins; amendment needed |
| K5 | GUI WM “later” in Stage 1 doc vs t785u demo now | Newest Matthew direction for demo; not Stage 1 gate |

---

## Open for Prima

1. **Template page addresses inside 00.00.02:** numbering plan (static section vs first template band).
2. **WM template (Shape C):** seat as template page or stay as code spec only until kernel book milestone.
3. **Where sign-in names appear on board:** merge clock + claim or two columns permanently.
4. **Job page range inside N4 band** after NN01: still open in SEQADDR amendment.
5. **Face 03 on templates:** act/pull content format for models (link list vs structured cards).

---

## Matthew review hook

Suggested read order:

1. This file — **Findings first**.
2. `RESEARCH.html` — same content, diagrams.
3. `SOURCES.md` — every external URL.

No Stage 2 core HTML was edited in this pass.

Model: Cursor (designer)