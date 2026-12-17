# REVIEW-1 — Stage 2 core proposals

Checker: Cursor (checker).  
Base: `cursor/stage2-cores-2026-12-09` @ `10689b90`.  
Date: 2026-12-09.  
Scope: `docs/design/cores/stage2/` (seven HTML cores + list + questions).  
Do not treat this file as seated law.

---

## Summary

The set matches Matthew's Stage 2 framing ask (1000 / N0·N4·N7, lock the door, NN00/NN01, wf templates, design-only).  
Conflicts C1–C4 in `QUESTIONS-FOR-PRIMA.md` are shown honestly.  
Main gaps: internal draft-vs-ready wording, a few Decided cards not quoting Matthew, one SVG geometry breach, t828u-only pass-cycle nuance.

---

## Verdict per page

| Page | Verdict |
|------|---------|
| Stage 2 Overview Core Design.html | **fixes needed** |
| Lock the Door Core Design.html | **fixes needed** |
| NN00 Register Core Design.html | **fixes needed** (small) |
| NN01 Master Core Design.html | **fixes needed** |
| Band Open Core Design.html | **fixes needed** |
| Sign-in and Writer Core Design.html | **fixes needed** |
| Stage 2 Labs Core Design.html | **fits** (small polish optional) |

Supporting: `STAGE2-CORE-LIST.md` **fits**. `QUESTIONS-FOR-PRIMA.md` **fits** (batch 2 still owed).

---

## Concrete fixes (numbered)

1. **Band open vs register state — contradicts S2-Q5.** `Band Open Core Design.html` last step: "Band ready · packs can be built" (svg ~line 240). NN00 screen says "Register … drafted" (~line 251). S2-Q5 proposes `draft` until Matthew seats. **Fix:** Say "drafted · framing only" or match chosen default everywhere. Cite: `QUESTIONS-FOR-PRIMA.md` S2-Q5; kit `NN00-REGISTER-TEMPLATE.md` state UNKNOWN (`cloud/stage2-spec-kit-2026-11-29`).

2. **Overview N7 band chip incomplete.** Thousand map shows `reg 1700` only on N7 (~line 234); N0 and N4 show reg + master. **Fix:** Add `master 1701` on N7 box. Cite: `STAGE2-CORE-LIST.md` row 7; Note 6 pattern in `STAGE-PAGE-SPACES-NOTES.md`.

3. **NN01 SVG — lines cross a box.** Teal link lines between NN00 and NN01 cut through the "Face 04 frame" box (`NN01 Master Core Design.html` svg ~lines 229–231). **Fix:** Route lines on the right loop per `docs/design/cores/README.md` §5 (no line crosses a box). Headless check: `/opt/cursor/artifacts/stage2-core-screens/NN01 Master Core Design-svg.png`.

4. **Decided cards must quote Matthew, not spec voice.** `S2-D5` quote does not match Note 1 verbatim ("Register is controlled…" vs "The register should be controlled by the compute…"). **Fix:** Use Note 1 words in `NN00 Register Core Design.html` ~lines 257–258. Cite: `STAGE-PAGE-SPACES-NOTES.md` Note 1.

5. **`S2-D3` is not Matthew's words.** Lock page quotes `docs/spec/AGENTS.md` in Decided (~line 266). **Fix:** Move to a non-decided note, or quote Matthew when he seats lock-the-door (roadmap names goal; AGENTS.md is Prima spec). Cite: `docs/design/cores/README.md` §6.

6. **`S2-D6` quote is partial on door.** Card quotes only "NN00 is the registry / door in"; Note 2 defines door as **NN00 + NN99** pair. **Fix:** Quote the sentinel-pair sentence (or add second line on card). Cite: `STAGE-PAGE-SPACES-NOTES.md` Note 2; tension with `DIRECTOR-RULINGS.md` R13 (amendment pending — already in C2).

7. **Pass cycle / close — t828u not seated.** Sign-in Decided uses `t828u` paraphrase (~lines 256, 235). wf v5 seats `t823u` for cycle (`wf Core Design.html` ~line 759). User brief t828u is not in repo. **Fix:** Label t828u card as **proposed / unconfirmed** until Matthew repeats; keep t823u authoritative for cycle string. Cite: `QUESTIONS-FOR-PRIMA.md` C4.

8. **"Only the Prime closes" — needs Matthew.** Sign-in svg footnote (~line 235). wf v5: sub-lead never closes (`wf Core Design.html` ~lines 674–710). No DIRECTOR-RULINGS line for "only Prime closes" (brief only). **Fix:** Open question or Decided only after Matthew quotes. Do not override wf sub-lead rules.

