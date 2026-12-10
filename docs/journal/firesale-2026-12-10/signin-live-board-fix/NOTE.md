# Goal 3 sign-in framing vs live board (10 Dec 2026)

**Trial only.** Not seated. Not the morning report.

Builder compare only. No edits to framing sources or `scratch/wm-live-board/` on either branch. Live board read at `firesale/wm-live-board-2026-12-10` commit `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3`. Sign-in framing read on `firesale/signin-framing-2026-12-10` (tip `b1911e5b`).

**Settled context (Matthew, 2026-12-09; carried in framing, not reopened here)**

Goal 3: **Add sign-in, so the Workshop Manager knows who is working.** That is **not** secured login; lock the door, writer list, and machine account belong to a **later unnamed stage**, not Stage 2. Secured sign-in is **later work**, not Stage 2 Workshop Manager scope. Sign-in itself does **not** wait for lock the door.

---

## What the sign-in framing says Stage 2 sign-in should do

| Topic | Citation |
|-------|----------|
| Stage 2 includes sign-in so WM knows who is working; lock the door is **not** Stage 2 | `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md` lines 7–8 |
| Separate **viewer** (display identity), **actor on record** (wf log), and **floor presence**; Stage 2 does **not** require secured auth or writer gate | lines 28–34 |
| **Framing target:** sign-in affordance (name, **eventually role** aligned with wf prompts); show **who wf says is holding open work** from the log — *stale framing wording; settled rule: the claims table lists every live pass that still has a claim, including return and review, not only stored-tail open* — distinct from viewer; plain copy that identity is **not secured** and **not written to wf** | lines 42–46 |
| Spike pattern accepted: local viewer + holders from log; **not** secured | lines 52–62, 147 |
| **Later:** secured sign-in, passwords, wf presence log lines, writer gate | lines 68–76, 147 |
| Parked product defaults (stay with **Prima**, not Director): primary “working” = **open-pass claim holders** *(stale framing wording; settled rule: live passes with a claim, including return and review, not only stored-tail open)* (Q1 **A**); sign-in fields **name + role** local-only labeled (Q2 **B**); banner + wf table (Q3 **A**); sign-in UX may ship before live read (Q4 **A**) | lines 94–141 |

---

## What the live board actually does

Paths below are under `scratch/wm-live-board/` at `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3`.

| Topic | Citation |
|-------|----------|
| Banner: **Sign-in is not secured.** Local display name only; not written to any log | `index.html` lines 17–18 |
| **Who is looking (local name)** input; **Viewing as:** display; separate from claims | `index.html` lines 19–21 |
| Claims section: live passes with a `claim` in the log; **Separate from the local name above**; column **Claimed by** | `index.html` lines 42–53 |
| Viewer name in `localStorage` key `wm-live-board-viewer-name`; load/save on input | `board.js` lines 2, 12–17, 93–103 |
| Claims table rendered from folded `openClaims` (`holder` → **Claimed by** column) | `board.js` lines 23–43; `board-core.mjs` lines 244–249, 272 |
| Book board **Claimed by** (current pass on page) plus optional **lock:** from log fold | `board.js` lines 61–67; `board-core.mjs` lines 258–259 |
| When served over HTTP: **live poll** of `pages/*/log.jsonl` via `/api/board` (read-only) | `board.js` lines 86–90, 108–118; `index.html` line 13 |

---

## Where they agree

1. **Unsecured local viewer** — Framing requires honest “not secured / not in wf” labeling (`signin-framing/NOTE.md` 46, 147). Live board states that explicitly (`index.html` 17–18) and never writes the viewer to a log (`board.js` 12–17).
2. **Viewer ≠ claim actor** — Framing separates viewer from wf-recorded work (`NOTE.md` 30–31, 45). Live board separates **Who is looking** from **Claimed by** in the claims table (`index.html` 19–21 vs 42–53) and fills **Claimed by** from log-derived `holder` (`board.js` 41, 28–29).
3. **Who is working on passes** — Framing’s minimum is open-pass holders from the log *(stale framing wording; settled rule: the claims table lists every live pass that still has a claim, including return and review, not only stored-tail open)* (`NOTE.md` 45, 102). Live board lists every live pass with a `claim` (`board.js` 23–24; `board-core.mjs` 244–249).
4. **No lock-the-door / no secured login in this slice** — Framing defers writer list and secured sign-in (`NOTE.md` 68–73). Live board implements only local name + read-only log display.

---

## Where framing asks for more than a local display name — and whether that is still Stage 2 (unsecured) or later

| Framing ask | Live board | Stage 2 unsecured vs later |
|-------------|------------|----------------------------|
| **Name + eventually role** (wf Name/Role prompt parity), still local, labeled not secured (`NOTE.md` 44, 114–115) | **Name only** — no role field (`index.html` 19–20) | **Still Stage 2 goal 3** (framing Q2 **B**); not secured sign-in |
| **Greet / attribute UI actions** to signed-in viewer (`NOTE.md` 44) | Read-only spike; no WM actions to attribute (`index.html` 13; `board.js` 86–90) | **Stage 2** when WM gains interactive actions; gap is UX scope, not crypto |
| **Floor presence** / idle workers (`NOTE.md` 32, 60) | Not shown; only log-backed claims and page-level claim/lock (`board.js` 46–71) | **Framing allows** merge later with clock (`NOTE.md` 74–75); punch clock / presence log = **later** |
| **Optional:** treat active `lockout` as “working” beyond claim table (`NOTE.md` 103–106) | Lock shown on book row, not a separate “on floor” sign-in surface (`board.js` 61–63) | **Additive Stage 2** display (Q1 **B**); stays with **Prima** |
| **Per-row hint** when viewer equals claim actor (`NOTE.md` 127–128) | Not implemented | **Stage 2 UX** polish (Q3 **B**); stays with **Prima** |
| **Live read of wf logs** (goal 4) | Implemented in live poll path (`board.js` 108–118) | **Ahead of** framing’s “fixture first” default (Q4 **A**) on goal 4; **compatible** with goal 3 honesty |
| Secured sign-in, wf “looking” log lines, writer enforcement (`NOTE.md` 72–76) | Absent | **Later**, not Stage 2 |

---

## Short verdict

**Agreement:** Unsecured local **Who is looking**, log-backed **Claimed by**, explicit separation, no wf write for viewer — matches framing’s honesty bar and spike defaults (`NOTE.md` 52–62, 147). *Those cited spike defaults still use stale open-pass / “open work” framing wording; the settled rule for who is working on passes is live passes with a claim, including return and review, not only stored-tail open.*

**Gap (still Prima, unsecured Stage 2):** Role field, richer “who is working” semantics (lockout-as-floor, viewer–holder hints), and UI attribution until WM is more than read-only — not secured login and not lock the door.

---

Model: Cursor (builder)