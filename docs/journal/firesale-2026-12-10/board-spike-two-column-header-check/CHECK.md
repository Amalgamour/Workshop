# Board spike two-column book header — independent checker

Checker only. No spike edits. No PR. No merge or seat.

## Run metadata

| Item | Value |
|------|--------|
| Checker branch | `firesale/board-spike-two-column-header-check-2026-12-10` |
| Parent branch | `firesale/board-spike-two-column-header-2026-12-10` |
| Parent tip (observed) | `f279008b84e2bc3867195c6e0d12fc48b44d91a6` |
| NOTE.md audited | `docs/journal/firesale-2026-12-10/board-spike-two-column-header/NOTE.md` on parent tip |
| Spike scan ref (NOTE) | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` (`origin/firesale/wm-board-spike-2026-12-10`, observed tip matches) |
| Prior claims-label note | `docs/journal/firesale-2026-12-10/board-spike-claims-label-fix/NOTE.md` (unchanged on parent vs `7fde0639bf557441475e3c049c13814badc4c9ce`) |

Settled model (same as NOTE): **Claimed by** and **lock held by** are separate fields in fixture/board data. The settled Workshop Manager board (D152 / WM-DEMO board screen) shows them as **separate columns**. The prior `board-spike-claims-label-fix` book-header proposal (**Claimed by / lock held by** in one `<th>`) only relabeled the single merged column; this note proposes a **two-column** header layout instead.

Verification method: `git show <commit>:path` with `nl -ba` for line numbers; `git diff` for spike and claims-label note immutability.

---

## Spike quotes — `index.html` line 32

NOTE current header quote:

```html
            <th>Held / lock</th>
```

At `f1a70ad`, `scratch/wm-board-spike/index.html` line 32:

```html
            <th>Held / lock</th>
```

**Match: yes** (file, line, and quote).

---

## Spike quotes — `board.js` lines 57–63 and field names

NOTE quoted cell block matches `f1a70ad` `scratch/wm-board-spike/board.js` lines 57–63 (through the single combined `<td>` for claimed + lock subline).

Row object fields used in that block: **`claimedBy`**, **`lockHeldBy`** — present in `board.js` and in spike fixture/core (`board-data.js`, `board-core.mjs`, `check-board.mjs`).

**Match: yes.**

---

## Proposed headers — two columns, not slash title

NOTE proposes **two** adjacent `<th>` texts after **Step**:

| Column | Proposed text |
|--------|----------------|
| 3 | **Claimed by** |
| 4 | **Lock held by** |

NOTE explicitly supersedes the prior single **Claimed by / lock held by** slash header for book layout when adopting two columns.

**Pass** — proposal uses two headers, not one slash title.

---

## Six claims-label replacements — left as written

Parent branch delta vs `7fde0639…` adds only `board-spike-two-column-header/NOTE.md`. `board-spike-claims-label-fix/NOTE.md` is **unchanged**.

NOTE states the **six** user-facing replacement proposals in `board-spike-claims-label-fix/NOTE.md` are **not** modified, superseded, or re-audited on this branch (only the seventh merged book-header row is superseded for book layout).

**Pass.**

---

## Spike files unchanged on parent branch

`git diff f1a70ad969c9a7c1f9a684422a7401d1dc723a28..f279008b84e2bc3867195c6e0d12fc48b44d91a6 -- scratch/wm-board-spike/` is empty.

NOTE also states no edits to spike HTML, JS, CSS, spike `REPORT.md`, or design docs.

**Pass.**

---

## Matthew / blocking on Matthew

Full text scan of NOTE: no `Matthew`; no `?` characters; no wording that the change waits on him. NOTE matches claims-label tone (“does not open questions” scope is satisfied).

**Pass.**

---

## `colspan` and column-shift detail

| Item | NOTE claim | Spike at `f1a70ad` | Assessment |
|------|------------|--------------------|------------|
| Column count after layout | Five headers → six (split **Held / lock** into two) | Five: Page, Step, Held / lock, Next, Log | **Correct** |
| **Next** / **Log** index | Shift right by one | — | **Correct** |
| Unreadable rows | `colspan` values would need **+1** | `board.js` line 53: `colspan="4"` after address `<td>` (1 + 4 = 5 columns) | After six columns, remainder is **5** → `colspan="5"`. **+1 is correct.** |

No wrong file, line, or arithmetic called out in the NOTE for colspan or column shift.

---

## Verdict

| Area | Result |
|------|--------|
| `index.html:32` quote at `f1a70ad` | **pass** |
| `board.js:57–63` quote; `claimedBy` / `lockHeldBy` | **pass** |
| Two-header proposal (not slash title) | **pass** |
| Six claims-label replacements untouched | **pass** |
| Spike tree unchanged on parent | **pass** |
| No Matthew question / no wait on Matthew | **pass** |
| Colspan / column-shift description | **pass** |

**Overall: pass**

Model: Cursor (checker)