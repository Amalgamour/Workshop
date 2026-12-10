# Stage 2 goal 4 — connect wf framing (10 Dec 2026)

Designer note only. No wf source, no spike edits, no cores, no v17. No implementation. Matthew is not asked to run commands.

**Settled (Matthew, 2026-12-09; do not reopen)**

- Stage 2 has **four goals**, all Stage 2: start WM, show board, add sign-in, **start connecting wf** so **the board and sign-in read what wf records** (t832u; `Stage 2 Overview Core Design.html`).
- **Lock the door** is a **later unnamed stage**. Do **not** frame goal 4 as waiting for lock-the-door, writer gate, or compute-only `books/` writes.
- **Pass cycle (display):** draft → packed → ready → open → return → review → closed. **Ready** = issued before claim (`pack` + `issue`, stored tail still `pack`). **Return** = builder submitted work; tail `return`; **claim may still name the builder**.
- **wf CLI sign-in** (`wf work` / `wf build`): Name and Role prompts **do not** append the viewer to the log. wf records **actors on commands** (`claim`, `lockout`, `return`, `check`, …).
- **Goal 3** is WM knowing who is working in the UI — **not** secured login, passwords, or writer enforcement in Stage 2.
- **Secondary claims table:** lists **every live pass** (not `closed` / `withdrawn`) that still has a **claim** in the log — includes **return** and **review**, not only tail `open` (live board spike; checker Q5).
- **Book line:** **claimed by** = current pass claim; **lock held by** = separate `lockout` session — not one field (D152).
- **Matthew is never a gear.** He uses the browser; he does not run `wf board` to satisfy Stage 2.
- **Framing first** (t813u). Board spikes are **rehearsals**, not seated product.

**Sources read**

| Material | Branch / path |
|----------|----------------|
| wf board fields map | `firesale/wf-board-fields-2026-12-10` → `docs/journal/firesale-2026-12-10/wf-board-fields/MAP.md` |
| Map checker | `firesale/wf-board-fields-check-2026-12-10` → `docs/journal/firesale-2026-12-10/wf-board-fields-check/CHECK.md` |
| Live board spike | `firesale/wm-live-board-2026-12-10` → `docs/journal/firesale-2026-12-10/wm-live-board/REPORT.md` |
| Goal 2 framing | `firesale/goal2-framing-2026-12-10` → `docs/journal/firesale-2026-12-10/goal2-framing/NOTE.md` |
| Goal 3 sign-in framing | `firesale/signin-framing-2026-12-10` → `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md` |
| wf pin (fold rules) | `cursor/wf-work-session-2026-12-09` @ `180d292a` |
| Stage 2 overview | `cursor/stage2-cores-2026-12-09` @ `06a75717` |

---

## What goal 4 needs for framing (not build)

Goal 4 text: **Start connecting wf into the Workshop Manager, so the board and sign-in read what wf records.**

Framing names the **read contract** between WM and wf’s append-only logs before seated passes own the pipe in `apps/wm/`. It does **not** require WM to write wf, secure identity, or gate `books/`.

| Need | Meaning for framing |
|------|---------------------|
| **Single source of truth** | Board rows and sign-in claim surfaces derive from **folding `log.jsonl`**, same rules as wf `Page::load` / `board()` — not view files, not a separate WM database for pass state |
| **Log location** | Live run: `pages/<addr>/log.jsonl` under the run’s `WF_ROOT` (same enumeration as `wf board` book lines) |
| **Book-line field set** | Per page: address, title, **displayed step** (`display_tail`), **claimed by** (current pass claim), optional **lock held by**, **next** (incl. halt) — aligns goal 2 columns with wf records |
| **Fold vocabulary** | Stored tail vs displayed step (`packed` / `ready` while stored `pack`; `review` displayed on book line vs “Checked” on column board — column board out of scope) |
| **Sign-in read slice** | From the same fold: **live passes with a claim** for the secondary table; **viewer name stays local** until a later design adds wf presence — goal 4 does not invent a “looking” log line |
| **Refresh** | WM must **re-read** logs when they change (poll, reload, or host API) — not a one-shot fixture embed only |
| **Read-only connection** | Connecting wf for goal 4 means **observe** logs; appending lines stays wf CLI / future write design |
| **Failure honesty** | Unreadable or empty logs per page surface like wf book board (one bad page does not fake others) |
| **Regression anchor** | Fixture export + `check-board.mjs` vs `wf board` text remains valid **alongside** live read — not a substitute for seated `pages/` |
| **Depends on goals 1–3 shape** | Goal 4 wires **data** into the shell (1), book table (2), sign-in + claims table (3); it does not redefine their UX copy |

**Framing deliverable:** builders can state where WM reads, what it folds, what goal 2 and goal 3 consume from that fold, and what is explicitly still manual wf — without claiming spikes are seated WM.

