# Stage 6 and Stage 7 core designs — framing survey

**Branch read:** `cursor/stage2-cores-2026-12-09` at `06a75717`  
**Survey written:** 2026-12-10 (firesale framing pass)  
**Status of all cited core HTML:** proposal, not seated; `05.NN` passes parked until Matthew unparks (after Stage 1).

This document surveys framing only. It does not seat passes, harden locks, or specify art/sound.

---

## Cross-cutting context (rulings and stale wording)

### Matthew 2026-12-09 — Stage 2 is not “lock the door”

Recorded on `docs/design/cores/stage2/STAGE2-CORE-LIST.md` and `Stage 2 Overview Core Design.html`: Stage 2 works toward the **Workshop Manager** (board, sign-in, wf connecting into it). **Lock the door** moved to a **later stage** (which stage is not named yet).

**Stale wording (not edited in this pass):**

| Location | What it still says |
|----------|-------------------|
| `docs/design/ROADMAP-2026-11-18.md` §3 Stage 2 | Built line still lists lock-the-door bullets (separate machine account, writer list, fsync) as Stage 2 |
| `docs/design/cores/stage5/Stage 5 Overview Core Design.html` | Host bar: “Needs Stage 2 **lock** + Stage 4 safe storage” |
| `docs/design/ROADMAP-2026-11-18.md` §U7 “Why stage 7…” | “they need the **locked door (stage 2)**” — conflicts with Stage 2 reframing |
| `docs/design/cores/stage2/Sign-in and Writer Core Design.html` | Diagram label “compute only (**Stage 2**)” on `books/` write |

**Stage 6 and Stage 7 cores** do **not** claim Stage 2 equals lock the door. They refer to “locked door” as a **dependency** (portal/board commands assume compute-only writes), consistent with lock moving later, but **without naming which stage seats it**.

### Source types (how to read this survey)

- **Matthew’s recorded words:** quoted on core pages with cite to `DIRECTOR-RULINGS.md`, `DIRECTOR-WORDS-*.md`, or roadmap lines explicitly attributed to Matthew (e.g. t268u:5, t259u 2.5, t212u).
- **Roadmap plan text:** unlock/built lines in `ROADMAP-2026-11-18.md` §3 — planning prose, not necessarily verbatim Matthew quotes unless the page says so.
- **Prima assumption / proposal:** ids `S6-An`, `S7-An`, spec “proposed answer”, `WORKING-PATH` items, REVIEW batch answers dated 2026-12-09.

### Conflicts to keep visible (do not resolve here)

1. **QD06 meaning:** `Stage 6 Overview Core Design.html` v3 (S6-A12) glosses **QD06** as “desk UX for apps”. Stage 7 cores and `STAGE7-ASSUMPTIONS.md` (S7-A7) use **QD06** for **suggested screen review order**: status strip → question inbox → work board (Matthew chooses). Same id, two glosses — both recorded in tree.
2. **Stage 7 built list vs HTML cores:** Roadmap Stage 7 built includes **day view** and **bots' message log**. Stage 7 design **does not** add separate HTML cores for those; **S7-A6** points to Stage 6 **T9** and Stage 5 message cores (display-only in the reader).

---

## Stage 6 — The tools (`5000–5999`)

### What Stage 6 is trying to do

Per **Overview** and `ROADMAP-2026-11-18.md` §3 Stage 6:

- Put **tools on the compute** so models work **on the log**, not beside it: menus, copy check, elevation, journal/day view, preflight, retire/promote, export, handbacks, and **WF inside the compute** (Rust).
- **Unlock (plan text, S6-D4):** “models get short menus, not whole books; hard cases reach Matthew only when compute and a model cannot settle them.”
- Sits **after Stage 5 messages** in the roadmap story; thousand **5000–5999** with N0 / N4 / N7 registers (**S6-D3** / `STAGE-PAGE-SPACES.md` §4).
- **Not trying to do in this stage (framing):** seat builder passes (parked S6-A2/S6-A15); build Stage 7 apps; decide **K10** case table (example only on Elevation Desk).

**Tool chain (Prima framing on Overview):** T3 → T6 → T7 on the Stage 5 log; **WF in Rust** and **T8 preflight** are **split cores** (S6-A7).

### Core pages (read order per `STAGE6-CORE-LIST.md`)

