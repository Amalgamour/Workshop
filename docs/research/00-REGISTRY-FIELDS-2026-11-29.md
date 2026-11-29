# DRAFT — 00 registry field types (2026-11-29)

**DRAFT.** Not seated. Not law.
For Matthew and Prima to read.
Pack P4. Branch `cloud/stage2-spec-kit-2026-11-29`.
Base: `origin/prima/build` at `24a8485b7dee15feb5b07c0fe7e5dfbd555a36bc`.

Why this file exists:
Follow-up B in `docs/spec/STAGE-PAGE-SPACES-NOTES.md` (lines 143-145).
Note 2: a 00 registry has field types; each type has properties that control it.
A band's 00 registry is a sub of the book, shelf and desk 00 registry.

Every fact cites a file and line or section.
Every guess is marked **UNKNOWN**.

---

## 1. Inventory (repo)

What the repo already says about face 00 and registries.

| Source | Line / section | What it says |
| --- | --- | --- |
| `docs/spec/DIRECTOR-RULINGS.md` | R9, lines 37-38 | Faces have no sentinels. Counters run 01-98. Face 00 is not a sentinel. |
| `docs/spec/DIRECTOR-RULINGS.md` | R10, lines 40-41 | Face 00 is the registry location on a page. On page 0000, face 00 is the only face. |
| `docs/spec/DIRECTOR-RULINGS.md` | R12, lines 53-54 | The stamp (address, title, type, state) lives in face 00. |
| `docs/spec/DIRECTOR-RULINGS.md` | R19, lines 74-76 | Face 00 holds stamp, type, and a registry. Each page type can have different registry fields. "Fill out what is missing". |
| `docs/spec/DIRECTOR-RULINGS.md` | R25, lines 99-101 | Face 00 is the registry root. Not seated the same way. A 00.counter lists prior fingerprints. |
| `docs/spec/DIRECTOR-RULINGS.md` | R32, lines 150-154 | Once face 00 is done, face 00 is locked (later narrowed by R36). |
| `docs/spec/DIRECTOR-RULINGS.md` | R36, lines 188-190 | Face 00 is like a registry: locked fields (address, title, page type) and open fields. Which other fields lock is open. |
| `docs/spec/face00.md` | §0, lines 14-24 | Face 00 holds stamp, type, and registry. |
| `docs/spec/face00.md` | §1, lines 57-66 | Stamp fields: address, title, type, state, why-draft, axioms, lineage. |
| `docs/spec/face00.md` | §3.1, lines 166-171 | Common registry fields include `faces` and `why-NN`. |
| `docs/spec/face00.md` | §3.2, lines 190-207 | Per-type fields. Band type: `role`, `default-type`, `lead`, `contents` (compute), `continues` (compute). |
| `docs/spec/face00.md` | §3.3, lines 232-240 | Page 0000 fields: `level`, `parent`, `continues`. |
| `docs/spec/examples/face00/10.11.40.0400.dev.seq` | lines 1-30 | Worked band example: type `band`, role `dev`, default-type `workflow`, lead `3MP`. |
| `docs/spec/examples/face00/10.11.40.0000.seq` | lines 1-20 | Book door example: face 00 only; `kind := book door`. |
| `docs/design/DECISIONS-LOG.md` | D396, line 488 | Face 00 layout: stamp then one Registry card; derived values as `:=`. |
| `docs/design/DECISIONS-LOG.md` | D397, line 490 | Lineage on face 00 is derived, never stored. |
| `docs/design/DECISIONS-LOG.md` | D398, line 492 | Approval pointer on face 00 is derived. |
| `docs/design/DECISIONS-LOG.md` | D399, line 494 | Owner class lives on law cards, not as a free face-00 field set. |
| `docs/design/DECISIONS-LOG.md` | D400, line 496 | `code` page type meaning (repo field). |
| `docs/spec/STAGE-PAGE-SPACES-NOTES.md` | Note 1, lines 15-25 | Register is compute-controlled and templated. A Prime can create a band. |
| `docs/spec/STAGE-PAGE-SPACES-NOTES.md` | Note 2, lines 29-45 | NN00 is the registry / door in. Field types have properties. Band registry is a sub of book/shelf/desk. |
| `docs/spec/STAGE-PAGE-SPACES.md` | §1.1, lines 27-44 | NN00 register contents (proposal). Templates not built yet. |
| `docs/spec/seqAddr.md` | §6.1, line 246 | Band head ending in 00 holds definition and contents. |