---

## What the spikes already read (rehearsal)

| Layer | Branch / artifact | Reads from wf records |
|-------|-------------------|------------------------|
| Field map | `firesale/wf-board-fields-2026-12-10` (`MAP.md`) | Full kind → column map; sign-in vs log; live-read gaps |
| Fixture board | `firesale/wm-board-spike-2026-12-10` → `scratch/wm-board-spike/` | Copied `log.jsonl` → fold → main table + claims table; parity check |
| Live board | `firesale/wm-live-board-2026-12-10` → `scratch/wm-live-board/` | Disk: all `log.jsonl` under resolved `pages/` (or `PAGES_DIR`); `serve.mjs` `/api/board` re-reads per request |
| Checker | `firesale/wf-board-fields-check-2026-12-10` | MAP accurate; secondary table = live + claim, not tail `open` only |

**Already demonstrated on pinned wf @ `180d292a`:**

- Book-line **step**, **claimed by**, **lock held by**, **next** match `wf board` for 16 fixture pages.
- Live path: same fold from `.workshop/logs`-shaped trees when `PAGES_DIR` is set; Workshop repo has no vendored `pages/` — spike falls back to fixture.
- **Claims table:** all live passes with `claim` (e.g. builder still named at `return` / `review`).
- **Sign-in:** `localStorage` viewer only; **not** written to logs — consistent with wf prompts.

Spikes **do not** seat goal 4: no product `apps/wm/` host, no guaranteed run-folder layout in the kit repo, no write bridge, no secured sign-in.

---

## What is not seated yet

- **Product WM** loading `pages/<addr>/log.jsonl` from the practice run folder without scratch `serve.mjs` / `PAGES_DIR` trial knobs.
- **Stable refresh** policy (interval, watcher, or event bus) when builders append lines during Matthew’s session.
- **Integrity policy** for WM read (optional hash-chain verify vs trust local disk like interactive wf).
- **Page board / status** extras: attention, stale, FEED, `wf board <page>` cards — wf records them; goal 4 firesale scope stays **book line + claim table**.
- **Sign-in → wf identity** (forward Name/Role into commands, presence log) — later write / identity design; **not** blocked on lock-the-door.
- **WM append** to `log.jsonl` (claim, return, … from browser) — after read connection is seated.
- **Lock the door**, writer list, punch-clock store, secured auth — later stage or later goals; explicitly outside goal 4 framing.

---

## Parked questions (product; no Director ping in this note)

| Id | Question | Suggested default |
|----|----------|-------------------|
| G4-Q1 | Live log root: only `pages/` or also legacy `.workshop/logs` via config? | **`pages/`** under `WF_ROOT` for seated WM; optional dev knob for archives (MAP Q2 **A**; live REPORT). |
| G4-Q2 | First seated acceptance: subprocess `wf board` vs in-process fold in WM? | **In-process fold** matching spike `board-core.mjs` / wf rules; keep text parity checks in CI on fixture. |
| G4-Q3 | Claims table scope for sign-in adjunct? | **Every live pass with claim** (spike + CHECK Q5 **A**); relabel UI if copy still says “open passes” only. |
| G4-Q4 | How much of goal 4 before goal 2/3 UI is seated? | **Pipe can land first** behind feature flag; framing allows fixture-backed goal 3 UX until live read is wired (sign-in NOTE Q4 **A**). |
| G4-Q5 | Mid-write / partial `log.jsonl` while wf appends? | Park for implementation; framing expects eventual consistency on reload, not corrupt silent rows. |
| G4-Q6 | WM vocabulary: book **claimed by** vs `wf status` “held by”? | **claimed by** on board; **lock held by** only for lockout (CHECK Q6). |
| G4-Q7 | Logs synced via git: poll only or watch? | Park with seated host (live REPORT). |

Do **not** park “when does goal 4 start?” on lock-the-door. Connection is Stage 2; hardening is later.

---

## Framing conclusion (plain words)

Stage 2 goal 4 is the **read path**: Workshop Manager **pulls the same facts wf already wrote** into `pages/*/log.jsonl` — for the **board book lines** and for **who holds live passes** in the sign-in area — without treating view files as truth and without making Matthew run wf in a terminal. Rehearsal spikes already fold logs correctly on a pin and on disk when logs exist; **seated** WM still needs a real run folder, a host that re-reads logs, and product code that owns that contract. Secured sign-in, writer gates, lock-the-door, and WM writing wf are **different** later work; they are not prerequisites to **frame** or **start** this connection in Stage 2.

Base for this branch: `cursor/stage2-cores-2026-12-09` @ `06a75717687a097686251e6c04cec28207bdae7b`.

---

Model: Cursor (designer)