| Core | Stated purpose (lead line) |
|------|----------------------------|
| **Stage 6 Overview** | Frames thousand 5000–5999, tool stack, roadmap unlock/built; pointer to Stage 7 needs QD56/QD06 (S6-A12) |
| **Menus (T3)** | Menu first, then only sections the model asks for |
| **Copy Check (T6)** | Stop silent copy; allow cite/quote; partial overlap elevates |
| **Elevation Desk (T7)** | Hold unsettled cases; model then person; K10 example table is **proposal only** |
| **WF Inside Compute** | Existing `wf` / `wf bench` moving into compute as core — **not** the same as T8 |
| **Preflight (T8)** | Per tool-run checks (kernel, identities, per-book line, manifest) before run |
| **Journal and Day View (T9)** | Book journal lines; day view = projection of all booked line kinds that day (S5-A6/S6-A6) |
| **Retire and Promote (T12)** | Retire linked pages without delete; promote system copy with face 08 links |
| **Book Export (T11)** | Whole book as marked export file, not stored copy; messages as face 09 rows (S6-A11) |
| **Handbacks (B12)** | Refusals with why / allowed / next — shared shape across gates |
| **NN00 Register** | Registers at 5000, 5400, 5700 |
| **NN01 Master** | Masters 5001, 5401, 5701 — authority frame for tool bands |
| **Band Open** | Prime opens N0 at **5000** first (S6-A1), then N4/N7 pattern |
| **Stage 6 Labs** | Framing labs: T6 overlap, T7 routing, T8 preflight smoke (S6-A9) |

### Matthew’s recorded words on Stage 6 cores

| Words (as on page) | Topic | Recorded in |
|--------------------|-------|-------------|
| “Build it in rust because it's going to become part of the core.” | WF inside compute | `ROADMAP-2026-11-18.md` Stage 6 built, cited as Matthew **t268u:5** on Overview, WF Inside Compute (**S6-D1**) |
| “Yes this is where the elevate comes in. If the comp can't solve according to it's code, it gives it to the model, if the model can't solve to a high degree of certainty. then it goes to the person.” | Copy check → elevation order | `DIRECTOR-RULINGS.md` **R35 item 1** (Matthew, t197u) on Copy Check |
| “Yes of course, a page might contain the piece of a story…” | Face 03 menu on pages | **R35 item 2** (t197u) on Menus |
| “Yes the menu is how the compute handles giving information to a model. If a model has a general query about \"Jim\"…” | Keyword → menus | **R35 note** (t198u) on Menus |

**Roadmap unlock/built** on Overview and NN01 cite **S6-D4** / **S6-D2** as plan text from `ROADMAP-2026-11-18.md` §3 — not labeled Matthew verbatim on those cards (except the embedded t268u quote inside S6-D2).

### Prima assumptions and proposals (Stage 6)

- Full index: `STAGE6-ASSUMPTIONS.md` (S6-A1–A15).
- Notable: passes parked (A2/A15); N0 at 5000 first (A1); T9 day view contents (A6); WF vs T8 split (A7); K10 table illustrative only (A8); journal dial default TBD (A10); T11 includes message lines (A11); Stage 7 pointer (A12); C19 developer role open (A13); K7/B14 line shape proposal only (A14).
- **Open spec ids on cores:** **K10**, **K6**, **K3**, **K12**, **K7**, **B14**, **Q8** (face 09 on copy-check fires), **C19**, **B12** field names (proposal until seated).
- **Prima answers** in `stage6/QUESTIONS-FOR-PRIMA.md` (2026-12-09 batch 3).

### Gaps that block a reader seeing the framing

1. **K10** — elevation desk shows an example case table but labels it **not law**; copy-check path is ruled (R35) but **which cases a model may settle** is not.
2. **Journal** — example line and min–max dial are explicitly **proposal** (S6-A14/A10); reader cannot tell what a seated journal line must contain.
3. **Unpark** — design OK but no unpark order; everything stays “drafted, not seated.”
4. **REVIEW markdown** — `QUESTIONS-FOR-PRIMA.md` says REVIEW files live on branch `cursor/stage2-cores-review-2026-12-09` only, not on the design branch — cross-review context is off-repo from this checkout.
5. **Stage 7 forward pointer** — S6-A12 mentions QD56 + QD06 but glosses QD06 differently than Stage 7 (see conflicts above).

### Questions already open (Stage 6)

From `stage6/QUESTIONS-FOR-PRIMA.md`:

- **K10** — seated case table when Matthew is ready.
- **Q8** — face 09 booking on every copy-check fire.

Plus roadmap **needs** line: K10, K6, K3, K12, K7.

---

## Stage 7 — The apps (`6000–6999`)

### What Stage 7 is trying to do

Per **Overview** and roadmap §3 Stage 7:

