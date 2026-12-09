# Stage 1 finish plan — page sets for sub-leads

Each **page set** is sized for one Cursor sub-lead run (~3–8 builder passes). Authority: **D156** (sub-lead completes inside the grant; Prime signoff/close only), **D153** (grant is a page set), **D157–D159** (typo notes, issue lock, check tiers). **Prime-only:** `close`, `publish-pack`, `unclaim` (D160). **Issue before claim** on pin `f8ae3863`.

**Do not schedule:** Codex-2 active **0424** / **0427** branches (see STAGE1-MAP).

### Compliance with D150–D161 (loop 3 check)

| Decision | Planner rule for every assignable set |
| --- | --- |
| **D156** | Sub-lead runs draft/pack/issue/publish-pack **inside grant**; independent checker; **only Prima** signoff + `close`. Set report is the single return to Prima. |
| **D153** | Each assignment lists explicit page addresses; no silent second pages. |
| **D157** | Non-blocking pack typo: note item # in return; blocking typo: return and request **new** pass (no in-place re-pack). |
| **D158** | One `--session issue` lock per issue sequence; teach builders. |
| **D159** | Pick **light** vs **full** check per pack; code under `tests/` → **full** only. |
| **D160** | Stuck claim: Prima may `unclaim` with logged why (Prime-only). |
| **D161** | Build from `workflow` @ **f8ae3863**; `wf issue` before `wf claim` on new packs. |
| **D152** | Board copy: **claimed by** / **lock held by** — satisfied by S1-SET-03, not re-done in other sets. |

**G1–G7 coverage:** G1→S1-SET-01; G2→S1-SET-17/18; G3→S1-SET-03 (+S1-SET-02); G4→S1-SET-05 (+0498 in SET-17); G5→S1-SET-13; G6→S1-SET-16; G7→S1-SET-03/04 (Codex, in flight). **Stage-plan “all pages passed”** extras: S1-SET-06–12, 15, 19 unless Matthew holds Stage 1 to D131 goals only (see OPEN-QUESTIONS).

---

## Page sets (ordered)

### S1-SET-01 — G1: Prime-only close and publish (wf pin `f8ae3863`)

| Field | Content |
| --- | --- |
| **Pages** | 90.50.10.0423 (`05.08` issued) |
| **Why now** | Unblocks **G1** and MVP criterion 9; enforcement exists in wf (REVIEW.md) but needs a **passed** close on record. |
| **Goals / MVP** | Face 01: only Prime may `close` / `publish-pack` — tests in `tests/page_close_who.rs` (see `BUILDER-BOARD.md`). |
| **Read first** | `docs/plan/cursor-wf-build/REVIEW.md` (workflow tip); `pages/90.50.10.0423/05.08/PACK.md` on `packs`; D156, D161; `docs/plan/BUILDER-BOARD.md` |
| **Sub-lead thinks about** | Builder runs from pin `f8ae3863`; **`wf issue` before `wf claim`**; refuse paths; checker **not** the builder (D159 full tier); record full test output **twice** for G1(b). |
| **Done when** | 0423.05.08 closed **passed**; checker pass on same wf binary; note in set report: lib count + `--test wf` count ×2 green. |
| **Risk** | Issued pack stale vs pin — retarget start if `pack` warns stale pin. |
| **Size** | ~1 pass + verification (~2–4 h builder) |
| **Depends on** | None (parallel to Codex 0424 **except** shared Grok builders) |
| **Parallel** | With S1-SET-04 if different builders |

### S1-SET-02 — Issued board/guard packs (Nov 30 queue)

| Field | Content |
| --- | --- |
| **Pages** | 0404 (`05.06`), 0408 (`05.05`) |
| **Why now** | Already issued on `packs`; finishes visible **G3** board polish started after 0424.05.02. |
| **Goals / MVP** | Face 01 on each page (guard assert; withdrawn column) — not full original 0404 design-review MVP. |
| **Read first** | `packs` face 01 + `05.06` / `05.05` PACK.md; `docs/plan/BUILDER-BOARD.md`; closed 0424 log |
| **Sub-lead thinks about** | Start from closed 0424 tip lineage; D157 if pack typo non-blocking. |
| **Done when** | Both passes closed passed; board tests named in packs green. |
| **Risk** | Scope creep into 0404 t416u MVP — keep to face 01 Done-when only. |
| **Size** | 2 passes |
| **Depends on** | 0424.05.02 closed (done) |
| **Parallel** | S1-SET-01 |

### S1-SET-03 — 0424 relabel track (reserved — Codex-2 in flight)

| Field | Content |
| --- | --- |
| **Pages** | 90.50.10.0424 (`05.03` at check) |
| **Why now** | **G3** + D152; already owned by Codex-2 (D134, D147). |
| **Action for Prima** | No new sub-lead; wait for Codex-2; then Prime signoff/close per D156. |
| **Done when** | 05.03 closed passed; book board shows **claimed by** / **lock held by**. |

### S1-SET-04 — 0427 punch clock (reserved — Codex-2 in flight)

