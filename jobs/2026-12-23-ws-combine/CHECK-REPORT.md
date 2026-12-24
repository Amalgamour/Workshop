# Checker report — Workstation Core Design v3.2 (combined)

**Subject commit:** `16f7bca43931debfb988179839654943e3b90bbb` (`work/cursor`)  
**Artifact:** `jobs/2026-12-23-ws-combine/Workstation Core Design - combined v3.2.html`  
**Parents:**  
- **A** `3e31c717233bc8a6657f812fe4a319e12700f0ba` — `jobs/2026-12-15-ws-design-merge/Workstation Core Design - merged draft 02.html` + `CONFLICTS.md`  
- **B** `9c56d30d5fb4533e1dd5b9a04673501c2d87d413` — seated `Workstation Core Design.html` (v3.1); archive `Workstation Core Design - v3.0.html`  
**Method:** Redraft Hand Card on `prima/build` (copy-forward + integrate; notes separate). Checker read HTML directly; did not treat `COVERAGE.md` / `RS05-REPORT.md` as proof.

## Verdict: **PASS**

Matthew’s Dec 23 combine succeeds as the official design gate: **Parent A’s Dec 15 rulings (M01–M09) are present**, **Parent B’s v3.0→v3.1 gate-book material is present and not regressed**, and the merged document is internally consistent enough to seat after Matthew’s approval (this report does not seat).

---

## Check 1 — Parent A vs combined

**Method:** Full-file read; `qn` card inventory (71 ids in A, 75 in combined); prose chunk presence; structural compare.

### A content preserved

- **71/71** Parent A question-card ids appear in combined (by `class="qn"` id text).  
- **Only card id removed:** `v3.1-draft-02 · 2026-12-15` (history row) → replaced by expanded history (`v3.1-draft-02 · 2026-12-15 (A)`, `v3.2 · 2026-12-23 · combined draft`).  
- **Expected additions from B:** `WS-G2 · RESEARCH`, `WS-G3 · CLOSEOUT`, `v3.1 · 2026-12-21 · seated 2026-12-23 (B)`.  
- **Substantive A-only prose:** Legacy LAYERS text (`five levels` / `L5`) **intentionally replaced** by `L0`–`L4` card (Dec 16 ruling)—not dropped silently.  
- **§0a Dec 15 fixnotes (Rulings 1–8):** Byte-identical quotes to Parent A.  
- **§0–§2d, §3 WS-D*, §4 built/proposal, §5 assumptions, 2c worker report, workbook:** Carried forward; loop-1 / grammar / D162–D169 blocks intact.

### Listed changes (A → combined) with justification

| Change | Justification |
| --- | --- |
| New **§0a** subsection `Dec 16–21 · Levels, transport, research, closeout` (4 paragraphs + SLM definition) | Parent B v3.1 gate book; not in A |
| **§0b** turn (was §0 in A) + **pre-gate** `fixnote` banner | Parent B v3.1; fences wf-era from gate law |
| **§4b** transport table + **WS-G2/G3** | Parent B v3.1 |
| **LAYERS · Draft 02** card → `L0`–`L4` labels | Dec 16 level ruling |
| **TODAY · wf** → adds `Pre-gate context.` prefix; product binary **workstation** (M09) | M09 + B banners; clarifies vs wf engine |
| **OP-WS-2 / WS-O6** → **SETTLED** (M09) | CONFLICTS M09 resolution |
| **§6** demo + **fixnote**; Demo card cites M09 / `ws.py` historical | Parent B v3.1 + M09 |
| Header/status → v3.2 combine pins | Provenance |
| Pull row in §4b adds `(M04/M07)` | Tie gate transport to Dec 15 pull/template rulings |
| §4b **check** split into **Clerk / L2** + **Checker / L1** rows | Dec 21 closeout / checker split (aligns with surgical v3.1 fix) |

No other A card bodies differ materially (`NAME · M01/M02` whitespace-only).

---

## Check 2 — Parent B (v3.0 → v3.1) vs combined

