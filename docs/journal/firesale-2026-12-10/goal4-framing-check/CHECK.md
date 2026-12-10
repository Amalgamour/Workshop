# Goal 4 framing note — checker report (10 Dec 2026)

Checker only. Read-only review of `docs/journal/firesale-2026-12-10/goal4-framing/NOTE.md`. No edits to NOTE, spikes, cores, wf source, or v17 files. No merge. No pull request. Matthew is not asked to run commands.

**Subject**

| Item | Value |
|------|--------|
| NOTE | `docs/journal/firesale-2026-12-10/goal4-framing/NOTE.md` |
| Branch | `firesale/goal4-framing-2026-12-10` |
| Tip reviewed | `0b723b9347749f2a840918b5b6305c98116e6d25` |

**Compared against (fetched)**

| Source | Branch @ tip read |
|--------|-------------------|
| wf board fields map | `firesale/wf-board-fields-2026-12-10` @ `e641b2a2f4c7e766845969a9a5b42a8debd3fd1d` → `docs/journal/firesale-2026-12-10/wf-board-fields/MAP.md` |
| Live board spike report | `firesale/wm-live-board-2026-12-10` @ `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` → `docs/journal/firesale-2026-12-10/wm-live-board/REPORT.md` |
| Goal 2 framing | `firesale/goal2-framing-2026-12-10` @ `e3826d12ab4f2787224cd9522dcd88e55f790942` → `docs/journal/firesale-2026-12-10/goal2-framing/NOTE.md` |
| Goal 3 sign-in framing | `firesale/signin-framing-2026-12-10` @ `b1911e5b2ee65c37d300d1625cba8406be31834b` → `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md` |
| Map checker (Q5 secondary table) | `firesale/wf-board-fields-check-2026-12-10` @ `bbdddea4d6e1dda83a75feb59020a108caee9dde` |

**Settled rulings (not reopened)** match NOTE throughout: Stage 2 goal 4 read connection; goal 3 is WM knowing who is working (not secured login); lock the door in a later unnamed stage with goal 4 not waiting on it; pass display cycle and stored `pack` through `issue`; claimed by vs lock held by; secondary claims = live passes with claim including return/review; Matthew uses the browser and is never gear; spikes are rehearsals not seated product.

---

## Settled-points checklist

| Ruling | NOTE |
|--------|------|
| Goal 4: connect wf so **board and sign-in read what wf records** | Lines 7–8, 33–34, 104 |
| Goal 3 ≠ secured login | Line 11; secured auth deferred lines 70, 82, 104 |
| Lock the door later; goal 4 must not wait | Lines 8, 80, 82, 98 |
| Display cycle draft → packed → ready → open → return → review → closed; ready = issued unclaimed; stored tail stays `pack` after `issue` | Line 9 |
| claimed by = pass claim; lock held by = lockout | Line 13; G4-Q6 |
| Secondary table = every live pass with claim (incl. return/review) | Lines 12, 43, 67, 92 |
| Matthew browser-only; not asked to run commands | Lines 4, 14, 104 |
| Spikes = rehearsal | Lines 15, 50–70 |

No quoted wrong lines for this block.

---

## Log location (`pages/` vs `.workshop/logs`)

**Practice / seated live shape:** `pages/<addr>/log.jsonl` under the run’s `WF_ROOT` (e.g. a practice tree `practice-wf-work/pages/10.10.10.9091/log.jsonl`).

**wf pin / archive shape:** same `<addr>/log.jsonl` layout under `.workshop/logs/` (MAP opening; live REPORT “Live logs”; fixture export from archive copies).

**What NOTE says**

- Framing needs row **log location** (line 40) names only `pages/<addr>/log.jsonl` under `WF_ROOT` as the live run path — correct canonical path for practice runs and seated WM (MAP Q2 default **A**; goal 2 NOTE G2-Q6).
- Lines **66** and **90** (G4-Q1) document that `.workshop/logs`-shaped trees work the same when `PAGES_DIR` or an archive dev knob points at them; seated default remains `pages/`.
- Conclusion (line 104) speaks in `pages/*/log.jsonl` terms for the seated read path; spike/pin trials are covered earlier.

**Verdict:** NOTE does **not** treat one path as the only live path without noting the other. It correctly centers **`pages/`** for live WF_ROOT and **also** records `.workshop/logs` as the equivalent shape for pin trials and regression copies. It does not spell out the `practice-wf-work/...` example path; that omission is cosmetic, not a framing error.

**Minor presentation nit (not quoted as wrong):** A reader who stops at line 40 alone might miss the pin/archive path until lines 66 or 90; cross-doc readers of MAP and live REPORT already have the full picture.

---

## Alignment with comparison docs

| Topic | Verdict |
|-------|---------|
| Book-line fields, fold vocabulary, claim vs lock | **Matches** MAP book row + display-tail tables; goal 2 NOTE settled block |
| Single source = fold `log.jsonl`, not views | **Matches** MAP framing + goal 4 NOTE line 39 |
| Refresh / live read gaps | **Matches** MAP “live read still needed” and live REPORT |
| Claims table scope (live + claim) | **Matches** live REPORT, map checker Q5 **A**; NOTE adopts fix MAP still misstates in one section |
| Sign-in: viewer local; wf actors from log | **Matches** MAP sign-in section and goal 3 framing; goal 4 sign-in read slice (line 43) does not invent “looking” lines |
| Goal 4 not blocked on goals 2/3 UI | **Matches** G4-Q4 and sign-in NOTE Q4 **A** |
| Goal 2 scope = book table; claims adjunct 3/4 | **Matches** goal 2 NOTE G2-Q3 and goal 4 dependencies (line 48) |
| Read-only connection; WM writes later | **Matches** MAP, live REPORT, sign-in “later” tables |

**Cross-doc drift (not errors in goal 4 NOTE):** `signin-framing/NOTE.md` still describes the spike table as **stored tail `open` only** in places; goal 4 NOTE correctly follows live spike + map checker **live + claim**. Builders should prefer goal 4 + live REPORT + CHECK Q5 over the older sign-in spike sentence.

---

## Overclaims / inaccuracies

None material. The NOTE does not reopen settled rulings, does not schedule goal 4 behind lock the door, does not mislabel goal 3 as secured sign-in, and does not ask Matthew to run wf.

---

## Parked questions (checker; no Director ping)

| Id | Question | Suggested default |
|----|----------|-------------------|
| G4C-Q1 | Should line 40’s log-location cell mention `.workshop/logs` same-shape in one sentence for skimmers? | **Optional** polish; substance already on lines 66 and 90 |
| G4C-Q2 | Should a future sign-in NOTE edit adopt goal 4 / CHECK Q5 wording for the secondary table? | **Yes** when that note is next edited; not required on goal 4 branch |

---

## Plain-words verdict

**Pass.** The goal 4 framing note is accurate against the settled Stage 2 rulings, `MAP.md`, the live board report, goal 2 framing, and the map checker on the read contract, log folding, claim vs lockout, secondary claims scope, Matthew-in-browser, and rehearsal vs product. Log layout is stated correctly: **`pages/`** for live runs, **`.workshop/logs`** noted as the same shape for pin/archive trials.

**Checker branch:** `firesale/goal4-framing-check-2026-12-10`
**Checker tip:** `3897d6d6d45d79c091f924dd51d06d28dcdbf791`

---

Model: Cursor (checker)