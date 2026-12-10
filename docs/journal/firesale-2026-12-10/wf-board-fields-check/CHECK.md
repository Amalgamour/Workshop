# Checker report — `wf-board-fields/MAP.md` (10 Dec 2026)

Checker only. No wf source edits. No spike edits. No merge. Matthew is not asked to run commands.

This report judges `docs/journal/firesale-2026-12-10/wf-board-fields/MAP.md` on branch `firesale/wf-board-fields-2026-12-10` at `e641b2a2f4c7e766845969a9a5b42a8debd3fd1d` against wf at the pinned commit and against the WM board spike and its checker review.

## Sources checked

| Source | Ref used in verification |
|--------|--------------------------|
| MAP under review | `firesale/wf-board-fields-2026-12-10` @ `e641b2a2` → `docs/journal/firesale-2026-12-10/wf-board-fields/MAP.md` |
| wf tool | `cursor/wf-work-session-2026-12-09` @ `180d292ad50fed8731697539d3bbaed93e930c5f` (`src/status.rs`, `src/board.rs`, `src/page.rs`, `src/log.rs`, `src/work.rs`, `src/build.rs`) |
| wf source map (external) | `firesale/wf-source-map-2026-12-10` → `docs/journal/firesale-2026-12-10/wf-map/WF-SOURCE-MAP.md` (branch exists; file not on the fields branch) |
| WM board spike | `firesale/wm-board-spike-2026-12-10` @ `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` |
| Spike checker review | `firesale/wm-board-review-2026-12-10` @ `82142e7393dd7570abe439b979bccc2e179828f7` → `docs/journal/firesale-2026-12-10/wm-board-review/REVIEW.md` |

MAP’s pin table matches these refs. No wrong tip or branch name was found in the pins table.

## Settled facts (not reopened)

| Fact | MAP alignment |
|------|----------------|
| Stage 2 = Workshop Manager; goal 4 = board and sign-in read what wf records | Framed correctly in MAP “Framing” and goal-4 sections. |
| Lock the door is a later unnamed stage | MAP does not assign a stage number to lock the door. Spike review (cited by MAP) correctly separates read-only `lock held by` display from Lock the Door product behavior. |
| Pass cycle: draft, packed, ready, open, return, review, closed; ready = issued and unclaimed; return = after work completed | Matches wf `display_tail` and `pass_next` at `180d292a`, and spike `displayTail` / `passNext`. |
| Matthew must not be treated as operational gear | MAP quotes wf’s own next-step strings; it does not instruct Matthew to run commands. |
| Framing first; no hardening tonight | MAP scopes live read and wf writes as later; defers attention/cards. |

## Verified claims

### `display_tail` (packed / ready / open / return / review)

**Verdict: correct** for book-line and status display at `180d292a`.

- Stored tail remains `pack` after `issue` until `claim` moves tail to `open` (`src/page.rs` `issue` / `claim` / `unclaim`).
- `display_tail` returns `packed` when `tail == "pack"` and no issue, `ready` when `tail == "pack"` and issue is set; all other stored tails pass through unchanged (`src/status.rs`).
- `return` and `check` set stored tails `return` and `review` respectively; displayed steps are those words on the book line.
- Page column board uses the label **Checked** for stored tail `review` (`src/board.rs` `COLS`); book line still prints `step review`. MAP’s distinction (book vs column board) is accurate.

### Claimed by (book line)

**Verdict: correct.**

- Book board uses the **current** pass (highest pass number whose tail is not `closed` or `withdrawn`) and prints `claimed by` from `Pass.claim` (set from `claim` entry `actor`, cleared on `unclaim`) — `src/board.rs` `book()`, comment D152.
- After `return`, wf does **not** clear `claim`; book line can show `claimed by <builder>` while step is `return`. MAP Q1 and the “holder wording” note match wf.

wf does not define a separate log field “holder” for the pass; claim actor is the book-line claimant. MAP is correct.

### Lock held by

**Verdict: correct for what the book line prints.**

- Separate from claim: `Page.hold` from latest unreleased `lockout` (cleared on `release`); book formats `lock held by <worker>` where `worker` is lockout `actor` (`src/board.rs`, `Hold` in `src/page.rs`).
- Spike sets `lockHeldBy` from `page.hold.worker` after a simplified lockout fold (`scratch/wm-board-spike/board-core.mjs`). `check-board.mjs` compares lock holder to `wf board` reference text.

Displaying historical lockout in the log is **not** Lock the Door enforcement (spike review + MAP “live read” gaps agree).

### Sign-in and the log

**Verdict: correct — interactive sign-in is not appended to the log.**

