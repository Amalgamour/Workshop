# 05 Lessons from the Hemi Wars trial

Source: `docs/plan/HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md` (Prima's record of Codex's report at commit `7b209541`). Observations from Matthew are marked as his.

## What the trial was

Codex ran a throwaway Workshop to carry a real game (Hemi Wars, a Pong-style boxing game) from an offline prototype to a playable build, using Grok builders. It was a test of the workflow, not a product.

## What it proved

- The workflow carries real work: assign a pack, scoped return, independent check, follow-up pack from an exact commit.
- Refusals worked: a missing pack field, a second claimant, a wrong pack hash and an out-of-grant change were all rejected in disposable trials.
- Page 1701.05.01 closed passed through claim, return, independent check and close.
- Matthew's play-tests drove the changes. The strong part was the chain from player feedback to a checked build.
- Matthew's note (t770u, not re-measured): all of this used about **20% of weekly usage** by the Grok builders.

## What Grok builders are good and weak at (Matthew's and Prima's view, not a ruling)

- **Good:** logic, rules, and tests.
- **Weak:** art and sound. Matthew judges person-facing quality. Use other models or a person for art and sound.

## What Codex did well

- Kept a **sealed pack's bytes** unchanged and filed returns against them.
- Treated Claude's fast cold-start file as a **read-only visual reference**, not a rules source.
- Ran checks in a throwaway copy at the exact returned commit.
- Kept a break log and hand-step log, so the manual work is visible.
- Closed a pass **failed** when visible defects remained, even though 57 tests passed (1704.05.07).

## What was costly or went wrong

- **A test can pass while the work fails acceptance.** An extra court border and a dropped wall hit both passed their tests. Record test execution and the independent verdict as separate facts. For visual work, check the rendered surface at real size.
- **Delayed effects need a cancel test.** Mute during an animation, then unmute early, revived a scheduled sound. Test mute, unmute, reset and replay while work is queued.
- **A sealed job needs a way to stop being dispatchable.** A held job went stale. Wanted: a supported hold-and-supersede action that keeps the evidence.
- **The board can lag the worker.** Returns sat in a separate checkout; refusals showed only in the terminal. Moving the chain between sessions and checkouts was the expensive part.
- **The stock builder prompt did not match the real lane** (branch rules). Generate instructions from the sealed pack and the real environment together.
- **Claude's ten-minute cold start was fast and wrong in places.** Missing values were guessed (target values, a speed rule). This is axiom 7: do not invent what is missing. Fast is not the same as right.
- **The candidate master pack was not good enough to seat.** It pointed to companion files for required values instead of putting them on the cards. One test had a wrong transition. It has no seat.
- Matthew's view (t775u): most of the effort went into **making the game**, and polishing would take about another week. So the game track is parked.

## The adjusted seated-05 template (D130, a proposal, **not seated**)

Matthew approved four changes on Dec 3, 2026, 10:39 AM CST:

1. **Seat record on 00 and `00.counter`** (R25). A printed pointer on face 05 is only a view.
2. **No in-place rewrite** (R24, axiom 6). Each new seat is a new `05.NN`. The old pack stays.
3. **Commission, receive, seat** are three steps, kept as entries on the 05 line. No new face or per-run counter (N17).
4. **Build time and fidelity** go on `06.NN` notes (N16). Exact rules stay on the cards.

Also in the template: put exact rules and inputs on the cards, pin companions as one input set, give every card a setup, expected state and an intended failure, and require a fresh builder and a check before any seat.