---

## 2. Outside practice (short)

Three to six outside examples.
What to borrow for a 00 registry page.

| # | Practice | URL | What to borrow |
| --- | --- | --- | --- |
| 1 | Dublin Core Metadata Element Set | https://www.dublincore.org/specifications/dublin-core/dcmi-terms/ | A small fixed set of identity fields (title, identifier, type) that every record carries. |
| 2 | MARC 21 bibliographic format | https://www.loc.gov/marc/bibliographic/ | Fixed vs variable fields: some lock at create; others stay open for later edits. |
| 3 | ISO/IEC 11179 metadata registries | https://www.iso.org/standard/78914.html | Each data element has properties (name, definition, datatype, obligation). |
| 4 | Confluent Schema Registry (Avro/JSON Schema) | https://docs.confluent.io/platform/current/schema-registry/index.html | Compatibility rules: who may change a field, and whether a change is breaking. |
| 5 | Windows Registry value types | https://learn.microsoft.com/en-us/windows/win32/sysinfo/registry-value-types | Matthew's own comparison (R36): typed fields with lock and open behaviour. |
| 6 | schema.org Thing / CreativeWork | https://schema.org/Thing | Nested types: a child record inherits the parent shape and adds only its difference. |

---

## 3. Proposed starting field types (DRAFT)

Properties for each field type:

- **locked or open** — R36 (`DIRECTOR-RULINGS.md` lines 188-190).
- **who writes** — compute (C), Prime (P), or person (person). Axiom 3.
- **required or optional**
- **stored or derived** — D396 / D326 pattern: compute-worked values are shown, not stored as authority.
- **format**

### 3.1 Stamp fields (every page face 00)

Cite: `face00.md` §1; R12; R36.

| Field type | Locked / open | Who writes | Required | Stored / derived | Format |
| --- | --- | --- | --- | --- | --- |
| `address` | locked | compute at create | required | stored | `DD.SS.BB.PPPP` |
| `title` | locked | Prime / person at create | required above 1000; optional below (`seqAddr.md` A2.8) | stored | lowercase title word |
| `type` | locked | Prime at create (from template) | required | stored | page-type word (`band`, `workflow`, …) |
| `state` | open | compute | required | stored + checked | `live` / `draft` / `retired` |
| `axioms` | open | Prime / person | optional | stored | axiom chain, e.g. `1.5.8` |
| `lineage` | open | compute | required | **derived** (D397) | ancestor chain text |
| `why-draft` | open | person / Prime | required if draft | stored | one plain sentence |

### 3.2 Common registry fields (every page)

Cite: `face00.md` §3.1; R10; R25.

| Field type | Locked / open | Who writes | Required | Stored / derived | Format |
| --- | --- | --- | --- | --- | --- |
| `faces` | open | compute | required | **derived** (D326 / D396) | list of face + state |
| `registry-standing` | open | compute | required | derived or stored — **UNKNOWN** which (D322 held) | e.g. `live-registry` |
| `fingerprint-line` | open | compute | optional until 00.counter is built | derived | points at 00.CC — **UNKNOWN** until QD66 |

### 3.3 Band-register fields (NN00 / type `band`)

Cite: `face00.md` §3.2 band rows; Note 1; Note 2; `STAGE-PAGE-SPACES.md` §1.1.

