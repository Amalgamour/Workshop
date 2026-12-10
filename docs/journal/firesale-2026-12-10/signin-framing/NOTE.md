# Stage 2 goal 3 — sign-in framing (10 Dec 2026)

Designer note only. No wf source, no spike edits, no implementation. Matthew is not asked to run commands.

**Settled (Matthew, 2026-12-09; do not reopen)**

- Stage 2 includes four goals: start WM, show board, **add sign-in so the Workshop Manager knows who is working**, connect wf so board and sign-in read what wf records (`Stage 2 Overview Core Design.html`, t832u).
- **Lock the door** is **not** Stage 2. It moves to a **later stage** (unnamed). Do not put lock-the-door in Stage 2 scope tonight.
- **Framing first:** no hardening, no password design, no security locks in this pass.

**Sources read**

| Material | Branch / path |
|--------|----------------|
| wf fields map | `firesale/wf-board-fields-2026-12-10` → `docs/journal/firesale-2026-12-10/wf-board-fields/MAP.md` |
| Board spike report | `firesale/wm-board-spike-2026-12-10` → `docs/journal/firesale-2026-12-10/wm-board-spike/REPORT.md` |
| Board spike review | `firesale/wm-board-review-2026-12-10` → `docs/journal/firesale-2026-12-10/wm-board-review/REVIEW.md` |
| Stage 2 overview | `cursor/stage2-cores-2026-12-09` → `docs/design/cores/stage2/Stage 2 Overview Core Design.html` |
| Sign-in core (context) | same → `Sign-in and Writer Core Design.html` |
| WM research | `cursor/wm-research-2026-12-09` → `docs/design/wm-research/RESEARCH.md` |

---

## What goal 3 needs for framing

Goal 3 text: **Add sign-in, so the Workshop Manager knows who is working.**

For framing (not build), WM must separate three ideas that industry and internal docs often blur:

1. **Viewer** — who opened WM and chose a display identity (looking at the manager).
2. **Actor on record** — who wf logged on commands (`claim`, `lockout`, `return`, `check`, …) via `actor` fields in `log.jsonl`.
3. **Floor presence** — who is on the floor but not necessarily on a pass (idle, standby, between jobs).

Matthew’s goal is WM **knowing who is working** in the manager UI. That does **not** require secured auth or a writer gate in Stage 2. It **does** require honest labels about what is wf-backed vs local vs not implemented yet.

**wf truth today** (`MAP.md`, wf @ `180d292a`):

- `wf work` / `wf build` show **Sign in**, then **Name?** and **Role?** — **prompt only**. Nothing from that prompt is appended to the log.
- wf **does** record **who claimed** (`claim` → `actor`), **session lockouts** (`lockout` / `release`), and **actors on pass actions**. It does **not** record “who is merely viewing” WM or the terminal.
- `init` → `data.person` is the page’s **designated person** (authority), not the WM viewer.

**Framing target for Stage 2 goal 3**

- WM shows a **sign-in affordance** (name, and eventually role aligned with wf prompts) so the manager can greet and attribute UI actions.
- WM shows **who wf says is holding open work** from the log (minimum: open passes with `claim` actors), distinct from the viewer label.
- Copy and UX must state plainly when identity is **not secured** and **not written to wf**.

Goal 4 (connect wf) will deepen read paths; goal 3 framing should not assume goal 4 is done, but should not contradict it (sign-in surfaces should be designed to consume the same fold/claim data the board will use).

---

## What the spike already shows

From `firesale/wm-board-spike-2026-12-10` (checker review: **partial** on goal 3):

| Surface | Behavior |
|--------|----------|
| Viewer name | `localStorage` (`wm-board-spike-viewer-name`); banner **sign-in is not secured** |
| wf-backed “who is working” on passes | Table **Open passes in wf (from log)** — holders from `claim` on passes with stored tail `open` |
| Not shown | Idle workers, secured identity, wf prompt parity, presence in log, lockout-as-“on floor” semantics beyond display |

The spike **does not** treat the local name as wf identity and **does not** write the viewer into any log. That matches wf behavior today and is the right honesty bar for framing.

Board spike review **Q3** options (viewer label vs wf `--as` alignment) are product choices; default for firesale remains **viewer local + holders from log** until write path and identity rules are seated — **without** treating that as “wait until lock the door.”

