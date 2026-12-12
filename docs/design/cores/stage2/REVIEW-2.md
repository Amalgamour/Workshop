# REVIEW-2 — Stage 2 cores v2 + Stage 3 draft

Checker: Cursor (checker).  
Design base: `cursor/stage2-cores-2026-12-09` @ `62614bbf`.  
Prior review: `REVIEW-1.md` @ `17455f3f`.  
Date: 2026-12-09.

Corrections to REVIEW-1 (do not re-open):
- **t828u** is Matthew to Prima, 2026-12-09: *"Ready should be the state where it's ready for building. The return is after it's been completed."* May sit in Decided beside t823u.
- **Close rule** is **D141** (Lead/Prime closes; sub-lead never closes) plus **D156** (sub-lead authority inside page set). Not an unrecorded brief-only rule.

---

## Stage 2 v2 summary

v2 closes most REVIEW-1 content and records answers in `PRIMA-ANSWERS.md` and `QUESTIONS-FOR-PRIMA.md`.  
Remaining gaps: **RQ5 / NN99 diagram**, **Overview Open vs answered Q1–Q2**, **Lock refuse label on arrow**, **duplicate section number on Overview**, **CHANGES-v2 overclaims Q1/Q2 on Overview**.

---

## REVIEW-1 fixes 1–14 and RQ5 — status

| Id | Status | Evidence |
|----|--------|----------|
| **1** Band draft vs ready | **done** | `Band Open Core Design.html` v2: last box "Band drafted · framing only" + `state: draft`; screen `drafted (state: draft)`. |
| **2** N7 master 1701 | **done** | `Stage 2 Overview Core Design.html`: N7 chip `reg 1700 · master 1701`. |
| **3** NN01 lines cross box | **done** | v2 path loops under Face 04 (`NN01` svg path via y=268); render: no line through frame interior. |
| **4** S2-D5 verbatim | **done** | `NN00` Decided quotes Note 1 full paragraph (Matthew). |
| **5** S2-D3 / AGENTS | **done** | `Lock the Door`: AGENTS in "Spec note (not Matthew)"; Decided only S2-D4 roadmap framing. |
| **6** S2-D6 door pair | **done** | `NN00` S2-D6 quotes Note 2 pair + chain; `Overview` adds § door sense (R13 vs Note 2). |
| **7** t828u in Decided | **done** | `Sign-in`: verbatim t828u quote; adds to t823u card (not replace). Overview MVP line splits pack ready vs band state. |
| **8** Who closes | **done** | `Sign-in`: D141 + D156 Decided; svg footnote cites D141/D156 (not brief-only). |
| **9** SVG text ≥12.5px | **partly** | `.flow .t-sub/.t-chip/.t-zone/.t-edge` = 12.5px; computed min in flow svgs = 12.5 on all seven Stage 2 pages. Still **11.5px** on `.fixnote span`, `.part .tag`; unused `.g-txt` at **10px** in shared CSS. |
| **10** MVP order caption | **done** | `Overview` figcaption: page-setup design order; `05.NN` passes parked; cites t829u/t830u. |
| **11** Sign-in arrow markers | **done** | `Sign-in` svg: `marker-end` on three top-row lines. |
| **12** Lock refuse label | **partly** | Labels moved left (`direct` / `refused` at x=68). Render: yellow text still **overlaps the vertical refuse stroke** (and sits beside Stage 1 Person box). Prima spot-on. |
| **13** Decided / Q consistency | **partly** | `QUESTIONS-FOR-PRIMA.md` + `PRIMA-ANSWERS.md` record S2-Q1–Q2 as **YES**. **`Overview` still lists S2-Q1 · NEXT and S2-Q2 in Open questions**; Decided still has `t813u` not S2-D10. `CHANGES-v2.md` claims "Q1/Q2 answered cards" on Overview — **not in HTML**. |
| **14** Batch 2 in md | **done** | `QUESTIONS-FOR-PRIMA.md` v2: S2-Q6–Q9 answered; `PRIMA-ANSWERS.md` matches. |
| **RQ5** NN99 section/diagram | **not done** | `NN00` **Changes v2** says "NN99 section"; **no numbered §2**. Only host-box text "NN00 + NN99 continuation". No **NN00 ↔ NN99 ↔ NN00** flow diagram. Prima confirmed. |

---

## New issues in v2 (not in REVIEW-1)

1. **Overview duplicate section index.** Two eyebrows **"2 ·"** (MVP order and Door sense). Renumber Door sense to **3** (README §4 order).

2. **`CHANGES-v2.md` vs `Overview.html`.** Table says fix 13 put Q1/Q2 in Decided on Overview; HTML still Open. Sync one source.

3. **Answered questions in wrong blocks.** Several pages put **S2-Qn · YES** under "Open questions" or "Decided (continued)" (`NN00` Q5, `NN01` Q6, `Lock` Q3–Q4, `Band Open` Q7). Prefer "Answered" or move to `PRIMA-ANSWERS.md` only; leave Open empty when batch closed.

4. **S2-D1/S2-D2 ellipses.** Overview cards still use `…` mid-quote; Note 5–6 have full text if tightening quotes later.

5. **No new ruling overrides found.** S2-Q1 design unpark matches t829u/t830u via Prima; does not claim execution unpark. D141/D156 align with `DECISIONS-INDEX.md` and wf v5 sub-lead rules.

---

## Render check (headless)

- **Engine:** Playwright Chromium on extracted `62614bbf` HTML (8 pages). `google-chrome --headless=new` failed on this VM (profile SingletonLock); Linux Chrome works for Prima locally.
- **Always dark:** `body` bg `rgb(18, 22, 20)` with `color-scheme: light` on all eight pages.
- **Flow font floor:** 12.5px measured inside `figure.flow` on Stage 2 + Stage 3 overview.
- **Geometry:** NN01 **OK**; Lock refuse label **still on arrow**; NN00 **no NN99 diagram** (text only).
- Artifacts: `/opt/cursor/artifacts/stage2-v2-screens/` (`*-diagram.png`, `*-full.png`).