| Field | Content |
| --- | --- |
| **Pages** | 90.50.10.0427 |
| **Why now** | Shop visibility (BUILDER-BOARD); D150 design owner Codex-2. |
| **Action for Prima** | Wait for `codex-2/0427-01`; then assign **build** set (S1-SET-18) after packs reviewed. |

### S1-SET-05 — G4: Core seated-05 (0418)

| Field | Content |
| --- | --- |
| **Pages** | 90.50.10.0418 |
| **Why now** | First **seated-05** in compute core; prerequisite for G4 on 0498. |
| **Goals / MVP** | Face 01: seated body on face 05 in seqaddr-core; trial `tests/lab_0418.rs`. |
| **Read first** | `pages/90.50.10.0418/01.md`; M5/X6 board notes in STAGE1-STATUS; D130 template |
| **Sub-lead thinks about** | Held pack `05.01` — withdraw/repack if start predates pin; lab trial after return. |
| **Done when** | Page closed **passed**; lab trial passes on checker box. |
| **Risk** | Overlap with 0421 (wf seated-05) — stay in core crate grant only. |
| **Size** | 3–5 passes |
| **Depends on** | Pin stable; 0424 board baseline |
| **Parallel** | After S1-SET-01 started |

### S1-SET-06 — 0425 book Prime page

| Field | Content |
| --- | --- |
| **Pages** | 90.50.10.0425 |
| **Why now** | Records book Prime on `90.50.10.0000`; unlocks overrides and 0423 live enforcement. |
| **Goals / MVP** | **MVP missing** — draft only today; sub-lead must write face 01 Done-when before pack. |
| **Read first** | `SUB-LEADS.md`; `docs/plan/STAGE1-STATUS` §5 M1; 0423 design draft |
| **Done when** | Page init + first pass closed passed; face 00 records Prime. |
| **Size** | 2–4 passes |
| **Depends on** | 0424 closed; Matthew M1 if set-prime needed |
| **Parallel** | With S1-SET-05 |

### S1-SET-07 — 0426 split wf (golden then move)

| Field | Content |
| --- | --- |
| **Pages** | 90.50.10.0426 |
| **Why now** | Long-term maintainability; was blocked on 0424 + M1. |
| **Goals / MVP** | Face 01: split kernel/commands, no behaviour change. |
| **Read first** | STAGE1-STATUS DW4; withdrawn `05.01` on `packs` |
| **Done when** | Golden 05.02 closed passed; move pass recorded. |
| **Size** | 4–6 passes |
| **Depends on** | S1-SET-03 done; M1 |
| **Parallel** | No — touches wf tree heavily |

### S1-SET-08 — Loop bucket: 0404 design review (true MVP)

| Field | Content |
| --- | --- |
| **Pages** | 90.50.10.0404 |
| **Why now** | Stage loop first job (t402u); blocks honest 0498 need for 0404. |
| **Goals / MVP** | STAGE-PLAN §11.3: v4 return template; refusal without `design review:` line. |
| **Read first** | STAGE-PLAN §4 0404; `tests/lab_0404.rs` expectation on 0701 |
| **Done when** | New pass closed passed **including** lab trial; template v4 in use. |
| **Size** | 3–4 passes |
| **Depends on** | 0701 harness; S1-SET-02 done (avoid conflicting 0404 work) |
| **Parallel** | 0407/0408 sets if cmd.rs queue respected |

### S1-SET-09 — Automate: 0407 door contents + lab

| Field | Content |
| --- | --- |
| **Pages** | 0407, 0701 (trial `lab_0407`) |
| **Why now** | Band door truth; failed 05.01 with carried lab. |
| **Done when** | 0407 closed **passed**; `tests/lab_0407.rs` passes. |
| **Size** | 2–3 passes |
| **Depends on** | 0403; 0701 |
| **Parallel** | Wave with 0408 withdraw core (S1-SET-10) after 0404 |

### S1-SET-10 — Automate: 0408 withdraw + 0409 retire

| Field | Content |
| --- | --- |
| **Pages** | 0408, 0409 (init) |
| **Why now** | Withdraw MVP + retire; stage plan waves 4–7. |
| **Goals / MVP** | STAGE-PLAN §10.2 for each; Q1 on 0409 scope. |
| **Done when** | Both pages closed passed with lab trials. |
| **Size** | 5–7 passes |
| **Depends on** | 0406 or hand links until tool lands |
| **Parallel** | Single cmd.rs queue — **serial** |

### S1-SET-11 — 0406 needs links (both ways)

| Field | Content |
| --- | --- |
| **Pages** | 0406 |
| **Why now** | Stops hand-written face 08 drift; needed for 0498. |
| **Done when** | Lab trial passes; verify catches one-way links. |
| **Size** | 3–4 passes |
| **Depends on** | 0404 closed; cmd.rs free |

### S1-SET-12 — Runner + grant pages (0411, 0412)

| Field | Content |
| --- | --- |
| **Pages** | 0411, 0412 |
| **Why now** | t424 Q1/Q8 seated in wf. |
| **Done when** | Both closed passed; trials pass. |
| **Size** | 4–6 passes |
| **Depends on** | cmd.rs queue after 0409/0406 |

