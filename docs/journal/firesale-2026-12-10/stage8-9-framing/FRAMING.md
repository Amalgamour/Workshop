# Stage 8 and Stage 9 — framing survey (fire-sale)

**Date:** 2026-12-10  
**Author:** Cursor (designer), Prima fire-sale  
**Source read:** branch `cursor/stage2-cores-2026-12-09` @ `06a75717687a097686251e6c04cec28207bdae7b`  
**Scope:** Plain-words survey only. No core HTML edited. Framing first — not locks, guards, enforcement, art, or sound.

**Cross-cutting context (not on Stage 8/9 pages, but affects how to read them)**

- **Matthew, 2026-12-09 (t832u):** Stage 2 works toward the **Workshop Manager** (board, sign-in, wf connecting into it). **Lock the door** moved to a **later stage** (stage not named). Recorded in `docs/design/cores/stage2/Stage 2 Overview Core Design.html` (S2-D11, S2-D12) and `STAGE2-CORE-LIST.md`.
- **Stale wording check:** No Stage 8 or Stage 9 core page still says Stage 2 is “lock the door.”
- **Passes:** **S8-A2** and **S9-A2** — passes **parked** on design branch until Matthew unparks.
- **Status on all cores read:** “proposal, not seated” unless noted.

**Supporting lists (read, not edited):** `stage8/STAGE8-ASSUMPTIONS.md`, `stage8/STAGE8-CORE-LIST.md`, `stage8/QUESTIONS-FOR-PRIMA.md`; `stage9/STAGE9-ASSUMPTIONS.md`, `stage9/STAGE9-CORE-LIST.md`, `stage9/QUESTIONS-FOR-PRIMA.md`; `docs/design/cores/NIGHT-INDEX-2026-12-09.md`; `docs/design/ROADMAP-2026-11-18.md` §3 (Stages 8–9), §U7, conflicts **C10**.

---

## Stage 8 — The whole Workshop (`7000–7999`)

### What this stage is trying to do

Stage 8 is the roadmap stage **“The whole Workshop.”** At a high level it aims to:

1. **Run the full automated pass loop** — compute packs, prompts builders, routes checker handoff, files completed face 05 (roadmap “built” line; Matthew on automation direction).
2. **Hold honest multi-model geometry** — person and models sit **outside** the page; compute sits **inside** (Matthew, t262u).
3. **Resolve brands on every read** — no silent guessing of user meanings.
4. **Add U7 physical structure** — real desks, shelves, and books with checked addresses; inheritance down kernel → desk → shelf → book; seeded defaults and local changes in `0000-0009`; lessons promoted to shelf guidance after a trial.

The **unlock** named on the Overview is a **driving-game-shaped example** (~50 pages, one per piece) used as **lab fixture**, not Matthew’s final product book until he picks one (**S8-D4**, **S8-A5**).

Person-visible motion is expected to keep coming from **Stage 7 apps** (strip, inbox, board, portal); Stage 8 does not require a new app beyond the roadmap built line (**S8-A8**).

**Band map (decided on register core):** **S8-D3** — N0 `7000`, N4 `7400`, N7 `7700` inside `7000–7999` (`STAGE-PAGE-SPACES.md` §4). **S8-A1 (Prima):** Prime opens **N0 at 7000** first.

---

### Core pages — what each says it is for

| # | Core | Version (HTML) | Purpose in plain words |
|---|------|----------------|------------------------|
| 1 | Stage 8 Overview | v2 | Thousand map `7000–7999`; ties batch-2 cores + U7 adds; points to Stage 7 apps for where a person sees work; holds S8-D2 built plan and S8-D4 example unlock. |
| 2 | NN00 Register | v2 | Three NN00 registers at 7000 / 7400 / 7700 when bands open; framing the stage thousand. |
| 3 | NN01 Master | v5 | Masters at 7001 / 7401 / 7701 index cores per band; N0 index lists U7 specs and batch-2 cores. |
| 4 | Band Open | v3 | Discipline for opening 7000 then 7400 then 7700; specs before implementation packs; labs on example fixtures. |
| 5 | Compute Runs the Work | v2 | Frames compute-owned loop: pack → prompt → return/checker → file 05 close. |
| 6 | Several Models on One Page | v5 | Page geometry: compute inside hex faces 01–06; roles outside; several models may share one page through compute only. |
| 7 | Brands on Every Read | v2 | Brand lookup on every read path; kernel table + face 01 cards; compute-enforced resolution. |
| 8 | Desks, Shelves and Books | v3 | First U7 add: checked SeqAddr desk / shelf / book levels replacing label-only trial groupings. |
| 9 | Inheritance Down the Chain | v2 | Child books inherit working rules from parents; sibling decisions seed as **changeable defaults** with xlinks. |
| 10 | Seeded Defaults and Local Changes | v2 | Book area `0000-0009` for overrides; **C10 shape open** — shows roadmap proposed layout as proposal only. |
| 11 | Lessons Promoted to Shelf Guidance | v2 | After desk trial, lessons become shelf guidance for new books; **where** the shelf record lives is open. |
| 12 | Stage 8 Labs | v2 | N7 band `7700–7799`: Lab A driving-game fixture, Lab B inheritance seed, Lab C brands-on-read smoke. |

