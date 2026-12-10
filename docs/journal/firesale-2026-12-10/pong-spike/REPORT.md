# Pong spike report

state: practice report. Not a pack. Not a ruling.
author: Prima
date: Thu Dec 10, 2026
branch: `firesale/pong-spike-2026-12-10`
base: `prima/build` at `97c6309af4b7995376455df3591ea1a86e78a019`
game file: `scratch/pong-spike/pong.html`
reading notes: `docs/journal/firesale-2026-12-10/pong-spike/PHASE-1-READING.md`

This is a practice spike. It is not seated work. It does not push to a throwaway model branch, and it does not touch workflow, packs, or returns.

## Summary

I read every Pong and paddle file on `prima/build`, then built a practice page that follows the Nov 30 Paddle Rally numbers. The later trial rules stay unwritten here, so they were not guessed. Art is plain. There is no sound. No locks and no guards were added.

The page is `scratch/pong-spike/pong.html`. Open that file. It needs no install. Tests read the same script.

Commits on `firesale/pong-spike-2026-12-10`, oldest first:

1. `43735bf6e1221a7eb164c798c8828a073cc1ebf4` — reading notes.
2. `da524b4c2a67f403534591412ad57261ab7a5f8b` — the page and the tick.
3. `026f35ae728442e2af72f98edbf39bdd65e4e22a` — the rules tests.
4. `836685224659c1c5ed0d328b67536f8d5a2ea0e7` — a visible ball, and a whole-number time on screen.
5. `c0337c8714da0403a94558830ec307b619fe4d8b` — this report.
6. `d80f26a91592a5bc53ff82d5753873b3dca90ef7` — a long tracked rally.

This summary was written after those six commits.

Test count after that last commit: **52 tests, 402 assertions, 0 failed.** The rules file is 48 tests and 351 assertions. The tracked rally is 4 tests and 51 assertions. Command: `node --test scratch/pong-spike/test/rules.test.js scratch/pong-spike/test/replay.test.js`

Findings:

- The Nov 30 file is the only full set of numbers in this checkout. D130 does not change them. D131 through D161 do not either.
- The tick matches that file, including the compound speed line and no speed cap.
- Free flight agrees when a frame is split. A wall bounce does not.
- Miss time is counted once.
- A play check found the ball drawn in the paddle's grey, and a long decimal on the rally time. Both are fixed. A second play check showed a light ball, whole milliseconds, a moving paddle, and a miss that advanced the rally.
- A follower that chases the ball is still inside a classic session after 12000 steps (192 seconds of game time): 41 left saves, 45 right saves, 4 goals. The same policy closes a rotated session in 11480 steps: 5 goals of 7, 189 hits. Reverse matches classic when the keys are reversed.

Questions for Matthew are in the Questions section. Short form:

1. Follow the Nov 30 file, or wait for the Dec 3 numbers?
2. Keep the compound speed line, or write the additive line and the cap?
3. Must a split frame land in the same place after a wall bounce?
4. Should Space serve when a button is focused?
5. Must the next real pack use the throwaway wf loop?
6. Should the on-screen time stay a whole millisecond?

Suggested defaults are in each question. None of them is a ruling.

## What the brief asked

The brief is `docs/plan/WORKSHOP-MODEL-PONG-BRIEF.md`. It is a brief, not a pack and not law. Matthew's aim (t684u) is a small model of the Workshop. Get it working, then break it. The real Workshop is the cathedral. The model is throwaway.

The model's five steps are: hold a template, hand it out, get a pack and a return, record both, and use that loop to build a Pong game.

The game, in the brief's own done-when, is one HTML file. No install. No internet. Two paddles, one ball, a score, and keys. Matthew downloads the raw file and double-clicks it. Every piece of that game was supposed to come through the model loop, with wf pages and a hand-step log on the throwaway branches.

Matthew later judged a fuller game good (t748u) and said to file it (t749u). That file is `docs/plan/hemi-wars-design-2026-11-30.html`. The title inside is Paddle Rally. The short note is `docs/plan/hemi-wars-design-2026-11-30.md`. The Dec 3 trial record is `docs/plan/HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md`. D130 records the seated-05 template shape. The template is still a proposal, not seated. No later row in `docs/design/DECISIONS-INDEX.md` (through D161) changes the paddle numbers.

