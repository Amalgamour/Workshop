=== WORKSHOP JOB 90.50.10.1703.05.04 ===
Pack hash: 0de5112d8541e87305460bb076f971a1cb79b50bce2cec9a282553e51c7be59d (log entry 37, 2026-12-01T18:04:52Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1703 04 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok1   Start: 1b14cd96976d86a33ea9abdb3f2d29463cc25a89
Read first: pages/90.50.10.1703/05.04/AGENTS.md (sha256 ad869624289a), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Fix the visible glove and arm continuity in the Classic animation demo. Builder: Grok-1. Checker: Codex.
Done when: Jab, uppercut and victory show exactly two attached gloves, with one moving and one at guard. The victory glove reaches above the top of the head, its referee anchor lies on the visible glove, and the smile and planted feet hold. Both colors use the same mirrored poses.
Done when: Inspect guard, motion and peak frames in offline Edge at 480 px and 900 px for both corners. The packed tests pass and deliberate duplicate-glove, disconnected-arm and low or misplaced victory regressions fail. Preserve the grimace, reset, reduced motion and stable stage.

Jobs:
  w01: Replace the inside guard glove with a connected moving arm and glove on jab, uppercut and victory. Keep the other glove, pose identity, colors and planted feet.
  w02: Raise the winning glove above the brain silhouette and put its anchor on the painted glove. Verify both corners and both widths with rendered evidence and negative controls. Write your own why before editing.
May touch: space/reports/classic-animation/index.html,space/reports/classic-animation/animation.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/reports/classic-animation/animation.test.cjs
Done when (face 01): Done when: Jab, uppercut and victory show exactly two attached gloves, with one moving and one at guard. The victory glove reaches above the top of the head, its referee anchor lies on the visible glove, and the smile and planted feet hold. Both colors use the same mirrored poses.
Done when: Inspect guard, motion and peak frames in offline Edge at 480 px and 900 px for both corners. The packed tests pass and deliberate duplicate-glove, disconnected-arm and low or misplaced victory regressions fail. Preserve the grimace, reset, reduced motion and stable stage.
Stop if: Start or branch differs, another path is needed, or sound is already claimed or in progress (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1703/05.04/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1703.05.04.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1703 04 --branch throwaway/model-pong/grok1 --commit <sha> --file space/.workshop/returns/90.50.10.1703.05.04.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