*Note:* `STAGE8-CORE-LIST.md` still lists NN01 as v2; the HTML header says **v5** — list not updated.

---

### Matthew’s recorded words (with source file)

| Topic | Verbatim or attributed quote | Recorded in |
|-------|------------------------------|-------------|
| Full automation / compute runs status and prompts | “Yes I agree… fully automated with compute doing status and prompting models to work… prompts between model and compute… forunning to that system.” (**t226u:9**, item 2) | `docs/review/DIRECTOR-WORDS-t226u.md:9` — cited on **Compute Runs the Work** |
| File completed 05 when model finishes | “That is right, when a model finishes it's work it pings the compute so the compute can file the completed 05.” (**t259u · 2.6**) | `docs/review/DIRECTOR-WORDS-t259u.md` — cited on **Compute Runs the Work** |
| Page geometry / several models | “The page is the what the compute sits in. person, model sit outside, sometimes multiple models can sit at this.” (**t262u**) | `docs/review/DIRECTOR-WORDS-t262u.md` — cited on **Several Models on One Page** |
| Driving-game unlock shape (example) | “If we build a driving game. We would break it into pages… Maybe it's 50 pages of work.” (answer 2, **t239u**) | `docs/review/DIRECTOR-WORDS-t239u.md` — cited on **Stage 8 Overview** (S8-D4) and labs via **S8-A5** |
| Sibling defaults on new book | “Other books' decisions start as defaults the new book can change” (**t306s1163**) | `docs/review/DIRECTOR-WORDS-t306s1163.md` — cited on **Inheritance Down the Chain** |

**Roadmap §3 “built” and U7 lines** on Overview and several cores (**S8-D2**, U7 bullets) compile Matthew quotes and roadmap text; where a core’s “Decided” card cites **ROADMAP §3** or **§U7** without a DIRECTOR-WORDS file, treat as **roadmap aggregation**, not a new verbatim line.

**Not Matthew-only on Decided cards:** REVIEW-18 hygiene: “Decided” sections should be Matthew or explicit ruling; items like **S8-D2** / **S8-D3** are **settled design references** (roadmap / page-space map) recorded on cores.

---

### Prima assumptions and proposals (not Director rulings)

From `STAGE8-ASSUMPTIONS.md` and cores:

| Id | Assumption |
|----|------------|
| S8-A1 | Open N0 at 7000 first |
| S8-A2 | Passes parked |
| S8-A3 | Example desk `90.50.10` |
| S8-A4 | **One desk per kind of work**, inheriting kernel — **Prima proposal** (NN01, Overview pointer) |
| S8-A5 | Driving-game ~50 pages = **example/lab fixture** until Matthew picks real book |
| S8-A6 | Design **every read path** for brands; **seating order** open for Matthew |
| S8-A7 | t226u:9 line mapping to DIRECTOR-WORDS line 9 |
| S8-A8 | Overview may point to Stage 7 apps; no extra app beyond roadmap built line |
| S8-A9 | **C10** shape **not settled** — show roadmap **proposed** answer only |
| S8-A10 | Lesson promotion **face/file open**; lesson keeps why + xlink; shelf record location not decided |

**Other proposals on cores:** **C8** (which sibling default to show — ROADMAP proposal) on Inheritance; **C10 proposed shape** on Seeded Defaults; **t245u** “big issues only” on Overview (**ROADMAP needs**, not a decided card); brands spec alignment seating order open on Brands core.

