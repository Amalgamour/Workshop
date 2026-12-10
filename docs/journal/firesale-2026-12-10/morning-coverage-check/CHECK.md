# Morning coverage checker — COVERAGE.md vs combined-research DRAFT.md

**Checker:** Cursor (checker).  
**Branch:** `firesale/morning-coverage-check-2026-12-10`.  
**Parent:** `firesale/morning-coverage-2026-12-10` @ `885bf441e4d660d461d8c29799ec8c758ee87703`.  
**Coverage under test:** `docs/journal/firesale-2026-12-10/morning-coverage/COVERAGE.md` at that commit.  
**Draft compared:** `docs/journal/firesale-2026-12-10/morning-report-combined-research/DRAFT.md` on `firesale/morning-report-combined-research-2026-12-10` @ `fdf1179203c777eaacd202f5c819a29c6c8bddc4`.  
**Remote `firesale/*` at check time:** **137** heads; coverage list accounts for **135** plus the two post-list branches noted below.  
**Nothing here is merged, seated, or a pull request.**

---

## Verdict

**PASS** — The coverage map’s branch inventory, group counts, and “not named” classification match the draft and origin at the stated snapshot. The draft does not hand parked questions to Matthew. Residual gaps are the five branches the coverage file already calls out; two of them overlap later-named index and stale-inventory work in the draft under different branch names.

---

## 1. Named-in-draft branches vs DRAFT.md

All **81** branches under **Named in the draft** in `COVERAGE.md` appear in the draft with their **full** branch name in backticks (81/81). Automated substring scan also found 0 omissions.

---

## 2. Group counts

| Group | COVERAGE.md | Recount |
|-------|------------:|--------:|
| Named in the draft | 81 | 81 |
| Checker or follow-on | 49 | 49 |
| Not named | 5 | 5 |
| **Total** | **135** | **135** |

Every one of the 135 listed branches exists on `origin` today. The two remote heads **not** in the coverage list are the expected post-snapshot branches:

- `firesale/morning-coverage-2026-12-10`
- `firesale/morning-report-combined-research-check-2026-12-10`

---

## 3. Five “not named” branches — absent from draft

| Branch | Named in draft? |
|--------|-----------------|
| `firesale/index-2026-12-10` | No |
| `firesale/morning-reading-2026-12-10` | No |
| `firesale/parked-questions-2026-12-10` | No |
| `firesale/stale-lock-wording-2026-12-10` | No |
| `firesale/stale-lock-proposals-2026-12-10` | No |

The draft contains **no** substring match for `stale-lock-wording`, `stale-lock-proposals`, `morning-reading`, `parked-questions`, or `index-2026-12-10` (only `index-refresh` branches; see §4).

---

## 4. Same work under other branch names in the draft

### Early index vs later index refreshes

`firesale/index-2026-12-10` is an early firesale index (**20** remote branches at starting ref). The draft instead names later inventory passes:

> **Index passes** — `firesale/index-refresh-2026-12-10` and `firesale/index-refresh-2-2026-12-10` inventory remote heads.

(`DRAFT.md`, Checks and inventories section.)

The draft does **not** cite `firesale/index-2026-12-10` by name. Substance overlaps (remote head inventory) but the early twenty-branch index is still a naming gap in the morning-report draft.

### Stale-lock wording vs stale-stage2 wording (hit counts)

Draft cites only the **stale-stage2-wording** branch and its total:

> **Stale Stage 2 / lock inventory** — `firesale/stale-stage2-wording-2026-12-10` lists **39** hits across standing docs; checker passed with weak flags on two overview lines.

(`DRAFT.md`, Stage 2 plan and framing section.)

On the firesale journals (not merged):

**`firesale/stale-lock-wording-2026-12-10`** — `docs/journal/firesale-2026-12-10/stale-lock-wording/INVENTORY.md`:

```text
| **Stale hits on starting ref** | **37** |
| **Additional hits on firesale branches only** | **1** |
| **Total hits** | **38** |
```

**`firesale/stale-stage2-wording-2026-12-10`** — `docs/journal/firesale-2026-12-10/stale-stage2-wording/LIST.md`:

```text
| Section A | 23 |
| Section B | 6 |
| Section C | 3 |
| Section D | 6 |
| Section E | 1 |
| **Total hits** | **39** |
```

The draft’s **39**-hit figure matches **stale-stage2-wording**, not **stale-lock-wording** (**38**). The coverage file correctly keeps **stale-lock-wording** and **stale-lock-proposals** in **Not named** even though related framing surveys appear under **stale-stage2-wording** and stage framing branches in the draft.

---

## 5. `firesale/morning-reading-2026-12-10` — parked questions for Matthew

`READING.md` on that branch **does** list parked questions for Matthew in two sections.

Section header and plan questions:

```markdown
## Parked questions (listed only — not decided here)

### From the Stage 2 plan (`PLAN.md` phase 5)

- **Q1.** May Stage 2 passes open when Stage 1 is a go?
...
- **Q11.** Do we seat `role: master` now?
```

Research review parked items:

```markdown
### From wm research review (`REVIEW.md`)

- **P1.** Pass cycle on the board vs in the log (full seven words vs shorter caption).
- **P2.** Merge clock name and wf claim on the board.
- **P3.** Seat board-derive rules (Shape C) in `00.00.02`.
- **P4.** Template page numbering inside `00.00.02` (ties to Q30).
```

Earlier, section 3 of the reading order points Matthew at `wm-research-review` and notes parked P1–P4 “at the end” without deciding them.

**Combined-research draft:** No section titled parked questions; no Q1–Q11 or P1–P4 handoff. The only “Matthew” mentions are Director framing, Stage 1 verification, NIGHT-INDEX metadata lines, and “Your move” — not the plan’s eleven questions or research review parked list. **Requirement met:** the morning-report draft does not hand parked questions to Matthew.

---

## Gaps (for Prima / morning report, not checker failures)

1. **Five branches** still unnamed in the draft (§3); coverage descriptions for each align with fetched journals.
2. **Early index** (`index-2026-12-10`) superseded in draft narrative by **index-refresh** passes only by name, not by early twenty-branch table.
3. **Parked-questions collector** branch is absent from the draft; content is not folded into Matthew-facing copy (intentional for combined draft).
4. **stale-lock-proposals** absent from draft; **stale-stage2-wording** carries the stale-inventory story with a **different** hit total than **stale-lock-wording**.

---

*Model: Cursor (checker)*