# Cleanup plan — Workshop branches and packs

Proposals only. Do not delete, close, merge, or rebase anything until Matthew says so. Items needing his opinion are marked **OP-SV-n**.

## Ordered plan

### 1. Mine first (highest value, at risk on tips with no merge-base to `prima/build`)

1. **Workstation core v3.0 + demo** from `cursor/wstat-core-2026-12-10` → land under `docs/design/cores/workstation/` and `demo/workstation/` on a Matthew-approved design integration branch (not by rewriting `wf`/`prima/build` from this survey).
2. **Layered Intelligence core v1.1** from `cursor/workshop-core-layered-2026-12-10` / `cursor/layered-intelligence-combined-2026-12-10` → same design line; fold checker notes from `cursor/layered-labs-check-2026-12-10`.
3. **Clay Draft 02 deltas** from `cursor/clay-experience-research-2026-12-10` → compare to `research/reference` Clay-02 papers; copy only improved synthesis + proof plan into `research/reference` or design tree.
4. **Template grammar tg-0.1** from `cursor/template-grammar-2026-12-11` → `docs/design/template-grammar/**` + grammar demo; keep lab result logs as evidence.
5. **Stage core HTML + REVIEW-1..23** from stage2-cores tips / `#39` `#40` → archive as one cores snapshot before any branch delete.
6. **WM research** `#41` → Stage 2 shelf when hold lifts.
7. **wf work/show** `#38` → cherry ideas into `wf` when hold lifts (code + `docs/plan/wf-work`).
8. **Firesale HOLD PRs `#42–#64`** — skim order: parked-questions `#57`, morning-reading `#56`, doc-audit `#46`, storage-research `#42`, why-collector `#44`+`#55`, wf-source-map `#47`, stage2-plan `#43`+`#48`, then live-board trials `#59–#64` (pick at most one tally idea).

**OP-SV-1** — Assumption: design landings should go to a short-lived `cursor/design-land-…` PR into `prima/build`, not force-pushed onto `wf`. Confirm target branch for mined design docs.

**OP-SV-2** — Assumption: `research/reference` remains the research shelf; Clay/LI papers land there, operational cores stay under `docs/design/`. Confirm split.

### 2. Packs to close or repack

1. **90.50.10.0418 / 05.01** — packed, never claimed → withdraw or assign (CLOSE-OUT).
2. **90.50.10.0427 / 05.01** — returned + elevated, still open → check/signoff/close or withdraw.
3. Leave closed/withdrawn passes as history; do not reopen.
4. Pages with `05*` dirs but no pass events (0201, 0202, 0400, 0422, 0700) → either draft a first pass or remove empty scaffolds.

**OP-SV-3** — Assumption: 0418 and 0427 are abandoned, not mid-flight. Confirm before withdraw.

### 3. Branches that could be deleted later (Matthew decides)

After mining (or explicit skip):

| Bucket | Approx count | When safe to delete |
|---|---:|---|
| Firesale JUNK (no open PR) | ~140 | After OP-SV-4 skim rule |
| Firesale SUPERSEDED checks | ~135 | After parent MINE skimmed |
| Firesale MINE with HOLD PR | 22 | After PR closed + value copied |
| `pass/*` CLOSE-OUT | 17 | After packs log confirms closed |
| Workstation/layered wave SUPERSEDED | ~12 | After tip mined |
| throwaway/* | 4 | Anytime |
| S1 framing HOLD report PRs `#12–#37` | many | After reports shelved or discarded |

**Never auto-delete from this plan:** `prima/build`, `wf`, `packs`, `workflow`, `returns`, `research/reference`, open HOLD heads until Matthew releases the hold.

**OP-SV-4** — Assumption: firesale branches without an open PR hold nothing Matthew still wants. Confirm a blanket “delete firesale without PR” rule or require a one-line index first.

**OP-SV-5** — Assumption: HOLD PRs `#8/#9/#11–#64` stay open until Matthew finishes reading; cleanup agents must not close them. Confirm.

### 4. Proposed simple branch rule going forward

1. **One live line per concern:** `prima/build` (book pin), `wf` (tool), `packs` (pack log), `research/reference` (research shelf).
2. **One working branch per job**, named `cursor/<job>-YYYY-MM-DD`, opened with a PR the same day.
3. **No firesale sprawl:** batch small research into one PR with a folder of notes, or write straight onto `research/reference` via one PR.
4. **Supersede in place:** when a wave replaces another, push the tip and mark older PRs “superseded by #N” in the description — do not leave parallel tips without a pointer.
5. **Delete after merge or explicit discard** within 7 days; pass branches deleted when packs log shows closed/withdrawn.
6. **Sub-lead jobs** return on one branch; do not fan out a branch per micro-step unless Matthew asks.

**OP-SV-6** — Assumption: Matthew wants fewer than ~20 active non-canonical branches at a time. Confirm a hard cap or a weekly prune ritual.

## OP-SV index

| ID | Question | Assumption used |
|---|---|---|
| OP-SV-1 | Where do mined design docs land? | New short-lived PR into `prima/build` |
| OP-SV-2 | Research vs design shelf split? | `research/reference` vs `docs/design/` |
| OP-SV-3 | Are 0418/0427 abandoned? | Yes |
| OP-SV-4 | Blanket-delete firesale without PR? | Yes after optional skim rule |
| OP-SV-5 | Leave HOLD PRs untouched? | Yes |
| OP-SV-6 | Active branch cap / prune ritual? | Cap ~20 + weekly prune |

