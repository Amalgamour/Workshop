# v17 rulings to confirm (CD-D11 to CD-D50)

**PROPOSAL / worksheet. Not seated.** Prima, Mon Dec 7, 2026, CST. Matthew said "Let's confirm them all now" (card t776s3502, about 1:50 PM CST, 2:50 PM EST).

## What this is

Forty rows in v17 (`docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`) carry the note "source: unconfirmed (Matthew in chat with Claude, Nov 30-Dec 1; no message id or EST time recorded)". This list groups them in 7 themes so Matthew can answer one theme at a time.

**How to answer a theme:** "yes" (confirm all in it), or name the ids to change. A "yes" is recorded with the clock time and card id. Nothing is marked confirmed until he says so (rule from the v17 review, section 4).

**Likely source** means: where I could find any trace. The chat with Claude is not in the repo, and my transcript search found nothing, so for most rows the only trace is the short quote carried in v17's own row. No message id exists for any of them. All "likely source" cells below are v17's own quote or "none found". I did not invent any.

**Flags:** CONFLICT = clashes with a recorded ruling. NARROWED / OVERRULED = a later recorded ruling already changed it (v17 says so in its own row). WORDING = leftover wording noted in v17 (items 1-9).

## Theme 1. Where it runs and who can reach it (5)

| Id | Plain words | Likely source | Flag |
|---|---|---|---|
| CD-D11 | The clerk runs first on Matthew's PC. A VPS comes later, once the clerk is proven. Pay for nothing until then. | Matthew, "batch 1". No quote in v17. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D16 | Only builders on Matthew's PC can reach the clerk. Cloud builders keep using wf on GitHub. | Quote starts "yes local only for now. We'll wait on ..." | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); SUPERSEDED by CD-D58 for the confirmation. Kept as record. 
| CD-D29 | Today's wf auto-release change is Prima's job to bring to Matthew. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Check against CD-D39: no conflict found (unreviewed by me today beyond the earlier note). 
| CD-D47 | No GitHub mirror. Sign-in is not hosted on GitHub. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); SUPERSEDED by CD-D56 (mirror kept). Kept as record. 
| CD-D48 | Later wf changes are not Claude's concern. They are Prima's lane. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 

## Theme 2. People, names, authority, budgets (8)

| Id | Plain words | Likely source | Flag |
|---|---|---|---|
| CD-D14 | A builder's slot name is its wf name. One name, case ignored. | Quote: "Yes I agree" | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D15 | Matthew registers. Matthew or Prima (as proxy) revokes. A proxy grant is in force right away, shown "not yet confirmed". | Quote: "Yes" | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Clash settled by D138: CD-D52 wins; Prima may register during construction. 
| CD-D31 | Revoking a desk blocks the books and shelves under it. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D44 | Every workshop employee has an access level, set at sign-in. Honor system for now. Security later. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Clash settled by D139, refined by D143: local sign-in works unsecured now; cloud waits for the thin key (t766s3450 stays for cloud). 
| CD-D46 | People levels: user, power user, lead, director. Models need levels too. | Quote: "for humans that is good, we need it for models as well" | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D50 | Model levels: worker, checker, sub-lead, lead. Each model gets one level. | Quote: "Yes, those four" | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Clash settled by D141: reword 'Lead' to Lead/Prime; a sub-lead never closes. 
| CD-D20 | A budget is granted per band on its NN01 page. A request over budget goes to Matthew's grant queue. | Quote: "Yes that is fine" | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D23 | Budgets are planned, not built, until the critical path works. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 

## Theme 3. Registries (5)