### v3.0 → v3.1 deltas — presence in combined

| v3.1 change (from B) | In combined? | Meaning lost? |
| --- | --- | --- |
| §0a gate book (research, transport, closeout, `L0` authority) | Yes — merged into unified §0a with A’s Dec 15 fixnotes | No; **enhanced** with SLM sentence in combined |
| `packs integrate` **refuses** research packs | Yes — §0a para + WS-G2 | No |
| `Retained` / `accepted_baseline` / `gate rebuild` | Yes | No |
| Six steps `issue · pull · return · check · accept · integrate` | Yes — §0a + §4b | No |
| §4b table | Yes | No |
| **LAYERS** `L0`–`L4` (was `L1`–`L5` in v3.0) | Yes | No — correct remap |
| Pre-gate **§0** / **§6** banners | Yes — §0b + §6 (`§0b` label in combined) | No |
| **WS-G2 / WS-G3** | Yes | No |
| §4b **pull** row | Yes; combined adds `(M04/M07)` | No — adds A ruling cross-ref |
| §4b **check** → Clerk L2 + Checker L1 (v3.1 seated) | Yes | No — clearer than single-row v3.0 |
| OP-WS-2 “demo until rebuild” | **Settled** to `workstation` binary (M09) in combined | No — **M09** overrides B’s pre-D168 assumption; banner + WS-O6 document this |

### B-only body not copied verbatim into combined — judgment

| B-only element | Disposition |
| --- | --- |
| v3.0 **why-first job walk** in ADDS / §2 screen | **Correctly dropped** as product shape (M03/M05); §2 documents **dropped** job-why gate; ADDS card uses queue + pack hand (A) |
| B **NAME · ws** / **OP-WS-1** opinion framing | **Superseded** by A **NAME · M01/M02** + settled OP-WS-1 (M01/M02) |
| B §0 without Dec 15 fixnote block | **Fixed** by combine — A fixnotes are the point of v3.2 |
| v3.0 **five levels / L5** LAYERS | **Replaced** — not omitted |
| B header “seated 2026-12-23” on v3.1 | Combined status remains **for Checker · not seated** until Matthew acts on this PASS |

---

## Check 3 — Rulings (quote carriers)

### CONFLICTS.md M01–M09 (Dec 15)

| ID | Carrying line(s) in combined v3.2 |
| --- | --- |
| **M01/M02** | §0a Ruling 4: `"workstation" is the name; "ws" is the short command.` — also `NAME · M01/M02` card, `WS-D1`, `D168`, `OP-WS-1 · SETTLED` |
| **M03/M05** | §0a Ruling 5 (full queue/pack/fillable-return quote); `D167`; §2 paras; lead ¶ |
| **M04** | §0a Ruling 6 (pull = pack + EMPTY RETURN…); `WS-P2`; §4b pull row `(M04/M07)` |
| **M06** | §0a Ruling 7 (interactive guided TUI…); §1 note; `t918u` |
| **M07** | §0a Ruling 8 (template + pin); `WS-P2`; §1 step 2 subtitle |
| **M08** | §0 note `Loop 1 (M08)…`; `WS-B1`; §4 para loop-1 @ `3a7c43e8` |
| **M09** | `WS-O6 · SETTLED`: `Product is the workstation binary on branch workstation`; `OP-WS-2 · SETTLED`; `TODAY · wf` (M09); §6 banner |

**Note:** §0a `h3` says `M01–M09`; fixnotes 1–8 map to session/workbook/L0/M01–M07 quotes. **M08/M09** are carried in settled cards and test sections (not duplicated as fixnotes 9–10)—adequate for audit.

### Dec 16 — `L0`–`L4` (no hyphen)

> `Intelligence levels use L0–L4 only (no hyphen; no L5): L0 = the person (Director)… L1 = LLM… L2 = refined deterministic compute… L3 = SLM — a specialized language model… L4 = basic compute.`

(`§0a` gate-book paragraph.) LAYERS card matches.

### Dec 21 — research / transport / closeout

