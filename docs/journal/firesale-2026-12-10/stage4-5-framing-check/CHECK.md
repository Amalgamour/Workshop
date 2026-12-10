# Stage 4 & 5 framing check (overnight fire-sale)

**Checker:** Cursor (checker) · 2026-12-10  
**Framing read:** `docs/journal/firesale-2026-12-10/stage4-5-framing/FRAMING.md` at `af646ef1` on `firesale/stage4-5-framing-2026-12-10`  
**Storage research read:** `firesale/storage-research-2026-12-10` → `docs/journal/firesale-2026-12-10/storage-research/REPORT.md` (tip on remote; not merged here)  
**Crash stand-in read:** `firesale/storage-crash-tests-2026-12-10` → `docs/journal/firesale-2026-12-10/storage-crash-tests/RESULTS.md` (tip on remote; not merged here)  
**Scope:** Report only. No edits to framing, cores, or compute.

---

## Executive summary

`FRAMING.md` is a solid plain-words map of Stage 4/5 design cores and correctly surfaces the **Stage 2 lock vs Workshop Manager** conflict without picking a winner. Stage identity, page thousands, and N0/N4/N7 register numbers **match** `STAGE-PAGE-SPACES.md` §4 and the decided cards on the Stage 4/5 cores.

What the framing **does not** carry from the parallel storage pass: the two **named recovery holes** (torn tail past the book line; in-place replace of face 04 / face 00), the **NN00 SVG door typo** (2099/2499/2799 vs decided 3000/3400/3700), or an explicit **framing-first vs hardening-later** line (though parked passes imply it). Crash-test stand-ins on the research branch **support** the research default for torn tails and **demonstrate** in-place replace risk; they do **not** clear claim `9` (no VM power cut, no seated five-step writer).

---

## Matches recorded decisions

| Decision | Source cores / spec | Framing |
|----------|---------------------|---------|
| Stage 4 = **Safe storage**, thousand **3000–3999** | `STAGE-PAGE-SPACES.md` §4 row 4; Stage 4 Overview; `STAGE4-CORE-LIST.md` | Yes — §Stage 4, `S4-D7` |
| Stage 5 = **Talk through the compute**, thousand **4000–4999** | Same table row 5; Stage 5 Overview; `S5-D3` | Yes — §Stage 5, `S5-D3` |
| N0 / N4 / N7 registers **3000, 3400, 3700** (Stage 4) | `NN00 Register` decided card `S4-D7`; Overview bands 3000–3099, etc. | Yes — repeats **3000 / 3400 / 3700** only |
| N0 / N4 / N7 registers **4000, 4400, 4700** (Stage 5) | `NN00 Register` `S5-D3`; Overview | Yes |
| Stage 2 → **Workshop Manager** (board, sign-in, wf into WM) | `Stage 2 Overview` `S2-D11`, `S2-D13`; `STAGE2-CORE-LIST.md` | Yes — cross-cutting §Matthew 2026-12-09 |
| **Move lock the door to a later stage**; **later stage unnamed** | `S2-D12`; Lock the Door core; Sign-in core | Yes — does not assign a stage id |
| **Framing / design only**; builder passes parked | `S4-A2`, `S5-A2`; core lists “proposal, not seated” | Yes — “What framing means here” |
| Director quotes seated on storage topics (R26, R27, R32, R36, R37.2, R37.9) | Small Files, Page Index, Locked Face 00, Five-Step, Journal | Yes — cross-check table |
| Stage 5 Matthew quote (t288u) | `S5-D1` on Overview | Yes |
| Stale **Stage 2 = lock** on roadmap & Stage 5 Overview banner | `ROADMAP-2026-11-18.md` §3; Stage 5 Overview | Yes — flagged, not rewritten |

**Page-space agreement:** Treating Stage 4 = 3000–3999 and Stage 5 = 4000–4999 as the framing’s claim, **source cores and `STAGE-PAGE-SPACES.md` agree**. Stage 5 cores label `S5-D3` as “§4 map” (table lives in doc §4 “Later stages”) — citation hygiene only, numbers are consistent.

---

## Stale or conflicted (framing calls these out — checker confirms)

