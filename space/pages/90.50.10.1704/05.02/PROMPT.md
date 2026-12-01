=== WORKSHOP JOB 90.50.10.1704.05.02 ===
Pack hash: 168c48eabaac7094eb93e47d073b52a38a61daf3ae5ee5bc7e4cd9857957d0a6 (log entry 15, 2026-12-01T18:13:40Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1704 02 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: 5e4227605bc4c49339f7f444875bcf7c4113e006
Read first: pages/90.50.10.1704/05.02/AGENTS.md (sha256 4ff931db9ac3), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Fix scoring near the horn and make the released Classic file ship with Dev Mode off. Builder: Grok-2. Checker: Codex.
Done when: A scoring wall reached before the horn awards exactly one punch and reflects the ball, including in a later collision substep. A hit exactly at or after the horn scores zero. Confirm mirror cases, split frames, final score and transitions into rounds two and three.
Done when: The release file uses an explicit default-off build setting, ignores address values and stale test settings, hides dev controls, keeps normal history and uses the standard 3 percent base-speed gain. An offline test variant enables the slider with a documented build toggle and keeps test matches out of ordinary records.
Done when: Packed Node tests pass and the prior candidate fails the two new regressions. Verify both configurations in Edge from disk and preserve the fixed stage, controls and existing alternate modes.

Jobs:
  w01: Fix the horn check to use one time origin. Test the 12 ms wall crossing with 16 ms left and with 20 ms left. Test equal and late crossings, left and right walls, and one tick versus split ticks. Test earlier round transitions as well as the final result.
  w02: Gate Dev Mode by an explicit setting in the single HTML, off by default. Remove address activation. Use an isolated dev copy with the setting on. Test normal release with #contest and ?test and stale dev settings. Verify normal history and test match isolation.
  w03: Run the packed tests, show both new tests fail on 05.01 at the intended assertions, and verify both builds from disk in Edge. Return instructions for building the dev copy. Write your own why before editing.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: A scoring wall reached before the horn awards exactly one punch and reflects the ball, including in a later collision substep. A hit exactly at or after the horn scores zero. Confirm mirror cases, split frames, final score and transitions into rounds two and three.
Done when: The release file uses an explicit default-off build setting, ignores address values and stale test settings, hides dev controls, keeps normal history and uses the standard 3 percent base-speed gain. An offline test variant enables the slider with a documented build toggle and keeps test matches out of ordinary records.
Done when: Packed Node tests pass and the prior candidate fails the two new regressions. Verify both configurations in Edge from disk and preserve the fixed stage, controls and existing alternate modes.
Stop if: Start or branch differs, another write path is needed, or a negative control fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1704/05.02/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1704.05.02.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1704 02 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1704.05.02.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