**Roadmap Prima proposal (not repeated as Matthew words):** “one desk per kind of work, all inheriting from the kernel” — `ROADMAP-2026-11-18.md` Stage 8 built bullet; aligned with **S8-A4**.

---

### Gaps that stop a reader seeing the framing

1. **C10 / Q30 (`0000-0009`)** — Core shows R7/R10/R21 and a **proposed** C10 layout, but Matthew has not picked option A vs C; design explicitly must not plan his pickup tonight (QUESTIONS-FOR-PRIMA, NIGHT-INDEX).
2. **Shelf guidance record location** after lesson promotion — open proposal (**S8-A10**); Lessons core does not pick face vs file.
3. **Brands seating order** — must design all read paths but which path seats first is open (**S8-A6**).
4. **Driving-game vs Stage 9 game** — Stage 8 Lab A uses a driving-game **example**; Stage 9 uses **`game-fixture-01`**; Matthew Picks says Stage 8 fixture is “unrelated example” — reader must not merge the two celebrations.
5. **Band-open screens on Stage 8** — example `wf` text says “Open Stage 8 N0 at 7000” with “drafted” success; Stage 9 policy (**S9-A5**) forbids band-open **fiction** on screens. Stage 8 does not carry the same REVIEW-15 “framing only, band not opened” label Stage 9 has — cross-stage reader may think bands are already open on 8.
6. **NN01 version** in `STAGE8-CORE-LIST.md` lags HTML (v2 vs v5).
7. **Person escalation** — t245u:8 appears in steps on Several Models and roadmap “needs”; Overview holds t245u as **proposal** card, not Decided — when person must step in for “big issues” is stated but not ruling-backed on the Overview Decided list.

---

### Questions already open (from QUESTIONS-FOR-PRIMA and NIGHT-INDEX)

1. **Matthew C10 / Q30** — morning report only; do not plan Matthew pickup (Prima 2026-12-09).
2. **Shelf guidance record** — location stays open (proposal); no trial hint.
3. **Unpark passes** — when Matthew unparks seated passes (cross-stage).
4. **REVIEW-16** (Stage 9 list) — checker re-read Several Models v5 viewBox + routing (hygiene on review branch).

---

## Stage 9 — Celebration: we build a game together (`8000–8999`)

### What this stage is trying to do

Stage 9 is **celebration**: after Workshop succeeds, the **whole team builds a game on Workshop pages**, and **every bot gives input** (Matthew, **t288u**). The game is also **built on seqaddr** (**t290u**).

**Built (roadmap / cores):** a **game book** — one page per piece with its own passes; bots add ideas through the compute’s **Stage 5 message log**, not side channels (**S9-A4**).

**Unlock:** celebration plus proof that Workshop can hold something people enjoy.

**Seating blocker (not design blocker):** Matthew must **pick the game** and write the **concept on face 04** before **seating**; design HTML may proceed (**S9-A3**, Matthew Picks core).

**Framing-only policy:** NN00 / NN01 / Band Open at **8000 / 8400 / 8700** are **design pages**; **bands not opened**, no band-open fiction on screens (**S9-A5**, REVIEW-15/17).

**Fixture:** labeled example **`game-fixture-01`** on desk **`90.50.10`** (**S9-A6**); face 04 empty until Matthew.

**Ledger game idea (**t289u**):** recorded verbatim as **candidate only** — not default concept until face 04 (**S9-A7**).

**Bench when seated:** reuse roadmap stage measures (first-try rate, passes per goal, etc.) — **no separate celebration scorecard** (**S9-A8**, proposal on Overview + Labs).

---

### Core pages — what each says it is for

| # | Core | Version (HTML) | Purpose in plain words |
|---|------|----------------|------------------------|
| 1 | Stage 9 Overview | v3 | Celebration goal; thousand `8000–8999`; roadmap quotes t288u/t289u/t290u; built/unlock/needs; bench pointer; links to other cores. |
| 2 | Game Book | v4 | One page per game piece with passes; fixture book until face 04; fractal book shape like Stage 8 lab **example**, but separate fixture name. |
| 3 | Every Bot Gives Input | v4 | All bots post ideas through compute → Stage 5 log on fixture; no off-log channels. |
| 4 | Matthew Picks the Game | v3 | Seating waits on face 04 concept; t289u shown as candidate text only. |
| 5 | NN00 Register | v2 | Registers at 8000 / 8400 / 8700 — framing only. |
| 6 | NN01 Master | v2 | Masters 8001 / 8401 / 8701 index celebration pages; 8401 for future build packs when unparked. |
| 7 | Band Open | v4 | Order 8000 → 8400 → 8700 on **design pages only**; open bands only when Matthew unparks. |
| 8 | Stage 9 Labs | v2 | N7 `8700–8799`: Lab A bot idea, Lab B game page, Lab C team read; design records only. |

