# wf log fields — board, sign-in, and WM board spike (10 Dec 2026)

Checker report only. No wf source edits. No spike edits. Stage 2 goal 4 framing: what must be read from wf records so the Workshop Manager board and sign-in can show the same facts wf already derives.

**Pins read for this map**

| Source | Branch / ref |
|--------|----------------|
| wf tool | `cursor/wf-work-session-2026-12-09` @ `180d292ad50fed8731697539d3bbaed93e930c5f` |
| wf source map | `firesale/wf-source-map-2026-12-10` → `docs/journal/firesale-2026-12-10/wf-map/WF-SOURCE-MAP.md` |
| WM board spike | `firesale/wm-board-spike-2026-12-10` → `scratch/wm-board-spike/`, `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` |
| Spike checker review | `firesale/wm-board-review-2026-12-10` → `docs/journal/firesale-2026-12-10/wm-board-review/REVIEW.md` |

**Log on disk (wf runtime)**  
Each page is `<WF_ROOT>/pages/<address>/log.jsonl`. The spike fixture copies archived logs from `.workshop/logs/<address>/log.jsonl` at the same commit; folding rules are the same JSONL shape.

---

## Framing

Matthew approved Stage 2 goal 4 on 2026-12-09: start connecting wf into the Workshop Manager so **the board and sign-in read what wf records**.

wf already builds board and status views by **replaying the log** (`Page::load` in `src/page.rs`). Nothing on the board is stored outside the log except rendered view files (which the board does not trust; it reads the log only — `src/board.rs`).

Two different “readers” matter:

1. **Board (book line)** — `wf board` with no page argument: one summary row per page under `pages/`.
2. **Board (page)** — `wf board <page>`: columns, attention, cards (broader than goal 4 needs tonight).
3. **Sign-in** — In wf today, **sign-in is a prompt**, not a log record (`wf work`, `wf build`: “Sign in.” then Name? / Role?). WM sign-in must choose whether to mirror that prompt, show **claim-derived holders**, or both.

The WM spike (`scratch/wm-board-spike/`) proves **book-line parity** on a copied fixture. It does not live-read the tree.

---

## Display words vs stored tail

These rules are implemented in wf `display_tail` (`src/status.rs`) and used by `wf board`, `wf status`, and `wf show`.

| Stored pass tail | Extra pass state | **Displayed step** | Meaning (Director wording) |
|------------------|------------------|--------------------|----------------------------|
| `pack` | no `issue` entry | **packed** | Sealed, not issued |
| `pack` | `issue` present | **ready** | Issued; ready for building (claim) |
| `open` | (after `claim`) | **open** | In the bay |
| `return` | (after `return`) | **return** | Work submitted; waiting check |
| `review` | (after `check`) | **review** | QC recorded (displayed as “Checked” on column board) |
| `draft` | — | **draft** | Not packed |
| `closed` / `withdrawn` | — | same as stored | Final |

**Stored tail stays `pack` after `issue` until `claim`.** `issue` is a separate log entry (`kind: "issue"`); it does not rewrite tail away from `pack`. Only `claim` moves tail to `open`.

**Return** is tail `return` after a successful `return` entry (work completed from the builder’s side; checker’s turn).

---

## Log line shape (all readers)

Every line is one JSON object. wf’s in-memory `Event` (`src/log.rs`) uses:

| Field | Source key | Used when folding |
|-------|------------|-------------------|
| Sequence | `seq` | Ordering; `last_seq` per pass |
| Time | `time_s` (and optional `time`) | Board “last …”, stale age |
| Actor | `actor` | **Claim holder**, lockout worker, halt author, check checker, etc. |
| Role | `role` | Authority checks on **write**; not shown on book line |
| Kind | `kind` | Dispatch in `Page::apply` |
| Payload | `data` | Kind-specific |

Chain fields `prev` / hash are for integrity; board does not print them.

---

## Book board row — wf reads vs spike uses

The book line is built in `board()` (`src/board.rs` ~477–539). The spike mirrors this in `bookRowFromPage` (`scratch/wm-board-spike/board-core.mjs`).

### Current pass selection

Both wf and spike:

- Take the **highest pass number** whose stored tail is **not** `closed` and **not** `withdrawn`.
- If none: step and claim are `none`; next is either halt resume text or “Prime writes a 06 note, then wf draft &lt;page&gt;”.

### Field map (goal 4 columns)

