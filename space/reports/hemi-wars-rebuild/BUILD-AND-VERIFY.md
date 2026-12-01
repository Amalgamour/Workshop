# WORKSHOP PACK - 90.50.10.1701 - Hemi Wars Classic rebuild

Restart: On face 05 of page 90.50.10.1701, open space/reports/hemi-wars-rebuild/BUILD-AND-VERIFY.md and run its cards from an empty folder.

This pack is the candidate master for the face 05 seat.
It is not an approved seat until a fresh builder rebuilds from an empty folder and Codex records that trial.
Do not copy the checked HTML, CSS, or JavaScript.
Do not copy the checked test file.
Use them as evidence of outcomes.
SPEC.md and DESIGN.md are the supporting record.
This file is the job list.

## Page and outcome

Page 90.50.10.1701.
The outcome is one playable offline HTML file of Hemi Wars Classic as checked at `d62a4ecd49e946ee91f98b135306c1f886a940d5`.
The player can open that file from disk with the network off.
A Node test file proves the rules.
Windows Edge proves both viewports and both 7 to 6 winners.

## Empty-folder start

Start in an empty directory.
The playable tree is:

```
game/index.html
tests/paddle-rally.test.cjs
```

The HTML file is the whole game.
The test file is proof.
The page must not load the test file.
Prerequisites are Node with the built-in test runner, and Windows Edge.
No package install is required.
No network is required while the game runs.

## Pinned inputs

Get the sprite from the page checkout.
Path: `space/reports/brain-boxers-draft.png`.
Commit: `6da203429010e71da0deeab0e6d8fbde13e37cfc`.
SHA-256: `8357c2367b65314c4693638b5c5798252bb5627b9607f13fdca6381c8fee6513`.
Decoded length: 1051505.
Sheet size: 1774 by 887.
Verify the hash before embedding.
If the hash differs, stop.
Do not draw a new sheet.

The storyboard is history only.
Path: `space/reports/brain-boxers-results-storyboard.png`.
SHA-256: `baeab23f1533b0b171eecb1cd12e7129cb6a2fcb3e4566ea57b68abdd83712cd`.
Do not embed it.

Checked evidence, not source to copy:

- Game: commit `d62a4ecd49e946ee91f98b135306c1f886a940d5`, `space/game/index.html`.
- Tests: the same commit, `space/tests/paddle-rally.test.cjs`.
- Release check: `space/reports/1701-05.12-CHECK.md` at the lead that sealed this pack.
- Art note: `space/reports/BRAIN-BOXERS-ART.md` at `6da203429010e71da0deeab0e6d8fbde13e37cfc`.

No other embedded asset is in the checked file.
The brain halves, ropes, referee, and sounds are drawn or synthesized in the page.
There is no second image, font file, or audio file.

## Output and scope

Write the two files above.
Implement SPEC.md and paint DESIGN.md.
Keep Runner, monsters, and a new Rotated sprite out.
The optional Workshop filing section is not part of the playable file.

## Stop

Stop if the sprite hash does not match.
Stop if a card's expected result fails and the card's rule cannot explain it.
Stop if the full court or Serve falls outside 480 by 720 or 900 by 720.
Do not keep going by scrolling the proof window.
Do not mark this candidate approved.

## Cards

Run these in order.
Each card depends on the cards it names.
Write the test in `tests/paddle-rally.test.cjs` as you go.
Load the HTML, read the script from the page, and call `createPaddleRally` with a memory store.
The default create is boxing, scored, and classic.

### Card 1. Pin the sprite

Depends on nothing.
Copy the pinned PNG into the build notes or straight into the CSS embed.
Hash the bytes.
Expected: SHA-256 `8357c2367b65314c4693638b5c5798252bb5627b9607f13fdca6381c8fee6513` and length 1051505.
If you embed it now, the later offline test reads the data URL back and hashes the decoded PNG.
Do not hotlink the file.
A network URL would fail the offline test and the Edge resource check.

### Card 2. Build the fixed stage

Depends on card 1.
Create `game/index.html` with one style block and one script block.
Put the canvas inside the ring floor.
Put Serve, Rematch, and the short Classic hand line in the stage bar inside the ring section.
Use the sizes in DESIGN.md.
Keep Skip in the flow when it is hidden.
Keep the winner banner absolute.
Give the stage bar a fixed height.
Do not use `position: fixed`.

Earlier failure: 05.11 put the playable court under a separate ring.
At 480 by 720 the ring ended near y 473, the court ran past y 720, and Serve sat near y 1351.
05.12 moved the court and Serve into the ring.
The check measured the rects in the table in DESIGN.md and a shift of 0.