### S1-SET-13 — G5: 0413 work-order view

| Field | Content |
| --- | --- |
| **Pages** | 0413 |
| **Why now** | **G5**; Matthew visibility into pass history. |
| **Goals / MVP** | STAGE-PLAN §14: read-only `WORK-ORDER.md` from log. |
| **Done when** | Closed passed; `tests/lab_0413.rs` passes; demo pass id `0498.05.02` works after 0498 exists. |
| **Size** | 2–3 passes |
| **Depends on** | render.rs free; 0701 |

### S1-SET-14 — 0414 builder name in pack

| Field | Content |
| --- | --- |
| **Pages** | 0414 |
| **Why now** | t439u; reduces hand-edited prompts. |
| **Done when** | Closed passed; wrong-name claim elevates. |
| **Size** | 2–3 passes |
| **Depends on** | 0404 template v4 (S1-SET-08) |

### S1-SET-15 — Platform: 0416 Windows e2e + 0701 lab

| Field | Content |
| --- | --- |
| **Pages** | 0416, 0701 |
| **Why now** | Windows builder path; closes failed 05.01 carries. |
| **Done when** | `cargo test --test wf` green on Windows **and** Linux proof recorded. |
| **Size** | 2–4 passes |
| **Depends on** | 0415 passed (done) |

### S1-SET-16 — G6: Pack and return templates (design + seat)

| Field | Content |
| --- | --- |
| **Pages** | (no wf page yet — Prima drafts book `00.00.02` slice) + seeds for 0498 |
| **Why now** | **G6**; checker compares 0498 pack/return to templates. |
| **Goals / MVP** | Two templates with field/check pairs on face 02. |
| **Done when** | Template docs seated; checker sign-off that 0498 pack matches. |
| **Size** | 2–3 passes (design-heavy) |
| **Depends on** | None early; gates 0498 pack |
| **Parallel** | Yes — design track |

### S1-SET-17 — G2: 0498 initialization and first packs

| Field | Content |
| --- | --- |
| **Pages** | 0498 |
| **Why now** | Integration page; **G2** target. |
| **Goals / MVP** | MVP-GOAL-PROPOSAL §4 (11 lines); face 01 **MVP missing** until written. |
| **Read first** | MVP §4; STAGE-PLAN §10.3; D130 seated-05 |
| **Done when** | Faces drafted; first real pack seated with D130; ready for walkthrough set. |
| **Size** | 3–5 passes |
| **Depends on** | G1 partial; G3; most automate pages |

### S1-SET-18 — G2: 0498 walkthrough execution

| Field | Content |
| --- | --- |
| **Pages** | 0498 (+ evidence files) |
| **Why now** | Stage done-when; Matthew go (criterion 11). |
| **Done when** | Section 4 evidence captured; Matthew go/hold/redo recorded. |
| **Size** | 1–2 passes + Matthew run |
| **Depends on** | S1-SET-17; S1-SET-01–14 materially complete |

### S1-SET-19 — 0422 worker reports (Claude track)

| Field | Content |
| --- | --- |
| **Pages** | 0422 |
| **Why now** | Automation; **not** MVP blocker (G8). |
| **Done when** | Prima accepts or defers post-0498. |
| **Size** | 3–6 passes |
| **Parallel** | After 0498 or parallel if capacity |

### S1-SET-20 — 0427 build (post-Codex design)

| Field | Content |
| --- | --- |
| **Pages** | 0427 (`05.02+`) |
| **Why now** | Operational board + punch clock after design approved. |
| **Depends on** | S1-SET-04 complete |

---

## Critical path to “Stage 1 done” (G1–G7 + 0498)

```mermaid
graph TD
  PIN[workflow pin f8ae3863 D161]
  G1[S1-SET-01 0423.05.08 G1]
  G3[S1-SET-03 0424 Codex-2 G3]
  G3B[S1-SET-02 board packs]
  G4[S1-SET-05 0418 G4]
  LOOP[S1-SET-08..14 automate pages]
  G6[S1-SET-16 templates G6]
  G5[S1-SET-13 0413 G5]
  G2A[S1-SET-17 0498 init G2]
  G2B[S1-SET-18 0498 walk Matthew]
  G7[G7 Codex track closes]
  PIN --> G1
  PIN --> G3
  G3 --> G3B
  G1 --> LOOP
  G3 --> G4
  LOOP --> G5
  G4 --> G6
  G5 --> G2A
  G6 --> G2A
  G2A --> G2B
  G3 --> G7
```

**Narrative:** Land **G1** proof (0423.05.08 + test counts) while **Codex-2** finishes **G3/G7** on 0424/0427. Close **0418 (G4)** and **automation wave** (0404–0414) with **0701** trials. Seat **G6** templates; init **0498**; run MVP §4 walkthrough (**G2**). **Stage plan** “all pages passed” may require additional route pages (0417, 0420–0421, 0426) — schedule after critical path unless Matthew narrows scope to G1–G7 only (D131).

---

## Set count

**20** page sets defined; **2** reserved (in-flight Codex); **18** assignable to sub-leads.

Model: Cursor (planner)