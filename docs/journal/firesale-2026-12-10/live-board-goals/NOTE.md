# Live board vs Matthew’s Stage 2 goals (09 Dec 2026)

**Trial only.** Not seated. Not the morning report.

Compared branch: `firesale/wm-live-board-2026-12-10` @ `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3`.  
Screen: `scratch/wm-live-board/index.html` + `scratch/wm-live-board/board.js` (read-only spike). Stage 2 is the Workshop Manager. “Lock the door” is a later, unnamed stage — not assigned here. Goal 3 sign-in is not secured login; secured sign-in is later work.

**Pass cycle (settled):** draft → packed → ready → open → return → review → closed. **Ready** = ready for building. **Return** = after work is completed.

**Claims table (settled):** lists every live pass that still has a claim, including return and review, not only stored tail open. **Claimed by** and lock held by are separate in data; the book header stays one column **“Held / lock”**. A two-column proposal exists and is not applied.

---

## Goal 1 — Start the Workshop Manager, so you can see the work without running commands

**Already shows**

- A browser Workshop Manager view titled **“Workshop Manager — live board spike”** with tag **“Trial only · reads pages/*/log.jsonl · no writes”** (`scratch/wm-live-board/index.html` L12–L13).
- On `file://`, the page loads embedded snapshot data and renders the board without a terminal workflow: `board.js` applies `window.WM_BOARD_DATA` when the protocol is not HTTP (L106–L121), backed by `scratch/wm-live-board/board-data.js` in this branch.
- Fixture metadata line (e.g. source label, page count, **“snapshot · read-only”**) is filled by `applyData` (`board.js` L74–L83).

**Does not show yet**

- A seated, always-on Workshop Manager product — this path is scratch under `scratch/wm-live-board/`, not a hosted run-folder service (`docs/journal/firesale-2026-12-10/wm-live-board/REPORT.md` L31–L36, L55–L58).
- Live re-read of logs in the browser without HTTP: polling uses **`/api/board`** only when served over HTTP (`board.js` L86–L118; `serve.mjs` L22–L28). That live path is framing, not a started WM deployment.
- Workshop repo root **`pages/`** for a seated run (`pages-root.mjs` L21–L28); this checkout falls back to the fixture pages tree when `pages/` is absent.

---

## Goal 2 — Show the board in the Workshop Manager: who holds each page, what step it’s on, and what’s next

**Already shows**

- Section heading **“Book board”** with table columns **“Page”**, **“Step”**, **“Held / lock”**, **“Next”**, **“Log”** (`index.html` L25–L35).
- Per-page **step** (display words including **packed**, **ready**, **open**, and stored tails such as **return** / **review** via `displayTail`, `board-core.mjs` L25–L27, L240–L242), **claimed-by** text in the **Held / lock** cell, optional **“lock: …”** under the claim when the log has lockout (`board.js` L61–L68; `board-core.mjs` L258–L259), and **next** wf-style instruction text (`board-core.mjs` L30–L49, L261).
- Helper copy on displayed step: **“packed”**, **“ready”**, **“open”** mapping (`index.html` L26).
- Second section **“Passes with a claim (from log)”** with **“Page”**, **“Pass”**, **“Step”**, **“Claimed by”** — every live pass with a claim, including return and review (`index.html` L41–L54; `board.js` L23–L43; `board-core.mjs` L244–L248).

**Does not show yet**

- **Claimed by** and **lock held by** as separate book columns — book header remains **“Held / lock”** (`index.html` L32; rendering merges claim + lock in one cell, `board.js` L61–L67).
- Full `wf board` surface (attention, stale, cards, extra columns) — spike is book lines only (`docs/journal/firesale-2026-12-10/wm-live-board/REPORT.md` L53).
- An in-UI roster of all passes per page beyond the book row’s current live pass plus the claims table (pass detail exists in payload `passes` but is not rendered in `board.js`).

---

## Goal 3 — Add sign-in, so the Workshop Manager knows who is working

**Already shows**

- Banner **“Sign-in is not secured.”** and **“Local display name only — not a key, not verified, not written to any log.”** (`index.html` L17–L18).
- Field label **“Who is looking (local name)”** and readout **“Viewing as:”** **`(not set)`** until filled (`index.html` L19–L21; `board.js` L12–L14, L93–L103).
- Persistence in browser `localStorage` only (`board.js` L2, L15–L17) — not wf identity, not secured sign-in.

**Does not show yet**

- WM knowing **who is working** in any server-backed or log-backed sense from sign-in — the local name is not sent to `/api/board` or written anywhere (`board.js` L93–L103; no writer roster).
- Presence, idle workers, or binding the viewer name to claims — **“Claimed by”** in the claims table comes from log fold (`board-core.mjs` L128–L133, L244–L247), explicitly **“Separate from the local name above.”** (`index.html` L43).
- Secured sign-in (later work; out of Scope 2 framing per spike report, `docs/journal/firesale-2026-12-10/wm-live-board/REPORT.md` L59).

---

## Goal 4 — Start connecting wf into the Workshop Manager, so the board and sign-in read what wf records

**Already shows**

- Board rows folded from **`pages/<addr>/log.jsonl`** (or resolved root) in Node: `load-board.mjs` L9–L16; fold mirrors wf pass machine (`board-core.mjs` L1–L4, L60–L210).
- HTTP **`/api/board`** re-reads logs each request (`serve.mjs` L22–L28; `load-board.mjs` L14–L15).
- Log-derived **“Claimed by”** in **“Passes with a claim (from log)”** from `claim` events (`board-core.mjs` L128–L133, L244–L247).
- Parity tooling against captured `wf board` reference (trial infrastructure, `docs/journal/firesale-2026-12-10/wm-live-board/REPORT.md` L23–L24, L45).

**Does not show yet**

- Sign-in reading what wf records — local **“Who is looking”** is not connected to wf actors or roster (`index.html` L17–L21; `board.js` L93–L103).
- wm invoking wf as a subprocess for display; connection is **read parsed logs**, not live `wf board` CLI (`board-core.mjs` header; `load-board.mjs`).
- Seated run-folder **`pages/`** in the Workshop kit repo as the default read source (`pages-root.mjs` L21–L28).
- Any write path (claims, returns, sign-in events) — spike is **“no writes”** (`index.html` L13; `serve.mjs` L4–L5).

---

**Unsettled product/hosting choices** (seating, URL, sync, poll vs watch) stay with Prima — not listed here as questions.

Model: Cursor (builder).