# Doc alignment: master files vs the core design (Nov 30, 2026)

state: alignment note. Not a ruling. Nothing here seats the design.
made: Mon Nov 30, 2026, about 5:45 PM EST, by Prima.
updated: Mon Nov 30, 2026, about 5:50 PM EST, by Prima: Matthew's t743u ruling (two separate books) recorded in item 7 and the WORK-BOOK note. Updated again about 5:50 PM EST for t744u (when the template book is seated, what it runs). Updated about 6:47 PM EST: D8-D10 recorded from Claude's v6 note (t750u, N16-N18); v6 file pending from Matthew. Updated about 6:36 PM EST: N14 ruled (t746u, checks on face 02). Updated about 6:35 PM EST: D2 confirmed by Matthew (6:34 PM EST) and the 5:40 PM approval confirmed (t741u). Updated about 6:10 PM EST: Claude's v4 swapped in (t745u), N2 answered from the wf code, §4 added with Prima's view on N1–N15 and slot pages. Updated Tue Dec 1, 2026, about 1:07 PM EST (12:07 PM CST), by Prima: Matthew's eight rulings on the v16 review (widget t765s3441, 12:03 PM CST / 1:03 PM EST) recorded in §3b. v16 stays a proposal, not seated. The v4 body is still the filed design body. Updated Tue Dec 1, 2026, about 1:59 PM EST (12:59 PM CST), by Prima: Matthew's N-1 and N-2 answers on the v17 review (widget t766s3450, 12:58 PM CST / 1:58 PM EST) recorded in §3c. v17 stays a proposal, not seated. Updated Tue Dec 1, 2026, about 2:04 PM EST (1:04 PM CST), by Prima: v17 adopted as the design overview (t767u). A v18 is not needed, per t767u. See §3d.
source: Matthew, t739u ("update our master files to make them align better so our documentation doesn't go stale") and t740u (the core design file).
design: `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` (drawing: `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html`), drawn by Claude from Matthew's sketch. **Adopted as the design overview (t767u). Not seated. It is the target, not today's system.** Where v17 wording differs from a recorded ruling, the recorded ruling wins. The v4 files are kept for lineage.
base: `prima/build` at `030ea62797f8f1165c971321ef63f0b08c071f0f`.

Rules kept: no R-numbered ruling changed, no seated face touched, no code touched. Each edit is a short marked note or one added link. Old text was left in place.

---

## 1. Master files and what changed