| UI concept | wf source | Log kinds / fields | Spike uses? |
|------------|-----------|-------------------|-------------|
| **Page address** | `Page.addr` from `init` | `init` → `data.address` (must match `pages/<addr>/` folder) | Yes |
| **Title** | `Page.title` | `init` → `data.title` | Yes (main table) |
| **Displayed step** | `display_tail(cur)` | Derived from `Pass.tail`, `Pass.issue` | Yes (`displayTail`) |
| **Stored tail** | `Pass.tail` | `draft` / `pack` / `claim`→`open` / `return` / `check`→`review` / `close` / `withdraw` | Yes (in `passes[].tailStored` in generated data; not main column) |
| **Issue** | `Pass.issue` | `issue` entry on pass (`data.pass`) | Yes (fold only; drives ready vs packed) |
| **Claim / holder (book)** | `Pass.claim` | `claim` → `actor`; cleared on `unclaim` | Yes as `claimedBy` |
| **Lockout** | `Page.hold` | Latest unreleased `lockout` minus `release`: `actor`, `data.face`, `data.reason`; optional `data.session` | Yes as `lockHeldBy` (worker name only) |
| **Next** | `pass_next` or halt | Pass tail + issue + claim + signoff; page `halt` overrides | Yes (`passNext` + halt) |
| **Person** | `Page.person` | `init` → `data.person` | Folded; **not** in spike main table |
| **Prime** | `Page.prime` | `init` → `data.prime`; updated `prime` entries | Folded; used in next text; **not** in spike main table |
| **Entry count / last time** | `events` | Line count; last event `time` / `time_s` | Yes (metadata column) |

**Holder wording (D152):** On the book line, **“claimed by”** is the current pass’s `claim` (from the `claim` entry’s `actor`). **“lock held by”** is separate, from session `lockout` when `Page.hold` is set. A page can show a claimant and a different lock holder, or a lock with `claimed by none`.

wf does **not** define a separate log field “holder”; it is always **claim actor** for the pass (or `none`).

### Pass lifecycle entries (fold)

| Kind | Affects tail / claim / issue | wf book | Spike fold |
|------|------------------------------|---------|------------|
| `init` | page identity | Yes | Yes |
| `draft` | tail `draft` | Yes (counts) | Yes |
| `pack` | tail `pack` | Yes | Yes |
| `issue` | sets `issue` | Yes (ready count) | Yes |
| `claim` | tail `open`, `claim = actor` | Yes | Yes |
| `unclaim` | tail `pack`, clear claim | Yes | Yes |
| `withdraw` | tail `withdrawn` | Yes (excluded from “current”) | Yes |
| `return` | tail `return` | Yes | Yes |
| `check` | tail `review` | Yes | Yes |
| `signoff` | no tail change | Yes (next → close) | Yes |
| `close` | tail `closed` | Yes | Yes |
| `halt` / `resume` | page halt | Yes (next + HALTED flag) | Yes |
| `lockout` / `release` | `hold` | Yes | Yes |
| `elevate` / `answer` | questions | Page board attention only | Folded; **not** in book row |
| `prime`, `grant`, `face`, `finding`, … | page state | Page board / stale / drift | **Ignored** by spike (`default: break`) |

---

## Page board and status (wf only — spike does not)

For a seated WM, these are still “what wf records,” but the spike explicitly defers them:

| Surface | Extra log-driven content |
|---------|--------------------------|
| `wf board <page>` | Column counts, attention (elevation, halt, view drift, stale, waiting check, …), cards with pack/return/check/signoff detail |
| `wf status` | NOW strip: `person`, `prime`, active passes with display tail + claim, waiting elevations, halt, rule locks, BOARD table, FEED (last 10 kinds/actors) |

---

## Sign-in — what wf records vs what WM should read

### wf CLI today (`180d292a`)

| Step | Written to log? | Record |
|------|-----------------|--------|
| “Sign in.” + Name? + Role? | **No** | Prompt only (`src/work.rs`, `src/build.rs`) |
| User runs `wf claim …` | **Yes** | `claim`: `actor` = signed-in name used on command |
| `wf work` session | **Yes** | `lockout` / `release` with `actor`; reason `wf work session` |
| `wf build` session | **Yes** | `lockout` / `release`; reason `wf build session` |
| Return / check / signoff / close | **Yes** | `actor` on each entry |

So: **wf records who claimed and who held lockouts**, not **who is merely looking** at the manager or who typed a name at sign-in without a subsequent log append.

