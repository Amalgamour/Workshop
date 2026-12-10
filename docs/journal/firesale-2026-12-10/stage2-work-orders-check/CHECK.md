# Stage 2 work orders — checker report

Date: 10 Dec 2026.  
Checker: Cursor (checker).  
Plan branch read (not edited): `firesale/stage2-plan-2026-12-10` at `d132c9b4`.  
Also read: `firesale/stage2-plan-check-2026-12-10` (`stage2-plan-check/CHECK.md`), `firesale/wm-board-spike-2026-12-10` (`wm-board-spike/REPORT.md`), `firesale/wm-board-review-2026-12-10` (`wm-board-review/REVIEW.md`).  
This report does not edit the plan, work orders, or core pages. It is not a pack and does not open a pass.

## Verdict in one breath

The eight draft work orders align sets 1–6 with Matthew’s four Stage 2 goals (9 Dec 2026, t832u). None of the orders build lock the door. Steps are Prime- and sub-lead-run wf and code work; Matthew’s touchpoints are rulings and following the walk in a browser, not typing wf. Several fields stay proposals (desk, page block, `apps/wm/`, face 01 lines, lab theme swap, band-open path). The wm-board spike already rehearses much of goals 2–4 on a static fixture; the work orders add the seated page queue, live log read, shell and walk, and checker discipline. Framing first: do not turn tonight’s hardening ideas into passes.

---

## Matthew’s four goals (reference)

1. Start the Workshop Manager — see work without running commands.  
2. Show the board — who holds each page, what step it is on, what is next.  
3. Add sign-in — Workshop Manager knows who is working.  
4. Start connecting wf — board and sign-in read what wf records.  

Lock the door was moved to a **later unnamed stage** (S2-D12). Do not assign that stage here.

---

## Per work order

Legend:

- **Goals:** which of the four goals the set serves (plus framing-only rows).  
- **Matthew runs a command?** Whether the order requires Matthew to type wf or similar.  
- **Builds lock the door?** Kernel gate, machine account, writer list, `books/` refuse, fsync, or a guard that enforces writers.  
- **Treats a proposal as seated?** Whether the order states or implies a proposal is already ruled or seated.

| Work order | Set | Goals served | Matthew runs a command? | Builds lock the door? | Treats proposal as seated? |
|------------|-----|--------------|-------------------------|------------------------|----------------------------|
| WO-S2-01 — Plan band | 1 | **None of the four directly.** Prerequisite: goals, map, questions, template text on N0 before dev pages. | **No.** Prime inits and writes faces. `Person: Matthew` on `init-page` is page metadata (`--person`), not “Matthew runs init-page” (same reading as plan check and `SAME-DAY.md`). Step 1 stops until Matthew **says** passes may open — a ruling, not a command. | **No.** | **No.** Face 01 lines stay proposal until he keeps or changes them; `1006` marks `role: master` as proposal; D140 — template book not seated. Grant folder `docs/stage2/plan-notes/` is proposed. |
| WO-S2-02 — Shell and wf read | 2 | **Goal 1** (local page, no command for look-up). **Goal 4** (first slice: one field matches `wf board`). | **No.** Prime inits; sub-lead builds view. | **No.** View read-only; D85 enforcement deferred. | **No.** `apps/wm/` and local-bind wording are proposed (plan Q5). Addresses and face 01 from plan phase 1, still proposal until Prime writes after go. |
| WO-S2-03 — Board | 3 | **Goal 2** (rows: page, step, claimed by, lock held by, next). | **No.** | **No.** Displays **lock held by** from the log (D152). That is not lock the door. Explicit: no new lock file. | **No.** Grant path `apps/wm/board/` is proposed. |
| WO-S2-04 — Sign-in | 3 | **Goal 3** (local name not secured + open claims from log). | **No.** | **No.** Writer list and machine account stay with lock the door (S2-D12). No key, clock server, or `wf work` as WM sign-in. | **No.** Grant path proposed. Split into two blocks is plan shape, not a new ruling. |
| WO-S2-05 — Walk | 5 | **All four goals** — integration and pass/fail lines; no new screen. | **No** for wf. Matthew is the **audience** for the walk (open view in browser). That is acceptance, not gear. | **No.** | **No.** Walk checks MVP; D102 — not promotion. |
| WO-S2-06 — Goal labs | 6 | **Goals 2–4 via trials** (1702 board, 1703 sign-in, 1704 walk). Indirect support for goal 1 in 1704. | **No.** Lab sub-lead may run `wf board` on a fixture; Matthew does not. | **No.** Explicitly not lock-the-door labs; old S2-Q9 themes deferred. | **No.** Lab theme swap is “proposal until Matthew says yes.” |
| WO-S2-07 — Band open | 7 | **Outside the four goals.** Framing: Prime opens a band from template text (1005/1006). | **No** for wf. **Gate:** Matthew must say band open is in the queue (ruling). He must **name** the wf tree with `wf build` — not “run wf build” himself in the order. | **No.** Cites t813u: framing, not the books lock. | **No.** `role: master` copied as proposal mark, not seated (S2-Q6). S2-Q7 (`wf build` path) is assumption. State **drafted** is assumption (S2-Q5). |
| WO-S2-08 — Band-open lab | 8 | **Outside the four goals.** Tries set 7 from another view. | **No.** Same yes gate as WO-S2-07. | **No.** Fail is reported; lab does not add a guard (t813u). | **No.** |

