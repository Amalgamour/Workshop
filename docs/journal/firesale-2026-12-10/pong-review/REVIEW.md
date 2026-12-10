# Pong spike checker review

state: overnight fire-sale review. Report only. Not a pack. Not a ruling.
checker: Cursor (checker)
director: Matthew
date: Thu Dec 10, 2026
review branch: `firesale/pong-review-2026-12-10`
spike branch reviewed: `firesale/pong-spike-2026-12-10` at `c8602abefaeebf5905e7618cbfb83edaac575893`
spike artifacts: `scratch/pong-spike/`, `docs/journal/firesale-2026-12-10/pong-spike/REPORT.md`, `docs/journal/firesale-2026-12-10/pong-spike/PHASE-1-READING.md`
brief (context only): `docs/plan/WORKSHOP-MODEL-PONG-BRIEF.md`
filed number source: `docs/plan/hemi-wars-design-2026-11-30.html` (title: Paddle Rally), note `docs/plan/hemi-wars-design-2026-11-30.md`
later trial record (not implemented here): `docs/plan/HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md`

This review did not edit the spike. It did not run art or sound work beyond reading what the spike report and page claim.

## Test rerun

Command (repo root):

```
node --test scratch/pong-spike/test/rules.test.js scratch/pong-spike/test/replay.test.js
```

| Metric | This checker run | Prima report |
|--------|------------------|--------------|
| Tests passed | 52 | 52 |
| Tests failed | 0 | 0 |
| Suites | 10 (`rules.test.js` 9 + `replay.test.js` 1) | same |
| Assertions (stdout hints) | 351 in rules + 51 in replay = 402 | 402 |

Node reported `# tests 52`, `# pass 52`, `# fail 0`. Counts match Prima’s rerun.

## What the spike shows

`scratch/pong-spike/pong.html` is a single-file Paddle Rally practice prototype. Rules and tick live in the `pong-engine` script tag; tests load that tag so page and checks share one source.

**Playable surface:** Scored, Practice, and Tuning modes; Classic, Reverse, and Rotated challenges; 7-rally scored sessions with time targets; serve countdown; pause/resume; export/import of last ten sessions and bests. Plain rectangles and a circle. No sound. No network.

**Tick behavior (as implemented and tested):**

- Court 800×450; side paddles 14×80 (inset 28); rotated 80×14; ball radius 8.
- Compound speed: `baseSpeed * (1 + rate * rallyHits)` after incrementing hits; no cap.
- Substep motion for fast balls; square (AABB) paddle hit test; wall bounce snaps on substep boundaries.
- Miss time uses only the fraction of the frame before the miss (not doubled).
- Page caps incoming frame delta at 100 ms before calling the tick; the tick does not cap `dt`.
- Deterministic when tests inject clock and RNG; otherwise `Date.now` and `Math.random` like the filed page.

**Display fixes (not rule changes):** Light ball with dark rim (first play pass drew paddle grey). On-screen rally time rounded to whole milliseconds; stored `rallyMs` and goal logic stay exact.

**Replay policy (`replay.test.js`):** Fixed follower (4 px dead zone), 16 ms ticks — not a game mode. At 12000 ticks classic stays in play (41/45 saves, 4 goals). Rotated follower closes scored session at 11480 ticks (5 of 7 goals). Reverse with reversed keys matches classic ball path.

## What matches recorded notes

| Source | Alignment |
|--------|-----------|
| Nov 30 Paddle Rally (`hemi-wars-design-2026-11-30.*`) | Spike and tests target this as the only full number set in the repo. Court, modes, targets, launch path list, keys, paddle speed, compound speed line, 7-rally scored structure, records, and pause/serve behavior match PHASE-1-READING and REPORT descriptions. |
| `PHASE-1-READING.md` / `REPORT.md` claims | Confirmed in code and tests: compound line, no cap (40th hit > 12), free-flight split-frame equality, wall-bounce split inequality (`y ≈ 64/3` vs `23`), miss fraction, goal-on-miss counted once. |
| `WORKSHOP-MODEL-PONG-BRIEF.md` | One HTML file, no install, paddles/ball/keys — satisfied for the game file. The model loop (template, pack, return, wf, hand steps on granted throwaway branches) is **not** present; spike and journal say that was out of scope. |
| Dec 3 trial findings | **Not implemented** (by design). Journal notes continuous play, three timed rounds, guard recovery, Space-to-rematch, additive speed — absent. `hemi-wars-design-2026-11-30.md` still says Nov 30 is filed snapshot, not latest playable trial. |
| D130 / D131–D161 | No seated change to paddle numbers (per reading notes). Seated-05 template shape is proposal only. |
| Known overnight notes | Nov 30 numbers: yes. Wall bounce differs when a frame is split: yes, test-locked. No speed cap: yes. |

## What is proposal only (not seated, not spike law)

- D130 seated-05 **template shape** — proposal, not seated.
- Dec 3 **live trial rules** — described in findings file; numbers not in repo; spike did not guess.
- REPORT **“What a real pack would need”** and **hardening ideas** — framing for a future pack, not built.
- **Replay follower policy** — test harness only.
- **Rounded rally label** — spike display choice; filed HTML prints raw `rallyMs` (REPORT Q6).
- **Fire-sale branches** — not on brief’s granted push list; practice evidence only.
- **Suggested defaults** under Director questions — parked options, not rulings.

