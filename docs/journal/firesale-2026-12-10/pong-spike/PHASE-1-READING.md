# Phase 1 reading: Pong spike (Dec 10, 2026)

state: practice notes. Not a pack. Not a ruling.
author: Prima
branch: `firesale/pong-spike-2026-12-10`
base: `prima/build` at `97c6309af4b7995376455df3591ea1a86e78a019`
read on: Thu Dec 10, 2026

This file is the phase 1 record. The later report stands on its own. This spike does not seat anything.

## What I read

These are the Pong and paddle files in this checkout.

| Path | What it is |
|---|---|
| `docs/plan/WORKSHOP-MODEL-PONG-BRIEF.md` | The model brief. Not a pack. Not law. |
| `docs/plan/hemi-wars-design-2026-11-30.md` | Short note. Matthew judged the design good (t748u) and said to file it (t749u). |
| `docs/plan/hemi-wars-design-2026-11-30.html` | The filed playable design. Title inside: Paddle Rally. This is the only full set of game numbers in the repo. |
| `docs/plan/HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md` | Live trial record from Codex at commit `7b209541`. The seated-05 template is a proposal, not seated (D130). |
| `docs/design/DECISIONS-INDEX.md` | Newer rows win. D130 is the game-adjacent ruling. D131 through D161 do not change paddle rules. |
| `docs/design/OPEN.md` | Two open outcomes from the trial. They are unfinished work, not new A/B questions. |
| `docs/MASTER-DIRECTORY.md` | Points at the same three plan files. |

Also mentioned, and not the game:

- `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` says the Pong throwaway model is not that sign-in work.
- `docs/checks/0707.05.04-PRIME-REVIEW.md` notes that `throwaway/model-pong/lead` moved and had no returns file.
- `docs/review/gemini-pack-2026-12-01/` copies the directory row. It is a review pack, not a second design.

No `scratch/` tree exists on this base. No game tests exist on this base. The throwaway branches named in the brief are not in this checkout. I did not check them out. This spike stays on its own branch.

## What the brief asks

Matthew's words (t684u): build a small model of the Workshop, get it working, then break it. The real Workshop is the cathedral. The model is throwaway.

The brief's MVP is five steps:

1. Hold at least one work template.
2. Hand that template plus data to a model.
3. Get a pack-shaped task and a return.
4. Record the pack and the return.
5. Use that loop so Grok builders make a Pong game that works.

