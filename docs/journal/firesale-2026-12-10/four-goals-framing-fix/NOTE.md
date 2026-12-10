> **Draft copy-fix, trial branch, not seated, original note unchanged.**

# Stage 2 — four goals framing (10 Dec 2026)

Designer note only. No implementation, no edits to spikes, wf, cores, or v17.

**Audience:** Prima, builders. Matthew reads when seated.

**Approved goals (Matthew, 9 Dec 2026, t832u)**

1. Start the Workshop Manager, so you can see the work without running commands.
2. Show the board in the Workshop Manager: who holds each page, what step it’s on, and what’s next.
3. Add sign-in, so the Workshop Manager knows who is working. This is **not** secured login.
4. Start connecting wf into the Workshop Manager, so the board and sign-in read what wf records.

**Settled for this firesale**

- **Lock the door** is a **later unnamed stage**. Do not assign secured sign-in or writer gate to that stage number in Stage 2 copy.
- **Stage 2 overview** and core HTML on `cursor/stage2-cores-2026-12-09` are **proposal, not seated**.
- **Spikes are rehearsals**, not seated product. A **local browser page** can count as Matthew **seeing** work; **`wf board` in a terminal does not** finish goal 1.
- **Pass display cycle:** draft, packed, ready, open, return, review, closed. **Ready** = issued before claim.
- **claimed by** = current pass claim. **lock held by** = separate lockout, not the same field.
- The **claims table** lists every **live** pass that still has a claim, including **return** and **review**.
- **Matthew uses the browser** and is never a gear. Do not ask him to run commands.
- **Framing first** (t813u).

Trial notes read: `firesale/goal1-framing-2026-12-10`, `firesale/goal2-framing-fix-2-2026-12-10`, `firesale/signin-framing-2026-12-10`, `firesale/goal4-framing-2026-12-10`, `firesale/wm-live-board-2026-12-10` (fixture spike on `firesale/wm-board-spike-2026-12-10`).

---

## Goal 1 — Start Workshop Manager

| | |
|---|---|
| **Framing needs** | Named bar for “started”: Matthew opens a **browser** to a local WM view, sees real workshop work (at least a title from wf’s world), **without typing `wf`**. Read-only: no log or `books/` writes. Practice tree / `WF_ROOT`; empty log → honest empty line. Product shape (proposal): `apps/wm/`, not the Dec demo seated as law. |
| **Rehearsals show** | `scratch/wm-board-spike/`: `file://` or dev host, “Workshop Manager” + data without Matthew running CLI. Proves **direction** only. |
| **Not seated** | Passes on `1402`, seated `apps/wm/`, walk default on spike now / accept on product later. Board depth, sign-in, live disk, lock the door, gate, hardening. |

---

## Goal 2 — Show the board

| | |
|---|---|
| **Framing needs** | One row per page (same scope as `wf board` book lines). Columns: address/title, **step** (display tail), **claimed by**, **lock held by**, **next** (D152 words). Empty workshop and bad log handled like wf. Board **inside** the WM browser shell (goal 1). Book table only for goal 2 — not the secondary claims table. |
| **Rehearsals show** | Fixture spike: 16 rows, `check-board.mjs` vs `wf board`. Live spike: same fields from disk when `PAGES_DIR` or `/api/board`; fixture fallback in kit repo. |
| **Not seated** | WO-S2-03 on `1403` in `apps/wm/board/`, stable host on practice `pages/`, full `wf board <page>` surface, writes, secured sign-in. |

---

## Goal 3 — Sign-in (not secured)

| | |
|---|---|
| **Framing needs** | Separate **viewer** (who opened WM), **actor on record** (wf `claim` / command actors), **floor presence** (later). Sign-in affordance + honesty: not secured, viewer **not** in log today. Show **who wf recorded on passes** from fold — primary “working” = claim holders; lockout additive later. wf CLI Name/Role prompts still do not persist viewer. |
| **Rehearsals show** | `localStorage` viewer + banner; table of passes with claims from log (spike often says “open”; live spike aligns with **all live + claim**). |
| **Not seated** | Secured auth, writer list, gate, lock the door, punch clock store, wf “presence” log lines, WM append to logs. Sign-in core’s full path is **later work**, not Stage 2. |

---

## Goal 4 — Connect wf (read path)

| | |
|---|---|
| **Framing needs** | Board and sign-in surfaces read **folded `log.jsonl`** under `pages/<addr>/` at `WF_ROOT` — same rules as wf, not a parallel WM DB. Re-read when logs change. Read-only connection: wf still owns writes. Fixture parity checks stay alongside live read. Goal 4 **wires data** into shell (1), book (2), sign-in + claims table (3). |
| **Rehearsals show** | MAP.md field contract; fixture copy + live disk path; claims table = live passes with claim; viewer stays local. |
| **Not seated** | Product WM without scratch `serve.mjs` / `PAGES_DIR`; refresh policy; in-process fold in `apps/wm/`; WM writes; integrity policy; page-board extras. |

---

## How the four goals fit

```text
Goal 1: browser shell, read-only, see work
   └─ Goal 2: book table (one row per page)
   └─ Goal 3: viewer sign-in + wf-backed claim list
        └─ Goal 4: same fold feeds book + claims; live pages/, not embed-only
```

None of the spikes **is** Stage 2 done. They reduce ambiguity for the firesale week.

---

## Parked questions (combined)

| Area | Question | Default |
|------|----------|---------|
| G1 | Spike for rehearsal vs wait for `apps/wm/` only? | Spike now; seated pass/fail on product. |
| G1 | Minimum on first open? | Title on `1402`; full book is goal 2. |
| G2 | Secondary claims table in goal 2 product? | **No** — book only; table is goal 3/4 adjunct. |
| G2 | Acceptance data source? | Live `pages/` under `WF_ROOT`; keep fixture CI check. |
| G3 | “Who is working” for Stage 2? | Claim holders from log; viewer separate. |
| G3 | Name + role before wf write path? | Frame **B** (match wf prompts), local-only labeled. |
| G4 | `pages/` only vs legacy logs path? | **`pages/`** for seated WM; dev knob optional. |
| G4 | Fold in WM vs subprocess `wf board`? | In-process fold; fixture text parity in CI. |

Do **not** park goal 4 on lock-the-door. Plan-wide desk, page numbers, and set gates stay in `firesale/stage2-plan-2026-12-10`.

---

Base: trial branches above; cores `cursor/stage2-cores-2026-12-09` @ `06a75717`.

Model: Cursor (designer)