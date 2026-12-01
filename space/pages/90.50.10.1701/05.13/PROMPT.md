=== WORKSHOP JOB 90.50.10.1701.05.13 ===
Pack hash: 38a9c320c7140f62183095e2481bb3caa5c588706877004c162522e8ff9d4298 (log entry 165, 2026-12-01T15:24:39Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 13 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: d62a4ecd49e946ee91f98b135306c1f886a940d5
Read first: pages/90.50.10.1701/05.13/AGENTS.md (sha256 17a0300a2101), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Seat a Hemi Wars Classic reconstruction brief that a fresh builder can follow from an empty directory. Builder: Grok-2. Checker: Codex.
Done when: SPEC.md, DESIGN.md and BUILD-AND-VERIFY.md describe the checked 05.12 release with pinned evidence, exact rules, assets and a complete offline build sequence.
Done when: The guide gives an independent builder observable outcomes for each feature, both 7-6 winners, and negative cases for layout and premature winner text. The source serves as evidence and the pinned assets are listed as inputs.
Done when: Only the three documents and the standard return are changed. The return records the builder's own why, the documentation checks and any reproduction blocker. Reconstruction remains a separate test.

Jobs:
  w01: Write the specification, design and build-and-verify guide. Write your own why before starting and quote it in the return. Report documentation checks and any gaps.
May touch: space/reports/hemi-wars-rebuild/SPEC.md,space/reports/hemi-wars-rebuild/DESIGN.md,space/reports/hemi-wars-rebuild/BUILD-AND-VERIFY.md
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: git ls-files --error-unmatch -- space/reports/hemi-wars-rebuild/SPEC.md space/reports/hemi-wars-rebuild/DESIGN.md space/reports/hemi-wars-rebuild/BUILD-AND-VERIFY.md; git diff --check d62a4ecd49e946ee91f98b135306c1f886a940d5 HEAD -- space/reports/hemi-wars-rebuild/
Done when (face 01): Done when: SPEC.md, DESIGN.md and BUILD-AND-VERIFY.md describe the checked 05.12 release with pinned evidence, exact rules, assets and a complete offline build sequence.
Done when: The guide gives an independent builder observable outcomes for each feature, both 7-6 winners, and negative cases for layout and premature winner text. The source serves as evidence and the pinned assets are listed as inputs.
Done when: Only the three documents and the standard return are changed. The return records the builder's own why, the documentation checks and any reproduction blocker. Reconstruction remains a separate test.
Stop if: Start or branch differs, another write path is needed, or the checked evidence cannot resolve a detail required for reconstruction (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.13/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1701.05.13.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 13 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1701.05.13.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
