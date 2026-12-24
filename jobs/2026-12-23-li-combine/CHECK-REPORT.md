# Checker report — Layered Intelligence Core Design v2.1 (combined)

**Subject commit:** `6dff1a11a7e48f80fb43192928c10969d038141e` (`work/cursor`)  
**Artifact:** `jobs/2026-12-23-li-combine/Layered Intelligence Core Design v2.1.html`  
**Parents:**  
- **A** `792daf2b632f7e8bb2f246df3c24d9f563ba6bc3` — `jobs/2026-12-16-li-update/Layered Intelligence Core Design v2.html` (+ `RULINGS.md`, Supplements 01–02, `REMOVED-PASSAGES.md`)  
- **B** `9c56d30d5fb4533e1dd5b9a04673501c2d87d413` — seated `docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html` (v1.3); archive v1.2 in same commit  
**Monday changelog (fetched):** `41b1d5f716c3218ec40ec41aa1a82d7fbd6c5c07` — `docs/design/cores/drafts/2026-12-21-cleanup/CHANGELOG.md` on `collab/int-levels-handout-2026-12-14`  
**Method:** Redraft Hand Card on `prima/build` (copy-forward + integrate). Checker read HTML at the subject pin directly; `COVERAGE.md` / `redraft-trail/` used only as hints, not proof.  
**Tree note:** At report time, `git diff 6dff1a11 HEAD -- jobs/2026-12-23-li-combine/` was empty for the combine HTML (pin matches tree).

## Verdict: **PASS**

Matthew’s Dec 23 dual-parent gate is met: **Parent A’s Dec 16 job v2 (Supplement 01 integration, Workshop-wide scope, SLM/guardian at L3, LI-P0/P3/P6, lab refresh including LI-LAB-03 PARTIAL) is the spine**, and **Parent B’s v1.2→v1.3 scale remap, §0 card, §8 stage closeout, and label refresh are present** without regressing A’s rulings. Cross-doc and id-collision items below should be fixed at seating (not blockers for this combine).

---

## Check 1 — Parent A vs combined

**Method:** `qn` inventory (39 in A, 41 in combined); stripped-line diff; card-by-card read; Parent A prose chunks traced in combined.

### A card ids

| Result | Detail |
| --- | --- |
| **38/39** ids preserved verbatim | All A cards except `LI-Q1 · L2 WORDING` |
| **Removed** | `LI-Q1 · L2 WORDING` from §8 open (A) |
| **Added** | `LI-R1 · L2 WORDING (was LI-Q1)` (§9); `v2.1 combined draft · 2026-12-23`; `v1.3 · 2026-12-21 cleanup · seated 2026-12-23` |

### Substantive card body changes (justified)

| Id | A → combined | Justification |
| --- | --- | --- |
| **LI-P1 · LEVELS** | Adds “intelligent curation” on L1; L2 → “Refined **deterministic** compute” + **Clerk validation**; L3 “(example)”; L4 drops trailing “deterministic validation” | Dec 21 closeout split; B v1.3 §0/LI-P1 alignment; Dec 16 SLM scope |
| **LI-Q3 · PUBLIC TWIN** | Appends “Supplement 02 stays advisory.” | Combine provenance / R4 clarity |
| **LI-LAB-05 · MIXED** | Unchanged text vs A | — |
| **LI-Q1** | Moved to **§9 LI-R1**, settled with Option B seated + Option A/B history | Dec 21 ruling; OPEN-CONFLICTS B-04 |

### Structural / section changes (A → combined)

| Change | Justification |
| --- | --- |
| New **§0 · Intelligence scale** (fixnote + climb rule) | Parent B v1.3 + Dec 16–21; absent in A |
| New **§8 · Stage closeout** | Parent B v1.3; Dec 21 L2/L1 split |
| Old A **§8 Open questions** → **§10**; **LI-Q1** out, **LI-Q2/LI-Q3** remain | LI-Q1 resolved → §9 |
| New **§9 · Resolved questions** (`LI-R1`) | Dec 21 Option B |
| Old A **§9 Change record** → **§11**; **Changes by version** → **§12** | Room for §8–9 |
| **§11 table** rows: stage closeout, LI-Q1→LI-R1, research baseline, v1.3 §0 merge | Combine audit trail |
| Header/status: v2.1 combined draft pins | Provenance |
| Lead: keeps A **Workshop-wide** (not B v1.3 “inside the workstation only” lead) | RULINGS R2 |