**Pass coverage for the four goals:** sets 1–5 and 6’s labs trace to goals 1–4. Sets 7–8 wait on a yes and a tree with `wf build`; they do not block goals 1–6 on pin `f8ae3863`.

**Matthew must not be a gear (cross-cut):** No work order assigns Matthew `wf init-page`, `assign-set`, claim, return, or close. SAME-DAY command shapes are for Prime the morning of go. Director inputs: Q1 go, Q7 band-open yes, words-file `<ref>`, build branch, and browser walk on `1406`.

---

## Work orders vs wm-board spike

Sources: spike `scratch/wm-board-spike/` on `firesale/wm-board-spike-2026-12-10`; review confirms `check-board.mjs` — 16 ok, 0 fail vs exported `wf board` reference.

### What the spike already shows

| Area | Spike behavior |
|------|----------------|
| Goal 1 (no terminal for the demo) | Browser `index.html` shows a sixteen-row board from embedded data; no `wf` for that view. **Partial** as “starting WM” — single scratch page, static until re-export. |
| Goal 2 | Main table: page, title, step, claimed-by, lock-held-by, next; second table for open passes. Parity check vs reference. |
| Goal 3 | Local display name (`localStorage`), banner **sign-in is not secured**; open passes from log folds. No wf-backed viewer identity. |
| Goal 4 | **Partial** — reads **copied** `log.jsonl` fixtures, not live `WF_ROOT` / workshop tree. |
| Display words | packed / ready / open / return via `displayTail` aligned with wf fold (review agrees). |
| Lock the door | **Not built** — lock-held-by is display from history only. |

### What the work orders would still add (beyond the spike)

| Work-order area | Addition relative to spike |
|-----------------|----------------------------|
| WO-S2-01 | wf pages for goals, map, parked questions, NN00/NN01 **field lists** on band N0 — spike has none of this documentation discipline. |
| WO-S2-02 | **`apps/wm/`** shell (proposed), bind to **live** log root (`WF_ROOT`), missing/empty log messaging, title line “Workshop Manager”, **one-field match UI** with explicit match/mismatch; byte-count proof log not written. |
| WO-S2-03 | Four incremental passes: row scaffold, D152 columns, next line per wf sentence, **empty root** and **one broken log** beside good pages (spike is fixture-complete). Thin shell mount hook — structured product layout vs monolithic `index.html`. |
| WO-S2-04 | Dedicated sign-in block separation (browser name vs open-pass list do not merge); pointer to `0427` clock not built; acceptance that clearing site data does not change claim list. |
| WO-S2-05 | Written **walk** with four explicit pass/fail lines for Matthew; practice-root setup; ties master `1401` done-when. |
| WO-S2-06 | **Another view** (axiom 9) lab notes under `tests/stage2/` with **no grant** on `apps/wm/` — spike was builder-trial in scratch, not checker-separated lab pages. |
| WO-S2-07 / 08 | `wf build` band-open framing on a **practice root** — out of spike scope entirely. |

