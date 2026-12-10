# Workshop Manager board spike — checker review (10 Dec 2026)

Checker only. Spike unchanged. wf source unchanged. Not seated. Not merged to main.

## Scope reviewed

| Item | Value |
|------|--------|
| Spike branch | `firesale/wm-board-spike-2026-12-10` |
| Starting ref (this review branches from) | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` (`f1a70ad9`) |
| Review branch | `firesale/wm-board-review-2026-12-10` |
| Spike page | `scratch/wm-board-spike/index.html` |
| Builder report | `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` |
| Check | `node scratch/wm-board-spike/check-board.mjs` |

## Check rerun (this run)

```
check-board: 16 ok, 0 fail, 16 rows
```

All sixteen fixture pages match `fixture/wf-board-reference.txt` on claimed-by, lock-held-by, displayed step, and next text.

## Builder report branch tip

The builder `REPORT.md` table lists **branch tip `ddbcd91c`** (includes report).

That does **not** match the spike branch tip at review time. The spike branch tip is **`f1a70ad9`** (`docs: list spike commit and branch tip separately`), one commit after `ddbcd91c`. The report is stale on branch tip; the newer commit exists precisely to separate spike content commit from documentation tip commits.

Spike commit named in the report (`66c86d43`) remains accurate as the board+fixture commit.

---

## Matthew’s four Stage 2 goals (approved 2026-12-09)

Sources: `docs/design/cores/stage2/Stage 2 Overview Core Design.html` (four goal cards), builder `REPORT.md`, spike sources under `scratch/wm-board-spike/`.

### 1. Start the Workshop Manager — see work without running commands

**Verdict: partial**

**Why:** Opening `index.html` in a browser (including `file://`) shows a sixteen-row book board from embedded `board-data.js` with no `wf` CLI and no server. That satisfies “see the work without running commands” for a **demo snapshot**.

It does not yet “start” a Workshop Manager product shell: there is no WM host, no single entry point beyond scratch HTML, and data is **static** until someone re-runs `export-fixture.sh` / `gen-board-data.mjs`. Goal 1 is framed as starting WM, not only a read-only board page; the spike is a useful slice, not the manager boot path.

### 2. Show the board — who holds each page, what step it’s on, what’s next

**Verdict: yes (for book lines)**

**Why:** The main table shows page address and title, displayed step, claimed-by (and optional lock holder from the log), and next text. A second table lists open passes with claim-derived holders. `check-board.mjs` confirms parity with `wf board` reference lines for all sixteen pages on the fields it compares.

**Caveat (not a goal miss for this spike):** No attention, stale, columns, or full card view — only book lines, as the builder report states.

### 3. Add sign-in — so the Workshop Manager knows who is working

**Verdict: partial**

**Why:** The UI includes sign-in as a **local display name** in `localStorage` (`board.js`), with a clear banner: **“Sign-in is not secured.”** WM does **not** treat that name as wf identity and does not write it to any log.

WM **does** show who wf recorded on open passes via the **“Open passes in wf (from log)”** table (claim entries). That is log truth for holders, but it is not the same as WM knowing “who is looking” or idle presence. The Stage 2 sign-in core design positions sign-in as telling wf who is acting; this spike only rehearses labeling the viewer locally.

Sign-in is **not** mislabeled as secured anywhere in the spike (good).

### 4. Start connecting wf — board and sign-in read what wf records

**Verdict: partial**

**Why:** **Board:** `board-core.mjs` folds copied `log.jsonl` fixtures the same way wf’s board book logic expects (`displayTail`, `passNext`, lockout hold display). That is a real read-only connection to **what wf recorded**, validated by the check script.

**Sign-in:** Only the claim list is wf-backed; the viewer name is local-only and not read from wf.

**Live wf:** No read of live `pages/` or `.workshop/logs` on disk; connection is via exported fixture, not an integrated runtime.

---

## Display words (packed / ready / open / return)

**Verdict: matches Director wording in the spike**