The Nov 30 file is the only full set of game numbers in this checkout. The Dec 3 trial changed the live game: continuous play, three timed rounds, guard recovery, Space to rematch, and a fixed additive speed gain. It also says the production speed cap is still a play-test decision. Those later numbers are not in this repo. The same record says a fast cold start went wrong by guessing them. This spike does not guess.

The user asked for the game rules, the scoring, the paddle and ball physics, a deterministic tick, and tests. Art and sound stay plain. Hardening ideas are written here. Locks and guards are not built.

## What was built

`scratch/pong-spike/pong.html` is one file. Open it in a browser. It needs no server and no package.

The language is HTML and JavaScript because the brief asks for one HTML file. Rust was the fallback if the briefs named no language. They named HTML, so Rust was not used.

The rules and the tick live in the script tag `pong-engine`. The tests load that same tag. The drawing is separate, and it is only rectangles, a center line, and a circle. There is no sound. The filed page also had no sound. Glove art and the four later sounds are not in this spike.

What the tick does, matching the Nov 30 file:

- Court 800 by 450. Side paddles 14 by 80, inset 28. Rotated paddles 80 by 14. Ball radius 8.
- Modes: Scored, Practice, Tuning. Challenges: Classic, Reverse, Rotated.
- Scored base speed 6. Practice base speed 3. Scored gain 3% per hit. Practice gain 0.5% per hit. Tuning slider 0.5% to 10% in steps of 0.5, start 3%.
- Speed on a hit is `baseSpeed * (1 + rate * rallyHits)`, and the hit count goes up before that line. There is no cap in the filed file, so this spike has no cap.
- A scored session is 7 rallies. Targets are 5, 10, 15, 20, 25, 30, and 35 seconds. A goal clears when the rally's active time reaches the target. Practice and Tuning do not close after 7 rallies.
- Space starts a 3 second count, then the ball launches. The launch list is vertical speeds 3, 3, -2, -2, 1.5, 1.5, then back to 3, scaled by `baseSpeed / 6`.
- Keys match the filed hands. Arrows follow J and K. Paddles move at 7 pixels per 16 ms. They also move while the ball is waiting or counting. They stop while paused.
- A hit uses the ball's square, not its circle. A fast ball is stepped in short pieces so it can still meet a paddle. A miss charges that side and ends the rally. Miss time is the fraction of the frame up to the miss, not the whole frame twice.
- The last ten scored sessions and the personal bests can be exported and imported. A bad import does not wipe the list.
- Tests can pass a clock and a random function. If they do not, the page uses `Date.now` and `Math.random`, as the filed file does.
- The page caps a frame at 100 ms, then calls the tick. The tick itself does not cap.

Two small display choices, both called out so they are not silent:

- The ball is a light circle with a dark rim. The first play check drew it in the right paddle's grey, because the fill colour was left over. That was a drawing bug, not a rules change.
- The on-screen rally time is rounded to a whole millisecond. The stored time is not. The filed label prints the raw sum, which showed a long decimal in the browser. The goal check still uses the raw sum.

## Tests

Command, from the repo root:

```
node --test scratch/pong-spike/test/rules.test.js
```

No packages. Node v22.23.5.

Count on Thu Dec 10, 2026, after the ball and label fix: **48 tests, 9 suites, 351 assertions, 0 failed** in `rules.test.js`.

The extra rally file adds 4 tests and 51 assertions. Together: **52 tests, 402 assertions, 0 failed.** See the extra phase below.

The log is the test run's own summary. The groups are the page file, the filed numbers, the opening state, serve and launch, paddles and keys, walls hits and misses, sessions modes and pause, records, and tick determinism.

Checks that would fail if the rules were swapped:

- Launch speed is 6 in a scored rally, and the seven angles are 3, 3, -2, -2, 1.5, 1.5, 3.
- The first hit speed is `6 * 1.03`. The 40th hit speed is `6 * (1 + 0.03 * 40)`, which is above 12. That locks the compound line and the lack of a cap.
- A miss adds only the fraction of the frame. A goal crossed on that miss counts once, not twice.
- Seven scored misses close one session. Eight practice misses do not.
- The same keys and the same `dt` produce the same digest. One skipped tick does not.
- Free flight matches if a 32 ms frame is split in two. A wall bounce does not: one 16 ms frame ends at `y = 64/3`, and two 8 ms frames end at `y = 23`.

## What the play check showed

The page was opened from the file itself, with no server.

