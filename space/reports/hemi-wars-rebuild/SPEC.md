# Hemi Wars Classic specification

This is the player contract for the checked release `d62a4ecd49e946ee91f98b135306c1f886a940d5`.
BUILD-AND-VERIFY.md is the seat that implements it.
This file is the supporting record.
Where an older note disagrees with this release, this release wins.
Evidence is the game and tests at that commit, and `space/reports/1701-05.12-CHECK.md`.

## 1. Product

One person plays both hands.
The left hand is Red.
The right hand is Blue.
The default game is Classic boxing.
The first hand to land 7 punches wins.
Timed Rally, Practice, Tuning, Reverse, and Rotated stay in the same file.
The approved boxers come from `space/reports/brain-boxers-draft.png` at commit `6da203429010e71da0deeab0e6d8fbde13e37cfc`.
The SHA-256 of that PNG is `8357c2367b65314c4693638b5c5798252bb5627b9607f13fdca6381c8fee6513`.
The decoded length is 1051505.
The player needs one offline HTML file.
The file must not fetch, and it must not contain `http://` or `https://`.
It must not use an external script, stylesheet, or image tag.

## 2. Court numbers

The internal court is 800 by 450.
The ball radius is 8.
A side paddle is 14 by 80.
The left paddle starts at x 28.
The right paddle starts at x 758.
Both start centered in y.
A rotated paddle is 80 by 14.
The top paddle starts at y 28.
The bottom paddle starts at y 408.
Both start centered in x.
Paddles clamp to the court.
Paddle speed is 7 pixels per 16 ms of game time.
One `tick(16)` moves a held paddle 7 pixels.

Scored and tuning base speed is 6.
Practice base speed is 3.
Scored speed-up is 3 percent of base speed per hit in the current rally.
Practice speed-up is 0.5 percent.
Tuning speed-up is the slider percent divided by 100.
The slider runs from 0.5 to 10 in steps of 0.5.
The default is 3.
A slider change applies on the next launch.
It does not change the rally already moving.

Launch paths, in rally order, repeat every six launches.
The vertical part is 3, then -2, then 1.5, and each value is used twice.
Scale that part by base speed divided by 6.
The horizontal part is the positive square root of base speed squared minus the vertical part squared.
The server on the left sends the ball toward the right.
The server on the right sends it toward the left.
Rotated play swaps those axes.
The top server sends the ball downward.
The bottom server sends it upward.

## 3. Time

The game clock is the `tick` argument, in milliseconds.
A missing or non-positive step becomes 16.
A visible frame caps one step at 100.
Ring timers, the intro, and the countdown use this clock.
Do not use a separate wall clock for those timers.
One large tick must not skip a nested ring step that was scheduled during that same tick.
Stepped `tick(16)` calls flush the decision in order.

Displayed seconds use one decimal.
Round the milliseconds to the nearest tenth of a second, then show one decimal and the suffix ` s`.
12,345.678 ms is shown as `12.3 s`.
The stored millisecond value stays exact.

Countdown words use the elapsed countdown time.
Below 750 ms the word is `3`.
From 750 ms it is `2`.
From 1500 ms it is `1`.
From 2250 ms it is `START!`.
At 3000 ms the ball launches.
Until launch the ball velocity stays 0.

Active time grows only while the phase is play.
Pause does not add time.
A cleared target is counted once and the rally continues.

Timed targets, in milliseconds, are 5000, 10000, 15000, 20000, 25000, 30000, and 35000.
Rally 1 uses the first target.
Later rallies use the next target.
The last target stays for any extra index.

## 4. Phases

The phases are ready, countdown, play, paused, summary, and won.
Classic boxing uses ready, countdown, play, paused, and won.
Timed Rally uses ready, countdown, play, paused, and summary.
Pause remembers play or countdown and returns to that phase.
Opening the page while hidden pauses the clock.