**Overlap:** WO-S2-03 and WO-S2-02 overlap spike logic (board fold, wf parity). A builder could **reuse** `board-core.mjs` ideas when implementing `apps/wm/`, but the queue does not say “copy scratch”; default Q5 is new folder `apps/wm/`, not extend `scratch/` or `gbtest/wm-demo-01`.

**Framing note:** The spike is appropriate trial evidence. The work orders describe the **seated pass queue** and product-shaped slices. Neither this check nor the plan turns SAME-DAY §5 hardening rows into tonight’s passes.

---

## Relation to prior plan check

`stage2-plan-check/CHECK.md` already judged PLAN.md against the four goals and lock-the-door deferral. This check adds **work-order granularity** and **spike comparison**. Substantive agreement: sets 1–6 cover the goals; lock the door absent; Q8 (0700) settled — **do not reopen** Stage 1 labs at 0700–0799.

---

## Parked Director questions (new from this check)

Stage 1 labs staying at 0700–0799 is settled (plan Q8 default (a), t434, Note 5). Not repeated below.

### NQ1. Should set 2 reuse the wm-board spike code or start clean under `apps/wm/`?

**Why it matters.** Spike already passes `check-board.mjs` on sixteen pages. Work orders default to `apps/wm/` (plan Q5) and do not name `scratch/wm-board-spike/`. Duplication vs reuse affects how fast goal 1–2 land and whether the spike stays the regression anchor.

**Options.** (a) Port spike modules into `apps/wm/board/` (and related) as the starting point. (b) Reimplement in `apps/wm/` using spike only as a reference; keep spike frozen in scratch. (c) Continue spike in scratch until Matthew seats WM, then move once (overlaps review Q4).

**Suggested default.** (b) for clear grants and pass boundaries; keep `check-board.mjs` on the fixture as the parity anchor (aligns with wm-board-review Q2 default **A** for trials, **C** hybrid later).

---

### NQ2. Is static fixture parity enough for WO-S2-02 acceptance until live read lands?

**Why it matters.** Spike proves fold logic on export. WO-S2-02 done-when requires pointing at **WF_ROOT** and one title from `pages/*/log.jsonl`. Matthew may want to know whether the first sub-lead pass can use the same fixture workflow the spike used.

**Options.** (a) Acceptance on **live** (or practice) tree only — no fixture-only close for 1402.05.02. (b) Allow fixture for early passes; live root required before set 2 closes. (c) Fixture-only for firesale week; live read deferred to a follow-on pass (stretches goal 4 wording).

**Suggested default.** (a) — matches face 01 on 1402 and WO-S2-02 step 3; use spike fixture as **dev helper**, not as seated proof.

---

### NQ3. When WO-S2-03 runs, is monolithic HTML acceptable inside `apps/wm/shell/` for the first close?

**Why it matters.** Spike is one HTML file. Work orders split `shell/`, `board/`, `signin/` grants with thin mount hooks. Matthew may prefer speed (one bundle) vs grant split (revoke sets without file clashes).

**Options.** (a) Enforce split folders from set 2 onward as written. (b) Allow a single app bundle through set 5, split grants only when a second sub-lead needs concurrent files. (c) Seat WM as one package path; blank-paths always that package.

**Suggested default.** (a) — matches PLAN assumptions A-folder and set revocation on door 1400.

---

### NQ4. Does “see work without a command” require auto-refresh of board data?

**Why it matters.** Spike is static until re-export. Goal 1 does not spell refresh. A local page that shows stale data still avoids the terminal but may not match Matthew’s expectation of “the work.”

**Options.** (a) Manual refresh control on the page is enough for Stage 2 slice. (b) Re-read log directory on each page load only. (c) Watch filesystem — out of scope until after walk passes.

**Suggested default.** (b) — minimal live connection without building a daemon; aligns with WO-S2-02 pointing at `WF_ROOT` on open/load.

---

## Hardening tonight

Do **not** recommend hardening passes tonight. `PLAN.md`, `SAME-DAY.md` §5–6, and WO-S2-04/06/07 stop lines keep frame first (t813u). Spike review agrees: trial scope is appropriate firesale framing.

---

Model: Cursor (checker)