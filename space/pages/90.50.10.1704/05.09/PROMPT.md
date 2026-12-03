=== WORKSHOP JOB 90.50.10.1704.05.09 ===
Pack hash: 1eb8ec9708e7a9b22dd89c872a677808e8085bb03f0389f3a034e4fd52d3d8f2 (log entry 82, 2026-12-03T16:55:47Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1704 09 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: fe61348cb76af6f1247d77039677b5cf9295351c
Read first: pages/90.50.10.1704/05.09/AGENTS.md (sha256 9399f924e588), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Give both boxers drawn hit reactions and make each move readable at about twice its current duration. Builder: Grok-2. Checker: Codex.
Done when: Use the supplied Red and Blue sprite sheets. Blue's open mouth has a pink tongue. Both hit frames are fully drawn recoils with a transparent surround. Show actual Edge frames for both corners at 480 by 720 and 900 by 720.
Done when: Jab lasts 560 ms. Uppercut lasts 840 ms. Recoil follows the impact and attack duration. Referee contact to result lasts 840 ms with a held victory pose. Show anticipation, contact and recovery. Verify both winners, reduced motion, rapid replacement and unchanged match logic. Run the packed suite and show a focused old-build failure.

Jobs:
  w01: Embed the supplied frames in the offline game. Use Blue's native source with pink mouth pixels, and show drawn recoil and recovery. Update glove anchors to match the painted hands. Write your own why before building.
  w02: Double the motion beats as described in the art brief. Prove the timing with tests and verify the composited colors, recoil, transparency and referee contact in Edge. Include focused old-build failures and evidence for both corners.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: Use the supplied Red and Blue sprite sheets. Blue's open mouth has a pink tongue. Both hit frames are fully drawn recoils with a transparent surround. Show actual Edge frames for both corners at 480 by 720 and 900 by 720.
Done when: Jab lasts 560 ms. Uppercut lasts 840 ms. Recoil follows the impact and attack duration. Referee contact to result lasts 840 ms with a held victory pose. Show anticipation, contact and recovery. Verify both winners, reduced motion, rapid replacement and unchanged match logic. Run the packed suite and show a focused old-build failure.
Stop if: Start or branch differs, a path outside the grant is needed, or the visual evidence cannot show the fix. (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1704/05.09/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1704.05.09.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1704 09 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1704.05.09.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