### A prose blocks verified present

§1 SVG (L0–L4, L3 twin loop, migration table), LI-P0/P3/P6, §2 screen (L3 search + **L3 guardian SLM**), clay paragraph, §3 LI-D*, §4 accumulation + LI-P2, §5 LI-O*, §6 C-LI*, §7 lab board + Supplement 02 advisory line, §11 adopted/deferred table (A rows), version history through v2 private.

---

## Check 2 — Parent B (v1.2 → v1.3) vs combined

**Sources:** `redraft-trail/v1.2-v1.3.diff`, `CHANGELOG.md` @ `41b1d5f`, seated B HTML @ `9c56d30`.

| v1.3 / changelog delta | In combined? | Meaning lost? |
| --- | --- | --- |
| New **§0** L0–L4 fixnote + climb rule | Yes — §0 (expanded SLM/guardian vs B search-only L3) | **No** — A rulings strengthen L3 |
| §1 SVG remap L0–L4 | Yes — matches A v2 SVG (preferred over B guardian `L4+L2` screen) | **No** — Dec 16 R6 guardian at L3 |
| LI-P1 seated scale | Yes — §0 + LI-P1 | **No** |
| §2 screen level labels (L3 search, L2 hand) | Yes — A §2 (L3 guardian SLM) | **No** |
| §8 **stage closeout** L2 validation + L1 curation + no rewrite | Yes — §8 (+ research baseline sentence) | **No** |
| C-LI1 scale wording | Yes — via LI-P1/§0 | **No** |
| Header seated v1.3 | Acknowledged in §12 history; combined status **for Checker · not seated** | **No** |
| B lead **inside workstation** + **v2.2 loop** pin | **Replaced** by A Workshop-wide lead | **No** — R2 scope; stale version pin dropped intentionally |
| §7 **Workshop Core map** branch paragraph (`a52b9b42`, FOLD stale) | **Dropped** | **No** — stale pin; FOLD/candidate-address covered in clay/LI-O7 (see 4b) |
| LI-LAB-03 **FAIL** → | **A PARTIAL kept** | **No** — B FAIL was stale (see 4a) |
| v1.3 §8 no research-pack baseline | Combined §8 adds Dec 21 baseline guard | **Enhancement**, not loss |

### B-only body not in combined — judgment

| Element | Judgment |
| --- | --- |
| Legacy L1–L5 five-level LI-P1 | Correctly absent (remapped) |
| Guardian `L4 + L2 rules` in §2 screen | Correctly superseded by L3 guardian SLM + L4 hash (A) |
| B-only LI-P0/P3/P6 absent in v1.3 | **Retained from A** — required for pass |

---

## Check 3 — Rulings (quote carriers in combined v2.1)

| Ruling | Carrying line (abridged if long) |
| --- | --- |
| **L0–L4, no hyphen** | §0 eyebrow “L0–L4 (no hyphen)”; climb rule “never legacy paper `L1`–`L5`” |
| **Workshop-wide scope** | Lead: “Workshop-wide levels design (t858u, t913u)”; §11 row “Workshop-wide scope · Adopted · R2” |
| **L0 = person; authority/accountability wherever listed** | §0 fixnote L0; LI-P1 “Level 0 (the Director) holds authority and responsibility (accountability) for outcomes.”; CLAY card repeats; §8 “`L0` holds seated authority.” |
| **L1 = LLM** | §0 “L1 · LLM”; LI-P1 “L1 LLM — larger language model…” |
| **L2 = refined deterministic compute incl. Clerk validation** | §0 “L2 · Refined deterministic compute — Clerk validation”; LI-P1 same; §8 “`L2` Clerk deterministic validation” |
| **L3 = SLM; search, guardian, assistant; guardian at L3** | §0 “L3 · SLM … guardian shape checks”; LI-P1; §2 `guardian:` “(L3 guardian SLM)”; LI-P6 “Guardian twin · L3 SLM” |
| **L4 = basic compute** | §0 / LI-P1 “hashes, compares, records events” |
| **Closeout: L2 validates, L1 curates** | §8 split paragraph; LI-P1 “intelligent curation at stage closeout”; LI-R1 seated reading |
| **Historical inputs never rewritten** | §8 “Historical inputs are never rewritten — the manifest points at preserved originals” |
| **Research packs never move code baseline** | §8 “Research packs never move the code baseline — acceptance retains engineering baseline…” |
| **Research packs flagged at creation** | **Not stated in LI HTML** — seated on Workstation §0a/WS-G2 at v3.2 combine (cross-core; see non-blocking) |
| **LI-Q1 settled Option B; both readings in history** | §9 LI-R1 seated + History Option A / Option B paragraphs |