---

## What is later (not goal 3 framing tonight)

| Topic | Why later |
|-------|-----------|
| **Lock the door**, writer list, compute-only `books/` gate | Later stage (Matthew S2-D12); not Stage 2 |
| Secured sign-in, passwords, crypto, writer enforcement | Explicitly out of scope for this framing pass |
| Punch clock as separate store (sign-in/start/stop) | Research shape D; Codex-2 / WO-PUNCH-CLOCK; wf still owns pass kinds |
| wf log entry for “looking” or WM presence | Would need wf write design; not assumed for goal 3 |
| WM actions that append wf log lines | After read-only connection; not sign-in framing |

Sign-in core diagram (`Sign-in and Writer Core Design.html`) describes the **full** sign-in → writer list → gate path. Only the **sign-in / name·role** slice is in Stage 2; writer list and gate are **later stage**, same as lock the door.

---

## Research vs ruling (record conflict; do not adopt research over ruling)

| Research (`RESEARCH.md`) | Ruling / fact |
|--------------------------|----------------|
| Build order: “sign-in/punch (separate store, wf still truth for passes)” | Stage 2 goal 3 is WM knowing who is working **in the manager**; separate clock store is a **later integration**, not a prerequisite to frame goal 3 |
| Sign-in core lead: “Sign-in **tells wf** who is acting” | wf today: sign-in prompt does **not** persist viewer; wf learns actor on **commands**, not on WM look |
| Industry: sign-in answers “who is on the floor?” | WM can **frame** floor view as merge of local viewer + log claims (+ clock later); must label sources |

Adopt research **patterns** (label sources, do not drag-reschedule the plan, clock vs wf split) without reversing Matthew’s four goals or implying goal 3 is blocked on lock-the-door.

---

## Parked questions (product; no Director ping tonight)

### Q1. What does “who is working” mean in WM for Stage 2?

**Why it matters:** Goal 3 can mean viewers, claim holders, lock-session workers, or all three.

**Options**

- A. **Claim holders on open passes** (spike table) as primary “working”; viewer label separate.
- B. Also treat **active `lockout`** (wf work/build session) as “working” even without open claim on that page.
- C. Require **viewer name match** claim actor before WM shows “you are working this pass.”

**Suggested default:** **A** for first seated UX; document **B** as additive when live log read includes lockout fold.

### Q2. Should WM sign-in mirror wf Name + Role prompts before any wf write path exists?

**Why it matters:** Aligns habit with `wf work` / `wf build` without claiming wf received the answer.

**Options**

- A. Single display name only (spike).
- B. Name + role fields, still local-only, labeled not secured / not in log.
- C. Defer interactive sign-in until WM can forward identity into wf commands.

**Suggested default:** **B** for framing (matches wf prompts); **A** acceptable for minimal spike carry-forward.

### Q3. How should WM show two identities on one screen?

**Why it matters:** Viewer may differ from claim holder; research asks whether to merge or split columns permanently.

**Options**

- A. Banner: “Signed in as … (not secured)” + wf table “Open passes …”.
- B. Per-row hint when viewer equals claim actor on a page.
- C. Single merged column (risky: hides local-only viewer).

**Suggested default:** **A** (spike pattern).

### Q4. Relationship to goal 4 without blocking goal 3

**Why it matters:** Goal 4 is live read of wf records; goal 3 can ship on fixture data first.

**Options**

- A. Sign-in UX on scratch with fixture-backed claim table until live read lands.
- B. No sign-in UI until live `pages/*/log.jsonl` read exists.

**Suggested default:** **A** — goal 3 is WM UX + honesty; goal 4 is data pipe.

---

## Framing conclusion (plain words)

Stage 2 goal 3 is **not** “invent secured login” and **not** “wait for lock the door.” It is: give the Workshop Manager a clear **sign-in experience** so people can say who they are in the UI, and show **who wf already recorded as working on open passes**, with **plain language** that wf’s CLI sign-in does not write the viewer to the log and the spike viewer name is **local and not secured**. Hardening, writer lists, gates, and punch-clock stores belong to **later** work; tonight’s job is only to frame that split so builders do not over-promise or smuggle lock-the-door into Stage 2.

---

Model: Cursor (designer)