| File | What changed | Still stale or open |
|---|---|---|
| `README.md` | Added one line linking the core design as the target architecture, marked proposal. | Still describes the Nov stack (crates, app). Fine for now. |
| `docs/MASTER-DIRECTORY.md` | Added two "Start here" rows: core design, builder board. Added a "partial update" note. | **Stale:** branch tables, folder maps and "Latest work page" rows are the Nov 29 map. Needs a full refresh (its section 6). |
| `docs/design/DESIGN.md` | Added a note: this page is "as built"; the target is the core design; it agrees with §7 "Only the compute writes". | Nothing on the page changes until Matthew seats the design. |
| `docs/design/DECISIONS-INDEX.md` | Added a note under "Proposals still waiting": core design is waiting, no D-number, not counted. | Gets a D-number only if Matthew wants it tracked or seats it. |
| `docs/design/OPEN.md` | Added one line under "How this list works" pointing to the design's four open items. | No O-numbers given yet. |
| `docs/design/QUESTIONS-FOR-DIRECTOR.md` | Added one line pointing to the design's questions and Prima's proposed answers. | No QD-numbers given yet. |
| `docs/checks/SIGNIN-PHASE1-RULINGS.md` | Q7 row: appended "proposed resolved by core design, pending seat". Ruling A text kept. §6: Q3 linked to the design's template-book question; Q7 noted. | Q7 stays ruling A until Matthew seats the design. |
| `docs/plan/workorders/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md` | Top note: target is the core design; this work order is a construction step and is unchanged. Q7 line: same "pending seat" mark. | Whether the local service later folds into the clerk (see §2, item 5). |
| `docs/design/ROADMAP-2026-11-18.md` | Marked **stale in parts**: §2 "Where we are now" is the Nov 18 state. Pointed to the core design. | §3 stages not yet checked against the design. |
| `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md` | v4 markdown rendering (t745u), with Prima notes through D8-D10. **Dec 1, about 2:04 PM EST:** a top note points at v17 as the current overview (t767u). v4 body kept for lineage. | Superseded as the current overview by v17. Kept for lineage. Not seated. |
| `docs/design/WORKSHOP-CORE-DESIGN-v4-2026-11-30.html` | **New.** Claude's v4 file, verbatim (t745u, 6:02 PM EST). | Not seated. |
| `docs/plan/CORE-DESIGN-v16-REVIEW-2026-12-01.md` | **New, Dec 1, about 1:10 PM EST.** Prima's review of Claude's v16, plus Matthew's eight rulings (t765s3441, 12:03 PM CST / 1:03 PM EST). | v16 stays a proposal, not seated. The v4 body is still the filed design. A v17 ask to Claude is in the review. |
| `docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md` | **New, Dec 1, about 1:25 PM EST, updated about 1:59 PM EST.** Prima's review of Claude's v17, plus Matthew's N-1 and N-2 rulings (t766s3450, 12:58 PM CST / 1:58 PM EST). | v17 stays a proposal, not seated. The v4 body is still the filed design. A v18 ask to Claude is in the review. |
| `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html` | **New, Dec 1, about 2:04 PM EST.** Claude's v17 file, verbatim (t766u, adopted t767u). | Adopted as the design overview (t767u). Not seated. |
| `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` | **New, Dec 1, about 2:04 PM EST.** Short pointer to v17. Recorded rulings win where wording differs. Leftover wording listed. A v18 is not needed, per t767u. | Current overview. Not seated. |

Not edited (checked, left alone this pass):

- `docs/plan/BUILDER-BOARD.md` — live board, changes every hour; no conflict with the design.
- `docs/plan/workorders/WO-GROKBUILD-SUBPRIME-TRIAL-2026-11-30.md` — trial plan for today's wf loop; no conflict.
- `docs/plan/hosting/WHC-VPS-SETUP-PREP.md` — the one-server host fits the design's "everything inside the dashed line runs on one server".
- `docs/design/WORK-BOOK-SPEC.md`, `WORK-BOOK-CONCEPT.md`, `WORK-BOOK-BRIEF.md` — **not stale. They stay as the build record** (Matthew, t743u, 5:45 PM EST: the work book is the record of building the Workshop project). The template book is a separate new book and will need its own spec later.
- `docs/design/CORE-AND-TOOLS-SPEC.md`, `WORKFLOW-TOOLS.md`, `WF-BOARD.md` — describe today's wf; still true for construction.
- `docs/spec/*` and `kernel/*` — law and seated faces; not touched.
- There is no top-level `AGENTS.md` on `prima/build`. The sub-prime trial uses `D:\Git\AGENTS.md` on Matthew's PC, which isn't in this repo.

---

## 2. Needs Matthew's ruling (proposed answer and why)