- **The apps** on the **real compute**: status strip, question inbox, work board, body-shop portal, localized **Workshop on Matthew's machine**, plus labs.
- **Unlock (plan text, S7-D4):** “Matthew no longer holds everything in mind; the page holds it.”
- Reader shell shows strip/inbox/boards **and embeds** day view (Stage 6 **T9**) and message log (Stage 5) **without duplicate cores** (S7-A6).
- Assign/move work through **portal commands on the log** (U7 family, proposal on Portal core) — no screen-only drag.
- Thousand **6000–6999**; N0 opens at **6000** first (S7-A1).

### Core pages (per `STAGE7-CORE-LIST.md`)

| Core | Stated purpose (lead line) |
|------|----------------------------|
| **Stage 7 Overview** | Apps thousand; reader panes; QD06 review order; QD56 portal framing; R2/WF-T3 prose only (S7-A8) |
| **NN00 / NN01 / Band Open** | Same register pattern as prior stages at 6000/6400/6700 (S7-D3) |
| **Status Strip** | Always-on summary for lead model and person — rebuilt from logs (t259u 2.5) |
| **Question Inbox** | Person questions projected from face 09 lines, not side chat |
| **Work Board** | Book board + pass board on real compute; assign/move are log commands |
| **Body-shop Portal** | Login, both boards, assign/move; first **designed** QD56 consumer (S7-A14 proposal) |
| **Workshop on Matthew's Machine** | Localized UI shell hosting reader/strip/portal; **t212u request**, not ruling |
| **Stage 7 Labs** | Strip rebuild, inbox answer, portal refuse drag; Lab D book→pass drill (S7-A9/A12) |

### Matthew’s recorded words on Stage 7 cores

| Words (as on page) | Topic | Recorded in |
|--------------------|-------|-------------|
| “Yes we need this to be part of it. lead model and person need this part. It's hard right now to keep in my mind everything that is going on. which is what we are doing.” | Status view required | `DIRECTOR-WORDS-t259u.md` **2.5** on Status Strip |
| “So here is what I am thinking. I want cursor to build a localized version of this in my local space.” (full block on page) | Localized Workshop | `DIRECTOR-WORDS-t212u.md` — **request, not ruling** on Workshop core |

**Roadmap** cites on Overview / strips: **S7-D2** built list, **S7-D4** unlock — plan text. Built list names t259u 2.5 and t212u as roadmap metadata.

**U7 portal paragraph** on Body-shop Portal is **Prima's proposal** from `ROADMAP-2026-11-18.md` §U7 later note — quoted on Portal core, not attributed as Matthew verbatim.

### Prima assumptions and proposals (Stage 7)

- Full index: `STAGE7-ASSUMPTIONS.md` (S7-A1–A16).
- Notable: passes parked (A2); QD06 suggested review order strip → inbox → board (A7); no duplicate day/message cores (A6); U7 cite roadmap §U7 only (A10); `<LOCAL-SPACE>` placeholder (A11); QD56 — do not seat first HTTP surface; portal first designed consumer (A14); agents.md method left open (A15); Stage 8 may point here (A16).
- **Open:** QD56 detail, QD06 detail (layout + Matthew’s real review order), **WF-T3** workers later (prose only), **R2** kernel faces through trial (prose on Overview).

### Gaps that block a reader seeing the framing

1. **QD56** — HTTP/packaging is proposal throughout; S7-A14 explicitly avoids seating a “first HTTP surface,” so integrators only see diagram + placeholder URLs.
2. **QD06** — Suggested review order exists; Matthew has not chosen; inbox row layout still “after strip review.”
3. **Day view / message log** — Listed in roadmap Stage 7 built but **no Stage 7 HTML** — reader must follow pointers to Stage 6 T9 and Stage 5 (easy to miss if one only opens `STAGE7-CORE-LIST.md`).
4. **Lock dependency** — Portal/Work Board screens mention locked door + grants; **which stage seats lock** is unnamed after 2026-12-09 Stage 2 reframe; ROADMAP still says “stage 2” in one U7 note.
5. **Workshop local path** — `<LOCAL-SPACE>` until Matthew names it (S7-A11).
6. **agents.md delivery** — t212u asks for design method; S7-A15 leaves open (no on-page vs per-job choice).

### Questions already open (Stage 7)

From `stage7/QUESTIONS-FOR-PRIMA.md`:

- **QD06:** Matthew's actual review order vs suggested strip → inbox → board.
- **REVIEW-13** on Stage 8 — whether to fold portal/local notes back into Stage 7.

Roadmap needs: **QD56**, **QD06**, Matthew's screen review.