The branch in the brief is `throwaway/model-pong/base`. It is an orphan. Work lives in `space/`. Handed-in files stay read-only. Ruled answers Q1-Q5 (Matthew's 👍, Nov 30, 2026, 11:15 AM EST) grant only these push branches: `throwaway/model-pong/lead`, `grok1`, `grok2`, and `base`. This fire-sale branch is not one of those. This spike does not push there.

Done, in the brief's own words, when all of these are true:

- Pong is one HTML file. No installs. No internet.
- Two paddles, one ball, a score, and keys to play.
- Matthew opens the GitHub link, downloads the raw file, and double-clicks it.
- Every piece of the game came through the model loop, and wf pages show the steps.
- Every hand step is in `space/HAND-STEPS.md` and in the wf log.
- The record names each pack, each return, who did it, and why.
- A short lessons file says what worked and what broke.

Codex leads. Grok builds. Prima checks. This practice spike is not that loop. The user asked for the game rules, the scoring, the paddle and ball physics, a deterministic tick, and tests. Art and sound stay plain. Framing only: write hardening ideas, do not build locks or guards.

## What the filed game is

The Nov 30 file is still the filed design snapshot. The Dec 3 note says it is not the latest playable game. The later game lives on the throwaway trial. Its exact numbers are not in this repo. Axiom 7 says not to invent a missing value. The Dec 3 record also says Claude's cold start was fast and wrong because it guessed targets, angles, and a speed rule.

So this spike follows the Nov 30 file, where the numbers are written. It does not pretend to be the later trial build.

Paddle Rally is one player, two hands. One hand is the left paddle. The other is the right paddle. In Rotated, the left hand is the top paddle and the right hand is the bottom paddle.

Court: 800 by 450. Side paddles are 14 by 80, set in 28 pixels from the side. Rotated paddles are 80 by 14, set in 28 pixels from the top and the bottom. Ball radius is 8. The ball starts in the middle, still.

Modes: Scored, Practice, Tuning. Challenges: Classic, Reverse, Rotated.

Scored base speed is 6. Practice base speed is 3. Scored speed-up is 3% per hit. Practice speed-up is 0.5% per hit. Tuning uses a slider from 0.5% to 10%, in steps of 0.5, starting at 3%. The written speed line is `baseSpeed * (1 + rate * rallyHits)`, and `rallyHits` goes up before that line runs. That compounds. The Dec 3 record says the checked later game uses a fixed additive gain, and that the production cap is still a play-test decision. Those later numbers are not here. See the questions in the report.

A scored session is 7 rallies. Targets, in ms, are 5000, 10000, 15000, 20000, 25000, 30000, 35000. A goal clears when the rally's active time reaches that target. Practice and Tuning do not close after 7 rallies. The target index still advances, and it stops at the last target. The on-screen rally number stops at 7.

Serve: Space, or the Serve button. A 3 second count, then the ball launches. The count words are 3, 2, 1, START! at 750 ms steps. Launch paths, in order, repeat every two rallies: vertical speeds 3, 3, -2, -2, 1.5, 1.5, then back to 3. The vertical speed scales by `baseSpeed / 6`. The horizontal speed is whatever is left so the total speed equals the base. The server on the right sends the ball left. Rotated swaps the axes.

Paddle speed is 7 pixels per 16 ms, times `dt / 16`. Classic: S down, F up, J or Up up, K or Down down. Reverse flips those. Rotated: S left, F right on top; J, Left, or Up left, and K, Right, or Down right, on the bottom. Paddles stop at the court edge. Paddles also move while the ball is waiting or counting. They do not move while paused.

Hit test: the ball's box (not its circle) overlaps the paddle, and the ball was moving toward that paddle. On a hit, the speed becomes the formula above. A small aim term is added from where the ball sits on the paddle (`distance from center / 20`), then the velocity is scaled to the new speed. The ball is placed 0.1 pixels outside the paddle. A miss is the ball fully past the goal edge. The side that missed is charged an opportunity and no save. A hit is a save and an opportunity. The cue line says whether that paddle was early or late, using the crossing point when one was stored.

Walls: top and bottom in Classic and Reverse. Left and right in Rotated. The tick splits a frame into short steps so a fast ball can still meet a paddle. Step size uses half the shorter paddle side. On a miss, active time gets only the fraction of the frame up to the miss, then the rally ends. The page caps a frame at 100 ms before it calls the tick. The tick itself does not cap.

Pause: blur or a hidden tab pauses. Resume is a button. A held Space key must not start the clock again. Space from the summary starts a new session and serves.

Scores: saves per side. A scored session also keeps hits, best rally, longest rally, and goals cleared out of 7. The last ten sessions are kept, plus personal bests per challenge and the preset name `scored-3`. Export and import are JSON. Bad import text does not wipe the saved list. The page says these numbers are hand performance in this game only.

The filed page draws two colored court halves and a plain ball. It has no sound. Later trial pages added glove art and four sounds. This spike keeps rectangles and no sound.

## What already exists

The filed HTML is a whole game in one file. It can be opened with no install. It has no test file next to it. The Dec 3 record says the throwaway trial ran Node tests (42, then 54, then 57) on later pages. Those tests are not in this checkout. The trial's last game pass closed failed on victory-sprite fragments. Public release was still pending. The candidate master pack was not seated.

The brief's workshop loop (templates, packs, returns, wf pages, hand-step log) is not in this checkout as a runnable model. It was built on the throwaway branches. This spike does not rebuild that loop. Standing rules say not to touch workflow, packs, returns, or those branches.

## What this spike will build

Under `scratch/pong-spike/`:

- One HTML file a person can open. Plain rectangles. No sound. No install.
- The same rules and the same tick as the Nov 30 file, including the compound speed line.
- A tick that is a pure step: same state, same keys, same `dt`, same result.
- Tests that call that tick. The tests read the HTML so there is one copy of the rules.
- A clock and a random function that tests can set. If they are omitted, the page uses `Date.now` and `Math.random`, as the filed file does.

Out of this spike, on purpose:

- wf pages, packs, returns, and the throwaway branches.
- Glove art, sounds, and the later trial's unwritten numbers.
- Locks, hold-and-supersede, and other Workshop guards. Those are named as ideas only, if at all.

## Decisions check

D130 (Dec 3, 2026) approves the shape of a future seated-05 template. It does not seat that template, and it does not change the paddle numbers. No later row in the index (through D161, the workflow pin at `f8ae3863`) mentions this game. The Nov 30 design file remains the number source. The Dec 3 findings remain the warning not to guess the later rules.
