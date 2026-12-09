# Stage 1 end review — MVP section 4 (criterion 11)

Draft for Matthew. **No Director go recorded here.**

Source: `docs/plan/MVP-GOAL-PROPOSAL.md` section 4. Packs tip **4da3f2af** (0424 **05.04** closed passed).

---

## For Matthew

Stage 1 **framing** is done for MVP section 4 **criteria 1–10**.

All ten are **proven** in the record (some **scoped** — see caveats).

**Your** step is **criterion 11** only: **go**, **hold**, or **redo**.

Record that in `docs/review` when you choose.

You may swap the criterion **10** job title at this review (default below).

Nothing else in the shop loop waits on you.

---

## Criteria 1–10 (one line each)

**1 — wf + one validate step on 0498.** **Proven.** Proof: https://github.com/Amalgamour/Workshop/blob/cursor/s1-framing-03-report-a48d/docs/plan/s1-framing-03/REPORT.md

**2 — wf refuses bad input; worker fixes and retries.** **Proven.** Proof: https://github.com/Amalgamour/Workshop/blob/cursor/check-s1-framing-03-2026-12-09/docs/plan/s1-framing-03/CHECK.md

**3 — worker runs each wf `Next:` line.** **Proven (scoped).** Chain doc after return, not inside return commit. Proof: https://github.com/Amalgamour/Workshop/blob/cursor/check-s1-framing-09-2026-12-09/docs/plan/s1-framing-09/CHECK.md

**4 — handoffs in the log (claim, return, check, close).** **Proven.** Proof: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0498/log.jsonl

**5 — failed pass stays; next pass gets a new number.** **Proven.** Proof: https://github.com/Amalgamour/Workshop/blob/packs/pages/90.50.10.0498/log.jsonl

**6 — board shows holder, step, and next (book board too).** **Proven (scoped).** Pass **05.03** closed **blocked**; pass **05.04** verifies labels. Proof: https://github.com/Amalgamour/Workshop/pull/37

**7 — pushes are on GitHub and searchable.** **Proven.** Live named-record checks, no snapshot files. Proof: https://github.com/Amalgamour/Workshop/blob/cursor/check-s1-framing-09-2026-12-09/docs/plan/s1-framing-09/CHECK.md

**8 — fresh session finds the page and explains a decision.** **Proven.** You judge the answer at criterion **11**. Proof: https://github.com/Amalgamour/Workshop/blob/cursor/check-s1-framing-04-2026-12-09/docs/plan/s1-framing-04/CHECK.md

**9 — one worker per page while a face is active.** **Proven (scoped).** wf does not log claim refusals; refusal text is on face **06**. Proof: https://github.com/Amalgamour/Workshop/blob/cursor/check-s1-framing-11-2026-12-09/docs/plan/s1-framing-11/CHECK.md

**10 — second-field trial on its own page (not 0498).** **Proven (scoped).** Default job below. Proof: https://github.com/Amalgamour/Workshop/blob/pass/90.50.10.0405.05.01/docs/plan/s1-crit10-0405/CURSOR-CLOUD-AGENT-SETUP-SOP.md and https://github.com/Amalgamour/Workshop/blob/cursor/check-s1-crit10-0405-2026-12-09/docs/plan/s1-crit10-0405/CHECK.md

---

## Scoped caveats (plain words)

- **3:** The step-by-step chain write-up lives on the report branch **after** return, not in the return commit itself.

- **6:** Build pass **05.03** is **blocked** because the full Windows test suite still fails six old tests. Verification pass **05.04** used **page_0424** tests and board snapshots. **Lock held by** is shown in tests, not a live photo of a lock.

- **9:** The second claim refusal is written in a face **06** note because wf does not store refusal lines for failed claims.

- **10:** Builder **release** was logged late once. **publish-pack** and **try-out** did not get log sequence numbers. One pack check still matched a stale “unused” row in **PAGES.csv**.

- **0424:** Sequences **65–66** are a stray Prime lock/release (case mismatch with page prime `prima`).

---

## Criterion 10 job (default)

**Title:** Cursor cloud agent setup SOP.

**Page:** `90.50.10.0405`.

**Deliverable:** markdown SOP for cloud agents doing wf work (clone, pin, return-only, path staging).

You may **swap** this job at criterion **11** review if you want a different non-code example.

---

## LATER (not done — framing first)

These are **not** blockers for your go/hold/redo on criterion **11**.

- **SET-01** — Prime-only close enforcement tests (**0423** full lock suite).
- **Credential-free wf remotes** — use `GIT_CONFIG_*=/dev/null` until code fixes URLs.
- **Sub-lead face 06** — tool should enforce what D156 allows by ruling today.
- **Pack template** — wf pin and full face **01** done-when in every pack.
- **assign-set / repo recipe** — lowercase `prima`, doc-only `repo: .` lines.
- **Non-vacuous pack checks** — guards so `checks:` never run zero tests.
- **Windows full wf suite** — six baseline failures on some hosts (**LATER-G**).
- **Face 00 person names** — normalize **mat** vs **matthew**.
- **Non-person actors** — wf should refuse models logging as a person.
- **0423 assign-set** band-door cleanup.
- **Evidence hygiene in code** — snapshots and self-referential transcripts (rules are in shop practice now).
- **0427 punch clock**, book Prime, route automation, Windows parity, worker reports — see **PLAN.md**.

---

## Criterion 11 (your decision only)

**Not recorded yet.**

When ready: run the **0498** walkthrough on your machine, read this packet, then record **go**, **hold**, or **redo** in `docs/review` (per MVP section 4 and **t816u**).

Model: Cursor (planner)