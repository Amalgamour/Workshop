# Reading: PROJECT-MANAGEMENT-DESIGN.md

No verdict is filed. This is a reading for Prima, not a wf check.

- file: `docs/spec/PROJECT-MANAGEMENT-DESIGN.md`
- branch: `claude-build/project-management-design-2026-11-28`
- commit read: `2603c19031b2b25bc1eec27d6db9c83bbeaf1b98` (the branch tip at 2026-11-29 16:07 EST)
- read: 2026-11-29 about 16:16 EST, Windows
- the file's own header says branch `claude/project-management-design` cut from `prima/build` `97195c88`. That prefix is the retired one. The bytes I read are the `claude-build/` tip above. The header is stale.
- pins inside the file: prima/build `97195c88`, returns `3092d492`, packs `c697e035`, cloud/stage-page-spaces `9b120be9`. Those pins are 2026-11-28. The worked board is that day's logs, not today's.

## What it proposes

A stage is split into work streams. A stream is a named list of pages with one lead and one goal. It is not a new SeqAddr. Relations are written on face 08 of both pages: `needs`, `needed by`, or a new `with` line for co-dependent work. No line means UNKNOWN, not independent. Pieces rejoin at a lead return, a golden-then-move, the pin move, or the stage integration page. The jobs board is a view of the logs plus those lines. It sorts work into running, ready, waiting, done, or UNKNOWN. Nothing new is stored. Section 6 is a worked Stage 1 board as of the pins. Section 7 lists 12 unknowns and says they are not decided here.

## Where it fits

- SeqAddr. A stream has no new address (section 1.1). The board is a view (section 4.3; axiom 2, write only the difference). One-way links are already invalid: seqAddr.md line 256, "A one-way link is invalid." The design refuses to show a one-way need as independent.
- Band shape. seqAddr.md lines 245-247: a band is 100 pages, `PP00-PP99`, and `PP99` is the continuation. The design cites SEQ:245-248 for that. It holds.
- Job pages. seqAddr.md line 328 rule 4 says work starts in band 0400 and jobs sit on NN01-NN98. The design cites SEQ:328 and then says the NN00/NN01 template would push new bands to NN02. It marks that as not law (section 5). That is the right tension to leave open.
- Stage thousands. The design says SEQ section 11.1 rule 4 (0400, 1400, 2400) and the Nov 28 words (Stage 2 at 1000, Stage 3 at 2000) disagree, and that SPACES is still a proposal. It leaves which one governs as UNKNOWN. It does not rewrite SeqAddr.
- wf. Face 08 already has needs lines. The design does not add a command that is live. The later `wf board` extension is marked "not in wf today" and its shape is UNKNOWN.
- Roster. One worker per page and a free lane are on `WORKER-ROSTER.md` line 28 of this commit. The design cites ROSTER:28 for the free lane. That line does contain the free-lane sentence. Grok-4 and Grok-5 are absent from the t626u table the design used. The design says their worker is UNKNOWN for 0418 and 0416. Today's roster at `c1d87820` does name Grok-4 and Grok-5 for Prima. The worked board is behind that roster.
- Director words. FRAME lines 20-22 contain the t631u quote. The design's "verbatim" block starts at "How we separate and merge", which is the second sentence of line 20. The first sentence of line 20 ("We need to establish a project management design... give this to claude") is not in the design's quote. The rest of lines 20-22 matches.

## Where it conflicts or is not ready

- `with:` is a new face 08 token. wf does not parse it. The design says so. A pack that treated `with` as live would be ahead of the tool.
- The worked board says 0701's log ends at entry 42 and that the Grok-Check result is UNKNOWN. That was true at the pin. It is not true on 2026-11-29: the 0701 page log I verified earlier in this session has a Grok-Check pass at entry 50 for 05.05. The board must not be packed from this snapshot.
- It says 0423.05.04 is waiting on a grant entry and that the 0423 log ends at entry 33. Later packs have been issued since (0423.05.05 is the open Grok-4 pass). The waiting table is a historical reading.
- Job range "NN02-NN98 (proposal)" cites SPACES section 1.3. That section drops NN02-NN98. The design's own tension paragraph is more careful than that one cite. The cite does not hold as a source for the range.
- The header branch `claude/` cannot be the push branch. Origin protects `refs/heads/claude`. The real branch is `claude-build/project-management-design-2026-11-28`.

## Citations I did not open

I did not re-open every `Pnnnn eN` log line at packs `c697e035`, nor PM:31, PLAN:166, STATUS:18, BOARD:38, or BSPEC:126. The load-bearing SeqAddr, FRAME, roster, and SPACES cites above are the ones I opened. A pack that depends on the worked board's entry numbers needs those log lines checked at the pin before anyone treats section 6 as current.

## Open questions for Matthew

1. Which stage map governs: 0400/1400/2400, or Stage 2 at 1000 and Stage 3 at 2000?
2. For a new band, do jobs start at NN01 or NN02, given that NN01 is the master in the Q2 template and SPACES section 1.3 dropped NN02-NN98?
3. Does he want a `with:` line on face 08, or should co-dependent work stay as prose until 0406 can parse needs?
4. Which face of 0400 holds the stream list? The design leaves this UNKNOWN on purpose.
5. Is the Nov 28 worked board something to keep as a dated reading, or does he want it rewritten against today's logs before any pack?

## Ready for a wf pack?

Not yet. The shape (a view, no new address, unknowns left visible) is fit to become a pack later. It is not ready to issue. The worked board is pinned to logs that have moved, one cite points at a dropped range, and `with:` is not a wf field. A later pack, if Matthew wants one, should be a short design correction or a board reprint, with may touch limited to this file, after someone re-reads section 6 against the live logs. I am not drafting that pack. This reading was not a FIX or FAIL of a builder return, and the file does not name a leftover to build.

## Proposed catch row

Proposal 46 in the self-review: section 5 cites SPACES section 1.3 for the NN02-NN98 range, and that section drops the range. The design also says the range is not law. The row is a proposal only. CATCH-LOG.md was not edited.