Mode, challenge, and rules changes are refused during countdown, play, and pause.
The message is `Finish the rally before changing mode.` or `Finish the rally before changing the challenge.`
A scored timed session also refuses a challenge change after the first rally has started.
The message is `The challenge stays fixed for this scored session.`

## 5. Input

Bind the physical code, not the typed letter.
`KeyD` is down for the left paddle in Classic even when the typed letter is `s`.
`KeyF` is up for the left paddle in Classic.
`KeyJ` is up for the right paddle in Classic.
`KeyK` is down for the right paddle in Classic.
`KeyS` and any other `Key*` code do nothing.
Arrow keys are aliases for the right hand.
In Classic, ArrowUp follows J and ArrowDown follows K.
ArrowLeft and ArrowRight matter in Rotated.
Space starts a serve from the court.
A key repeat is ignored on the way down.
The matching key-up still releases the hold.

A focused button or link owns Space and Enter.
The game must not serve from that key.
A focused field owns every key.
Arrow keys and Space on the court call preventDefault so the page does not scroll.

Serve is a button.
Skip is a button.
Rematch is a button.
The mode buttons are Classic, Timed Rally, Reverse, Rotated, Scored, Practice, Tuning, Mute, and Reduced motion.

## 6. Serve

From ready, Serve or Space enters countdown and keeps the ball still.
The message is the server name, then ` serves. `, then the countdown word.
The first session starts with the left server when no session has been saved.
Each saved session swaps the next server.
A miss makes the side that missed serve next.
In side-by-side play the ball is served from x 200 or x 600, at mid court.
In Rotated play it is served from mid x, at 25 percent or 75 percent of the height.

The first boxing launch of a session sets the fight line to `FIGHT!` and plays one bell.
Later launches in that session do not play that bell again.
Rematch clears the bell so the next match can play it once.

## 7. Hits and misses

Move the ball in short steps.
The step count is the distance divided by half the shorter paddle side, and at least 1.
A paddle saves the ball only when the ball is moving toward that paddle and the rectangles overlap.
A save adds one hit, one opportunity, and one save for that side.
The new speed is base speed times one plus the rally rate times the hit count after this hit.
The ball is placed just outside the paddle.
Its angle changes by the offset from the paddle center, divided by 20, then the velocity is rescaled to the new speed.

Walls bounce.
Side-by-side play bounces off the top and bottom.
Rotated play bounces off the left and right.

A miss is the ball fully leaving the far side.
Record the ball position where it crossed the paddle plane, not the position after it has left the court.
The cue names that side, the rounded paddle position, and the rounded crossing.
If the ball crossed before the paddle, say move earlier toward that side.
If it crossed after the paddle's far end, say move earlier the other way.
Side-by-side earlier words are `move up earlier` and `move down earlier`.
Rotated words are `move left earlier` and `move right earlier`.

A miss before the target earns no clear.
A miss at or after the target earns one clear.
The clear does not end the session by itself.

## 8. Timed Rally

Timed Rally is seven rallies.
The label shows the rally number, the target seconds, the server, and the live hit count during play.
After seven rallies the phase is summary.
A scored timed session stores one history record and may improve a personal best.
Practice does not store history.
Tuning does not store history.
Practice may show a landing marker.
Scored play keeps that marker off.
The marker is predicted only in practice while the rally is moving.

Personal bests are stored by challenge and preset.
The timed preset name is `scored-3`.
The best line starts `No personal best yet.` when that pair is absent.
Improvements say which part improved.
A longest-time gain that rounds to under 0.1 seconds says `Longest improved by less than 0.1 s.`

## 9. Classic boxing