---

### Matthew’s recorded words (with source file)

| Topic | Quote | Recorded in |
|-------|-------|-------------|
| Celebration / team input | “Let the team know when we succeed we'll build a game. They all get input. The more we grow the more fun we can have.” (**t288u**) | `ROADMAP-2026-11-18.md` §3 Stage 9 — cited on **Stage 9 Overview**, **Every Bot Gives Input** |
| Ledger game (candidate) | “Next week I'll share with you the ledger based game idea I have.” (**t289u**) | `ROADMAP-2026-11-18.md` §3 — cited on **Overview**, **Matthew Picks** (not default per **S9-A7**) |
| seqaddr | “It's also build on seqaddr.” (**t290u**) | `ROADMAP-2026-11-18.md` §3 — cited on **Overview** |

**Indirect Matthew (Stage 5 family):** Every Bot cites Matthew’s hold-system honesty from **t288u family** on Stage 5 Overview — paraphrase on core, not a new verbatim block on Stage 9 HTML.

**Needs (roadmap, not a quote card):** “Matthew picks the game and writes its concept on face 04” — `ROADMAP-2026-11-18.md` §3; restated on Overview and Matthew Picks.

---

### Prima assumptions and proposals

| Id | Assumption |
|----|------------|
| S9-A1 | Space `8000–8999` from STAGE-PAGE-SPACES §4 row 9 |
| S9-A2 | Passes parked |
| S9-A3 | Matthew picks game + face 04 before **seating** |
| S9-A4 | Bot input via Stage 5 message log only |
| S9-A5 | Draft NN00/NN01/Band Open — **framing only**; no band-open fiction |
| S9-A6 | Fixture `game-fixture-01` @ `90.50.10` on screens |
| S9-A7 | t289u **candidate only** until face 04 |
| S9-A8 | Celebration bench = roadmap stage measures — **proposal** |

**Prima answers (QUESTIONS-FOR-PRIMA):** deepen with fixture without game theme; no bench section on Game Book; short pass on NN00 / Matthew Picks OK; face 04 stays empty.

**Open dependency (not Stage 9 assumption):** grants shape still TBD from Stage 5 (**S5-A7**) — noted on Every Bot.

---

### Gaps that stop a reader seeing the framing

1. **Face 04 empty** — correct by policy, but a reader landing on Game Book sees structure without **what game** until Matthew writes concept.
2. **t289u vs face 04** — candidate quote visible; easy to mistake for chosen theme unless reader sees **S9-A7** / Matthew Picks.
3. **Two example books** — Stage 8 driving-game lab vs `game-fixture-01`; only Matthew Picks explicitly says they are unrelated; Overview does not repeat that distinction.
4. **Band Open depth** — QUESTIONS-FOR-PRIMA still asks if Band Open v2 was thin; on branch HTML is **v4** — reader checking only the open question file may think gap remains.
5. **Grants (Stage 5)** — Every Bot depends on log-only input but grant shape open upstream.
6. **Celebration bench** — S9-A8 is proposal only; no Matthew confirmation that celebration should use the same bench bar as other stages.

---

### Questions already open

From `stage9/QUESTIONS-FOR-PRIMA.md` and NIGHT-INDEX:

1. **Stage 9 thin pages** — deepen Band Open in a future pass or OK for framing-only? (Band Open is now v4 on branch; question text may be stale.)
2. **REVIEW-16** — Several Models v5 diagram hygiene (Stage 8 core, listed under Stage 9 questions file).
3. **Matthew:** write face 04 concept; unpark celebration passes; confirm game choice (t289u remains candidate until seated).
4. **Grants shape (Stage 5)** — affects bot input story.

---

## Cross-check against rulings and recorded decisions