| Id | Plain words | Likely source | Flag |
|---|---|---|---|
| CD-D13 | A book's users are listed on page 0010. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); SUPERSEDED by CD-D53. Kept as record. 
| CD-D17 | A builder is registered in the band (NN00) and the book (0010). | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Reading confirmed: the band half (NN00) stands; book registration means face 00 (CD-D53). 
| CD-D19 | A revoke does not run on the kernel desk. The registry it goes through is on the local desk. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Re-checked against CD-D53: CD-D53 itself says CD-D19 stays as a placement rule, pointed at face 00, on the local desk. No conflict. 
| CD-D22 | Every book, shelf and desk has a registry on page 0010. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); SUPERSEDED by CD-D53. Kept as record. 
| CD-D27 | A builder must be registered (book and band) and have a page with a 05.NN counter. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Reading confirmed: book registration means face 00; the band half (NN00) stands. 

## Theme 4. Band layout and addresses (5)

| Id | Plain words | Likely source | Flag |
|---|---|---|---|
| CD-D12 | Band layout: NN00 sentinel, NN01 stage/goals/MVP/spec, NN02-NN97 slots. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Wording fix: the 12NN example reads as the dev band 14NN. New bands only; 0400 is not retrofitted. 
| CD-D18 | NN99 is the end sentinel. It bridges to a continuation band. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D21 | A continuation goes to the next hundred band. NN99's map names it. | Quote: "the next hundred band is the next best place for a ..." | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Wording fix: '1299 bridges to 1300' reads as the next free hundred of the same band type. 
| CD-D25 | All of an address is lowercase. Titles may use capitals elsewhere. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D26 | If the next hundred band is taken, use the next ideal open one. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 

## Theme 5. What models see (3)

| Id | Plain words | Likely source | Flag |
|---|---|---|---|
| CD-D40 | A model gets only the content. Addresses are hidden from it. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Reading confirmed: as narrowed by CD-D51 (a worker sees only its assigned book). 
| CD-D42 | A model cites a page by page number and title. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D43 | Who may see addresses depends on authority. Most never do. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Reading confirmed: as narrowed by CD-D51. 

## Theme 6. The template book (7)

| Id | Plain words | Likely source | Flag |
|---|---|---|---|
| CD-D24 | The template book will be seated at 00.00.02. For now we just need one. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D34 | A pack is checked against the template version it was made with. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D35 | The work book is a book in the library. Same writer, same chain. | Quote: "Yes it is." | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D37 | The template book never finishes. It keeps improving. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Clash settled by D140: temporary book now; registered for all desks only after test and vet; keeps growing. 
| CD-D38 | A template holds: how to do the work, what to fill, what may be edited, and where to find kernel references. Instructions, not screens. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D41 | When the template book is first seated is not a concern now. Build first. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D45 | "templates" in address or title is already solved. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 

## Theme 7. How work moves, failure, and the guardian (7)

| Id | Plain words | Likely source | Flag |
|---|---|---|---|
| CD-D28 | On a failure, switch to hand-written work or report. A return is always required. A failure is information. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Wording fix: the leftover wording (writer re-opens the claim for the same worker after a failed check) is dropped. 
| CD-D30 | The guardian is a concept for now. It is why every face, pack and return gets a template. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D32 | A failed return needs no new fields. It is the same open to return tail. | Quote: "Returns have tails that is already settled." | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D33 | Until the guardian exists, today's basic checker runs the checks. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D36 | Pack states map to tails: draft, pack, open, return, review, bare (closed). | Quote: "Yes I agree write it up" | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST) 
| CD-D39 | Face 01 holds goals and MVP, 04 the why, 05 the passes. Prime marks 01 complete when the MVP is met. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Checked against D130: both say climb 05.CC; D130 puts the seat and fingerprint list on face 00 and 00.counter, with the 05 header a printed pointer. CD-D39 is silent on where the seat is recorded. No conflict. 
| CD-D49 | The full secret scan is the guardian's job, later. | None found. | CONFIRMED (t776s3515, Dec 8 2026, 9:35 AM CST); Reading confirmed: refined by CD-D54 (one read-only secret check before the clerk's first write). 

## Count check

5 + 8 + 5 + 5 + 3 + 7 + 7 = 40.