1. **Seat the core design?** Proposed: **not yet.** Keep it as the target while the sign-in service is built and tested locally. Seat it once the clerk can take claim and return in a local test. Why: a design seated before anything runs would make the docs claim more than the system does.
2. **Guardian: own process, or a module in the clerk?** Proposed: **a module in the clerk binary, with no write handle** (agrees with Claude). Why: one binary is easier on one small VPS. With no write path, the writer still can't check itself (axiom 9).
3. *(Template-book half superseded by v4's D2: book `00.00.02` "templates" on the kernel desk, confirmed by Matthew 6:34 PM EST. The slot-page half is still open; see §4.)* **Where do the template book and slot pages live?** (sign-in Q3, the band question) Proposed: **template book in static pages below `0100`; slot pages per pack page.** Why: templates rarely change and everyone reads them; slots change with each pack and belong with it.
4. **Grants when you're away from the keyboard.** Proposed: **keep today's record**, an `--as matthew` entry marked "typed by Prima as proxy (t641u)" with your message id and EST time. **Later**, the shop board holds a queue and you give a one-tap yes. Why: the record already says who typed it and whose yes it was.
5. **Does the Phase 2 sign-in service stay a separate binary?** Proposed: **yes, for Phase 2 (packs 0427.05.01–05.03), then fold it into the clerk** when the clerk is built. Why: the packs are already planned and Grok builders are lined up; changing the shape mid-build wastes work. Q7 ruling A covers the separate writer until then.
6. **Auto-release on return.** Proposed: **the clerk releases the worker's lock when it records a return.** Why: today Grok-5 left P3's lock on (0424 entry 26), and it took your override, typed by Prima as proxy (entry 29), to clear it. Until the clerk exists, prompts tell each Grok to run `wf release` after `wf return`.
7. **RULED (t743u, 5:45 PM EST): two separate books.** The work book stays as the record of building Workshop. The template book is its own new book that the compute uses to get templates and send them to models. It is not a rename. The design's "work book is now the template book" line is overruled. **Added t744u (5:47 PM EST):** the template book is seated when a **kernel-level template book is finished**. It holds, for each piece of work, the instructions for how to act and what to pull, and it really runs the WMS. In his words: "Yes, when we have a kernel level template book finished. It should have the instructions for how to act and what to pull for each piece of work. It really runs the WMS so as a workorder in a 05.nn I can watch it check the faces what is on it see the past runs. So any page can be pulled up viewed and see how it connects. It's an ambitious project we are building." **Goal:** any work order in a `05.NN` can be watched as it checks faces, showing what is on them and its past runs; any page can be pulled up to see how it connects. **Next step:** a template book spec toward this goal. Where it lives: book `00.00.02` (v4's D2, confirmed by Matthew 6:34 PM EST).
8. **Prime book page `90.50.10.0000`.** Not in the design, but found today: wf refused Prime's override because this page is missing. Proposed: make it in a later pack. Why: so Prime can clear a stale lock without a proxy.

---

## 3. v4 swapped in (t745u, 6:02 PM EST)

- Claude's v4 is stored verbatim as `docs/design/WORKSHOP-CORE-DESIGN-v4-2026-11-30.html`. The core design `.md` body is now a markdown rendering of v4's text, with no new claims.
- v4 folds in D1–D6 and A1, and asks N1–N15 plus where the slot pages live.
- **D2 confirmed by Matthew 6:34 PM EST:** "Yes, the template book is 00.00.02". The template book is book `00.00.02`, titled "templates", on the kernel desk.
- v4 marks D1, D3 and D4 "(5:40 PM EST)" and says Prima's answers were "approved at 5:40 PM EST". **Confirmed:** Matthew t741u, 5:40 PM EST: "your answers are good to me".

## 3a. v6 rulings recorded (t750u)

- Claude's v6 file has not reached Prima yet (**v6 file pending from Matthew**). The v4 body is left as Claude wrote it.
- Matthew answered N16-N18 in chat with Claude, Nov 30, exact time not recorded; passed on to Prima at 6:46 PM EST (t750u).
- Those answers are recorded as **D8, D9 and D10** in the core design's Prima notes. Status stays proposal, not seated.
- Still open: slot pages; N1-N13 except N2 and N14; and N15.

## 3b. v16 review rulings (t765s3441, Dec 1, 1:03 PM EST)

Claude's v16 (Dec 1) was reviewed against our recorded decisions. The review is `docs/plan/CORE-DESIGN-v16-REVIEW-2026-12-01.md`. **v16 stays a proposal, not seated.** The filed design body is still v4, with Prima notes through D8-D10. Claude's v16 branch is not merged.

Matthew answered the eight conflicts on widget t765s3441, Tue Dec 1, 2026, at 12:03 PM CST (1:03 PM EST). Where he typed his own words, they are quoted. For C7, C8 and C9 he accepted Prima's proposed answers on the widget.

1. **C2, addresses.** His words: "It depends on the authority a model has. A worker should never have access to anything more then the book they are assigned to. Leads possible can, or it might turn into a compute guardian layer we never expose. We'll decide that later." A worker sees only the book it is assigned to. What a lead may see is decided later. The clerk still keeps full addresses inside. Today's wf still uses full addresses until the clerk takes over (D4).
2. **C3, registration.** His words: "for now you can we'll want a compute automated process for procuring more workers if needed in the future, but during constrction lead has authority to do it." During construction the lead (Prima) may register. Later, an automated compute process will procure more workers if needed. This updates sign-in Q4 for the construction period.
3. **C4, page 0010 registry.** His words: "ignore it has 50 questions I might of wrote the wrong thing." Drop Claude's page 0010 registry (D13, D17's book-0010 half, and D22). Face 00 stays the registry (R19, R25, R36).
4. **C7, secret scan.** He accepted Prima's answer. Build one read-only secret check before the clerk's first write. The full scan stays the guardian's job later. The Q9 pattern list is still needed.
5. **C8, keys and close.** He accepted Prima's answer. Label the key store "later". Close and publish-pack stay Prime-only, and stay in wf, until keys exist. Key hashes never go in an export.
6. **C9, GitHub mirror.** He accepted Prima's answer. Keep the GitHub mirror. Claude's D47 is overruled. Sign-in Q6 stands.
7. **C12, updating a page.** His words: "If it can't be updated that will break the page design. some fields lock some can be edited and we track the changes. Think Google docs for tracting a pages changes." Some fields lock, some can be edited, and every change is tracked, like Google Docs version history. Prima's proposed reading of how this fits R30, R32 and R34 is in the review: freeze means the locked fields (as R36 already says); editable fields track changes the Google Docs way (R29); the past is not rewritten (axiom 6). That reading is not a rewrite of R30, R32 or R34.
8. **C14, cloud sign-in.** His words: "We can setup it so when my computer is on we test the server there first. So make it so cloud can sign in." Cloud Groks must be able to sign in. The first server test runs on Matthew's PC when that computer is on. A VPS is still later (D11). Nothing is bought yet.

