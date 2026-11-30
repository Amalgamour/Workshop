# Doc alignment: master files vs the core design (Nov 30, 2026)

state: alignment note. Not a ruling. Nothing here seats the design.
made: Mon Nov 30, 2026, about 5:45 PM EST, by Prima.
updated: Mon Nov 30, 2026, about 5:50 PM EST, by Prima: Matthew's t743u ruling (two separate books) recorded in item 7 and the WORK-BOOK note. Updated again about 5:50 PM EST for t744u (when the template book is seated, what it runs). Updated about 6:47 PM EST: D8-D10 recorded from Claude's v6 note (t750u, N16-N18); v6 file pending from Matthew. Updated about 6:36 PM EST: N14 ruled (t746u, checks on face 02). Updated about 6:35 PM EST: D2 confirmed by Matthew (6:34 PM EST) and the 5:40 PM approval confirmed (t741u). Updated about 6:10 PM EST: Claude's v4 swapped in (t745u), N2 answered from the wf code, §4 added with Prima's view on N1–N15 and slot pages.
source: Matthew, t739u ("update our master files to make them align better so our documentation doesn't go stale") and t740u (the core design file).
design: `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md`, drawn by Claude from Matthew's sketch. **Proposal, not seated. It is the target, not today's system.**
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
| `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md` | **New.** First the design verbatim. **Now (6:10 PM EST) the body is a markdown rendering of Claude's v4** (t745u); the earlier version is superseded and kept in git history. Header (proposal, not seated) and "Prima notes" kept, with v4 notes and the N2 answer added. **About 6:47 PM EST:** D8-D10 recorded in Prima notes (t750u). v4 body untouched. | Not seated. D2 confirmed. N14 ruled. D8-D10 recorded (t750u). **v6 file pending from Matthew.** |
| `docs/design/WORKSHOP-CORE-DESIGN-v4-2026-11-30.html` | **New.** Claude's v4 file, verbatim (t745u, 6:02 PM EST). | Not seated. |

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