- `wf work` and `wf build` print “Sign in.” then Name? / Role? before any page work (`src/work.rs`, `src/build.rs`). Those prompts do not write log lines.
- wf records identity on command entries (`claim`, `lockout`, `return`, `check`, etc.) via `actor`.
- `init` → `data.person` is page authority, not WM viewer identity. MAP states this correctly.

Spike: viewer name in `localStorage` only; wf-backed holders via folded claims (`board.js`). Aligns with wm-board-review goal 3 / 4 “partial” verdicts.

## Inaccuracies and overclaims in MAP

1. **Secondary sign-in table scope (material).** MAP says the spike table lists “every pass with stored `open` and `claim`” (`MAP.md` § Sign-in, WM spike). Implementation uses `passes.filter((x) => live(x) && x.claim)` — any **live** pass with a claim, including tails `open`, `return`, and `review`, not only `open`. Index heading “Open passes in wf (from log)” is similarly loose. Book-line `claimedBy` still uses only the **current** pass claim; the secondary table is broader.

2. **MAP document labeling.** The file is titled and structured as a field map, but its opening line says “Checker report only” and its commit message calls it a checker report. This checker output is `CHECK.md`; MAP is the artifact under review, not the checker deliverable.

3. **Minor wording.** “goal 4 needs tonight” on the page-board bullet is timeline language; substance (page board deferred) is fine.

4. **Spike lockout fold vs wf.** Spike stores only `worker` and `seq` on lockout; wf `Hold` also keeps `face`, `reason`, `session`. Acceptable for book-line parity on worker name only; live WM may need full hold metadata for write/refusal paths later. Not an error in MAP’s book-row scope.

## Paths and references

| MAP reference | Checker note |
|---------------|--------------|
| `docs/journal/firesale-2026-12-10/wf-map/WF-SOURCE-MAP.md` on `firesale/wf-source-map-2026-12-10` | Valid on that branch; absent from fields branch (pointer-only is fine). |
| `scratch/wm-board-spike/*` on spike branch | Paths match `f1a70ad9`. |
| `src/board.rs` ~477–539 for `book()` | `book()` starts at line 477 at `180d292a`; line numbers will drift. |
| Runtime log path `pages/<addr>/log.jsonl` | Matches wf `book()`; fixture export uses `.workshop/logs/<addr>/log.jsonl` at the same pin (`export-fixture.sh`). MAP documents both. |

## Agreement with wm-board-review

MAP’s technical claims align with `REVIEW.md` on: book-line parity check fields (`claimedBy`, `lockHeldBy`, `step`, `next`); packed/ready display rules; sign-in not secured and not in log; goal 4 partial (fixture read, not live `pages/`); lock display ≠ Lock the Door stage.

REVIEW documents REPORT.md branch-tip staleness (`ddbcd91c` vs spike tip `f1a70ad9`); MAP does not need to repeat that for field mapping.

## Parked questions — MAP defaults vs settled framing

| MAP Q | Default | Checker note |
|-------|---------|--------------|
| Q1 Holder = current pass claim | A (match wf) | Sound. |
| Q2 Live source `pages/` vs archive | A live; fixture for regression | Sound. |
| Q3 Viewer local vs log | A until **lock-the-door** | **Wording risk:** “until lock-the-door” reads as scheduling the unnamed later stage as the next gate. Prefer “until a later stage defines wm↔wf identity” without naming lock the door as the milestone. |
| Q4 Board surface | A book lines first | Sound; matches firesale framing. |

## New questions parked (not for Matthew in this run)

### Q5. Secondary table: which passes count as “open” for sign-in?

**Why it matters.** Goal 3 language suggests “who is working.” wf keeps `claim` through `return` (and into `review`). Spike’s table includes all live passes with a claim, not only tail `open`.

**Options.**

- A. Match spike: any live pass with a claim (builder still named after return).
- B. Only stored tail `open`.
- C. Book line current pass only (no secondary table).

**Suggested default:** **A** if the table is explanatory; relabel UI copy away from “open passes” if B is rejected.

### Q6. WM copy: “claimed by” vs wf status “held by”

**Why it matters.** `wf status` active pass list formats claim actors as `(held by …)` while the book line says `claimed by`. WM should pick one vocabulary for workers.

**Suggested default:** Use **claimed by** on the book row (D152 / MAP); use a different phrase for page lockouts only.

## Overall verdict

**MAP is substantially accurate** for Stage 2 goal 4 framing: display tail rules, book-line field sources, claim vs lockout separation, sign-in not logged, spike fixture workflow, and live-read gaps. **Fix or clarify** the secondary sign-in table description (stored `open` vs live+claim). **Avoid** Q3’s “until lock-the-door” phrasing as the implicit next stage.

---

Model: Cursor (checker)