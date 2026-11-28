# Stage 1 status and Codex sub-lead draft

For Prima. Matthew asked (t623u). Sub-leads stay on their own branches and report to Prima (t622u).
t622u and t623u are UNKNOWN in the repo text today (rg finds none).

Written Sat Nov 28 2026 by Cursor-C for Prima.
Pins: `returns` `3092d492`, `packs` `c697e035`, `prima/build` tip at write time.
PAGES.csv from Codex X3 at `bc38979b`. X6 note at `3092d492`.

This is a plan page. Not a wf page. Proposal only until Prima and Matthew decide.

---

# Part A: Stage 1 status

## 1. What Stage 1 is, and Done-when

Stage 1 is roadmap stage 1, "WF for daily use", band 0400-0499.
Cite: `docs/design/STAGE-PLAN-90.50.10.md:23-25`.

Quoted Done-when (stage plan):
"Done when: every page below is closed `passed`; the stage review step has run; and
Matthew has said go, hold or redo (section 7)."
Cite: `STAGE-PLAN-90.50.10.md:24-25`.

MVP target is page 0498.
"Stage 1 closes only when section 4 passes."
Cite: `docs/plan/MVP-GOAL-PROPOSAL.md:156`.
Section 4 is the 11 acceptance lines at `MVP-GOAL-PROPOSAL.md:89-137`.

## 2. Stage 1 page table

Source: `labs/stage1-route/PAGES.csv` @ `bc38979b` (24 rows: 0403-0425 and 0498).
0426 is on the route and has logs, but X3's CSV omits it (README:44 lists those 24 only).
Last log = last line of `.workshop/logs/<page>/log.jsonl` on `returns` `3092d492`, or packs if returns absent.
"Code on returns" from the CSV column (blank = not closed / not filled).

| Page | What | State | Last log | Code on returns |
|---|---|---|---|---|
| 0403 | Address guard | closed passed (packs); returns stopped at elevate | returns e9 elevate | yes `d9110934` |
| 0404 | Design review in returns | closed failed (05.02; cards accepted) | returns e22 close failed | yes `954ba76a` |
| 0405 | Unused Windows-test slot | not started (unused; work moved to 0416) | ABSENT | (blank) |
| 0406 | Two-way needs links | not started | ABSENT | (blank) |
| 0407 | Band door type and contents | closed failed (cards accepted; lab trial carried) | returns e12 close failed | yes `38a9b7f1` |
| 0408 | Withdraw an unclaimed pack | closed failed (cards accepted; lab trial carried) | returns e11 close failed | yes `e2140ad8` |
| 0409 | Retire a page | not started (Q1 open) | ABSENT | (blank) |
| 0410 | Unused security slot | not started (unused / Stage 2) | ABSENT | (blank) |
| 0411 | Runner starts a page | not started | ABSENT | (blank) |
| 0412 | Runner records Matthew's grant | not started | ABSENT | (blank) |
| 0413 | Work order view | not started | ABSENT | (blank) |
| 0414 | Builder name in prompts | not started (Q4 open) | ABSENT | (blank) |
| 0415 | Windows log folder sync | closed passed | returns e11 close passed | yes `0e7708d3` |
| 0416 | Windows tests and Linux parity | closed failed (cards accepted) | returns e12 close failed | no `c5bde1e2` (pass branch only) |
| 0417 | Publish pass views on return | not started | ABSENT | (blank) |
| 0418 | Core seated 05 | packed, unclaimed (held) | packs e6 pack; returns ABSENT | (blank) |
| 0419 | Windows pack-check quoting | closed passed (05.02) | returns e22 close passed | yes `fa82cf29` |
| 0420 | Recover a dead lock | not started (Q2 open) | ABSENT | (blank) |
| 0421 | wf seated 05 | not started (Q3 open) | ABSENT | (blank) |
| 0422 | Worker-report automation | open (init + faces; no pack) | packs e5 face; returns ABSENT | (blank) |
| 0423 | One worker per page | closed failed latest (05.03; w02 carried to 05.04). 05.02 had closed passed | returns e33 close failed | no `f1e2481a` (05.03 on pass branch) |
| 0424 | Book board | packed, unclaimed (held) | returns e7 pack | (blank) |
| 0425 | Book Prime | not started (draft text only) | ABSENT | (blank) |
| 0426 | Split commands (golden then move) | packed, unclaimed (held). Not in PAGES.csv | returns e8 pack | UNKNOWN in CSV |
| 0498 | MVP walkthrough | not started | ABSENT | (blank) |

## 3. Finished and testable today