Still open from v16: S1 and S2 (Prima's proposals, pending Matthew), and lead-level address access. Wording fixes and Prima's dropped conditions N1, N3, N6 and N12 go in the v17 ask to Claude, which is in the review.

Pointer files updated in this same pass: `DECISIONS-INDEX.md`, `OPEN.md`, `QUESTIONS-FOR-DIRECTOR.md`, and `SIGNIN-PHASE1-RULINGS.md`. The core design `.md` body was not changed.

## 3c. v17 review rulings (t766s3450, Dec 1, 1:58 PM EST)

Claude's v17 (Dec 1, sent by Matthew at 12:21 PM CST, t766u) was reviewed against the v17 prompt and our recorded decisions. The review is `docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md`. **v17 stays a proposal, not seated.** The filed design body is still v4. Claude pushed no new branch.

Matthew answered N-1 and N-2 on widget t766s3450, Tue Dec 1, 2026, at 12:58 PM CST (1:58 PM EST). He accepted Prima's proposed answers on the widget.

1. **N-1, the tunnel.** Move the tunnel out of CD-D58 into its own proposal (S3). Matthew picks the tool, free only, and no account is made without his yes.
2. **N-2, a thin key before cloud sign-in.** Build a thin per-builder key first. Only a hash is kept. It is never exported, never written in a log, and never shown in face 00. Cloud sign-in stays off until that thin key exists. **This adjusts the Dec 1 1:03 PM EST ruling 5 / CD-D55 ("key store later") for the cloud test only.** The full key store stays later. Local testing can go on without the thin key. Close and publish-pack stay Prime-only in wf.

**N-4:** he did not ask for a single list, so Prima's wording stands: the user list is open fields on face 00 of the book's page 0000; NN00 stays the band's assignment list; the clerk checks both.

A v18 ask to Claude was drafted in the v17 review §7. **It is not needed, per t767u.** See §3d.

Pointer files updated in this same pass: `DECISIONS-INDEX.md`, `OPEN.md`, `QUESTIONS-FOR-DIRECTOR.md`, and `SIGNIN-PHASE1-RULINGS.md`. The core design `.md` body was not changed.

## 3d. v17 adopted as the design overview (t767u, Dec 1, 2:02 PM EST)

Matthew t767u, Tue Dec 1, 2026, 2:02 PM EST (1:02 PM CST): we are done updating this; it is just an overview of our design. With t765u (once reviewed, apply it as the new design going forward), **v17 is adopted as the design overview (t767u).** It is **not seated**. It is the target, not today's system.

- The drawing, verbatim: `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html`
- The pointer: `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`
- The v4 files are kept for lineage.

Where v17 wording differs from a recorded ruling (Matthew's Dec 1 12:03 PM and 12:58 PM CST rulings, `DECISIONS-INDEX.md`, or the R-rulings), **the recorded ruling wins**. The leftover wording is listed in the pointer. In short: CD-D15 vs CD-D52 on who may register during construction; leftover key lines in the drawing; the tunnel note still in the CD-D58 row (it belongs in proposal S3); old 12NN examples in CD-D12 and CD-D21; CD-D50 missing "Prime (the lead) closes"; N3 not yet in the move table; leaked review labels and "her" for Prima; N-4 and N-5 wording (which face 00, and kernel pulls stay inside the form).

A v18 from Claude is **not needed, per t767u**.

README, `MASTER-DIRECTORY.md`, and `DESIGN.md` now point at v17. The core design `.md` v4 body was not rewritten.

## 4. Open items in v4, with Prima's view (N2, N14, and N16-N18 now decided)

| Item | v4 proposes | Prima's view |
|---|---|---|
| Slot pages | Each pack's slot pages go with that pack's page. | **Agree** (this is Prima's own proposal): slots change with each pack. |
| N1 register | Its own desk book on the kernel desk; Matthew picks the number. | **Agree.** One place for a revoke. Add: key hashes and revocation detail never go in the redacted export (Q6). |
| N2 faces for assignment and sessions | Prima names them. | **RULED, refined by D8 (N16).** Assignment stays on the pass counter `05.NN`. Sessions stay on `06.NN`. Not 09. D8 refines the notes half: each note and each session is its own `06.NN` counter (not notes inside Prime's own session counter); sessions continue after the last note; every entry is marked note or session; wf's prime notes on face 06 stay as written. Answered in chat with Claude, Nov 30, exact time not recorded; passed on to Prima at 6:46 PM EST (t750u). His words: "I agree. We use the counter on face 06 so it holds a .nn so we can store additional notes." |
| N3 failed check | Writer re-opens the claim for the same worker, unless Prime reassigns. | **Agree.** No pack sits in Working with nobody holding it. |
| N4 auto-release in today's wf | Yes, a small wf pass Prima packs. | **Agree.** Pack it only when a builder can start that day (catch 69). Until then, prompts say `wf release` after `wf return`. |
| N5 proxy grant before the tap | In force, shown "proxy, not yet confirmed"; new slot registration waits for his yes. | **Agree, with one condition:** a proxy grant is filed only on Matthew's own message, cited by id. With no message from him, there is no proxy grant. |
| N6 proving no write handle | Read-only store type; a test fails the build if the guardian uses the write type. | **Agree.** The compiler is the only proof inside one binary. |
| N7 template version | The version named in the pack at Ready. | **Agree.** Same as wf pinning face 01 at pack time today. |
| N8 work book | A book inside the library, same writer, same chain. | **Agree.** One history (axiom 2). |
| N9 "finished" | A template for every hand-in plus one for templates; one test pack Draft→Closed, checked by a non-author. | **Agree.** It turns "finished" into a test. |
| N10 screens | Only instructions; views are built from the log. | **Agree.** |
| N11 past runs | Read from the page log; no separate list. | **Agree.** |
| N12 pull content or address | Content as of an exact entry (seq and hash), with the address. | **Agree.** Add: the content still passes the secret scan and the Q5 who-sees-what rule before it is sent. |
| N13 who sees the view | Matthew and Prima all; workers and checkers their own, no private fields. | **Agree.** Same as Q5. |
| N14 template layout | One page per piece of work; 02 fields, 03 act and pull, **01 the guardian's checks**, 04 why, 08 map. | **RULED by Matthew, t746u (6:35 PM EST): checks on face 02, next to each field, not face 01.** His words: "Yes I agree 02 is better for where the guardian works." Overrules v4's face 01. Why: the spec gives 02 "templates, formats, exact processes" and 01 "agents: the meaning of the page" (`seqAddr.md:150-151`); field and check in one table can't drift. Page band still waits on Q30. **Agrees with D10 (N18, t750u):** the clerk sends the whole face 02 table, each field with its check, plus 01 and 03, and the guardian still runs every check. |
| N15 title or address | Title in the stamp on `00.00.02.0000`; address stays `00.00.02`. | **Agree.** Doesn't decide kernel Q28 early. Still open. |
| N16 face 06 notes and sessions | (v6) wf's prime notes on face 06 stay as written. Each note and each session is its own `06.NN` counter. Sessions continue after the last note, and every entry is marked note or session. | **Decided as D8.** Answered in chat with Claude, Nov 30, exact time not recorded; passed on to Prima at 6:46 PM EST (t750u). His words: "I agree. We use the counter on face 06 so it holds a .nn so we can store additional notes." Refines N2, as in the N2 row. |
| N17 runs on the pass counter | (v6) Every run (hand-in, verdict, release, re-open) is an entry on `05.NN`. There is no counter per run. | **Decided as D9.** Answered in chat with Claude, Nov 30, exact time not recorded; passed on to Prima at 6:46 PM EST (t750u). His words: "I agree" |
| N18 what the clerk sends | (v6) The clerk sends the whole face 02 table, each field with its check, plus 01 and 03. The guardian still runs every check. | **Decided as D10.** Answered in chat with Claude, Nov 30, exact time not recorded; passed on to Prima at 6:46 PM EST (t750u). His words: "yes that is good" Agrees with N14 (checks on face 02). |

## 5. Honesty notes

- The design is marked **proposal, not seated** everywhere it is linked.
- "Proposed resolved" on Q7 means only that the proposal removes the exception. Ruling A still stands.
- The MASTER-DIRECTORY note says the update is partial. The full refresh was not run.
- The v4 `.md` body is a rendering of Claude's text. Where the rendering and the HTML differ, the HTML is the original.
- The N2 facts still cite the wf code at `3a88c649` and the spec. N2 is now decided, refined by D8 (t750u). The one change from Prima's proposal: each note is its own `06.NN` counter, not a note inside Prime's own session counter.
- The v6 file is pending from Matthew. The v4 body is left as Claude wrote it until that file arrives.
- Dec 1: Claude's v16 was reviewed and is not the filed body. Matthew ruled on the eight conflicts (t765s3441). Those rulings are in §3b and in the review file. They do not seat the design.
- Dec 1 later: Claude's v17 was reviewed. Matthew answered N-1 and N-2 (t766s3450). Those rulings are in §3c and in the v17 review. N-2 adjusts the 1:03 PM EST "key store later" ruling for the cloud test only.
- Dec 1, t767u: v17 is adopted as the design overview. It is not seated. A v18 is not needed, per t767u. Where v17 wording differs from a recorded ruling, the recorded ruling wins.
