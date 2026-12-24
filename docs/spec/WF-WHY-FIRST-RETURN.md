# Return: WF why-first design pack

**Pass:** design-only (no wf page). **Builder:** Cursor-C (Prima). **Date:** Sun Nov 29 2026.
**Branch:** `cloud/wf-why-first`. **Files:** `docs/spec/WF-WHY-FIRST.md`, this file.
**Pack aim:** write the why-first + decline-outlet spec so pack/return templates can carry them later. No code edits.

This return uses the **same why-first shape** the spec asks of builders: for each numbered section of the goal list, why → status → did → issues; then a pack review.

---

## w01 — The rule, in plain words, marked as a TRIAL

**why:** So Matthew and every builder share one short law before any template change. Marking TRIAL (axiom 9) keeps us from treating a new habit as seated law. Matches t637u–t639u: amend how tasks run, put why first, update WF design as a trial first.

**status:** done

**did:** Wrote §1 of `docs/spec/WF-WHY-FIRST.md`. Quoted t637u, t638u, t639u verbatim. Named axioms 4, 5, 7, 9. Tied t635u (big packs / unfinished return).

**issues:** none for the rule text. Seating still needs Matthew's yes (§10 of the spec).

---

## w02 — Per-task return order (why, status, did, issues)

**why:** t637u asks for why first on each task, then what was done, then issues. Axiom 4 wants the why at choice time. A fixed order stops drift (axiom 2) so compute can lint shape later.

**status:** done

**did:** Spec §2: order (a) why against named axioms, (b) `done` | `partly-done` | `declined`, (c) did with files/SHAs, (d) issues. Proposed multi-line job block. Kept pack-level return fields from `templates/return.txt`. Cited today's one-line stub `src/render.rs:114` and parse `src/cmd.rs:419-422` on `workflow` @ `a00bc535`.

**issues:** Five status words vs three in the Director ask — deferred to open Q1 with a keep-all-five default.

---

## w03 — Decline outlet (report, move on, override as new step)

**why:** t638u: big packs may hold a bad task; need an outlet before forced fail work; override allowed. Axiom 5 (frame) and 7 (missing); axiom 1 for who overrides; axiom 6 so override never rewrites the decline.

**status:** done

**did:** Spec §3: when to decline; required report (why bad/incomplete, fix, authority); move to next task; unfinished pack still returns (t635u); override as new `override-decline` log step by Prime or Director; declined counts as not-done for `passed` unless named like today's `refuse_passed` (`src/cmd.rs:473-480`).

**issues:** Event kind name and card default for declined-on-passed are open (Q3, Q8). No code written (by design).

---

## w04 — End-of-pack review

**why:** t637u end: after all tasks, look over whys and responses. Catches mismatch the single-task view misses (axiom 4 + 9).

**status:** done

**did:** Spec §4: required `pack review:` field; mismatches; MVP link; authority next if unfinished.

**issues:** Exact slot before `proof:` is a default (Q4), not a Director ruling.

---

## w05 — Checker's part (why vs pack reason; fake why → CATCH-LOG)

**why:** Builder is easiest to convince (axiom 9). Checker already cannot be the builder (`src/cmd.rs:538`). CATCH-LOG is the append-only place for catches (`docs/quality/CATCH-LOG.md`). Fake why breaks axiom 4.

**status:** done

**did:** Spec §5: compare why to pack reason; marks holds/weak/fake/missing; fake → CATCH-LOG row by checker/Prime; good decline may be `refusal`; shape missing why refused at return, not only at check.

**issues:** Compute cannot auto-grade "fake"; depends on checker skill (named in §8).

---

## w06 — Exact wf changes (templates, commands, cites)

**why:** t639u: update WF design with something builders and compute can actually print and refuse. Cites must be real (`workflow` kit) so a later code pack does not guess.

**status:** done

**did:** Spec §6 with file:line cites on `workflow` @ `a00bc535`: `templates/pack.txt`, `templates/return.txt`, `templates/prompt.txt`, `templates/agents.txt`, `src/render.rs` job_lines and `TEMPLATE_VER`, `src/cmd.rs` `RETURN_KEYS`, `parse_return`, `ret`, elevate, `jobs_not_done`, `check`, `signoff`. Proposed template ver bump. Noted live kit is `returns` (MASTER-DIRECTORY) sharing v2 text.

**issues:** Proposed only; no patch. Multi-line job parse is a real build cost for the next code pass. Q7 picks `returns` to seat first.

---

## w07 — How the trial is measured

**why:** A trial without counts cannot promote (axiom 9). Matthew needs plain numbers: right declines, overrides, bad whys.

**status:** done

**did:** Spec §7: metrics D-right, D-override, Y-mismatch, Y-holds, Pack-unfinished-ok; log in check report, CATCH-LOG, and proposed `docs/trial/WF-WHY-FIRST-TRIAL.md`; rollup after 5 packs (Q6).

**issues:** Trial rollup file does not exist yet (created when first why-first pack closes).

---

## w08 — Axiom check of the design (person, model, compute)

**why:** Cold check `1.7.8` and leads `3` before claiming the design is better. Director wants plain words on who gains and who still hurts.

**status:** done

**did:** Spec §8 table for axioms 1–9; per-lead note under axiom 3; verdict: better for big packs and honest returns; short until code, override event, and practiced fake-why catching exist.

**issues:** No hostile pass on this spec yet (axiom 9 still open for the design itself).

---

## w09 — Open questions with proposed defaults

**why:** Axiom 7: name holes; do not invent. Defaults let a trial start without waiting on every ruling (frame that can finish, axiom 5).

**status:** done

**did:** Spec §9: Q1–Q8 each with default and why (status words, pack reason shape, override event name, pack-review slot, check vs return refusal, sample size, seat branch, declined-on-passed cards).

**issues:** Defaults are builder proposals until Matthew edits them.

---

## Pack review

Re-read all nine whys against the goal list and the Director quotes.

- **Match:** Every section maps to one ask in the user goal (1–9). Why-first order used here as dogfood.
- **Match:** Verbatim t637u–t639u sit in the spec; t635u folded into unfinished-pack and MVP notes.
- **Match:** wf cites point at real `workflow` lines (`a00bc535`), not invented APIs.
- **Mismatch risk:** Director said three statuses; spec default keeps five (Q1). Called out, not hidden.
- **Mismatch risk:** Design cites `workflow` while live kit is `returns` — called out in header and Q7.
- **Authority needed next:** Matthew on Q1–Q8 (or "use defaults"); then a code pack on `returns` to bump templates and `parse_return`; then a hostile check of this spec before dropping TRIAL.

**not done:** No code. No CATCH-LOG row (nothing to catch yet). No trial rollup file. No wf page / pass opened (plan said design only).

**proof:** Files on branch `cloud/wf-why-first`: `docs/spec/WF-WHY-FIRST.md`, `docs/spec/WF-WHY-FIRST-RETURN.md`. Kit cites verified read-only from `origin/workflow` (`src/cmd.rs`, `src/render.rs`, `templates/*`). Spec axioms from `docs/spec/Axioms.md`. CATCH-LOG shape from `docs/quality/CATCH-LOG.md`. Work page context from `docs/plan/WORK-PAGE-2026-11-30.md`.

**unprompted:** Added a short §10 "what done looks like for seating" so the trial has an exit ramp.

**overflow:** Later: teach `wf board` to show declined counts; optional draft lint that every `wNN` has `reason:` before pack.