1. **Roadmap** still titles Stage 2 “Lock the door” and Stage 5 “needs the locked door (2)” while **December ruling** moves K8 off Stage 2 and renames Stage 2’s goal to Workshop Manager (`docs/design/ROADMAP-2026-11-18.md` lines 89–99 vs `Stage 2 Overview`).
2. **Stage 5 Overview** banner: “Needs Stage 2 lock + Stage 4 safe storage” — stale relative to `S2-D12`; framing records conflict; checker does not resolve.
3. **`FRAMING.md` header** says read at `06a75717` on `cursor/stage2-cores-2026-12-09`; file on branch tip `af646ef1` may differ only by branch metadata — cores on this branch are the Stage 4/5 set the survey describes.
4. **`STAGE-PAGE-SPACES.md` §4 table** still lists Stage 2 name “Lock the door” — same staleness class as roadmap, not overridden by December ruling in that table.

---

## Proposal-only vs decided (framing mostly right; checker adds storage-pass nuance)

| Item | Status on cores | Framing | Storage research / crash pass |
|------|-----------------|--------|------------------------------|
| K1, K2, K5, C28, K4, B6 roll-back | Spec proposals (`S4-A4`–`A5`, `A9`–`A10`) | Listed as proposals | REPORT agrees; D130–D161 do not seat |
| `S4-D1`, `S4-D10`, `S5-D2`, `S5-D4` | Roadmap plan text on “Decided” cards | Labeled not always Matthew verbatim | — |
| S5-P1 pass messages on page log | Prima/roadmap proposal | Yes | — |
| S5-A6–A9 | Prima assumptions (2026-12-09) | Yes — not Director rulings | — |
| K9 roll-back / set aside unfinished tails | Proposal `S4-A5`, spec §B6 | Mentioned under Recovery; points to spec | REPORT default **A**; RESULTS S4/S5 match stand-in |
| Torn piece **past** committed book line | Recovery core: unfinished vs **damage**; no third sentence for “past head” | **Not named** | REPORT finding 3 + Q1; boot table treats as unfinished (default A) |
| In-place **face 04 / face 00** replace | Five-Step step 3 “current-view file”; file plan tension | **Not named** | REPORT finding 4 + Q2; RESULTS S6/S19 halt on copies |
| VM **claim `9`** power-cut proof | Recovery core calls for VM proof | Mentioned theme only | RESULTS: **not** run; kill-9 ≠ power cut (also in research) |
| Directory **fsync** / OS flush | Not in framing | **Not named** | REPORT findings 5–6; scenarios S17–S18 skipped |

---

## Drawing catch — NN00 doors (report only; checker does not decide)

| Set | Where |
|-----|--------|
| **3000, 3400, 3700** (registers inside 3000–3999) | `FRAMING.md`; `S4-D7`; Stage 4 Overview SVG (3000–3099, etc.); Stage 5 NN00 uses consistent 4000-band ranges |
| **2099, 2499, 2799** (door labels on wrong band ranges) | `NN00 Register Core Design.html` SVG only: e.g. “N0 · 3000–**2099**”, “door **2099**” (Stage 3 pattern bleed) |

**Framing repeats the decided set (3000/3400/3700), not the mis-drawn door set.** Storage `REPORT.md` documents the SVG inconsistency explicitly; framing omits it.

---

## Framing first vs hardening later

- **Matthew (t813u), cited in storage REPORT:** framing first; no lock/fsync/test harness in that pass.
- **Stage 2 Overview** “LATER” strip: fsync, crash tests, writer list — lock moved to unnamed later stage.
- **`FRAMING.md`:** design homework, passes parked (`S4-A2`, `S5-A2`), no enforcement — **aligned in practice** but does not quote t813u or contrast “hardening” by name.

Crash-tests branch: stand-in harness only; **no** change to seated books or wf; **does not** seat storage engine — consistent with framing-first.

---

## Storage research ↔ framing ↔ crash stand-in

| Research / RESULTS theme | Framing coverage |
|--------------------------|------------------|
| Book line = commit point; roll back tails | Yes — Stage 4 plain goal, Five-Step, Recovery summary |
| Git/SQLite/LMDB survey mapping | No — out of scope for framing survey |
| Torn tail past book line ambiguous on Recovery core | **Gap** |
| In-place face 04/00 destructive replace | **Gap** (step 3 wording not critiqued) |
| Journal ≠ commit (journal “booked” without book line) | Partial — Journal core; not crash hole |
| Multi-page write / single book line | **Gap** (research Q6) |
| 16/16 stand-in scenarios match proposed boot table | **Not referenced** (parallel branch) |