The first pass served, counted 3, 2, 1, START!, moved the ball, and advanced to rally 2 after a miss. The cue named the right paddle. F moved the left paddle up. S moved it down. Reverse during a scored session stayed Classic and said the challenge stays fixed. That is the filed rule. Reverse worked after a switch to Practice. Practice, Classic, and Scored all changed the lines. A sent blur showed "Paused", and Resume continued. A 390 px window kept the buttons readable. No console errors.

That pass also found two defects. The ball matched the grey paddle. The rally time showed a long decimal. Both are fixed in the page now.

The second pass, after the fix, showed a light ball with a dark rim, distinct from the grey paddle. The rally line read "Rally 1 of 7. Target 5 seconds. This rally 0 hits. Active time 850 ms." Other readings in that run were whole numbers (500, 683, 800, 1017, 1267, 1500). F moved the left paddle from y 185 to y 76. After the miss the status was "Right serves. Right paddle was at 185. Ball crossed at 343. Right paddle: move down earlier." Rally 2 offered a 10 second target. Saves stayed 0. No console errors.

Space does nothing if a button still has focus. The first pass lost a serve that way. The page now says to click the court first. That is the filed key rule, not a new one.

The HTML score and rally lines sit under the court. On a short window they need a scroll. The court itself paints the saves and the message, so play does not depend on those lines.

## Extra phase: a tracked rally

The rules tests place the ball by hand. This extra pass does not. A fixed follower moves both paddles toward the ball, with a 4 pixel dead zone, and the tick is always 16 ms. It is a policy for the test, not a player model and not a new game mode.

`scratch/pong-spike/test/replay.test.js` runs that policy.

- Two classic runs of 2000 ticks have the same digest. Each side has saved the ball at least once.
- At 12000 ticks the classic game is still in play. Left saves 41. Right saves 45. Goals cleared: 4. Total hits in closed rallies: 63. Best rally: 25. The ball is still finite.
- Reverse, with the reversed keys, lands on the same ball and the same saves as classic. The reverse challenge changes the keys, not the ball.
- Rotated closes a scored session at tick 11480. Goals 5 of 7. Left saves 96. Right saves 93. Total hits 189. One history row. The message starts "Seven rallies complete. Goals 5 of 7."

12000 ticks is 192 seconds of game time. The follower keeps classic rallies alive that long. That is a finding about this policy, not a change to the rules.

## Gaps

- This file did not go through a template, a pack, a return, or wf. The brief's done-when includes that loop. This task said not to do seated work and not to touch those branches.
- The Dec 3 live rules are not implemented. The numbers are not here.
- No glove art. No sound. No guard recovery. No three timed rounds. No Space-to-rematch. Space from the summary does start a new counted serve, which is the Nov 30 rule.
- No speed cap.
- A wall bounce does not agree across two splits of the same motion. Miss time does not get added twice.
- The hit test is the ball's square. A near corner can count when the circle misses.
- `rallyMs` stays on the state until the next serve. The waiting label does not show it.
- Session ids use the clock and `Math.random` unless a caller passes its own.
- The granted push list in the brief is only `throwaway/model-pong/lead`, `grok1`, `grok2`, and `base`. This fire-sale branch is not on that list. It is practice evidence only.

## Questions

Each one is parked. None of these is a ruling.

### 1. Which rules snapshot is the target?

Question: Which rules should a later build follow, the Nov 30 Paddle Rally file or the Dec 3 live trial?

Why it matters: The Nov 30 file has every number. The Dec 3 trial replaced first-to-seven with continuous play, three timed rounds, guard recovery, and Space to rematch, and it changed the speed line. Those later numbers are not in this repo. Filling them in is how the cold start went wrong.

Options: Follow the Nov 30 file until the later numbers are copied here. Or cut back to the brief's minimum (two paddles, one ball, a score, keys) and drop the rally targets. Or wait, and do not build again until the later spec is filed on `prima/build`.

Suggested default: Follow the Nov 30 file until the later numbers are written down. This spike already did that. It is not the live game.

### 2. What is the speed line, and is there a cap?

Question: Should speed stay the Nov 30 compound line, or move to the later additive gain, and what is the cap?

Why it matters: The two lines do not play the same. The Dec 3 record says the checked game adds a fixed gain based on base speed, and that the production cap is still a play-test decision. This spike has no cap. After 40 hits the speed is 13.2 from a base of 6.