Classic sets rules to boxing, mode to scored, and challenge to classic.
Reverse and Rotated leave boxing and use timed rules.
Choosing Classic again restores boxing, base speed 6, the 3 percent ramp, and no landing marker.
A non-final miss gives one punch to the other side, plays one punch, and starts the next countdown immediately.
The seventh punch on either side sets phase to won.
It sets the internal winner to the side with more punches.
It stores the boxing record when the mode is scored.
It does not start another serve.
Another Serve or Space while the phase is won does nothing.
The locked score is `Red N. Blue M.`
That score line does not say who won.

The public winner sentence waits.
Until the ring publishes winner text, the message is `Final punch.`
The status, the rally line, and the canvas accessible name use that message.
The rally line during won is `First to 7. ` plus the message.
The banner stays empty.
After the ring publishes `Red wins` or `Blue wins`, the message becomes that name, then `. Red N. Blue M.`
A red 7 to 6 reads `Red wins. Red 7. Blue 6.`
A blue 7 to 6 reads `Blue wins. Red 6. Blue 7.`
The banner then reads `Red wins` or `Blue wins` with no period.

Rematch runs only from won.
It clears the banner, the fight line, the winner words, and the punches.
It returns to ready on the same stage.
The next server follows the saved-session swap.

## 10. Ring order

The ring does not choose the winner.
The game sends the winner it already locked.
Durations in milliseconds are bell 350, punch motion 280, punch sound 120, tally step 90, and lift 420.
A normal punch traces `punch`, shows a jab and a reaction, and returns to idle after the punch motion.
The final punch is the same punch.
After the punch motion, the game plays the final bell.
After the bell, the game starts the decision with both totals and the winner side.
The tally starts at 0 and 0 and steps both sides until both totals are shown.
The trace name for the finished tally is `tally-done`.
The referee then touches the winner glove.
That trace name is `glove`.
The lift stage is `contact`, then `raised` 200 ms later.
Winner text is published 420 ms after the glove contact.
That trace name is `winner-text`.
The last trace name when the status first says who won is `winner-text`.
The order of the last punch, bell, tally-done, glove, and winner-text is that order.

Reduced motion keeps the same result and skips the waits.
The scoring tick still must not say who won.
The next 16 ms tick may publish the raised glove and the winner text together.
Mute plays no sound and does not add a sound start.
The result text still appears.

A 7 to 6 match has 13 punches, one for each miss.
The decision does not add a punch.

The ring can show a draw if a decision says draw.
The checked game never sends a draw.
Both totals cannot reach 7 on the same miss.

## 11. Opening

The opening question is `Who is stronger?`
The intro phases are conflict, corners, reveal, and ready.
Each phase lasts 900 ms of game time unless Skip or reduced motion ends it.
Skip sets the intro to ready and clears the question.
The Skip control stays in the layout when it is hidden.
Reduced motion skips the intro.
The court and Serve stay in the same place through the opening, countdown, play, and decision.

## 12. Storage

The storage key is `paddle-rally-history-v1`.
The saved object has `sessionsDone`, `history`, and `bests`.
A valid session needs an id, hit counts, a longest time, and both sides' saves and opportunities.
Keep the first copy of an id.
Sort by completion time.
Keep the newest ten.
An older import must not remove a newer session.
A storage failure still allows export.
Import of bad text does not change the saved sessions.
The message is `Import did not change the saved sessions.`
A successful import says `Imported the newest scored sessions.`
Boxing records use preset `boxing`, the punch totals, and both colors.
History text for boxing is the id, `Boxing`, the two totals, and the longest time.

## 13. Words that must appear

The page shows `D down`, `F up`, `J up`, and `K down`.
It shows `Rotated`, `Seven rallies`, `First to 7`, and `Timed Rally`.
It shows a Rematch control.
It shows `Hand comparison in Paddle Rally` and `hand performance`.
It shows `Who is stronger?`
The comparison sentence says the numbers are hand performance in this game.

## 14. Not in this release

Runner, monsters, and a second Rotated sprite sheet are later work.
Do not build them in this reconstruction.
Two people on one keyboard is not a separate mode.
The checked game is one player and two paddles.
