=== WORKSHOP JOB 90.50.10.1701.05.04 ===
Pack hash: 4650bc62a04ebea49b1abddc76e05272f054a9a7e55ad18f4ecc46aa1c018c15 (log entry 73, 2026-11-30T20:14:13Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 04 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: 630421739fb3073fc3174a9f6a54d7eb57eefe16
Read first: pages/90.50.10.1701/05.04/AGENTS.md (sha256 a588468a8a2a), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Repair solo Paddle Rally history and miss feedback. Builder: Grok-2. Checker: Codex.
Done when: Importing a backup from another install keeps distinct completed sessions even when local counters match. Reimporting the same session adds nothing. Importing an older backup cannot evict newer records. The most recent ten completed scored sessions display in chronological order.
Done when: A miss reports the ball and paddle positions at the playable paddle crossing. The cue agrees with the crossing when ball height or paddle position changes before the ball exits the court.
Done when: The original solo controls, seven-rally session, 0.5% of base speed per hit, practice and offline operation still work. The packed Node check passes, the three new regression cases fail against 05.03, and a Windows Edge file run confirms live miss feedback and history across reopen and import.

Jobs:
  w01: Repair history identity and chronological retention, and capture the playable crossing for a miss cue. Preserve readable existing history, keep offline import and export, and verify deduplication by a stable session identity. Add regression checks for independent histories, stale import, and an angled miss with different crossing and exit positions. Write your own why before editing and include it in the return.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: Importing a backup from another install keeps distinct completed sessions even when local counters match. Reimporting the same session adds nothing. Importing an older backup cannot evict newer records. The most recent ten completed scored sessions display in chronological order.
Done when: A miss reports the ball and paddle positions at the playable paddle crossing. The cue agrees with the crossing when ball height or paddle position changes before the ball exits the court.
Done when: The original solo controls, seven-rally session, 0.5% of base speed per hit, practice and offline operation still work. The packed Node check passes, the three new regression cases fail against 05.03, and a Windows Edge file run confirms live miss feedback and history across reopen and import.
Stop if: the start or branch differs, the fix needs another path or network access, or a regression run fails before the intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.04/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1701.05.04.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 04 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1701.05.04.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
