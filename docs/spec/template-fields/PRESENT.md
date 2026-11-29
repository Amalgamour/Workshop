# DRAFT — How the compute shows a template

**DRAFT. Not seated.** Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.
Builds on TF §7. No new object type (t661u). Any command named here is only a view, **under construction** (t643u).

## 1. The steps

1. **A lead asks.** It names itself (person, Prime, builder, checker) and the template page (address plus title). It also names the work page the template is for, if there is one.
2. **The compute opens the page.** It reads the template page's log. The faces it shows are views printed from that log (KD §3). Nothing is written yet.
3. **It checks the frame.** The work page's type must be in the template's `page-types`. The lead's role must appear in some card's `who-may-fill` (KINDS.md §4, checks 4 and 8). On a failure it shows the refusal and why, and stops.
4. **It lists, for that lead, in this order:**
   1. **Hand-out** cards, all of them. Instruction fields are always shown to the model, because they are its frame (axiom 5; TF §7 step 5).
   2. **Hand-back** cards this lead must fill and are still empty: the required ones first, then optional, each with its `choices` and `checks`.
   3. **Already filled**, read-only: the value, which lead filled it, and the work-page log entry and time (compute-filled).
   4. **Cards for other leads**, by label only, so the lead sees the whole pair without being able to fill the other half.
5. **Each card links to its face 04 twin** (the why of the field, SEQ §5.4), so a person can read why a field exists.

## 2. What each lead sees (return template, for one pass)

| Lead | Sees to fill | Sees read-only |
|---|---|---|
| Prime (at draft or pack) | instruction cards: jobs, may-touch, stop-if, done-when, checks | compute-filled pins and hashes |
| Builder (at return) | hand-back model-answer cards: done, changed, noticed, each job's status, why, did and issues, pack review, proof, design review, not done, unprompted, overflow | the whole hand-out; compute-filled pack hash, start |
| Checker (at check) | its check card (verdict and per-job notes) | the whole hand-out and hand-back |
| Person | person-ruling cards: grant, signoff override | everything |
| Compute | compute-filled cards, written at the named `when` | |

## 3. Today, and later

- **Today the show step is the printed pack.** PACK.md, PROMPT.md, AGENTS.md and RETURN-TEMPLATE.md are printed by wf from fixed templates with pinned versions. Nobody writes them by hand (KD §3; render.rs:39-52). They stay **views**, never a second source of truth.
- **After migration**, the same printed files are printed from the template page's seated 05 instead of from `templates/vN/` (MIGRATION.md). They are still views.
- **A later command** (TF's `wf show-template`, TF Q5) would only run steps 1-5 above against a page. It would not open a new object. Its name and flags are `7` and under construction (t643u). It is not built in this lab.