| Ruling / decision | Stage 8 treatment | Stage 9 treatment | Conflict? |
|-------------------|-------------------|-------------------|-----------|
| **Matthew 2026-12-09:** Stage 2 → Workshop Manager; lock the door later | Not referenced on S8/S9 pages (no stale Stage 2 lock wording) | Same | None on S8/S9 |
| **S8-D2** built plan (roadmap §3) | On Overview, Compute, Several Models, Brands | N/A | None |
| **S8-D3** §4 map 7000/7400/7700 | NN00 Decided | N/A | None |
| **S8-D4** example unlock (t239u) | Overview Decided; Labs **S8-A5** | Game Book points to Stage 8 Lab A **shape** only | Fixtures **different labels** by design |
| **U7 Stage 8 adds** | Desks, Inheritance, Seeded, Lessons | Stage 9 **builds on** seqaddr (t290u); uses desk/book from U7 world | Stage 9 assumes U7 exists; does not re-spec U7 |
| **R7, R10, R21** | Seeded Defaults cites; R21 = no override pages during Workshop app build | Not re-litigated | None |
| **C10 / Q30** | Open; proposal shown (**S8-A9**) | N/A | Awaiting Matthew |
| **t306s1163** sibling defaults | Inheritance Decided | N/A | Supersedes older Prima “reference only” note on Inheritance core |
| **S9-A5** framing only, bands closed | Stage 8 Band Open screens read like N0 “open” workflow | Stage 9 screens say “framing only · band not opened” | **Presentation policy differs** — not a ruling conflict; reader should know 8 vs 9 screen conventions |
| **REVIEW-18** Decided = Matthew-only | S8-D2/D3/D4 mix roadmap + Matthew quotes | Stage 9 “S9-built” on Game Book is roadmap | Hygiene: some “Decided” cards are roadmap built lines |

**Do not override:** C10 shape, face 04 game concept, unpark timing, t289u as non-default — all left open as recorded.

---

## Summary for Director / Prima

**Stage 8** frames the **whole Workshop**: automated compute loop, multi-model page geometry, brands on every read, and **U7** desk/shelf/book structure with inheritance and local-change area — plus **N7 labs** on a **driving-game example** that is explicitly not Matthew’s final book. Main waits: **C10/Q30**, **shelf guidance record**, **brands seating order**, **unpark**.

**Stage 9** frames **celebration**: team-built **game book** on Workshop pages, **every bot** on the Stage 5 log, **fixture** until **face 04** concept; **bands stay closed** on design branch. Main waits: **face 04**, **game choice** (t289u candidate), **unpark**, optional **bench** confirmation.

**Stale wording:** None in Stage 8/9 re Stage 2 lock the door.

**List drift:** `STAGE8-CORE-LIST.md` NN01 version; Stage 9 QUESTIONS item on thin Band Open vs current v4.

---

## New Director questions (parked — not decided)

### Q1 — Stage 8 example `wf` screens vs Stage 9 “no band-open fiction”

**Question:** Should Stage 8 design pages adopt the same screen convention as Stage 9 (always label band actions as “framing only / band not opened”), or is Stage 8 allowed to keep “Open N0 at 7000 → drafted” example text?

**Why it matters:** A reader comparing stages may think Stage 8 bands are operationally open while Stage 9 bands are explicitly closed on the same branch.

**Options:**

- A. Align Stage 8 screens to Stage 9 convention (framing-only labels) in a future pass — **not this fire-sale** unless Matthew asks.
- B. Keep Stage 8 as-is; document the convention difference only (this survey).
- C. Matthew sets one rule for all stages ≥6.

**Suggested default:** B — record the difference; do not edit cores in this fire-sale.

---

### Q2 — Celebration bench (S9-A8)

**Question:** When Stage 9 seats, should celebration use the **same roadmap bench measures** as other stages with **no separate scorecard**?

**Why it matters:** Labs and Overview already state S9-A8 as proposal; seating without a ruling leaves observers unsure how to score “success.”

**Options:**

- A. Same bench as §3 “How every stage is built and measured” — no celebration-specific scorecard.
- B. Celebration gets a short supplemental metric set (still logged on page log).
- C. Bench deferred until face 04 concept exists.

**Suggested default:** A — matches current proposal (**S9-A8**) pending Matthew’s yes.

---

*End of framing survey.*