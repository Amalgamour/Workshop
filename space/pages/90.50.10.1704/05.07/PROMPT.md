=== WORKSHOP JOB 90.50.10.1704.05.07 ===
Pack hash: 3e18bfa1d84a0ad8b76c18543baa27a70d8b3061e19a067d76a09110bf88af6d (log entry 63, 2026-12-02T17:57:31Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1704 07 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: 7379f6b562c67a8e3b0a38e7145cfc73fca5742f
Read first: pages/90.50.10.1704/05.07/AGENTS.md (sha256 3486ded06719), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Keep one clear court and show only real punches in the integrated media build. Builder: Grok-2. Checker: Codex.
Done when: The only court rectangle is the gameplay court. All boxer pose layers are transparent and borderless. Remove the visible cutout remnants without detaching the moving arm. Check both colors and both viewport sizes through jab, uppercut, grimace and both lifts.
Done when: The final horn with a stopped ball adds no punch event, score, guard change, punch animation or punch cue. A real hit just before the horn still counts once. Preserve the tally, spirit, actual lift completion, delayed winner text and cue, draw, mute, reduced motion and Space rematch.
Done when: The Node suite is green and the broken prior behavior fails the new checks. Return offline Edge evidence and actual pose frames at 480 by 720 and 900 by 720.

Jobs:
  w01: Scope court paint and border to the court and make pose canvases transparent. Clean the remaining cutout flecks. Verify the actual painted glove, arm and surrounding court for both sides and both widths.
  w02: Remove the synthetic punch at the final horn. Separate result presentation from the typed punch path. A real pre-horn impact still produces one score, one punch event and its one cue. The horn itself produces only the result sequence.
  w03: Add both regressions and prove they fail on 05.06. Verify both winners, draw, muted lift, reduced motion, fixed stage and Space rematch in offline Edge. Write your own why before work and include it with the proof.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: The only court rectangle is the gameplay court. All boxer pose layers are transparent and borderless. Remove the visible cutout remnants without detaching the moving arm. Check both colors and both viewport sizes through jab, uppercut, grimace and both lifts.
Done when: The final horn with a stopped ball adds no punch event, score, guard change, punch animation or punch cue. A real hit just before the horn still counts once. Preserve the tally, spirit, actual lift completion, delayed winner text and cue, draw, mute, reduced motion and Space rematch.
Done when: The Node suite is green and the broken prior behavior fails the new checks. Return offline Edge evidence and actual pose frames at 480 by 720 and 900 by 720.
Stop if: Start or branch differs, another write path is needed, or a negative control fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1704/05.07/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1704.05.07.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1704 07 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1704.05.07.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
