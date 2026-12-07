# 02 Pages, faces and counters

Sources: `docs/review/gemini-pack-2026-12-01/04-HOW-WORKFLOW-ACTUALLY-WORKS.md` §2, `docs/spec/DIRECTOR-RULINGS.md` (R2, R20, R22-R25, R28), `docs/spec/seqAddr.md`.

## Page

A **page** is one unit of work. In wf a page is a folder `pages/<address>/` with a hash-chained log `log.jsonl`.

- **The log is the only truth.** Every other file on the page is a *view* printed from the log. Never edit a view by hand. If one is edited, wf refuses to run until `wf verify <page> --fix` reprints it.
- Page addresses look like `90.50.10.0404` (desk 90, shelf 50, book 10, page 0404). The second digit of the page number is the **band** (`0400` is the dev band, `0700` is the lab band).

## Faces

Faces are the parts of a page, numbered. The design meaning (decision D24 in `docs/design/DECISIONS-INDEX.md`):

| Face | Design meaning |
|---|---|
| 00 | Registry root (the page's stamp). Special, see below |
| 01 | Law: what the page means (the agents card) |
| 02 | Schema: templates, fields, and their checks (N14, ruled by Matthew) |
| 03 | Operate (menu) |
| 04 | The person's why (goals, decisions, responses) |
| 05 | Tasks: the passes of work |
| 06 | Notes |
| 07 | Reserved (labs) |
| 08 | Map (connections) |
| 09 | The page log (R28) |

**Honest gap:** wf at the pin knows faces `00`-`08` only. It has **no face 09**; it keeps the log in `log.jsonl`. Its face names also differ a little from the design table (for example 02 is "pseudo code" in wf). The design is ahead of the tool. Where they differ, rulings win and wf is what runs today.

## Counters

Some faces count. `05.NN` is the NNth pass of work (`05.01` to `05.98`; `05.99` is not valid). `06.NN` is the NNth note.

- **05.NN entries record runs** (hand-in, verdict, release, re-open). There is no counter per run (N17, decision D9).
- **06.NN entries hold notes and sessions.** Each is its own counter and is marked "note" or "session" (N16, decision D8).
- In the design, the tail of a counter says its state: draft, pack, open, return, review, and bare means closed.

## The registry: face 00 and `00.counter`

- Face 00 is the **registry root**. It is special and is **not seated in the same way** as other faces (R25).
- Changes are recorded onto 00. A separate face, **`00.counter`**, keeps the list of 00's fingerprints from just before each change. Snapshot first, then change, then compare.
- So **the authoritative seat record and fingerprint list live on 00 and `00.counter`** (R25, applied as C1 in D130).
- Held as unknown (`7`) in R25: whether `00.counter` faces are seated the normal way, and how the list climbs.

## Seating, in plain words

- To **seat** a face is to promote it from draft to its lasting form after a hostile trial by a *different view* (axiom 9).
- During this build stage, R2 lets a face be seated **without Matthew's review**, if it passed that trial. The seat is recorded as `approved-by: build-stage (R2)` with the trial reference. This does **not** let anyone answer an open Director question.
- A fresh session of the same model counts as a different view (R20).
- **The seated 05 is the best version of that page's pack** (R22, R23). While work runs, the pack may change to cover the 3-5 fixes found. When the page is done, the best pack is seated, so the next model hits fewer problems.
- **Climb, do not rewrite** (R24, axiom 6). The first stretch is `05.01`-`05.06`. Then the best pack is seated. If scope grows, start `05.07`, built from the seat plus the changes. Later, seat an update. The old seat stays in the line.
- wf does **not** seat. Seating is done by the kernel builder and checker (`kernel/MAP.md`, `docs/trial/`).

## Other rules to know

- Faces do not have sentinels. Only pages, books, shelves and desks do (R9). Counted faces run `01-98`.
- **Freeze rules depend on the page type on face 00** (fixed Dec 7, 2026 after Codex-2's report 94c31881):
  - Once face 00 is done, face 00 is locked (R32). The page can later only be retired, never deleted.
  - A **system page** (a linked back-end page) freezes faces 00-04 once linked (R34).
  - A **general page** is different. Its other faces may still change after face 00 locks. Old versions stay in the log (R29, R32). R30's "registered pages lock" is narrowed by R32.
  - Additions written by the compute (05, 06, 08, 09) may continue on any page.
  - If face 00 does not say the page type, you do not know which rule applies. Hold the edit and ask Prima (axiom 7).
  - **wf does not enforce any of these.** They are design.