Options: Keep `base * (1 + rate * hits)` until the additive formula and the cap are written as numbers. Or switch to additive once that formula is written, and keep no cap until the play-test. Or pick a cap now.

Suggested default: Keep the compound line. Do not invent the additive formula or the cap.

### 3. Must a split frame land in the same place?

Question: Should one ball motion land in the same place when one frame is split into two?

Why it matters: Free flight matches. A wall bounce does not. From `y = 10` and `vy = -20`, one 16 ms frame ends at `y = 64/3`. Two 8 ms frames end at `y = 23`. The bounce snaps to the wall on a substep, and the substep size follows the frame. The Dec 3 trial already found a cousin of this: a substep counted time twice. This spike does not double-count miss time. The wall split still disagrees.

Options: Keep the filed bounce, and tell the checker to use one fixed `dt`. Or bounce at the exact impact time so splits agree. Or run the game on a fixed 16 ms step and ignore the real frame time.

Suggested default: Keep the filed bounce in this spike. A real pack should name the `dt` the checker uses. Do not change the bounce until that is written.

### 4. Does Space serve when a button is focused?

Question: Should Space always serve, even when a button is focused?

Why it matters: The play check lost a serve after a click on Scored. The filed rule gives Space and Enter to a focused button or text field. Other keys still reach the paddles. The page now tells the player to click the court first.

Options: Keep the filed rule. Or let Space serve unless the focus is a text field. Or move focus off a button after each click.

Suggested default: Keep the filed rule here. A real pack should pick one and put that sentence on the card.

### 5. Does the next real pack have to use the model loop?

Question: Does the next real Pong pack have to go through the throwaway wf loop, or may a rules file stand on its own?

Why it matters: The brief's done-when includes templates, packs, returns, wf pages, and hand steps on the granted throwaway branches. This task said this spike is practice, not seated work, and said not to touch workflow, packs, returns, or those branches. The game file here did not pass through that loop.

Options: The next real build uses the granted throwaway branches and wf, and this spike stays practice. Or a rules-only pack on a granted build branch is enough, and the loop is a separate job. Or this file is copied onto a throwaway branch as the next hand-out.

Suggested default: The next real build uses the granted loop. This file is practice evidence. It is not a return.

### 6. Should the shown rally time be the raw sum?

Question: Should the on-screen rally time be the raw sum or a whole millisecond?

Why it matters: The filed label prints `rallyMs` raw. In a browser that became a long decimal. This spike rounds the label only. The stored time, the goal check, and the saved session stay exact. Rounding the stored time would move the moment a goal clears.

Options: Round the label only. Or print the raw sum, as the filed file does. Or round the stored time too.

Suggested default: Round the label only. Leave the stored time exact.

## What a real pack would need

The seated-05 template is still a proposal (D130). This list is what that kind of pack would have to carry for this game. It is not a seat.

- Put the exact rules on the cards. A pointer to this HTML, or to the Nov 30 file, is not the source. Say which snapshot it is.
- Write the speed line and the cap as numbers, or write "use the Nov 30 compound line, no cap" in so many words.
- Pin one input set: the rules file, the test command, and the `dt` the checker must use.
- Every card needs a setup, an expected state, and an intended failure. A test that cannot fail proves nothing.
- Say that art and sound are placeholders, so a builder does not invent glove sprites or cues.
- Record build time and fidelity apart. A fast file can still be the wrong rules. That is C4, and it is still not a seat.
- If the brief's loop still stands, run it on the granted throwaway branches. Do not publish to the real `packs` or `returns` branches.
- A fresh builder's evidence and a separate check come before any seat. This spike is not that check.
- Look at the picture at the real size. The tick tests were green while the ball was the wrong colour. The Dec 3 finding still holds: a tool check can pass while the picture is wrong.

## Hardening ideas

Framing only. Nothing in this list was built as a lock or a guard.

- Do not add a speed cap until the number is written. A hidden cap would be a new rule.
- Pin `dt` in the checker. Do not reject odd frame sizes in the game.
- Say which clock a check uses. Do not add a secret seed store. Tests already pass a clock in.
- The button-focus note is a sentence on the page. Do not add a focus trap.
- Leave the square hit box until a card says the circle is the hit shape.
- Leave `rallyMs` as the filed file leaves it.
- The Dec 3 notes about hold-and-supersede, terminal-only refusals, and a live activity view are Workshop gaps. They are not this game, and they are not built here.