- 0415 closed passed. Code on returns. Cite: PAGES.csv; log e11.
- 0419.05.02 closed passed. Lab `tests/lab_0419.rs` on returns. Cite: log e22; week page:24.
- 0403 closed passed on packs (returns log ends at elevate e9). Cite: PAGES.csv; packs e12.
- 0423.05.02 closed passed (lockout). Workers still run pinned a823, so closed ≠ live. Cite: catch row 14; week page:47.
- Lab batch 1 is checked: Claude C2/C3/C21 PASS; Codex X2/X3/X6 PASS. Cite: `BATCH1-CLAUDE-CHECK-2026-11-28.md`, `BATCH1-CODEX-CHECK-2026-11-28.md`.
- No Grok build pass is open. Three packs sit packed and held: 0426.05.01, 0424.05.01, 0418.05.01. Cite: week page:22.

## 4. What is left, in order

1. **Matthew grant** for `tests/page_0407.rs` on 0423, then pack **0423.05.04**. Blocks: Matthew grant; N1/N2 (defaults exist). Cite: week page:80,236-238.
2. **0408.05.02** (withdrawn counts as final for draft) + **0701 trial**. Blocks: 0423.05.04; M2 (Q13). Cite: week page:90-91; catch row 19.
3. **Recorded pin move** past 0423. Blocks: Matthew pin OK; question 2 (where pin is recorded). Cite: week page:96-101; catch row 14.
4. **0424 / 0418 / 0416** replacement passes. Blocks: pin; M2; M5 (H3) for 0418; X4/X5/X6 text. Cite: week page:103-109; X6 `No.` @ `3092d492`.
5. **0426** golden then move. Blocks: M1 (set-prime); M2; 0424 first (DW4). Cite: week page:115; Monday list M1.
6. **0425 → 0422 → 0409/0406… → 0498**. Blocks: earlier closes; Q1–Q4; R1 booking. Cite: stage1-route README route block; QUESTIONS.md Q1–Q4.
7. **0498 run + Matthew go**. Blocks: section 4 evidence. Cite: MVP-GOAL-PROPOSAL.md:89-137.

## 5. Open Matthew questions that block Stage 1

One line each. Sources: work page questions, Monday list M1–M6, N1–N3.

1. **0409 scope (Q1 / Codex Q1):** keep on route? Blocks 0409 and 0407 dropped-page. Default A keep. `WORK-PAGE-2026-11-30.md:142-144`.
2. **Where is the live pin recorded? (Q2):** blocks C4–C7 and the pin move. Default A face 08 of door 0400. `:145-148`.
3. **M1 set-prime 0426 (and 0422) to prima:** blocks 0426 close. Default A yes. Monday list M1.
4. **M2 / Q13 three held packs:** withdraw-then-repack fails today (catch 19). Blocks 0424/0426/0418 repacks. Default A hold until wf fix. Monday list M2.
5. **M5 / H3 05 pass board address:** blocks 0418. Default A derived, no address. Monday list M5; X6.
6. **Draft-page Q1,Q3–Q8 and Q5 default clash:** blocks draft design packs; Q5 star differs on work page vs QUESTIONS.md. `:152-158`; catch row 20.
7. **Codex Q2–Q4 (0420, 0421, 0414):** scope of later pages. Defaults after 0498 / v5. `:160-164`.
8. **N1 assertion edits in 0423.05.04:** default A yes with cites. week page:218-222.
9. **N2 how pass-branch code reaches the pin:** default A chain. week page:224-228.
10. **M3 sub-lead roles:** this Part B. Monday list M3.
11. **Grant command** for `tests/page_0407.rs`: not a lettered Q, but blocks packing 0423.05.04. week page:236-238.

## 6. Rough count

4 of 24 CSV pages have a passing close (0403, 0415, 0419, 0423.05.02).
Cite: `labs/stage1-route/README.md:48-52` @ returns (X3 pin family); week page:21.
3 of those look finished for their own scope (0403, 0415, 0419).
0423 still needs 05.04.
0426 is a 25th live Stage 1 page missing from the CSV (UNKNOWN why X3 dropped it).

---

# Part B: Codex sub-lead draft (proposal only)

## 1. Role

