=== WORKSHOP JOB 90.50.10.1704.05.05 ===
Pack hash: 1a49047bf970996de45f8497a020ada6785410b267b002eb48eceabb4435203a (log entry 44, 2026-12-02T16:11:38Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1704 05 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: f142c4e55274be627fecc94ab82b18b2da79fe15
Read first: pages/90.50.10.1704/05.05/AGENTS.md (sha256 4e278619ccd5), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Make timed Classic easier to recover in, with tunable round pace, guard and Space-to-rematch. Builder: Grok-2. Checker: Codex.
Done when: Classic launches at 100, 125 and 150 percent from one named tuning block. Paddle saves add the checked gain up to a dev-only cap. Back-wall misses reflect at the same speed and score once. The cap respects launch and live speed, and release controls stay hidden.
Done when: Each boxer starts with three guard points. A miss costs one point and resets that defender's streak. A hit against zero guard is an uppercut. Three blocks by the same boxer restore one guard. Both punch types score once. Preserve guard through round breaks and reset it on rematch. The horn boundary still decides what counts.
Done when: One fresh Space press after the decision returns to Ready. A held key cannot also serve. Keep the mouse Rematch and normal settings controls. Edge from disk verifies both widths and both build configurations. Return Node green, expected red and the typed punch event contract.

Jobs:
  w01: Put launch multipliers 100, 125 and 150 percent in one tuning block. Add the dev-only max speed slider and per-round save and miss evidence. Keep the other two sliders. Remove gain on wall punches and enforce the dev cap without changing ball direction.
  w02: Add independent guard and block streak state. Guarded hits are jabs. Later hits at zero guard are uppercuts. Three consecutive saves restore one guard. Expose the typed event for later integration and preserve scoring, phase and horn behavior.
  w03: Add fresh Space-to-Ready after either winner or a draw. Keep the mouse rematch. Require a release before Space can start the next match.
  w04: Write your own why before editing. Run tests and targeted red controls and check both builds in offline Edge. Include the tuning values and typed event contract in the return.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: Classic launches at 100, 125 and 150 percent from one named tuning block. Paddle saves add the checked gain up to a dev-only cap. Back-wall misses reflect at the same speed and score once. The cap respects launch and live speed, and release controls stay hidden.
Done when: Each boxer starts with three guard points. A miss costs one point and resets that defender's streak. A hit against zero guard is an uppercut. Three blocks by the same boxer restore one guard. Both punch types score once. Preserve guard through round breaks and reset it on rematch. The horn boundary still decides what counts.
Done when: One fresh Space press after the decision returns to Ready. A held key cannot also serve. Keep the mouse Rematch and normal settings controls. Edge from disk verifies both widths and both build configurations. Return Node green, expected red and the typed punch event contract.
Stop if: Start or branch differs, another path is needed, or a negative test fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1704/05.05/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1704.05.05.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1704 05 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1704.05.05.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