Test the markup before play.
Find the ring section.
The canvas, `id="serve"`, and `id="controls"` must sit between the section start and its end tag.
Expected: all three indexes are inside the section.
Negative: a canvas after the section fails the first assertion.
That is the 05.11 stage bug.

Then open the file from disk in Edge at 480 by 720 and at 900 by 720.
Do not scroll.
After Skip, and again after a won match and Rematch, record the court and Serve rectangles.
Expected: both are fully inside the viewport.
The court is not clipped by the floor.
Serve is visible, enabled, and the first Tab from the page focuses it.
`elementFromPoint` on the center of Serve hits that button.
The rectangles do not change from Skip, through countdown and play, to the decision and Rematch.
Target rects are in DESIGN.md.
`scrollY` stays 0.
`document.hidden` is false in the headed or headless proof.

### Card 3. Add the court loop

Depends on card 2.
Add the 800 by 450 court, both paddles, and the ball from SPEC section 2.
Paint the brain halves from DESIGN section 4 before the paddles and the ball.
`tick` moves the simulation.
A frame caps the step at 100 ms.
A bad step becomes 16.
Draw reads state.
Draw does not decide points or the winner.

Test: hold `KeyF` and `tick(16)`.
Expected: the left paddle y decreases.
Hold `KeyD` and tick once.
Expected: the left paddle y increases by about 7.
The colors `#d4537e` and `#3c8cc4` are in the file.
The half paint happens before the paddle paint.

### Card 4. Own the keys

Depends on card 3.
Bind `event.code` first.
`KeyD` moves the left paddle down in Classic even when `event.key` is `s`.
`KeyS` does nothing.
Ignore `event.repeat` on key down.
Still release on key up.
If the event target is a button, Space and Enter do not serve.
Arrow keys follow the active challenge, including Reverse and Rotated.
Call preventDefault for arrows and Space on the court so the page does not scroll.

Earlier failures: 05.02 used W, S, and the arrows as the main scheme.
That scheme is replaced.
05.05 had to cancel repeated arrows or the paddle kept the first repeat.
05.06 closed failed because a focused mode button swallowed Space and there was no Serve button, and because ArrowUp ignored Reverse.
05.07 added Serve and made the arrow alias follow the mode.
05.08 kept KeyD when the typed letter was different.

Tests:

- Setup: classic, ready. Input: key down `code` `KeyD`, `key` `s`, repeat false, target a div. Then `tick(16)`. Expected: left y increases.
- Setup: the same. Input: `code` `KeyS`. Expected: left y stays put.
- Setup: key down ArrowDown with repeat true. Expected: no extra movement from the repeat.
- Setup: focus a button and press Space. Expected: phase stays ready.
- Setup: Reverse, play, right paddle y recorded. Input: ArrowUp held, `tick(16)`. Expected: right y increases by 7. The 05.06 bug moved it up instead.

### Card 5. Serve and countdown

Depends on cards 3 and 4.
Add Serve, Space from the court, the 3000 ms countdown, and launch.
The ball stays at velocity 0 through `3`, `2`, `1`, and `START!`.
Launch uses the path table in SPEC.
The first boxing launch shows `FIGHT!` and plays one bell.
Pause and resume keep the countdown from advancing while paused.

Earlier failure: a countdown that moved the ball, or a slider that changed the live rally.
The slider applies on the next launch only.

Tests:

- From ready, press Space down and up. Expected: phase countdown, ball vx 0 and vy 0.
- `tick(749)`. Expected: the word is still `3`, and the ball is still.
- Continue to 750, 1500, and 2250. Expected: `2`, then `1`, then `START!`.
- `tick` through 3000 from the start of the countdown. Expected: phase play and a moving ball.
- Click Serve. Expected: the same countdown.
- Change the tuning slider during a moving rally. Expected: the current rate stays, and the next launch uses the new rate.

### Card 6. Hits, misses, and cues

Depends on card 5.
Add overlap, the short integration steps, the speed formula, wall bounces, and the crossing cue.
A fast ball still meets a paddle it crosses.
Active time grows only in play.
Displayed time uses one decimal while the stored time stays exact.

Earlier failure: 05.04 showed the cue from the wrong height when the ball was already off the court.
Use the crossing on the paddle plane.
05.05 and 05.06 required the clear to happen only at the target, and the sample inside the frame.
05.08 required `12.3 s` for 12345.678 ms.

Tests:

- Scored rally, one hit. Expected: speed is 6 times 1.03.
- Next serve. Expected: base speed is 6 again and the rally hit count is 0.
- Place the ball so it crosses a paddle that is thin relative to its speed. Expected: the side still saves it.
- Force a miss with the ball above the paddle. Expected: the cue uses the crossing y, and it says move up earlier when the ball crossed above the paddle.
- Set the rally time to 12345.678 during play. Expected: the label contains `12.3 s`, and the state still holds 12345.678.

### Card 7. Timed modes and storage

Depends on card 6.
Add seven timed rallies, the target list, Practice, Tuning, history, import, export, and personal bests.
Practice base speed is 3 and its rate is 0.005.
Practice can show the landing marker.
Scored play does not.
Practice and Tuning write no history.
A scored timed session writes one record at the summary.
Keep ten sessions, the first copy of an id, and do not let an older import drop a newer one.
Storage failure still returns export text.
The storage key is `paddle-rally-history-v1`.

Earlier failure: 05.03 closed failed on session identity, history length, and the miss cue.
05.04 fixed those and is the surviving storage contract.
05.10 kept practice and tuning out of the scored record when Classic boxing arrived.

Tests:

- Finish seven scored timed rallies. Expected: phase summary, one history record, preset `scored-3`.
- Open a second game with the same store. Expected: that record is still there.
- Import the same id again. Expected: one copy.
- Import an older export after a newer session exists. Expected: the newer session remains.
- Throw on `setItem`. Expected: export still returns the history JSON.
- Practice through a session. Expected: history length 0.
- A miss with rally time under the target. Expected: goals cleared stays 0 and play continues.
- A miss after the target. Expected: goals cleared is 1 and the rally count still advances.

### Card 8. Reverse and Rotated

Depends on cards 4 and 7.
Reverse swaps the Classic directions.
D moves the left paddle up, F moves it down, J and ArrowUp move the right paddle down, and K and ArrowDown move it up.
Rotated puts the hands on the top and bottom.
D moves the top paddle left, F moves it right, and the right-hand arrows move the bottom paddle.
A rotated miss past the bottom counts for the bottom hand.
The next serve comes from that side and travels back toward the other paddle.
Reverse and Rotated switch the rules to timed.
Classic switches them back to boxing.

Tests from the 05.06 and 05.07 checks:

- Rotated, bottom miss. Expected: the next ball moves upward toward the top.
- Reverse, ArrowUp, one `tick(16)`. Expected: right paddle y increases.
- After Rotated, choose Classic. Expected: rules boxing, mode scored, challenge classic, base speed 6, rate 0.03, marker off.

### Card 9. Lock the boxing score

Depends on cards 6 and 8.
A confirmed miss in boxing gives one punch to the other side.
A non-final miss starts the next countdown by itself.
The seventh punch sets phase won, sets the internal winner, saves the scored record, and does not serve.
The message at that instant is `Final punch.`
Rematch from won clears the punches and returns to ready.
Serve during won does not change the phase.
The score line is `Red N. Blue M.` with no winner name.

Earlier failure: 05.09 had to prove the other side receives the punch and that seven punches reach won.
Before that, the game counted rally clears instead of punches.
05.08's automatic next countdown still applies to non-final boxing misses.
05.10 had to drop a leftover tuning mode when Classic was chosen.
05.12 kept the lock at the miss while moving the public words later.
Do not delay the punch count until the banner.

Tests:

- One right-side miss. Expected: Red punches 1, Blue punches 0, one punch event.
- Six more alternating misses, then the seventh Red punch. Expected: phase won, punches 7 and 6, winner left, and Serve leaves the phase won.
- A Blue 7 to 6, built by ending on a left-side miss. Expected: punches 6 and 7, winner right.
- Rematch. Expected: punches 0, phase ready, banner empty.
- From Tuning, choose Classic, then launch. Expected: base speed 6 and rate 0.03.

### Card 10. Ring, sound, and the late announcement

Depends on cards 1 and 9.
Add the sprite windows from DESIGN section 6.
Add the contact glove as a box around the painted glove, with the hand inside it.
Add the temporary referee and the reach line.
Drive poses, tally, lift, banner, and sound from the game clock.
The ring must not pick a different winner.
Gate every user-facing `Red wins` and `Blue wins` on the winner-text step.
That includes the canvas pixels' message, the canvas accessible name, the status, the rally, and the banner.
The rule sentence `First to 7 punches wins` may show earlier.
Mute and reduced motion keep the result.

Earlier failure: 05.11 showed `Red wins` on the status, rally, and canvas during the last punch, while the banner was still empty.
05.12 held those strings until the glove lift finished.
The 05.11 animation source `4d493b4e969271bdfe27a2f5943d2b64615e47b4` was read and was not merged.
Implement the contract in SPEC section 10.
Do not merge that branch.