| Ruling | Carrying line(s) |
| --- | --- |
| Research at create; no code baseline on accept | `Research packs are marked at creation… packs accept never moves project.accepted_baseline…` (§0a); **WS-G2** |
| `Retained` + rebuild | `packs close-evidence → Retained… gate rebuild` (§0a, WS-G2) |
| `packs integrate` refuses research | `packs integrate refuses research packs` (§0a, WS-G2) |
| Six transport steps | `issue · pull · return · check · accept · integrate` (§0a); §4b table |
| L2 validate, L1 curate closeout | `Stage closeout: L2 Clerk deterministic validation, then L1 intelligent curation…` (§0a); **WS-G3** |
| Split check | §4b rows: `Clerk / L2` and `Checker / L1` |

---

## Check 4 — Internal read (new worker)

### Contradictions / stale material

| Item | Severity | Notes |
| --- | --- | --- |
| Duplicate section labels **`4 ·`** (Built now / Design proposal) and **`6 ·`** (Pointers / Minimum demo) | Non-blocking | Inherited from Parent A numbering; content distinct |
| **Loop-1 grammar walk** vs **pack-at-once** seated UX | Documented | §0 note, §4 para, `D167`, `WS-B1` label proof vs target |
| **wf** page-log commands vs **gate** `packs *` | Documented | §0b pre-gate banner + §0a/§4b as current gate law |
| **Stage 2 / punch** tension | Recorded | `WS-O2`, `C-WS-TURN-2` — assumption, not silent clash |
| **OPEN-CONFLICTS.md** claim “none” | **Confirmed** | No two seated rulings require opposite live behavior; tensions are carded as OPINION or historical |

### Ruling clashes for Matthew

**None** that force picking between two seated Dec 15 / Dec 16–21 rules. (Stage 2 page text vs ws sign-in remains an open **OPINION** path, already carded.)

---

## Check 5 — File mechanics

| Probe | Result |
| --- | --- |
| HTML parse (tag stack) | Balanced — stack empty after parse |
| `<svg>` loop diagram | Present (1) |
| Tables (`§2b`, `§2c`, `§4b`) | Present; one `<tr>` per row in source |
| `pre.screen` blocks | Present |
| Open redraft notes (`>>> NOTE`, strike placeholders) | **None** in `Workstation Core Design - combined v3.2.html` |
| Browser | Valid HTML5 doctype + self-contained CSS (standard core template) |

---

## Why PASS

Dual-parent audit shows the **Dec 15 merge draft (A)** is the structural spine and **all M01–M09 resolutions remain quotable**; **v3.1 gate book (B)** is integrated without losing research/transport/closeout rules that were missing when v3.1 was built from an old copy alone. Rewordings (LAYERS, check rows, banners, M09 settlement) **track Director rulings**, not silent deletion.

## Why it might not (non-fatal)

- **§0a** could add explicit fixnotes for **M08/M09** to match the `h3` label (quotes already elsewhere).  
- **Duplicate section numbers** (two `4·`, two `6·`) may confuse cross-refs until a numbering cleanup pass.  
- **Gate CLI names** (`packs close-evidence`, etc.) are design vocabulary—implementation mapping remains outside this HTML.

## Blocking findings

**None.**

## Non-blocking findings

1. Add fixnotes or retitle `h3` if Matthew wants nine visible quote boxes for M08/M09.  
2. Renumber sections 4/6 when convenient (editorial).  
3. `§6 · Pointers` vs `§6 · Minimum demo` — consider `6a`/`6b` on seat.  
4. When seating, reconcile `status` line from “for Checker” to seated metadata on `prima/build`.

## Unprompted

- `jobs/2026-12-23-ws-combine/` at `16f7bca` matches the working-tree combine HTML (`git diff 16f7bca HEAD -- jobs/2026-12-23-ws-combine/` empty at report time).  
- Combine §0a is **strictly stronger** than Parent B v3.1 alone (adds Dec 15 fixnotes + SLM definition in one place)—appropriate for roadmap SoT.

---

Model: Cursor (Checker)