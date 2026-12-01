# DRAFT — Core sign-in: questions for Matthew (rev 2)

**DRAFT.** Phase 1 of `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (WO).
Each question has options, a recommended **default** and the why (t189u).

**Rev 2 (2026-12-01):** Matthew answered rev 1's Q1–Q9, and the follow-ups, in the Workshop Core Design batches (rulings D1–D50, v15). The table below shows where each went. Only two new questions are left.

## Rev 1 questions, answered

| Rev 1 | Answered by | In short |
|---|---|---|
| Q1 host | CD D11, D16 | local on Matthew's PC first; a VPS once proven; only builders on the PC can reach it |
| Q2 one name | CD D14, D25 | one name, matched ignoring case; always lowercase in an address |
| Q3 band | CD D2, D12, D13, D17, D22 | the template book at `00.00.02` in time; band layout `NN00`–`NN99`; registries on `0010`; builders registered at the book and the band |
| Q4 register and revoke | CD D15, D31 | Matthew registers; Matthew or Prima as proxy revokes; a desk revoke blocks everything under it |
| Q5 who sees what | CD D40, D43, D44, D46, D50 | by authority level; models never see addresses; an honor system for now |
| Q6 mirror | CD D47 | no GitHub mirror |
| Q7 two writers | CD D1 | withdrawn: the clerk is the one writer |
| Q8 later wf passes | CD D29, D48 | Prima's, not Claude's |
| Q9 secret scan | CD D30, D49 | the guardian's job, added later |

---

## New in rev 2

### S1. Refuse an unregistered or revoked name, even under the honor system?

- **A (default): yes, refuse (C0).** A name that isn't on the book's `0010` and the band's `NN00`, or that is revoked at any level above, is refused at punch-in and at assign. Every other conflict only warns.
- B: warn only, like everything else for now.
- **Why A:** you said a model "needs access at both locations" (CD D17) and that a desk revoke "blocks the children" (CD D31). That only means something if the clerk acts on it. Refusing here reads your own record; it isn't security against an attacker, which comes later (CD D44).

### S2. Where does the hourly backup copy go on your PC?

- **A (default): a folder on a second drive**, if WHITE01 has one. Otherwise a folder you name outside the clerk's own folder.
- B: no backup until the VPS.
- **Why A:** a copy on the same folder is lost with that folder. A second drive costs nothing and fits D11's $0 budget. Only you know what drives WHITE01 has.