Durations: punch motion 280, bell 350, tally step 90, lift 420.
Reduced motion uses 0 for the punch wait and the bell wait.
The scoring tick still ends on `Final punch.`
The following tick may reveal the winner.

Tests:

- Build a red 7 to 6 and `tick(16)` once for the miss. Expected: message, rally, and any canvas name do not match `Red wins` or `Blue wins`. Phase is won. Punches are 7 and 6. Banner is empty.
- Then `tick(16)` until the message matches. Expected: the last trace name is `winner-text`. The last punch, bell, tally-done, glove, and winner-text indexes increase in that order. The message is `Red wins. Red 7. Blue 6.` The banner is `Red wins`. The referee pose is `lift-red`.
- Rematch, then a blue 7 to 6 the same way. Expected: the words wait, then `Blue wins. Red 6. Blue 7.`, banner `Blue wins`, pose `lift-blue`.
- Mute and reduced motion, seven right-side misses. Expected: after the seventh scoring tick the words still wait and Red has 7. One more `tick(16)` says `Red wins. Red 7. Blue 0.` The sound-start count does not change.
- Negative: if the winner sentence is present on the scoring tick, the first assertion fails. That is the 05.11 announcement bug.

Edge, both widths, both winners:

- After the final miss, read status, rally, canvas name, and banner. Expected: no `Red wins` and no `Blue wins`.
- After the lift, those fields name the correct side.
- The raised glove is visible.
- The hand rectangle sits inside the glove rectangle.
- The reach line meets that glove.
- A 7 to 6 match shows 13 punch events.
- Rematch clears the banner, the fight line, and the winner words.
- No HTTP request is recorded.

### Card 11. Assemble and verify the offline file

Depends on cards 1 through 10.
The HTML file stands alone.
Confirm there is one `data:image/png` embed and no `http://` or `https://`.
Confirm there is no `fetch(`, no external script, no link tag, and no image tag.
Run:

```
node --test tests/paddle-rally.test.cjs
```

Expected: every test passes.
On a scratch copy of the previous behavior, the new stage test and the new winner-text test fail at their own first assertions.
A missing function that throws before the assertion is not that proof.
Restore the scratch copy.

Open `game/index.html` from disk in Edge.
Repeat the viewport and winner steps in card 10 at 480 by 720 and 900 by 720.
Record the rectangles, the winner order, the glove, mute, reduced motion, and the empty network log.
The deliverable is that one HTML file plus the test output and the Edge notes.

## Feature checklist

| Feature | Card | Proof |
| --- | --- | --- |
| Offline single file | 11 | No fetch, no http, no external tags |
| Approved sprite | 1, 10 | Hash and length |
| Fixed ring, Serve, both viewports | 2, 11 | Markup test and Edge rects |
| Brain halves and paddles | 3 | Colors and paint order |
| Physical keys and focus | 4 | KeyD, KeyS, repeat, button Space |
| Countdown and FIGHT bell | 5, 10 | Still ball, one bell |
| Speed, cue, displayed time | 6 | 3 percent, crossing cue, 12.3 s |
| Timed Rally, practice, history | 7 | Seven rallies, ten sessions, no practice record |
| Reverse and Rotated | 8 | ArrowUp and the return serve |
| Punch lock and rematch | 9 | 7 to 6 either side, Serve refused |
| Late winner text | 10 | First assertion waits, then lift order |
| Mute and reduced motion | 10 | Sound count steady, result still appears |
| Glove contact | 10 | Hand inside glove, reach line, opacity 1 |

## Traceability

