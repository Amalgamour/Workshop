# Checker report — `signin-framing/NOTE.md` (10 Dec 2026)

Checker only. No edits to the designer note, wf source, board spike, core pages, or any v17 file. No merge. Matthew is not asked to run commands.

This report judges `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md` on branch `firesale/signin-framing-2026-12-10` at `b1911e5b2ee65c37d300d1625cba8406be31834b` against the pinned wf commit, the wf fields map, the map checker output, the WM board spike, and the Stage 2 overview.

## Sources checked

| Source | Ref used in verification |
|--------|--------------------------|
| NOTE under review | `firesale/signin-framing-2026-12-10` @ `b1911e5b` → `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md` |
| wf tool | `cursor/wf-work-session-2026-12-09` @ `180d292ad50fed8731697539d3bbaed93e930c5f` (`src/work.rs`, `src/build.rs`, `src/status.rs`, `src/board.rs`, `src/page.rs`) |
| wf fields map | `firesale/wf-board-fields-2026-12-10` → `docs/journal/firesale-2026-12-10/wf-board-fields/MAP.md` |
| Map checker | `firesale/wf-board-fields-check-2026-12-10` @ `bbdddea4d6e1dda83a75feb59020a108caee9dde` → `docs/journal/firesale-2026-12-10/wf-board-fields-check/CHECK.md` |
| WM board spike | `firesale/wm-board-spike-2026-12-10` → `scratch/wm-board-spike/`, `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` |
| Spike checker review | `firesale/wm-board-review-2026-12-10` → `docs/journal/firesale-2026-12-10/wm-board-review/REVIEW.md` |
| Stage 2 overview | `cursor/stage2-cores-2026-12-09` → `docs/design/cores/stage2/Stage 2 Overview Core Design.html` |

NOTE’s sources table matches these branches and paths. It does not list the map checker branch; that is fine for a designer note, but this checker used `bbdddea` for the settled secondary-table catch.

## Settled facts (not reopened)

| Fact | NOTE alignment |
|------|----------------|
| Stage 2 goals (2026-12-09): start WM; show board; add sign-in so WM knows who is working; start connecting wf so board and sign-in read what wf records | Matches overview goal cards and NOTE “Settled” block. |
| Lock the door → later unnamed stage; do not assign to Stage 2 | NOTE states this repeatedly and defers writer list / gate with lock the door. |
| Pass cycle: draft, packed, ready, open, return, review, closed | NOTE does not contradict; spike row cites those display steps. Overview SVG shorthand omits **packed** / **open**; NOTE follows wf `display_tail` via MAP/spike, not the SVG alone. |
| Matthew is never operational gear; framing first; no hardening tonight | NOTE is designer-only, does not instruct Matthew to run wf, and defers crypto / enforcement. |
| Known map catch: spike secondary table lists every **live** pass with a **claim**, not only stored tail `open` | **NOTE does not adopt this correction** (see inaccuracies). |

## What matches

### Stage 2 scope and lock the door

NOTE treats Stage 2 goal 3 as WM UX + honest labels, **not** secured login or lock the door. The “What is later” table and framing conclusion align with Stage 2 overview (S2-D11–D13, t832u) and with wm-board-review: read-only `lock held by` display is not Lock the Door product behavior.

**Lock the door as next gate:** NOTE does **not** schedule goal 3 behind lock the door. It says spike defaults are **viewer local + holders from log** “**without** treating that as ‘wait until lock the door.’” That matches settled framing and corrects the risk flagged in the map checker on MAP Q3 (“until lock-the-door” wording).

### wf truth at `180d292a`

Verified against wf source:

- `wf work` / `wf build` print “Sign in.” then Name? / Role? before session work; those prompts do **not** append log lines.
- Identity appears on command entries (`claim`, `lockout`, `return`, `check`, …) via `actor`.
- `init` → `data.person` is page authority, not the WM viewer.

NOTE’s three-way split (viewer vs actor on record vs floor presence) is consistent with MAP and wm-board-review.