9. **SVG text below 12.5px.** All seven pages use `.t-sub` at 11.5px (~line 73). README §5: no text smaller than 12.5px. **Fix:** Bump `.t-sub` / table `th` to ≥12.5px (match Pack v5 overrides). Cite: `docs/design/cores/README.md` §5.

10. **Overview MVP order vs roadmap K8.** Diagram orders "1 Plan band" before "2 Lock door" (~lines 252–255). Roadmap §3 lists compute-only write as Stage 2 built work. **Fix:** Add caption that this is **page-setup design order**, not kernel pass order—or swap if Prima agrees K8 frames first. Cite: `docs/design/ROADMAP-2026-11-18.md` §3; t813u framing-first.

11. **Sign-in top row — arrows weak.** Horizontal lines (~line 232) have no markers; flow is easy to misread. **Fix:** Add one-way markers or labels (README §5 arrows). Optional polish.

12. **Lock the Door — yellow refuse label tight on Stage 1 box.** "direct write refused" sits on the vertical refuse arrow (~lines 242–243). **Fix:** Nudge label left or shorten line so label does not sit on the Person box edge. Screenshot: `Lock the Door Core Design-svg.png`.

13. **Decided section uses message ids inconsistently.** Good: `t823u` on Sign-in. Mix: `t813u` on Overview without S2-Dn. **Fix:** Either all `S2-Dn` with source line, or quote id + label per README §6. Optional consistency.

14. **`QUESTIONS-FOR-PRIMA.md` batch 2.** S2-Q6–S2-Q9 live on HTML pages only. **Fix:** Add batch 2 to the md file when Prima publishes (≤5 per batch). Cite: README §3.

---

## Render check (headless Chromium, light `color_scheme`)