---

## Stage 2 v2 verdict per page

| Page | Verdict |
|------|---------|
| Stage 2 Overview | **fixes needed** (Q1/Q2 Open stale; duplicate §2) |
| Lock the Door | **fixes needed** (refuse label #12) |
| NN00 Register | **fixes needed** (RQ5 NN99 diagram / honest changes card) |
| NN01 Master | **fits** |
| Band Open | **fits** |
| Sign-in and Writer | **fits** |
| Stage 2 Labs | **fits** |

---

## Stage 3 draft (`docs/design/cores/stage3/` @ `62614bbf`)

### What exists

- `STAGE3-CORE-LIST.md` — one page listed (Overview); left-out table names G01–G12 page, Part F flows, N4 job range.
- `Stage 3 Overview Core Design.html` — 2000–2999 map (N0/N4/N7), depends-on-Stage-2 strip, guard framing from `docs/spec/drafts/GUARDIAN-LAYER.md` (same draft cited as `prima/build` guardianship; path is draft not seated law).
- `QUESTIONS-FOR-PRIMA.md` — S3-Q1–S3-Q5 batch 1 with proposed answers.

### Fit vs roadmap / specs

- **Thousand shape** matches `STAGE-PAGE-SPACES.md` §3 and Note 6 (2000/2400/2700 + masters 2001/2401/2701). **Good.**
- **Roadmap §3 "First proof" built list** (face 09, review tool T5, K11 fingerprint, B11 start-up, Part F tests) — **mostly absent** from overview drawing; only guard/N0 spec hinted. **Gap** for Prima planning.
- **GUARDIAN-LAYER.md** — overview reflects §2 principles and §3 Option A (separate guard, wf calls). S3-Q2 proposed answer matches. Draft state clearly not seated. **Good framing.**
- **S3-D1/S3-D2** cards are Prima/draft cites, not Matthew quotes — OK for proposal if labeled; README §6 when seating.

### Stage 3 HTML nits

- Duplicate `</main>` at file end (markup error).
- No `.flow` font overrides like Stage 2 v2; `th` still 11.5px if tables added later.

### Core pages missing (recommended next batch)

Compared to Stage 2 seven-page set + roadmap built items:

| Missing core (proposed) | Why |
|-------------------------|-----|
| **Guard compute core** (wf calls guard; not in kernel) | GUARDIAN-LAYER §2–3; S3-Q2 |
| **Guardianship rule list page** (G01–G12 as SeqAddr page) | GUARDIAN-LAYER §4; STAGE3 list left-out |
| **First proof / Part F core** (face 09, review binding, K11, B11, 10 tests) | `ROADMAP-2026-11-18.md` Stage 3 built |
| **NN00 / NN01 for Stage 3 bands** (2000, 2400, 2700) | Same template pattern as Stage 2 |
| **Band open Stage 3** (Prime opens 2000 N0 first) | Mirror Band Open; S3-Q1 |
| **Stage 3 labs N7** (2700 band) | Parity with Stage 2 Labs |
| **Review tool core** (T5 exact version) | Roadmap built; not in overview |
| **Depends on locked door** (explicit) | Stage 3 overview has short strip; Lock core is Stage 2 |

STAGE3-CORE-LIST already names three left-outs; table above is the fuller gap vs Stage 2 parity + roadmap.

---

## Questions for Prima (batch 1 — ≤5)

**NR1 · NN99 in NN00 v2.**  
Proposed: Add numbered **§2 · NN99 continuation** with svg chain NN00→NN99→next NN00, or edit Changes card to say "host note only" until §2 exists.  
Why: RQ5 not done; changes card overclaims.

**NR2 · Overview Open questions.**  
Proposed: Remove S2-Q1/S2-Q2 from Overview Open (answered in md); add S2-D10 for t813u or cross-link `PRIMA-ANSWERS.md`.  
Why: fix 13 partly; avoid two truths.

**NR3 · Lock refuse label.**  
Proposed: Move labels fully left of x=30 or place on horizontal segment away from Person box and yellow stroke.  
Why: fix 12 partly; Prima render.

**NR4 · Stage 3 roadmap built items.**  
Proposed: Next Stage 3 core after Overview = **First proof** (Part F + face 09 + T5/K11), not only guardianship.  
Why: `ROADMAP-2026-11-18.md` § Stage 3 built list.

**NR5 · Stage 3 markup.**  
Proposed: Remove duplicate `</main>` in `Stage 3 Overview Core Design.html` before next publish.  
Why: validator / browser DOM.

---

## Matthew-only (unchanged from REVIEW-1 where still open)

- Seat R41 door sense over R13 reading (amendment Follow-up C).  
- N4 job range inside 1400 / 2400 when bands open.  
- Templates band hundred (Q9).  
- Prima assumptions (S2-Q3/Q4/Q6/Q9, most S3-Q*) until Matthew confirms.

---

## References

- Design: `62614bbf` on `cursor/stage2-cores-2026-12-09`.  
- `CHANGES-v2.md`, `PRIMA-ANSWERS.md`, `QUESTIONS-FOR-PRIMA.md` (Stage 2 v2).  
- `docs/spec/STAGE-PAGE-SPACES.md` §2–3; `docs/spec/drafts/GUARDIAN-LAYER.md`.  
- `docs/design/ROADMAP-2026-11-18.md` Stage 2–3.  
- `docs/design/DECISIONS-INDEX.md` D141, D156.