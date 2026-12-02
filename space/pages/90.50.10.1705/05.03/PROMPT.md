=== WORKSHOP JOB 90.50.10.1705.05.03 ===
Pack hash: 2bc31e63e3001f5bc9dd4dc4bd93553d8d10002d42517072138f405ab1ae5fe2 (log entry 21, 2026-12-02T16:16:46Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1705 03 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok1   Start: a992334185bfb4fb84d19631c1bbf24af4579e88
Read first: pages/90.50.10.1705/05.03/AGENTS.md (sha256 4f4abe7a49da), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Cancel queued winner audio permanently when the player mutes during the lift. Builder: Grok-1. Checker: Codex.
Done when: Mute during the lift and unmute before it ends. The result still completes and no old winner sound plays. A new unmuted cue and the next unmuted match still play once. Mute and reset still cancel active and pending sounds.
Done when: The packed tests pass, the old commit fails the new timing regression, and Edge from disk verifies the mute sequence and a normal unmuted winner. Preserve the four cue recipes and their cue IDs.

Jobs:
  w01: Keep result completion separate from the queued audio authorization. Mute during lift permanently cancels the old winner cue, even if unmuted before reveal. A new unmuted match and new valid cue still play.
  w02: Add the timing regression and prove 05.02 fails it. Check reset, normal winner, draw, and other cue cancellation in Edge from disk. Write your own why and include the exact integration event interface.
May touch: space/reports/classic-sound/index.html,space/reports/classic-sound/sound.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/reports/classic-sound/sound.test.cjs
Done when (face 01): Done when: Mute during the lift and unmute before it ends. The result still completes and no old winner sound plays. A new unmuted cue and the next unmuted match still play once. Mute and reset still cancel active and pending sounds.
Done when: The packed tests pass, the old commit fails the new timing regression, and Edge from disk verifies the mute sequence and a normal unmuted winner. Preserve the four cue recipes and their cue IDs.
Stop if: Start or branch differs, another write path is needed, or the negative control fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1705/05.03/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1705.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1705 03 --branch throwaway/model-pong/grok1 --commit <sha> --file space/.workshop/returns/90.50.10.1705.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