### Spike and checker review

NOTE’s spike summary matches `REPORT.md` and `REVIEW.md`: local `localStorage` viewer name with “not secured” banner; goal 3 **partial**; goal 4 **partial** (fixture read); book-line display words (`packed` / `ready` / `open` / `return` / `review`); no wf write for viewer.

### Goals 3 vs 4

NOTE correctly frames goal 3 as sign-in UX + claim visibility without requiring goal 4’s live pipe first (parked Q4 default **A**). That aligns with MAP “read-only connection not implemented here” and firesale framing-first.

### Research vs ruling

The conflict table records punch-clock / “sign-in tells wf” design language without adopting it over wf behavior or Matthew’s four goals. Sound.

### Matthew

NOTE cites Matthew’s approved goals and S2-D12; it does not assign him builder/checker commands or treat him as a gear in the workflow.

## Overclaims and inaccuracies

1. **Secondary table scope (material; repeats pre-fix MAP wording).** NOTE says the wf-backed table shows holders from `claim` on passes with stored tail **`open`** (`NOTE.md` § “What the spike already shows”). Implementation in `board-core.mjs` sets `openClaims` from `passes.filter((x) => live(x) && x.claim)` — any pass whose tail is not `closed` / `withdrawn` and that still has a claim, including stored **`return`** and **`review`**. UI copy says “Open passes in wf (from log)” but rows include non-`open` steps. The map checker at `bbdddea` documents this as the settled catch; NOTE should describe **live + claim**, not tail `open` only.

2. **Parked Q1 option A ties the spike table to “open passes”.** Default **A** (“Claim holders on open passes (spike table) as primary ‘working’”) reads as tail `open`, but the spike table is broader. Prefer “claim holders on live passes (spike secondary table)” or relabel UX if product wants tail `open` only.

3. **Minor:** NOTE labels wm-board-review as “checker review” for goal 3 partial — accurate. It does not repeat REPORT branch-tip staleness (`ddbcd91c` vs spike tip); not required for sign-in framing.

4. **Minor:** Stage 2 overview move diagram text says “draft ready return review closed” without **packed** / **open**; NOTE’s technical pass vocabulary comes from MAP/wf, which is the right pin for builders. Not an error if readers use NOTE + MAP, not SVG alone.

## Parked questions (checker; not for Matthew tonight)

### Q1. Should NOTE (and builders) standardize “who is working” table copy?

**Why it matters.** Goal 3 language and NOTE Q1 default say “open passes” while wf keeps `claim` through `return` / `review` and the spike lists all live claimed passes.

**Options.**

- A. Match spike implementation: live pass + claim; change NOTE/spike headings away from “open passes” only.
- B. Product narrow to stored tail `open` only (spike would need to filter).
- C. Book-line current pass only (no secondary table).

**Suggested default:** **A** — align copy with `bbdddea` map check and `openClaims` fold.

### Q2. When should WM surface `lockout` session workers for goal 3?

**Why it matters.** NOTE Q1 option **B** (active lockout as “working”) is additive; spike shows lock on book row but not as sign-in presence list.

**Suggested default:** Keep **A** (claims primary) for first seated UX; treat **B** as goal 4 / live-read enhancement, still not lock the door.

### Q3. Name + role local fields (NOTE Q2 default B) vs spike single name

**Why it matters.** Aligns with wf prompts without implying log write.

**Suggested default:** **B** for framing note; **A** remains valid minimal spike carry-forward — NOTE already says both.

## Overall verdict

**NOTE is substantially accurate** for Stage 2 goal 3 framing: settled four goals, lock the door deferred to a **later unnamed stage** (not Stage 2, **not** the gate before sign-in), wf prompt-vs-log honesty, spike partial goal 3, separation from goal 4 and from hardening. **Fix or clarify** the secondary-table description (stored `open` vs **live + claim**) and tighten Q1 wording so builders do not under-read return/review claim rows. No instruction for Matthew to run commands.

---

Model: Cursor (checker)