`init` → `data.person` is the **page’s designated person** (authority), not the worker viewing WM.

### WM spike sign-in (`board.js`)

| Source | Behavior |
|--------|----------|
| Viewer name | `localStorage` key `wm-board-spike-viewer-name`; banner says not secured |
| Who is working (wf truth) | Secondary table **“Open passes in wf (from log)”**: every pass with stored `open` and `claim` → holder = `claim` actor |

Spike **does not** read wf for viewer identity. It **does** read claim actors for open passes only (not ready/packed passes waiting for claim).

### Target for goal 4 (read-only, not implemented here)

| WM concern | Should read from wf |
|------------|---------------------|
| Board row | Folded page state as above (book line) |
| Sign-in / presence | At minimum: **open claims** from log; optionally align typed name with future `claim --as` identity — still **no log line for “looking”** unless wf gains one later |

---

## Copied log (spike) vs live read (still needed)

**What the spike does**

1. `export-fixture.sh` copies `.workshop/logs/<addr>/log.jsonl` at `180d292a` into `scratch/wm-board-spike/fixture/pages/<addr>/`.
2. `gen-board-data.mjs` runs `loadPageFromLogText` → embeds `board-data.js`.
3. `check-board.mjs` compares `claimedBy`, `lockHeldBy`, `step`, `next` to `wf board` reference text.

**What a live WM read would still need**

| Gap | Notes |
|-----|--------|
| **Path** | Read `pages/<addr>/log.jsonl` under live `WF_ROOT`, not only `.workshop/logs` archive copies. |
| **Refresh** | Replace one-shot export with on-load or watch/poll when logs append. |
| **Page list** | Enumerate `pages/` directories (same as `book()`). |
| **Unreadable pages** | Surface errors (empty log, missing init) like wf book line. |
| **Integrity** | Optionally verify hash chain (`prev`) before fold — wf load enforces order rules via `apply`. |
| **Views** | Board ignores view files; `wf work` refuses when views differ — WM write path would need that later; read-only board does not. |
| **Time / stale** | Book line uses entry times; full stale/attention needs clock + more kinds (page board). |
| **Sign-in** | If WM should match wf worker sessions, observe `lockout`/`release` and open claims on live logs; viewer name remains local until wf stores presence. |

---

## Director questions (parked)

### Q1. Book row: is “holder” always the current pass claim?

**Why it matters**  
After `return`, wf keeps the builder on `claim` until unclaim/withdraw/close; book line still shows that name under “claimed by” while step is `return`. WM copy must not invent a blank holder between builder and checker.

**Options**

- A. Match wf: holder = current pass `claim` or `none`.
- B. Show nobody between return and check even if claim remains.
- C. Show last `claim` actor on page regardless of current pass.

**Suggested default:** **A** (wf `src/board.rs` book line).

### Q2. Log source for seated WM — `pages/` vs `.workshop/logs`?

**Why it matters**  
Fixture uses archive copies; live wf mutates `pages/*/log.jsonl`.

**Options**

- A. Always `pages/` under workshop root.
- B. Prefer `.workshop/logs` when present.
- C. Fixture only until API exists.

**Suggested default:** **A** for live WM; keep fixture export for regression (`check-board.mjs`).

### Q3. Sign-in: viewer label vs wf actors

**Why it matters**  
Goal 3 asks WM to know who is working; wf only logs actors on commands.

**Options**

- A. Viewer label local-only; holders from log claims (spike).
- B. WM stores viewer name in a wf log entry (would require wf write design — out of scope tonight).
- C. No viewer label; only log-derived tables.

**Suggested default:** **A** until lock-the-door; document that wf has no “looking” record.

### Q4. How much board surface for first connection?

**Why it matters**  
Goal 4 names board + sign-in; wf also exposes attention, stale, cards.

**Options**

- A. Book lines only (spike scope).
- B. Add status NOW strip fields next.
- C. Full `wf board <page>` parity before seating.

**Suggested default:** **A** for firesale; add B when WM hosts page detail.

---

## References (code)

| Area | Path @ `180d292a` |
|------|-------------------|
| Fold from log | `src/page.rs` (`apply`, `Pass`, `Hold`) |
| Display tail / pass next | `src/status.rs` |
| Book + page board | `src/board.rs` |
| Sign-in prompts | `src/work.rs`, `src/build.rs` |
| Spike fold | `scratch/wm-board-spike/board-core.mjs` (spike branch) |

---

Model: Cursor (checker)