Nothing in this review seats game rules or Workshop workflow.

## Gaps (checker confirms REPORT)

- No wf / pack / return loop; not on `throwaway/model-pong/{lead,grok1,grok2,base}`.
- No Dec 3 gameplay (rounds, guards, rematch, additive speed, cap).
- No glove art or sounds.
- Square hit box can register near corners the circle would miss.
- Wall bounce not split-invariant (unlike free flight).
- Space does not serve when a button has focus (filed rule); page warns to click the court.
- Session ids use clock + `Math.random` unless tests override.
- `rallyMs` lingers on state until next serve; waiting label does not show it.

## Checker read on spike quality

- **Fidelity to chosen snapshot:** Strong for Nov 30 numbers where written; deliberate omission of unfiled Dec 3 numbers is consistent with Axiom 7 / trial warnings.
- **Test signal:** Rules tests would catch wrong launch angles, wrong speed line, wrong session close, and miss-time double-count. Replay adds long-run sanity. Visual wrong-color ball was found by play check, not by rules tests alone (matches Dec 3 theme that tools can pass while the picture is wrong).
- **Determinism caveat:** Same keys and same unsplit `dt` digest-match; wall bounce and substep sizing tie outcome to how frames are sliced.

## Director questions (parked)

Six questions are carried forward from Prima’s report (still open). One additional question came from this checker pass. None is a ruling.

### 1. Which rules snapshot is the target?

**Question:** Which rules should a later build follow — the Nov 30 Paddle Rally file or the Dec 3 live trial?

**Why it matters:** Nov 30 has every number in-repo. Dec 3 changed session shape, speed line, rematch, and guards; those numbers are not filed here. Guessing them broke the cold start.

**Options:** Follow Nov 30 until later numbers are copied to `prima/build`. Or shrink to brief MVP only. Or wait and do not rebuild until the later spec is filed.

**Suggested default:** Follow Nov 30 until the later numbers are written down. This spike already did that.

### 2. What is the speed line, and is there a cap?

**Question:** Keep the Nov 30 compound line or move to Dec 3 additive gain, and what is the cap?

**Why it matters:** Lines play differently. Trial record says cap is still a play-test decision. Spike has no cap; 40 hits → speed 13.2 from base 6.

**Options:** Keep compound until additive and cap are written. Switch to additive when filed, cap optional until play-test. Or pick a cap now.

**Suggested default:** Keep the compound line. Do not invent additive formula or cap.

### 3. Must a split frame land in the same place?

**Question:** Should one ball motion end at the same state when one frame is split into two?

**Why it matters:** Free flight matches across splits; wall bounce does not (`64/3` vs `23` for the filed test setup). Substep bounce timing depends on frame size.

**Options:** Keep filed bounce and pin checker `dt`. Or bounce at exact impact time for split invariance. Or fixed 16 ms simulation step.

**Suggested default:** Keep filed bounce in this spike; a real pack should name checker `dt`. Do not change bounce until written.

### 4. Does Space serve when a button is focused?

**Question:** Should Space always serve, even when a button is focused?

**Why it matters:** Play check lost a serve after UI focus. Filed rule gives Space/Enter to focused controls.

**Options:** Keep filed rule. Space serves except in text fields. Auto-blur buttons after click.

**Suggested default:** Keep filed rule; a real pack should state the chosen sentence on the card.

### 5. Does the next real pack have to use the model loop?

**Question:** Must the next real Pong pack use the throwaway wf loop, or may a rules file stand alone?

**Why it matters:** Brief done-when includes templates, packs, returns, wf, and granted branches. This spike explicitly skipped that.

**Options:** Next build uses granted loop; spike stays practice. Rules-only pack on a build branch. Copy spike to throwaway as hand-out.

**Suggested default:** Next real build uses the granted loop; this file is practice evidence only.

### 6. Should the shown rally time be the raw sum?

**Question:** On-screen rally time — raw sum or whole milliseconds?

**Why it matters:** Filed label showed long decimals. Spike rounds display only; goals use exact stored time.

**Options:** Round label only. Print raw like filed file. Round stored time too (would shift goal timing).

**Suggested default:** Round label only; keep stored time exact.

### 7. Is the square ball hit box the long-term hit shape? (checker-added)

**Question:** Should production keep the filed square overlap hit test, or move to circle-vs-paddle?

**Why it matters:** Tests document that a near corner can count as a hit when the circle would not. That is faithful to Nov 30 but affects feel and fairness.

**Options:** Keep square until a card rewrites hit geometry. Switch to circle in a later snapshot. Keep square for Nov 30 fidelity only in throwaway practice.

**Suggested default:** Keep square while Nov 30 is the named snapshot; any change waits on a filed rules revision, not this spike.

## Checker conclusion

The spike is credible practice evidence for **Nov 30 Paddle Rally numbers** in one deterministic, well-tested HTML file. It is **not** the Dec 3 live game, **not** the brief’s workshop loop, and **not** a pack or check suitable for seating. Tests are green at 52/52; the known wall-bounce split asymmetry and lack of speed cap are intentional mirrors of the filed design, not oversights. Director defaults in the report remain reasonable; question 7 is the only addition from this pass.