| Rule | Implementation |
|------|----------------|
| Stored tail stays `pack` until claim | `claim` sets `tail` to `open`; unclaim resets to `pack` without clearing `issue` (`board-core.mjs`). Display uses `displayTail`, not rewriting stored tail. |
| **packed** before issue | `tail === "pack" && !issue` → displayed `packed` |
| **ready** after issue until claimed | `tail === "pack" && issue` → displayed `ready` (ready for building — next text prompts `wf claim`) |
| **open** after claim | stored `open` → displayed `open` |
| **return** after work completed | `return` event sets stored `return` → displayed `return`; next prompts checker `wf check` |

Copy in `index.html` documents this explicitly. Fixture includes at least one **packed** row (`90.50.10.0426`) consistent with the reference.

---

## Lock the door (not Stage 2)

**Verdict: the spike does not build lock the door**

The spike **displays** `lock held by` when a `lockout` entry is present in the folded log (e.g. `90.50.10.0424` in the reference). It does **not** implement Stage 2-later **Lock the Door** core behavior: no compute gate, no enforced writer list, no WM-side lockout/release commands, no guards. The builder report correctly defers those. Read-only lock display from history is not “locking the door.”

---

## Framing assessment (firesale, not hardening)

The spike is appropriately scoped as **trial / scratch / read-only**: fixed fixture, honest sign-in labeling, book-line board parity with wf reference, explicit non-goals (no writes, no live disk, no secured auth). It demonstrates Stage 2 direction without asking for production hardening tonight.

**Strengths**

- End-to-end visible board without terminal commands on a static snapshot.
- Automated parity check (`16 ok, 0 fail`) gives confidence in fold logic vs wf reference.
- Display vocabulary and “not secured” sign-in align with design intent.

**Gaps to carry forward (product framing, not tonight’s blockers)**

- WM “start” vs single HTML spike.
- Live or periodic wf log read vs manual export.
- Sign-in that wf recognizes vs local viewer label.
- Broader board surface (attention, cards) when WM matures.

---

## Parked Director questions

Questions are for product framing. No commands requested of Matthew.

### Q1. What counts as “starting” the Workshop Manager for Stage 2?

**Why it matters:** Goal 1 is satisfied today by opening scratch HTML; a seated WM at a band address may be a different bar. Scope for the next increment depends on which definition Matthew wants.

**Options:**

- A. Scratch browser page (current spike) is enough until seating.
- B. A named WM shell (single URL or app entry) that can host more than the board spike.
- C. WM must read live workshop tree/logs before Goal 1 is “yes.”

**Suggested default:** **A** for firesale proof; track **B** as the next visible milestone without requiring hardening.

### Q2. How should the board get wf data — fixture export vs live read?

**Why it matters:** Goal 4 is partial because connection is copy-on-export. Director choice sets how “connected” feels day to day.

**Options:**

- A. Keep fixture export for trials; refresh on demand.
- B. WM watches `.workshop/logs` (or wf API) on the same machine.
- C. Hybrid: fixture for CI/checks, live read for local WM.

**Suggested default:** **A** for tonight; plan **C** so `check-board.mjs` stays the regression anchor.

### Q3. What should “sign-in” mean in WM before lock-the-door?

**Why it matters:** Goal 3 splits between local viewer name and wf claim truth. Stage 2 sign-in design points at wf knowing the actor.

**Options:**

- A. Viewer label only (current), with log table for holders.
- B. WM prompts for the same identity wf would use on `claim` / `--as`, still without crypto until later stage.
- C. Defer interactive sign-in until writer list / gate exists.

**Suggested default:** **A** for spike; document **B** as the next UX step when wf write path connects.

### Q4. When should scratch move from `scratch/` to a seated WM page?

**Why it matters:** Avoids premature seating while keeping a clear promotion path.

**Options:**

- A. After Goals 1–4 are “yes” on a live-connected prototype.
- B. After board + sign-in UX approved on scratch, seat shell first with fixture data.
- C. Stay in scratch for Stage 2 entire band; seat only with lock-the-door stage.

**Suggested default:** **B** — seat a thin WM host when Matthew approves layout; keep data read-only until live wf read is agreed.

---

Model: Cursor (checker)