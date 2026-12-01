=== WORKSHOP JOB 90.50.10.1701.05.11 ===
Pack hash: 7321e01adc52dfb92f63c8cdf807cfd91d52cfbdde80af905fc77fe4eefae24a (log entry 145, 2026-12-01T01:05:07Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 11 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok2   Start: 6d947e5de3f14b8fb8dec77567975e5198482c55
Read first: pages/90.50.10.1701/05.11/AGENTS.md (sha256 98e476cdef19), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: Integrate the checked Classic boxing rules and animation into one offline Hemi Wars HTML. Builder: Grok-2. Checker: Codex.
Done when: Classic opens with one brain in conflict, two boxers taking corners, Who is stronger, and the ring reveal. The introduction can be skipped. Normal Serve starts the first countdown, then FIGHT and a bell accompany launch. Rematch goes straight to the ring.
Done when: Each confirmed Classic miss produces one correct punch with a jab, reaction, score and short sound. The seventh punch finishes before the final bell and tally. Both overhead totals complete before the referee contacts and raises the actual winner's glove and the winner text appears. Verify both 7-6 winners.
Done when: The court and controls stay still. Mute, reduced motion, pause, replay and rematch have no stale cues. Preserve physical keys, scored settings, automatic rounds, time labels, and other challenge modes. All resources are embedded in the HTML.
Done when: The packed Node suite passes, intended red controls catch duplicate scoring events and wrong winner animation, and offline Windows Edge verifies the intro, both winners, visible glove contact and rematch at narrow and desktop widths.

Jobs:
  w01: Integrate the checked animation and sound contract into Classic. Keep gameplay authoritative for scoring and winner. Add the Hemi Wars opening, sound and final decision with reliable reset and offline launch. Write your own why before editing and include the pinned source, green and red evidence, and browser proof in the return.
May touch: space/game/index.html,space/tests/paddle-rally.test.cjs
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: node --test space/tests/paddle-rally.test.cjs
Done when (face 01): Done when: Classic opens with one brain in conflict, two boxers taking corners, Who is stronger, and the ring reveal. The introduction can be skipped. Normal Serve starts the first countdown, then FIGHT and a bell accompany launch. Rematch goes straight to the ring.
Done when: Each confirmed Classic miss produces one correct punch with a jab, reaction, score and short sound. The seventh punch finishes before the final bell and tally. Both overhead totals complete before the referee contacts and raises the actual winner's glove and the winner text appears. Verify both 7-6 winners.
Done when: The court and controls stay still. Mute, reduced motion, pause, replay and rematch have no stale cues. Preserve physical keys, scored settings, automatic rounds, time labels, and other challenge modes. All resources are embedded in the HTML.
Done when: The packed Node suite passes, intended red controls catch duplicate scoring events and wrong winner animation, and offline Windows Edge verifies the intro, both winners, visible glove contact and rematch at narrow and desktop widths.
Stop if: start or branch differs, animation SHA differs, another path or network is needed, or a negative control fails before its intended assertion (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.11/RETURN-TEMPLATE.md to space/.workshop/returns/90.50.10.1701.05.11.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 11 --branch throwaway/model-pong/grok2 --commit <sha> --file space/.workshop/returns/90.50.10.1701.05.11.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