Codex leads one team:
- Grok Builder A and Grok Builder B (Cursor cloud Grok 4.5),
- Grok-Check (Matthew's local checker),
- one designer.

Codex designs the task as a page.
It may create the sub-pages it needs.
It packs with wf and assigns builders.
Builders build. Grok-Check checks.
Codex reviews and reports to Prima.
Prima, then Matthew, approve.
Codex never closes its own build or signs off its own work.
(Axiom 9; AGENTS.md checker row on returns.)

Branch rule (t622u, not in repo text): each worker uses its own branch, e.g. `sublead/codex/<page>`, `builder/grok-a/<page>`.
Nobody pushes to `prima/build`, `returns`, `packs`, or `main` except through Prima.

Note vs standing file: `docs/plan/SUB-LEADS.md:25` today forbids sub-lead pack.
This draft asks Matthew to allow pack for Codex's track only, still no signoff/close.
M3 default today pauses Claude lead and keeps Codex lab-only. Cite: Monday list M3 option A.

## 2. Candidate tasks

### Top pick: 0701 lab trial for 0408 withdraw (`tests/lab_0408.rs`)

Why: Stage 1 left evidence for 0408 (catch row 2; PAGES.csv missing lab trial).
No lettered Matthew question blocks it.
Lane is free: week page:83 says 0423.05.04 will not touch `tests/lab_0408.rs`.
Does not clash with Claude folders or held X4/X5.
Absorbs ready Codex pack X13 into the page design (`CODEX-QUEUE.md:19`).
Done-when (test you can run): `cargo test --test lab_0408` passes on the return commit; fails as designed on pinned a823 without the page code (same shape as 0419 lab close note, 0419 e22).
Size: small. One design/pack pass, one builder pass, one check. About one half-day of wall time if relays are prompt.

### Backup A: 0423.05.04 finish lockout test suite

Why: first critical gate on the route (README; week Wave 1).
Letter questions N1/N2 have defaults.
Still needs Matthew's grant command for `tests/page_0407.rs` (week page:236-238).
Done-when: pack checks green; `cargo test --no-fail-fast` pasted; carried w02 closed or named.
Size: medium. One builder (Grok-2 named), one check, Prima Linux re-run (catch 16).

### Backup B: 0424 book-board replacement (after 0423 chain)

Why: MVP criterion 6 needs holder/step/next (`MVP-GOAL-PROPOSAL.md:114-117`).
Blocked today by 0423.05.04 and M2 (held 05.01).
Done-when: `cargo test --lib` and `cargo test --test page_0424` on the box (packs 0424 Done-when text).
Size: medium. Needs X5 text first (`CODEX-QUEUE.md:31`).

## 3. Page plan for the top pick

Parent page: 0701 (existing lab), new pass (next free 05.NN after 05.04).
Or Codex may open a thin design sub-page under `labs/` for pack text only, then Prima packs 0701.

| Step | Who | Branch (example) | Check |
|---|---|---|---|
| 1. Write face 01 / pack text / Done-when (from X13 job) | Codex (+ designer if layout help) | `sublead/codex/0701-lab-0408` | Prima reviews text; no wf close |
| 2. Prima packs with wf (or Matthew allows Codex pack this track) | Prima (default) | packs via Prima | pack hash on packs |
| 3. Build `tests/lab_0408.rs` only | Grok Builder A | `builder/grok-a/0701-lab-0408` | `cargo test --test lab_0408` |
| 4. Independent check | Grok-Check | local check folder | `wf check`; never own build |
| 5. Optional hostile case page | Grok Builder B | `builder/grok-b/0701-lab-0408-h` | second check |
| 6. Review + report to Prima | Codex | sub-lead branch | recommend pass/fail |
| 7. Signoff + close | Prima, then Matthew if needed | returns/packs through Prima | Codex does not close |

Order: 1 → 2 → 3 → 4 → (5) → 6 → 7.
Stop if any step needs a file outside the grant.

## 4. Risks and controls

| Risk | Control |
|---|---|
| Budget / usage (week was 97.6%; Grok share UNKNOWN) `WEEKLY-2026-11-26.md:4-6` | One page only. Stop at Prima report. No burn past Matthew's mark. |
| Lane clash (catch row 3: both leads locked same files) | One grant. `tests/lab_0408.rs` only. Re-check QUEUE before pack. |
| Rule break: prompt blanks (catch 17); wrong path (catch 13); word-cap split (catch 26) | Filled prompts. Real clone paths. One file limits. |
| Sub-lead packs vs SUB-LEADS.md:25 | Default: Prima packs. Codex packs only if Matthew picks that in B.5. |
| Codex never signs own work (axiom 9; catch 6) | Grok-Check checks. Prima closes. |
| Branch leak to returns/packs/prima/build | t622u: workers stay on `sublead/*` and `builder/*`. Prima alone merges. |
| Lab trial superseded by later 0408.05.02 | Accept as evidence of today's withdraw; re-trial after 05.02 (week Wave 2). |

## 5. What Matthew must decide

1. May Codex lead this lab-trial page with 2 Grok builders, Grok-Check, and a designer, reporting only to Prima? **Yes (default)** / No.
2. Who packs: Prima only as today (`SUB-LEADS.md:25`), or Codex may pack its track only (still no signoff/close)? **Prima packs (default)** / Codex may pack.
3. Top task: 0701 lab_0408 now, or wait and start 0423.05.04 after you run the grant? **lab_0408 now (default)** / 0423.05.04 first.
4. Worker branches: enforce `sublead/codex/<page>` and `builder/grok-*/<page>` with Prima-only push to returns/packs? **Yes (default, t622u)** / keep today's shared returns writer model for builders.

---

End. Under ~2,000 words. Facts cited; UNKNOWN marked.