| Field type | Locked / open | Who writes | Required | Stored / derived | Format |
| --- | --- | --- | --- | --- | --- |
| `role` | locked | Prime at open (from template) | required | stored | `plan-docs` / `dev` / `labs` / `tbd` (N0/N4/N7; Note 6) |
| `default-type` | locked | Prime at open | required | stored | page-type word for band children |
| `lead` | open | Prime | required | stored | axiom-3 letters, e.g. `3MPC` |
| `master` | locked | compute at open | required | stored | address of NN01 |
| `contents` | open | compute | required | derived from band pages | list of `PPPP title` |
| `continues` | open | compute | optional | stored when NN99 has a target | address of next NN00 |
| `band-state` | open | compute | required | derived summary | `open` / `held` / `closed` — **UNKNOWN** exact words |
| `parent-registry` | locked | compute at open | required | stored | address of book (or shelf/desk) 00 this band is under |
| `template` | locked | compute at open | required | stored | path of the NN00 template used |

### 3.4 Container registry fields (book / shelf / desk 00)

Cite: Note 2; `face00.md` §3.3 page 0000; R10.

| Field type | Locked / open | Who writes | Required | Stored / derived | Format |
| --- | --- | --- | --- | --- | --- |
| `level` | locked | compute | required | derived from address | `desk` / `shelf` / `book` |
| `parent` | locked | compute / system | required | stored | back-link to the pointer that names this container |
| `continues` | open | compute | optional | stored when 9999 (or next) has a target | next book / container address |
| `child-bands` | open | compute | optional | derived | list of NN00 registers under this container |

---

## 4. Nesting: band under book, shelf, desk

Note 2 (`STAGE-PAGE-SPACES-NOTES.md` lines 33, 41):

> This band registries are a sub of the 00 registry of the books/shelfs/desks.

Proposed reading (DRAFT):

1. Desk 00 is the top registry for that desk.
2. Shelf 00 is a sub of the desk 00.
3. Book 00 (page 0000) is a sub of the shelf 00.
4. Band NN00 is a sub of the book 00.

"Sub" means (proposal):

- The band inherits locked identity rules from the book (address space, title rules, R4 plain text).
- The band does **not** copy the parent's whole registry (axiom 2: write only the difference).
- The band stores `parent-registry:` pointing up.
- The parent stores or derives `child-bands:` pointing down (axiom 8: both ways).
- A field that contradicts the parent needs a named override (axiom 2), approved above the band.

Worked Stage 2 example (proposal, not seated):

| Level | Address (on book `90.50.10`) | Role |
| --- | --- | --- |
| Book 00 | `90.50.10.0000` | book door / registry |
| N0 band register | `90.50.10.1000` | Stage 2 plan and docs |
| N4 band register | `90.50.10.1400` | Stage 2 starting dev space |
| N7 band register | `90.50.10.1700` | Stage 2 labs |

Cite: Note 6; `STAGE-PAGE-SPACES.md` §2.

---

## 5. Open / UNKNOWN

1. Exact `band-state` words — UNKNOWN until Matthew or Prima names them.
2. Whether `registry-standing` is stored or derived — UNKNOWN (D322).
3. When 00.counter is required on a new band — UNKNOWN (R25 held 7; QD66).
4. Full desk/shelf 00 field sets beyond page-0000 practice — UNKNOWN; follow fractal from book 0000 for now.
5. Whether Stage 1 `0400` must gain these new fields, or wait — UNKNOWN (`STAGE-PAGE-SPACES.md` §6.2).

---

## 6. Links

- Templates that use this table: `docs/spec/templates/NN00-REGISTER-TEMPLATE.md`, `docs/spec/templates/NN01-MASTER-TEMPLATE.md`.
- Layout cite: `docs/spec/STAGE-PAGE-SPACES.md` v2.
- Notes cite: `docs/spec/STAGE-PAGE-SPACES-NOTES.md` Notes 1-2, Follow-up B.

End of draft.