- **Always dark:** OK on all seven pages (`body` bg `rgb(18, 22, 20)` with light theme). "Always dark" block present (~line 155), matches Pack v5.
- **Geometry:** NN01 link lines cross frame box (fix #3). Others readable; no major overlap on Overview, Band Open, NN00, Labs, Sign-in.
- Artifacts: `/opt/cursor/artifacts/stage2-core-screens/`

---

## Coverage (Stage 2 needs vs this batch)

**In scope and well placed:** thousand map (N0/N4/N7), lock/gate framing, NN00/NN01, band open, sign-in/writer list, N7 labs, wf templates (C1), pass/return/06 split (t823u), parked execution vs design (C1).

**Missing (OK if left named in list):** NN99 continuation page core; templates **band** hundred (TEMPLATE-FIELDS Q9); N4 job page range (Follow-up C); SeqAddr amendment seated text; fsync/crash cores (t813u later). `STAGE2-CORE-LIST.md` "Left out" table is accurate.

**Risky if silent:** R13 ("door" = all-zero sentinel) vs Note 2 — designs use Note 2; keep R13 + amendment pointer on every door claim (NN00 does in host text; repeat on Overview once).

---

## S2-Q1–S2-Q9 — proposed answers vs rulings

| Id | Proposed answer fits? | Note |
|----|----------------------|------|
| S2-Q1 | **Yes**, pending Matthew | Matches tonight ask + `STAGE-PAGE-SPACES.md` §0 park for **work**, not design HTML. |
| S2-Q2 | **Yes** | `90.50.10` in kit `00-REGISTRY-FIELDS-2026-11-29.md` (draft branch). |
| S2-Q3 | **Yes** | t813u; OS account not in core drawings. |
| S2-Q4 | **Yes**, path open | Roadmap writer list outside `books/`; exact path for K8. |
| S2-Q5 | **Yes**, pending Matthew | Aligns with kit UNKNOWN and parked execution; **conflicts** Band Open "ready" (fix #1). |
| S2-Q6 | **Yes**, pending Matthew | NN01 kit: page type UNKNOWN; `workflow` + master role is reasonable draft read. |
| S2-Q7 | **Yes** | Frame-only; do not seat CLI; wf build band mode matches C1. |
| S2-Q8 | **Yes with care** | wf v5 allows sub-lead sign-in; scope must not imply sub-lead **closes** (wf forbids). |
| S2-Q9 | **Yes** | Framing; lab titles at 1700 open — matches Note 5 and t432 reusable labs. |

---

## Assumptions A1–A8

| Id | Fits? |
|----|-------|
| A1 | **Yes** — ask record; must get S2-Q1 from Matthew. |
| A2 | **Yes** — kit + STAGE-PLAN 90.50.10. |
| A3 | **Yes** — t824u brief. |
| A4 | **Yes** — t813u; later boxes labeled LATER. |
| A5 | **Mostly** — cycle from t823u; ready/return timing from t828u brief only (fix #7). |
| A6 | **Yes** — t724u design-only. |
| A7 | **Yes** — README §6 prefix rule. |
| A8 | **Yes** — P4 drafts marked DRAFT on screens. |

---

## Conflicts C1–C4

| Id | Shown correctly? |
|----|------------------|
| C1 | **Yes** — status proposal; S2-Q1. |
| C2 | **Yes** — Note 2; do not delete R13. |
| C3 | **Yes** — Labs core; Stage 1 0700 unchanged. |
| C4 | **Yes** — but Sign-in Decided should not treat t828u as seated (fix #7). |

---

## Recommended answers for Prima (designer questions)

Use the **Proposed** lines in `QUESTIONS-FOR-PRIMA.md` for S2-Q1–Q5 and the HTML pages for Q6–Q9, with fixes #1 and #7 applied before Matthew sees pages.

---

## New questions for Prima (batch 1 — ≤5)

**RQ1 · Seat design unpark?**  
Proposed: Matthew confirms S2-Q1: design + draft pages OK; `05.NN` builder passes stay parked until explicit unpark.  
Why: `STAGE-PAGE-SPACES.md` line 9 vs tonight core work.

**RQ2 · Band state at first open?**  
Proposed: `draft` on NN00 until Prime seats band; screens say "drafted" not "ready".  
Why: fixes #1; kit template state UNKNOWN.

**RQ3 · MVP setup order?**  
Proposed: Ask Matthew whether core **reading** order (Overview: plan → lock → N4 → labs) is OK for page setup, or K8 lock must precede plan band in docs.  
Why: fix #10 vs roadmap K8.

**RQ4 · Quote t828u for Decided?**  
Proposed: Do not move t828u into green Decided until Matthew's words are in repo (message id + quote). Keep t823u cycle on Overview/Sign-in.  
Why: C4; wf v5 authority.

**RQ5 · NN99 core in batch 2?**  
Proposed: Add short NN99 continuation core or expand NN00 § host to a second numbered section with NN99 svg.  
Why: Note 2 pair; door claims incomplete without NN99 on the map.

---

## New questions for Prima (batch 2 — ≤5)

**RQ6 · "Only Prime closes" ruling?**  
Proposed: Ask Matthew to confirm or narrow wf v5 (Prime vs sub-lead). Until then, diagram footnote = **proposal**.  
Why: fix #8; not in DIRECTOR-RULINGS.

**RQ7 · R40/R41 seating?**  
Proposed: When filing Stage 2+ door sense, record as new ruling entries that **point at** R13 and Note 2 (axiom 6).  
Why: `RULINGS-TO-RECORD-2026-11-29-DRAFT.md` R41 proposal.

**RQ8 · N4 job range on drawings?**  
Proposed: Keep "TBD" on Overview; do not draw NN02–NN98 as law until Matthew seats amendment default (NN02–NN98 proposal in kit).  
Why: `STAGE-PAGE-SPACES.md` §1.3; NOTES Prima note 1.

---

## Needs Matthew (no ruling covers it)

- S2-Q1 design vs execution unpark (C1).  
- S2-Q5 default `state` on NN00 open.  
- t828u ready/return timing and "only Prime closes" if not same as wf v5 t823u block.  
- Seating R41 door sense over R13 reading (amendment Follow-up C).  
- N4 job page range inside 1400 band.  
- Templates band hundred (Q9).  
- Confirmation that tonight's core batch matches his "start Stage 2 cores" ask (assumption A1).

---

## No wrong overrides found

- wf compute + templates (C1): aligned with `wf Core Design.html`.  
- Worker note in return, 06 for leads: aligned with t823u / wf v5.  
- Stage 2+ labs 1700, not shared 0700: Note 5–6.  
- Stage 1 not retrofitted: stated.  
- No code committed (t724u).  
- No claim that Stage 2 execution is unparked.

---

## References (compare baseline)

- Cores style: `docs/design/cores/README.md`, `core-template.html`, `Pack Design.html`, `wf Core Design.html` (`claude-build/cores-2026-12-09` @ `e3c4aee3` — same always-dark override as this branch).  
- Law / map: `docs/spec/DIRECTOR-RULINGS.md`, `Axioms.md`, `STAGE-PAGE-SPACES.md`, `STAGE-PAGE-SPACES-NOTES.md`, `seqAddr.md` (workflow `f8ae3863` cited in task; current `prima/build` copies used where identical).  
- Kit: `cloud/stage2-spec-kit-2026-11-29` NN00/NN01 templates, amendment draft, `ROADMAP-2026-11-18.md` Stage 2.