=== WORKSHOP JOB 90.50.10.1703.05.03 ===
Pack hash: d1ba178024b32226ce5e5e71c901df286f067b9589932f500110bf9221590645 (log entry 27, 2026-12-01T16:00:04Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1703 03 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok1   Start: 4d493b4e969271bdfe27a2f5943d2b64615e47b4
Read first: pages/90.50.10.1703/05.03/AGENTS.md (sha256 f543d8599824), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Return reusable jab, uppercut, grimace and victory animations for Hemi Wars Classic. Builder: Grok-1. Checker: Codex.
Done when: The standalone offline demo shows distinct jab and uppercut paths, a shared mirrored grimace with correct corner gear, and a smiling victory pose with the inside glove raised and the feet planted. Preview all four for both colors.
Done when: Run the packed tests and intended negative controls. Check both colors in offline Edge at 480 px and 900 px. Show stable layout, keyboard controls, reduced motion and clean interruption. Return frame evidence and an integration contract with the contact and victory glove anchors.

Jobs:
  w01: Add distinct jab and uppercut previews for both corners.
  w02: Add one reusable mirrored grimace and recoil. Recolor corner gear and preserve skin and brain colors.
  w03: Add a smiling victory pose with a raised inside glove and planted feet. Document the handoff interface. Write your own why before editing and file it with the proof.
May touch: space/reports/classic-animation/index.html,space/reports/classic-animation/animation.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/reports/classic-animation/animation.test.cjs
Done when (face 01): Done when: The standalone offline demo shows distinct jab and uppercut paths, a shared mirrored grimace with correct corner gear, and a smiling victory pose with the inside glove raised and the feet planted. Preview all four for both colors.
Done when: Run the packed tests and intended negative controls. Check both colors in offline Edge at 480 px and 900 px. Show stable layout, keyboard controls, reduced motion and clean interruption. Return frame evidence and an integration contract with the contact and victory glove anchors.
Stop if: Start or branch differs, a file outside the grant is needed, or a negative test fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1703/05.03/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1703.05.03.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1703 03 --branch throwaway/model-pong/grok1 --commit <sha> --file space/.workshop/returns/90.50.10.1703.05.03.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
