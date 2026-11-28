# Return to Prima: project management design (t631u)

Builder: Claude (Matthew's PC, D:\Git\claude). Sat Nov 28 2026.
Frame: `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md` @ `prima/build` `97195c88`.

## Commit and link

- Design doc commit: `598923f8df979f57c7f438009f338830ab8671b0`, local branch `claude/project-management-design`, cut from `origin/prima/build` `97195c88`.
- **Not pushed. Stop rule hit.** `git push origin HEAD:claude/project-management-design` was refused by GitHub with "directory file conflict". Origin already has a branch named `claude` (`refs/heads/claude` at `bcaaee8c`). Git cannot hold `claude` and `claude/<anything>` at once. `claude` is also on the protected list (`docs/MASTER-DIRECTORY.md:13-14`).
- So the granted branch cannot exist on origin. I did not pick another name, did not retry, and did not touch `claude`.
- The link the frame asks for would be https://github.com/Amalgamour/Workshop/blob/claude/project-management-design/docs/spec/PROJECT-MANAGEMENT-DESIGN.md. **It will not resolve until a branch name is granted that does not collide.**
- Needed from Prima: one branch name to push to, for example `lab/claude-project-management-design` or `prima-design/claude-project-management` (UNKNOWN which you want). Then I push both commits there unchanged, except for this section and the link.

## Files touched

- `docs/spec/PROJECT-MANAGEMENT-DESIGN.md` (new)
- `docs/spec/PROJECT-MANAGEMENT-DESIGN-RETURN.md` (new, this file)
- Nothing else. No wf command. No page created. No file already on `prima/build` edited. Secret scan of both files: none found.
- Work was done in a separate worktree, `D:\Git\claude\pm-design`, so the `returns` checkout at `D:\Git\claude\wf-run\work` stayed clean. `D:\Git\claude` itself is not its own repo (catch 13).

## What I proposed (plain words)

1. **Work streams.** A stream is a named group of pages inside one stage, with one goal, one lead and one join point. It sits between stage and page. It is a list of addresses, not a new address. Prima proposes the streams and Matthew approves them. The list goes on the NN01 master page, and the NN00 register points to it. In Stage 1 both are 0400. A stream run by a sub-lead is the pyramid's lead page plus its listed children, so there is no second list.
2. **Three relations, written on face 08 of both pages.**
   - `needs:` / `needed by:` for depends-on, naming exactly what is waited for (close, accepted return, grant entry, ruling, pin).
   - New `with:` for co-dependent pieces, naming where they join and who checks it.
   - Independent only when the t422 test passes and both pages' lines are complete.
   - Unwritten or one-way means UNKNOWN, never independent.
   - A shared read found later (like DW4, 0424 and 0426) turns "independent" into "co-dependent".
3. **Split and remerge.**
   - Splitting uses what already exists: init-page, the pyramid's listed children, one pass at a time, and disjoint grants.
   - Pieces join again at four existing join points: a lead return (child proof or an open reason), golden then move (0426), the pin move (needed because wf v0 close does not merge), and the integration page (0498).
   - A join is checked by someone who built neither side.
   - If one side is late, the other may close alone. The join waits and shows what it waits on. The freed worker moves to another lane. A changed shared behaviour marks the early side STALE. A dropped side needs a written reason, and Matthew decides at the gate.
4. **Jobs board.**
   - Five states: running, ready, waiting (on what), done, UNKNOWN.
   - Two lists: "can run together now" and the critical path.
   - It is a view of the logs plus the face 08 lines. Nothing new is stored. It is hand-kept on the NN00 register now, and later becomes an extension of `wf board`. That extension is not in wf today.
   - The key difference from `wf board`: a packed pass held by a ruling (0424, 0426 and 0418 .05.01, under M2) shows as waiting, not ready.
5. **Fit.** Every word maps onto bands, NN00/NN01, face 08, the pyramid and the four join points. No spreadsheet, no new scheme. I named the tensions and settled none of them: NN01 vs NN02 job start, 0400/1400/2400 vs 1000/2000, `N?98` as a rule, and M5.

## Stage 1 board, in short

- **Running:** the 0701 lab trial for 0408, on Codex branches only. Grok-1 built `tests/lab_0408.rs` (`42304af3`). It is not in the log as a pass.
- **Ready:** none in the log today.
- **Waiting:**
  - 0423.05.04 waits on the `wf grant` entry for `tests/page_0407.rs`. Matthew said yes, but the entry is not in the log.
  - Then 0408.05.02 (the withdraw fix), then the pin move.
  - Then the withdraw and repack of 0424, 0418 (also M5) and 0416.
  - Then 0426 (M1 set-prime entry, 0424 first), then 0425 and 0422.
  - 0409 waits on Q1.
  - 0498 waits on everything, then the gate.
- **Done:** 0403, 0415, 0419.05.02 and 0423.05.02 (not live). Several pages are closed failed with cards accepted: done for that pass, not for the page.
- **Critical path:** grant entry, 0423.05.04, 0408.05.02, pin, 0424.05.02, 0426.05.02, 0425, to 0498, then the gate.

## UNKNOWN list

1. Which face of 0400 holds the stream list and the hand-kept board.
2. Where the live pin is recorded (Q2). Face 08 of 0400 is empty.
3. The 0424 and 0426 relation is not written on face 08.
4. The 0701 lab is not in the log. Grok-Check's result was not found.
5. Workers for 0418.05.02 and 0416.05.02 (Grok-4 and Grok-5 are not on t626u).
6. Needs of the pages with no log (0406, 0411-0414, 0417, 0420, 0421; 0409 in full).
7. Shared reads between the 0701 lab and 0423.05.04.
8. Whether 0404 and 0407 need more passes, and whether 0422 is on the critical path.
9. Whether the pyramid build is a Stage 1 stream, and its page id.
10. Leads of streams S4 and S6.
11. The stage-start rule, the job range in new bands, and `N?98`. All are proposals.
12. The command shape of the `wf board` extension.
13. Which branch name to push to (above).

Not decided, on purpose: 0409 (Q1), M5/R9, any SeqAddr rewrite. Nothing closed or signed off.