---

## Cross-check against rulings (Stage 6–7 usage)

| Ruling | How Stage 6/7 cores use it |
|--------|----------------------------|
| **R35** | Copy check elevation (item 1); menus / face 03 (item 2 + note) — Decided on Menus and Copy Check |
| **R31 / R32** | Retire and Promote — links, retire without delete, promote copy |
| **R37** | Preflight (item 7), Handbacks (item 8), Menus coverage line (item 10 cited on Menus) |
| **S5-A6** (carried) | Journal day view and Stage 7 reader — page log authoritative; projections only |

**Not ruled on Stage 6 cores (held open / proposal):** R35-adjacent **Q8** (audit lines on copy-check fires); **K10**; **K3/K12/K6/K7/B14**.

---

## Parked Director questions (four-part)

These are **not decided** in this survey.

### Q-D1 — K10: which cases may a model settle?

- **Question:** What is the seated table of case types a judging model may settle without a person?
- **Why it matters:** Elevation desk and copy-check partial-overlap path depend on it; example table on Elevation Desk is explicitly non-law (S6-A8).
- **Options:** (a) Matthew supplies full table; (b) narrow v1 list (copy-check only) then expand; (c) no model settlement — always person after compute refuse.
- **Suggested default:** None — wait for Matthew; keep example on Elevation Desk labeled proposal.

### Q-D2 — QD06: what does “QD06” mean for Stage 7?

- **Question:** Is QD06 **only** Matthew’s screen review order (strip → inbox → board), or also “desk UX for apps” as Stage 6 Overview v3 suggests?
- **Why it matters:** Same id appears with two glosses (S6-A12 vs S7-A7); inbox core also ties QD06 to row layout.
- **Options:** (a) Review order only; (b) UX spec only; (c) One umbrella “apps desk” question with sub-parts.
- **Suggested default:** None — Director picks id meaning; update Stage 6 pointer text in a future design pass (not this firesale).

### Q-D3 — Matthew’s actual screen review order

- **Question:** Confirm or reorder: status strip, then question inbox, then work board, then portal and Workshop local shell?
- **Why it matters:** Framing labs and REVIEW batches assume an order; portal is explicitly **not** third in the strip–inbox–board trio (S7-A7).
- **Options:** Prima suggested order; portal earlier; local Workshop before portal; other.
- **Suggested default:** Suggested trio order for **review sessions only** until Matthew answers (already in S7-A7 — not a ruling).

### Q-D4 — Which stage seats “lock the door”?

- **Question:** Lock the door left Stage 2 on 2026-12-09 — which roadmap stage owns seating compute-only `books/` writes and writer list?
- **Why it matters:** Stage 7 portal/board prose and ROADMAP U7 still reference “locked door (stage 2)”; Stage 5 Overview still says “Stage 2 lock.”
- **Options:** New stage number; fold into Workshop Manager stage; align with old roadmap Stage 2 bullets without renaming stage id.
- **Suggested default:** None — record conflict only until Matthew names the stage.

### Q-D5 — agents.md method (t212u)

- **Question:** How should agents.md be delivered — on-page, per-job print, version-stamped copy, or other?
- **Why it matters:** Workshop on Matthew's Machine and builder workflow book depend on it; t212u is a request; S7-A15 leaves open.
- **Options:** Per t245u Prima mapping (compute-printed stamped copy per job); static file in repo; hybrid.
- **Suggested default:** None — t212u asked Matthew what Prima needs from him.

---

## Summary

| Stage | In one line | Seated? | Matthew words on cores | Biggest framing gaps |
|-------|-------------|---------|------------------------|----------------------|
| **6** | Tools on the log: menus → copy check → elevation + journal, preflight, export, handbacks, WF in Rust | No — passes parked | t268u:5 (Rust WF); R35 quotes on menus/copy check | K10; journal line shape; Q8 |
| **7** | Apps that project logs: strip, inbox, boards, portal, local shell; T9 + messages as pointers | No — passes parked | t259u 2.5 (status); t212u request (local Workshop) | QD56 packaging; QD06 naming/order; lock stage id |

**Files indexed:** `STAGE6-ASSUMPTIONS.md`, `STAGE6-CORE-LIST.md`, `stage6/QUESTIONS-FOR-PRIMA.md`, fourteen Stage 6 HTML cores; `STAGE7-ASSUMPTIONS.md`, `STAGE7-CORE-LIST.md`, `stage7/QUESTIONS-FOR-PRIMA.md`, eleven Stage 7 HTML cores (list counts NN triple as grouped entries).

Model: Cursor (designer)