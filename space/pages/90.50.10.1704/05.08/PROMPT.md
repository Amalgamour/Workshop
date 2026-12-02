=== WORKSHOP JOB 90.50.10.1704.05.08 ===
Pack hash: 0b08cfc270988a646bd080fec8a313bd9e13aa1c76b16bd912a1d414be6f89d5 (log entry 72, 2026-12-02T18:38:02Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1704 08 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: 97def0407521d80dfb232bbfdbeba20541b3b27f
Read first: pages/90.50.10.1704/05.08/AGENTS.md (sha256 0ee37a9e5800), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Remove visible cutout remnants from the winning boxer frames. Builder: Grok-2. Checker: Codex.
Done when: Both held victory frames show a clean, connected shoulder, arm and glove silhouette. The background shows through the vacated guard-glove area and the space outside the drawn arm. Compare the exact regions in the supplied red and blue screenshots. Check both 480 by 720 and 900 by 720.
Done when: Keep the planted feet, painted glove contact, spirit hover and reset. Leave the checked horn, sound, rules and court handling intact. Run the packed tests, a targeted old-art failure and return the actual Edge frames.

Jobs:
  w01: Fix the victory frame's source mask or draw a clean arm and glove layer. Remove detached fragments outside the intentional pose. Preserve the approved standing sprite, connected glove, arm, smile and feet. Mirror for either corner.
  w02: Verify actual composited pixels against the cited bad regions, not just CSS bounds or anchor data. Show new red and blue rendered frames at both widths. Include a focused old-art failure and keep the packed tests green. Write your own why first.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: Both held victory frames show a clean, connected shoulder, arm and glove silhouette. The background shows through the vacated guard-glove area and the space outside the drawn arm. Compare the exact regions in the supplied red and blue screenshots. Check both 480 by 720 and 900 by 720.
Done when: Keep the planted feet, painted glove contact, spirit hover and reset. Leave the checked horn, sound, rules and court handling intact. Run the packed tests, a targeted old-art failure and return the actual Edge frames.
Stop if: Start or branch differs, a path outside the grant is needed, or the capture cannot verify the painted area (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1704/05.08/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1704.05.08.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1704 08 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1704.05.08.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
