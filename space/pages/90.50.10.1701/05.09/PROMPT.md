=== WORKSHOP JOB 90.50.10.1701.05.09 ===
Pack hash: ba8b984191f10cd44c032931f3604b9c1a8a19187880413c6fc81bde287127ba (log entry 125, 2026-11-30T23:47:05Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 09 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: fce27379fa88c5473e04e3cd7cfc0b0669325326
Read first: pages/90.50.10.1701/05.09/AGENTS.md (sha256 f867a509d864), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Build Hemi Wars Classic as a first-to-seven brain boxing match. Builder: Grok-2. Checker: Codex.
Done when: In Classic, red on the left and blue on the right face off behind the court and each background shows its side's punch total. A save does not score. A confirmed miss awards one punch to the opposite side. First to seven wins, including either side winning from 6-6. Show the winner and require a rematch after the last point.
Done when: Start once. A non-final miss displays its rally duration to 0.1 seconds and starts the next four-beat countdown automatically. The missed side serves. The score and short punch cue update without moving the ring or controls. Rematch resets both scores.
Done when: Keep the accepted D/F and J/K physical inputs, offline HTML, pause and exact timing. Preserve timed and alternate challenges and their existing history. The packed Node suite passes, deliberate breaks hit the intended scoring and match-end assertions, and Edge from disk verifies both winners and rematch.

Jobs:
  w01: Build the Classic scoring and match loop. Show the red and blue brains and punch totals behind play. Keep the timed challenge available separately. Add a brief scoring cue and last-rally time. Write your own why before editing and include it with green and red proof.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: In Classic, red on the left and blue on the right face off behind the court and each background shows its side's punch total. A save does not score. A confirmed miss awards one punch to the opposite side. First to seven wins, including either side winning from 6-6. Show the winner and require a rematch after the last point.
Done when: Start once. A non-final miss displays its rally duration to 0.1 seconds and starts the next four-beat countdown automatically. The missed side serves. The score and short punch cue update without moving the ring or controls. Rematch resets both scores.
Done when: Keep the accepted D/F and J/K physical inputs, offline HTML, pause and exact timing. Preserve timed and alternate challenges and their existing history. The packed Node suite passes, deliberate breaks hit the intended scoring and match-end assertions, and Edge from disk verifies both winners and rematch.
Stop if: start or branch differs, another path or the network is needed, or a red control fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.09/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1701.05.09.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 09 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1701.05.09.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