---

## Check 4 — Direct tests

### 4a · LI-LAB-03 — PARTIAL vs B FAIL

| Source | Status |
| --- | --- |
| B v1.3 @ `9c56d30` | `LI-LAB-03 · FAIL` — “job-level only; three-card scenario not built” |
| A v2 @ `792daf2b` | `LI-LAB-03 · PARTIAL` — C-TG-4 field flags; three-card UX still open |
| Combined | **PARTIAL** (matches A) |

**Repo evidence for PARTIAL (not full PASS):**

- `docs/design/template-grammar/TEMPLATE-GRAMMAR.md` — checker validates per `wNN` line; one missing `response` flags only that id.
- `docs/design/template-grammar/RETURN.md` **C-TG-4** — LI-LAB-03 gap; checker field-level; ws still job-step oriented.
- `docs/design/template-grammar/check.py` — `missing item {wid} (field-level flag)`.
- `jobs/2026-12-16-li-update/redraft_li_v2.py` / `REMOVED-PASSAGES.md` — intentional FAIL→PARTIAL during Dec 16 update.

**Honest status:** **PARTIAL** is correct: field-level checker behavior is documented and implemented in grammar tooling; full Draft 02 three-card UX remains open. B’s FAIL is obsolete.

### 4b · Dropped B “Workshop core map” paragraph

B §7 stated a stale branch pin (`cursor/workshop-core-layered-2026-12-10` @ `a52b9b42`) and FOLD researcher stale note. **Dropped in combined.** Nothing current was lost: candidate-address / packet behavior remains in §2 clay paragraph, LI-O7, and lab narrative. Keeping it would mislead readers about branch state.

### 4c · Cross-design pointers (WS ↔ LI)

| From | Pointer | Verdict |
| --- | --- | --- |
| **WS v3.2** `jobs/2026-12-23-ws-combine/Workstation Core Design - combined v3.2.html` @ `16f7bca` | §0a levels para ends: “Aligns with Layered Intelligence core **§0a**.” | **Wrong** — LI has **§0**, not §0a |

**Exact fix (WS file, at seat; Checker did not edit):**

- **File:** `jobs/2026-12-23-ws-combine/Workstation Core Design - combined v3.2.html` (and seated copy when merged)
- **Replace:** `Aligns with Layered Intelligence core §0a.`
- **With:** `Aligns with Layered Intelligence core §0.`

| From | Pointer | Verdict |
| --- | --- | --- |
| LI v2.1 lead | `../workstation/Workstation%20Core%20Design.html` | OK for seated tree layout |
| LI §1 SVG | “ws core §1” | OK (WS loop section 1) |
| LI §2 | “shape (§2)” | OK (internal) |
| LI §7 LI-LAB-04 | “§6 row 2” | OK (conflicts table C-LI row) |
| LI LI-R1 | “stage closeout (§8)” | OK |
| WS §0a / §6 banners | internal §0a / §4b | OK for WS (not LI) |

No other broken LI↔WS section numbers found.

### 4d · Internal section pointers (renumber)

After insert of §0 and §8, former A §8–9 became §10–12. **Checked references:**