**RESULTS.md highlights:** S4–S5 torn 09 → OLD live, no halt (supports research Q1 default A); S6/S19 in-place replace → halt / lost bytes (supports Q2 risk); S13–S18 skipped (no boot/K1/VM); seated `trial-compute` / `seqaddr-core` tests are **rehearsal** on `.book` jsonl, not Stage 4 small files.

---

## Framing’s parked Director questions (still valid)

`FRAMING.md` already parks Q1–Q6 (lock stage id, Stage 5 prerequisites, S5-P1, K1/K2/K5/C28, S4-D10 id split, journal path). Checker **does not duplicate** those; they remain open for Matthew.

---

## New Director questions (from storage pass; not in FRAMING.md)

### Q7 — Torn or missing bytes past the last book line

**Question:** After boot, is a torn or missing face piece **past** the chain head (after the last book line) **unfinished** (set aside, keep running) or **damage** (halt)?

**Why it matters:** Recovery core draws unfinished tails vs damage inside the committed head but does not classify “past head.” Research warns a halt here fails after ordinary crashes; stand-in S4/S5 used default A.

**Options:** (A) Unfinished — set aside, no halt. (B) Damage — halt. (C) Unfinished but always elevate once.

**Suggested default:** None seated; research **suggested default A** for the written boot table only.

---

### Q8 — May face 04 or face 00 be replaced in place?

**Question:** For step 3 “current-view” and open-field updates to face 00, may the compute overwrite the **only** live file, or must it write new bytes and swing the name at the book line?

**Why it matters:** Five-Step and file-plan wording conflict; stand-in S6/S19 show committed head loss or halt when the only copy is torn mid-overwrite.

**Options:** (A) New file; book line points to it; keep previous until durable. (B) Overwrite only after a flushed full copy elsewhere. (C) Overwrite in place; rebuild from 09 only.

**Suggested default:** None; research **suggested default A**.

---

### Q9 — Boot finishes a partial five-step write?

**Question:** If face piece and 09 line are flushed but the book line never landed, should start-up **set aside** (K9 proposal) or **finish** the book line at boot?

**Why it matters:** Older file-plan “rebuild forward” would book a write the caller never heard; framing cites roll-back as proposal (`S4-A5`) without a Director seat.

**Options:** (A) Set aside to recovery; live page = last book line; retry same delivery id. (B) Finish at boot. (C) Leave as draft for human accept; never book.

**Suggested default:** None; research **suggested default A**; framing aligns with (A) as **proposal**.

---

### Q10 — Reads during the start-up check (K5)

**Question:** While K5 moves tails aside, may reads return the **last committed** page (marked `9`), wait until check completes, or return whatever is on disk?

**Why it matters:** K5 proposal allows reads with `9`; concurrent move risks a never-booked mix.

**Options:** (A) Last commit only, marked `9`; no in-flight files. (B) Block reads until check ends. (C) Raw disk, marked `9`.

**Suggested default:** None; research **suggested default A**.

---

### Q11 — First OS for VM power-cut proof (claim `9`)

**Question:** Which environment must pass before claim `9` counts: Linux only, Windows only, or **both** with per-OS records?

**Why it matters:** fsync/rename semantics differ; SQLite docs cite broken flushes on both; D145 does not name FS.

**Options:** (A) Both, per-OS pass. (B) Linux first. (C) Windows first (PC server).

**Suggested default:** None; research **suggested default A**.

---

### Q12 — Multi-page write commit

**Question:** One write touching several pages: one book line after **all** pages flush, a separate super-journal commit file, or per-page booking?

**Why it matters:** Book line after page A only publishes A; retry can double-book; file plan left a second journal open.

**Options:** (A) Single book line last, naming every touched page. (B) Separate commit journal file. (C) Independent per-page commits.

**Suggested default:** None; research **suggested default A**.

---

## Checker verdict for Matthew (Director)

1. **Safe to use** `FRAMING.md` for an overnight read of Stage 4/5 **design intent**, prerequisites (with Stage 2 lock called out as conflicted), and what is Matthew-quoted vs roadmap vs Prima.
2. **Before hardening or seating**, fold storage **REPORT** + **RESULTS** gaps into Director answers (Q7–Q12 above plus framing’s Q1–Q6); do not treat stand-in JSON as claim `9`.
3. **Schedule a drawing-only fix** for Stage 4 `NN00 Register` SVG band/door labels (2099/2499/2799) when a future pass edits HTML — checker does not assign that to a stage id.

---

*Model: Cursor (checker)*