| Pass | Evidence | What it taught | Where the pack uses it | What proves it |
| --- | --- | --- | --- | --- |
| 05.01 | `space/reports/1701-05.01-CANDIDATE-CHECK.md`, log close at entry 45 | The Workshop records a scoped in-space return. The playable file needs no Workshop runtime. | Workshop handoff. Card 11. | The HTML test rejects a runtime fetch. Filing stays in the handoff. |
| 05.02 | Check report `1701-05.02-CHECK.md`, commit `d9df6e4fe94c8cc48c9efbe4e3aa299ad5fc5d5e` | The first offline paddle loop. W, S, and Space-to-restart were the first controls. | Cards 3, 4, and 9. Those keys and the Space restart are replaced. | KeyS does nothing. Won boxing ignores Space. The file stays offline. |
| 05.03 | Check report `1701-05.03-CHECK.md`, commit `630421739fb3073fc3174a9f6a54d7eb57eefe16` | Solo speed, practice, and history. The pass closed failed. | Cards 6 and 7. The failed gaps are the 05.04 rules, which survive. | Speed returns on the next serve. Practice stays out of history. |
| 05.04 | Check report `1701-05.04-CHECK.md`, commit `c526873d16b42f6771d7d919e1d5389495c7fe9e` | Stable ids, newest ten, stale import, and the cue at the crossing. | Cards 6 and 7. | Dedupe, newest ten, and the crossing cue tests. |
| 05.05 | Check report `1701-05.05-CHECK.md`, commit `283acb9ba546a6ab6b5a9c79ac78d000017186d8` | Countdown holds the ball. The slider waits. Repeats cancel. The pass closed failed on keys and modes. | Cards 4 and 5. The failed gaps are cards 4 and 8. | Still ball, next-launch rate, repeat ignored. |
| 05.06 | Check report `1701-05.06-CHECK.md`, commit `ff2f70fc9d8ec13f4d4f91717f51c3114fb2a612` | Physical codes, bests, focus, and the miss sample inside the frame. It closed failed on Serve and Reverse arrows. | Cards 4, 6, and 8. | KeyD with another letter. Space on a button. The arrow fix is card 8. |
| 05.07 | Check report `1701-05.07-CHECK.md`, commit `cb7f33cf14302bc8cc29d2d3f33224e1d3e395f1` | A real Serve control. Arrow aliases follow the mode. | Cards 4, 5, and 8. | Tab to Serve. ArrowUp in Reverse moves down. |
| 05.08 | Check report `1701-05.08-CHECK.md`, commit `fce27379fa88c5473e04e3cd7cfc0b0669325326` | KeyD replaces KeyS. One decimal on screen. A non-final miss starts the next countdown. | Cards 4, 6, and 9. | `12.3 s`. Automatic countdown. KeyS inert. |
| 05.09 | Check report `1701-05.09-CHECK.md`, commit `f5c2db3ad725ed647b3212a3b1941d6dc43be16d` | Punches and first to 7. Timed Rally stays a separate mode. | Card 9. | One miss, one punch. Either 7 to 6. |
| 05.10 | Check report `1701-05.10-CHECK.md`, commit `6d947e5de3f14b8fb8dec77567975e5198482c55` | Classic clears tuning and practice settings. Those modes do not write the boxing record. | Cards 7 and 9. | Classic after Tuning is speed 6 and rate 0.03. |
| 05.11 | Check report `1701-05.11-CHECK.md`, commit `54c45790b707dac98adcb9903f30a368297b263e` | The ring follows the game, with the opening, the punch, and the bell. It closed failed. | Cards 2 and 10. 05.12 replaces the two failed outcomes. | The negative tests in those cards. |
| 05.12 | Check report `1701-05.12-CHECK.md`, commit `d62a4ecd49e946ee91f98b135306c1f886a940d5` | One stage. The score locks at the miss. The winner words follow the lift. | Cards 2, 9, 10, and 11. This is the baseline. | Edge rects, both winners, 13 punches, no HTTP. |

## Workshop handoff

This section is for filing a later rebuild.
The playable HTML does not use it.

Use a clean checkout.
Set `core.autocrlf` to false before checkout.
Write text as LF.
Do not let PowerShell `Set-Content` or `>` rewrite a file as UTF-16.
Stage by path.
Do not force-push.
Do not edit `pages/` by hand.
Claim before the work.
The return file is LF.
A line that continues a field starts with a space, so a colon does not become a new key.
Push only the builder branch the page names, and only as a fast-forward, unless the sealed prompt says otherwise.
Fetch that tip into the remote-tracking ref.
Do not leave a local branch of the same name if that would hide the remote tip.
Run `wf return` without `--push` when the local setup pushes the branch itself.
The 05.02 sandbox could refuse the Node test child with `spawn EPERM` before any assertion.
That is an environment block, not a failed rule.
The formal check runs the exact `node --test` command with approval.
Red runs must fail at the intended first assertion.
A throw from a missing API is not that red run.
Prove the 720 px height.
A taller window is how 05.11 missed the overflow.
Keep the twelve earlier passes in the page log.
This candidate does not replace them.

## Hand-back evidence

The fresh builder returns the HTML path, the test command and its pass count, the two red first-assertion failures, and the Edge notes for both sizes and both winners.
The sprite hash is part of that proof.
Reconstruction of this candidate is still pending until that trial is checked.

## Out of scope

Runner.
Monster attacks.
A new Rotated sprite sheet.
A second pose sheet.
Marking this file as the approved seat.

## Gaps

No required rebuild detail is UNKNOWN.
The two-person keyboard feel was left as a human play note in 05.02.
It is not a second mode and it does not block this rebuild.
The referee remains the temporary CSS figure from the checked release.