| Ref | Target today | OK? |
| --- | --- | --- |
| §0 → §1 migration table | §1 LI-P1 table | Yes |
| §0 → LI-P3 climb | §1 card | Yes |
| LI-D3 → §2 | §2 | Yes |
| LI-LAB-01 → §7 blind model | §7 (self) | Yes |
| LI-LAB-04 → §6 row 2 | §6 conflicts | Yes |
| LI-R1 → §8 | §8 closeout | Yes |
| §11 table → §0, §8, §9 | Correct | Yes |

No stale “§8 open questions” or “§9 change record” pointers found in body prose.

---

## Check 5 — Design against itself

| Issue | Severity |
| --- | --- |
| **LI-R1 id used twice** — §7 “LI-R1 Prime bottleneck” (Supplement 02 advisory) and §9 “LI-R1 · L2 WORDING (was LI-Q1)” | **Non-blocking** but confusing; fix at seat (see below) |
| LI-Q1 settled vs §7 still listing “LI-R1 Prime bottleneck” as open advisory | Context disambiguates; naming collision only |
| v1.3 history says seated; header says for Checker | **OK** — history vs current status |
| Demo-era / wf references in labs | **OK** — labeled Dec 10 demonstrated, not current gate law |
| Option A L2 “background SLM services” in LI-R1 history | **OK** — explicitly historical, not seated |

**OPEN-CONFLICTS.md “none”:** **Confirmed** for Director-level clashes. Guardian level, L3 SLM scope, L2 closeout, and LI-Q1 settlement are integrated as documented in that file — no two seated rulings contradict without a resolution card.

**Ruling clashes for Matthew:** **None.**

---

## Check 6 — File hygiene

| Probe | Result |
| --- | --- |
| `jobs/2026-12-23-li-combine/scripts/rs05_check.sh` on clean HTML | `note-free: PASS`, `open-notes: PASS` |
| HTMLParser tag balance | **OK** (no leftover stack) |
| `<svg>`, `<table>`, `<pre class="screen">` | Present; structure intact |
| `>>> NOTE` / `\| OPEN \|` in `v2.1.html` | None |

Browser open not re-run in this VM; structure probes match WS check method.

---

## Blocking findings

**None** for the combine at `6dff1a11` against both parents.

---

## Non-blocking findings

1. **LI-R1 duplicate id** — In `Layered Intelligence Core Design v2.1.html` §7, rename advisory tokens to **LI-S15–S20** (per v2 history card) *or* rename §9 resolved card to **LI-R1-L2** only; keep Supplement 02 alignment.
2. **WS → LI §0a typo** — Fix in WS combined HTML (4c) when seating pair.
3. **“Flagged at creation”** for research packs lives on Workstation gate text; LI §8 states baseline-only rule — acceptable split; optional one-line cross-ref to WS §0a/WS-G2 at seat.
4. Relative WS href will point at seated tree, not job-folder WS v3.2 — fix `href` on both cores when co-seated on `prima/build`.
5. LI lead still says “extends … Workstation Core Design loop” without v3.2 version pin — taste/provenance only.

---

## Why it passes

- Dual-parent intent recovered: Monday v1.3 **lost Dec 16 job v2** when built from an old copy; this combine restores **A** while ingesting **B** scale/closeout.
- Every B v1.2→v1.3 changelog row that is still a seated rule appears in combined, with **A winning** on scope, SLM/guardian, screen example, and LI-LAB-03 honesty.
- Matthew’s listed rulings are quotable in §0, LI-P1, §8, and LI-R1.

## Why it might not (residual risk)

- Cross-doc §0a typo and duplicate **LI-R1** ids can confuse workers until seating fixes.
- Lab §7 claims remain **Dec 10 demo** evidence, not re-run on current `workstation` binary.

---

## Unprompted notes

- Fetched `CHANGELOG.md` @ `41b1d5f` successfully on `collab/int-levels-handout-2026-12-14` (contrary to researcher note in `OPEN-CONFLICTS.md`).
- Workstation v3.2 Checker report on same branch: `df87511c2907ee359dce0e0090a4c0a835ab0203` — **PASS** @ `16f7bca`; pair seating should apply WS §0a→LI §0 fix together.

---

Model: Cursor (Checker)