## Settled clashes (Dec 8, 2026, 9:30 AM CST, card t776s3510)

| # | Clash | Matthew's answer | D row |
|---|---|---|---|
| 1 | CD-D15 vs CD-D52 (registration) | **Settled: D52 wins.** Prima (the lead) may register during construction. | D138 |
| 2 | CD-D44 honor system vs thin key | **Settled for construction:** "Currently we use the log in but we don't secure it. We make it work first. This is the concept: complete a successful design, then secure it." Securing (thin key) comes after the design proves out. | D139 |
| 3 | CD-D37 never finishes vs CD-D6 / N9 first seat | **Settled:** "We'll always be updating the template book. But to become registered and available for any desk to use, we must test and vet it. So we use a temp book for now." Temporary book now; registration for all desks only after test and vet; the book keeps growing. | D140 |
| 4 | CD-D50 "Lead closes" wording | **Settled:** "Lead is prime/prima, sorry for the confusion. You can mark as lead/prime." Reword to Lead/Prime. | D141 |
| 5 | Keys in the v17 drawing | **Settled:** "Mark as under construction and park in a stage of the build." Parked in the later stage "Front door, sign-in, per-builder keys, punch clock" (Stage 1 doc, later-stages list). | D142 |

**Open point on clash 2:** the Dec 1 ruling t766s3450 says cloud sign-in stays off until the thin key exists. D139 does not say whether that is lifted for cloud. Raise it before any cloud sign-in.

v17 itself is not edited. These notes live here and in `DECISIONS-INDEX.md`.

## Conflicts that need Matthew's eye first (now settled, see above)

1. CD-D15 vs CD-D52 (registration). Proposed: CD-D52 wins during construction.
2. CD-D44 honor system vs the thin-key ruling for cloud sign-in. Proposed: honor system for local only.
3. CD-D37 never finishes vs CD-D6 and N9 first-seat test. Proposed: first seat still waits for N9; improvement continues after.
4. CD-D50 "Lead closes" wording. Proposed: Prime closes.
5. The "keys" wording in the drawing. Ruling: thin per-builder key first; full key store later (t766s3450).

## Not verified

- No source with a message id exists for any of the 40. Transcript search of this bot found nothing for them.
- I read rows from the v17 HTML text (the .md carries only the leftover-wording list). Long rows were cut in my read; plain-words lines are my summary.

Model: Grok Bot (Prima)

## Status after Dec 8, 2026, 9:35 AM CST (card t776s3515)

Matthew confirmed all 40 rulings, themes 1-7, as presented, with Prima's stated readings (D144). The five clashes were settled on Dec 8, 9:30 AM CST (card t776s3510, D138-D142). Cloud sign-in is D143: local sign-in works unsecured now; cloud waits for the thin key.
- Source for the confirmation: card t776s3515. Source for the five clash settlements: card t776s3510.
- Superseded rows (CD-D13, CD-D16, CD-D22, CD-D47) are confirmed only as history. The later ruling stands.
- Wording fixes to carry into any later wording list (v17 itself is not edited):
  1. CD-D12 and CD-D21: use the dev band 14NN and "next free hundred of the same band type".
  2. CD-D15: the clause "a new registration waits for Matthew's yes" is dead during construction (CD-D52, D138).
  3. CD-D28: drop the leftover re-open wording.
  4. CD-D50: say Lead/Prime (D141).
  5. Keys in the drawing: under construction, parked in the later "Front door, sign-in, per-builder keys" stage (D142).

## Re-check results

- **CD-D19 vs CD-D53:** no conflict. CD-D53 says CD-D19 stays as a placement rule, pointed at face 00 (the registry) on the local desk, not the kernel desk.
- **CD-D39 vs D130:** no conflict. Both say climb 05.CC and keep the old seat in the line. D130 adds where the seat is recorded: face 00 and `00.counter`; the face 05 header is a printed pointer. CD-D39 does not say where the seat lives, so it does not disagree.
