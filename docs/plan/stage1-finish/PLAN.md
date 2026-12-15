# Stage 1 finish plan — page sets for sub-leads

**Director steer (t813u):** Finish **one complete loop** end to end first — the **framing**. Guards, Prime-only close proof, refusal tests, and lock hardening are **later** (“locks on the doors after the framing”). Do not overwork.

Each **page set** is sized for one Cursor sub-lead run (~3–8 builder passes). Authority: **D156** (sub-lead completes inside the grant; Prime signoff/close only), **D153** (grant is a page set), **D157–D159** (typo notes, issue lock, check tiers). **Prime-only:** `close`, `publish-pack`, `unclaim` (D160). **Issue before claim** on pin `f8ae3863`.

**Do not schedule:** Codex-2 active **0424** / **0427** branches (see STAGE1-MAP).

---

## What “one complete loop” means (Stage 1 framing)

In plain words: **one real work page** goes from **goal on face 01** through **today’s wf** — draft → pack → publish-pack → issue → claim → build → return → **check by another view** → **Prime signoff** → **close** — with **handoffs in the log**, and while that runs Matthew can see **who holds what** on the **book board** (**G3**, page 0424) and **who is on the clock** locally (**0427**, when built). The loop is **proven on page 0498** against **MVP section 4** and Matthew’s go (**G2**, **D131**).

Sources: `docs/plan/STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md` (G2, G3, G5–G7); `docs/plan/MVP-GOAL-PROPOSAL.md` §4 (criteria 1–8, 11 for the first loop); **D131** (Stage 1 = seven goals); **D156** (sub-lead works inside grant; Prime closes). **Not** required for this framing pass: **G1** enforcement proofs (Prime-only close tests, full-suite counts), one-worker lock enforcement (**0423.05.08**), or board **guard** micro-passes — those are **LATER** hardening.

Smallest shop pieces for the framing loop:

| Piece | Why it is framing |
| --- | --- |
| **0498** faces + first seated pack (**G2**, **G4** with D130) | The tie-together page that demonstrates the loop |
| **G6** two templates | Shape of a real pack/return before 0498 pack is judged |
| **0424** book board (**G3**) | “Holder, step, next” visible during the run |
| **0427** punch clock (after Codex design) | Who is working — Matthew’s shop view |
| **0413** work-order view (**G5**) | Read-only history for one pass id |
| **0404** design-review line (when needed) | A honest return in the loop, not a guard assert |

---

## Set order: FRAMING first, then LATER

| Order | Set | Track | One line why |
| --- | --- | --- | --- |
| 1 | S1-SET-16 | **DONE** | **G6** templates for first pack — closed with SET-17 (Prima 2026-12-09 11:02 CST) |
| 2 | S1-SET-17 | **DONE** | **0498.05.01** closed **passed** on `packs` @ **e4ff150**; report PR **#13**; check PR **#14** (`cursor/check-s1-framing-01-2026-12-09` CHECK.md). First framing loop closed. |
| 3 | S1-SET-03 | **FRAMING** | Finish **0424** board labels (**G3**); Codex-2 in flight |
| 4 | S1-SET-20 | **FRAMING** | Build **0427** after Codex design — shop clock |
| 5 | S1-SET-08 | **FRAMING** | Return carries `design review:` when the walkthrough needs v4 |
| 6 | S1-SET-13 | **DONE** | **0413.05.02** closed passed on `packs` **0dc4f13** with **0498.05.02** (PR **#15** / **#16**); **G5** |
| 7 | S1-SET-05 | **FRAMING** | Seated-05 in core when 0498 pack needs it (**G4**) |
| 8 | S1-SET-18 | **FRAMING** | **05.11** closed @ **7b214599** (check PR **#33**); crit **9** proven (scoped); **0498** §4 evidence complete except **6**/**11** |
| 9 | S1-SET-21 | **FRAMING (ready)** | Crit **10**: **90.50.10.0405** — Cursor cloud agent setup SOP (**NEXT.md**) |
| — | S1-SET-04 | **FRAMING** | Reserved: Codex-2 owns **0427** design (D150) |
| 9 | S1-SET-01 | **LATER** | **Deferred** — Prime-only close proof (**G1** enforcement); first framing loop is done |
| 10+ | S1-SET-06,07,09–12,14,15,19 | **LATER** | Book Prime, split wf, automate route, builder-name enforcement, Windows parity, 0422 |
| — | **S1-LATER-A** | **LATER** | wf: sealed remote URL must never embed credentials; Cursor recipe: `GIT_CONFIG_GLOBAL=/dev/null` `GIT_CONFIG_SYSTEM=/dev/null` around wf until fixed in code |
| — | **S1-LATER-B** | **LATER** | **F2:** seat sub-lead face **06** writes in wf (**D156**); behaviour allowed now, tool enforcement pending |
| — | **S1-LATER-C** | **LATER** | Pack template carries **wf pin** field and **full face 01 done-when** in pack body (framing trial gaps) |
| — | **S1-LATER-D** | **LATER** | **F3** lowercase `prima` in `assign-set`; **F5** `repo: .` as recipe doc lines (not framing) |
| — | S1-SET-02 | **DONE** | **0404.05.06**, **0408.05.05** closed on `packs` **2087d7c**; check PR **#19** (LATER hardening, complete) |
| — | **S1-LATER-E** | **LATER** | Code-page pack **start** must be **workflow pin**, not `packs` tip (**0413.05.01** withdrawn for wrong start) |
| — | **S1-LATER-F** | **LATER** | **0413** pack `checks:` `cargo test --test wf work_order` ran **0 tests** — need non-vacuous guard on checks lines |
| — | **S1-LATER-G** | **LATER** | Full wf suite @ **16d338eb**: 1 timing fail (`draft_refuses_a_99th_pass` > 10s on Cursor VM) |
| — | **S1-LATER-H** | **LATER** | Face **00** person mismatch: **matthew** on **0413**, **mat** on **0498** — normalize |
| — | **S1-LATER-I** | **LATER** | wf must refuse or flag non-person actor logging as person (checker **release** as **mat** @ seq **73** on **0498**); builder **auto-release face 05** on return |
| — | **S1-LATER-J** | **LATER** | **0423** band-door **assign-set** cleanup (leftover from earlier set; not blocking framing) |
| — | **S1-LATER-K** | **LATER** | Evidence hygiene from **05.05–05.08**: no snapshot inside search scope; no transcript that cites its own return SHA; use **live named-record** pack `checks:`; **`WF-CHAIN.md` on report branch after return**; pathspec excludes evidence artifacts; **step-5 gate** (builder stops at **return**, return SHA on **origin** before check). Sub-lead **never** logs check / signoff / close (hard rule in Cursor prompts). |

**Stage 1 done (ruled):** **G1–G7 + 0498 §4** per **D131** (not every stage-plan page). Route extras trail after the framing loop unless Matthew reopens scope.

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

**G1–G7 coverage (framing vs later):** G2/G4→SET-17/18; G3→SET-03; G5→SET-13; G6→SET-16; G7→SET-03/04; **G1→SET-01 (LATER)**. SET-02 is **G3 polish** but **LATER** hardening.

---

## Set detail (framing sets listed first in table above)

## Later / deferred sets

### S1-SET-01 — G1: Prime-only close and publish (wf pin `f8ae3863`) — **DEFERRED**

| Field | Content |
| --- | --- |
| **Pages** | 90.50.10.0423 (`05.08` issued) |
| **Track** | **LATER** — enforcement / “locks on the door”; **not** framing (t813u). |
| **Why now** | After one loop works on **0498**; then prove **G1(a)** and MVP criterion 9 on record. |
| **Goals / MVP** | Face 01: only Prime may `close` / `publish-pack` — tests in `tests/page_close_who.rs` (see `BUILDER-BOARD.md`). |
| **Read first** | `docs/plan/cursor-wf-build/REVIEW.md` (workflow tip); `pages/90.50.10.0423/05.08/PACK.md` on `packs`; D156, D161; `docs/plan/BUILDER-BOARD.md` |
| **Sub-lead thinks about** | Builder runs from pin `f8ae3863`; **`wf issue` before `wf claim`**; refuse paths; checker **not** the builder (D159 full tier); record full test output **twice** for G1(b). |
| **Done when** | 0423.05.08 closed **passed**; checker pass on same wf binary; note in set report: lib count + `--test wf` count ×2 green. |
| **Risk** | Issued pack stale vs pin — retarget start if `pack` warns stale pin. |
| **Size** | ~1 pass + verification (~2–4 h builder) |
| **Depends on** | Framing loop on **0498** complete |
| **Parallel** | No |

### S1-SET-02 — Issued board/guard packs — **DONE**

| Field | Content |
| --- | --- |
| **Track** | **LATER** (complete) — board hardening, not framing-first. |
| **Proof** | `packs` **2087d7c**; **0404.05.06** + **0408.05.05** closed passed; check PR **#19**. |

### S1-SET-03 — 0424 relabel track (reserved — Codex-2 in flight)

| Field | Content |
| --- | --- |
| **Track** | **FRAMING** — book board for the loop (**G3**). |
| **Pages** | 90.50.10.0424 (`05.03` at check) |
| **Why now** | **G3** + D152; already owned by Codex-2 (D134, D147). |
| **Action for Prima** | No new sub-lead; wait for Codex-2; then Prime signoff/close per D156. |
| **Done when** | 05.03 closed passed; book board shows **claimed by** / **lock held by**. |

### S1-SET-04 — 0427 punch clock (reserved — Codex-2 in flight)

| Field | Content |
| --- | --- |
| **Track** | **FRAMING** — design gate before **S1-SET-20** build. |
| **Pages** | 90.50.10.0427 |
| **Why now** | Shop visibility (BUILDER-BOARD); D150 design owner Codex-2. |
| **Action for Prima** | Wait for `codex-2/0427-01`; then assign **S1-SET-20** after packs reviewed. |

### S1-SET-05 — G4: Core seated-05 (0418)

| Field | Content |
| --- | --- |
| **Track** | **FRAMING** — seated pack for **0498** (**G4**). |
| **Pages** | 90.50.10.0418 |
| **Why now** | First **seated-05** in compute core; prerequisite for G4 on 0498. |
| **Goals / MVP** | Face 01: seated body on face 05 in seqaddr-core; trial `tests/lab_0418.rs`. |
| **Read first** | `pages/90.50.10.0418/01.md`; M5/X6 board notes in STAGE1-STATUS; D130 template |
| **Sub-lead thinks about** | Held pack `05.01` — withdraw/repack if start predates pin; lab trial after return. |
| **Done when** | Page closed **passed**; lab trial passes on checker box. |
| **Risk** | Overlap with 0421 (wf seated-05) — stay in core crate grant only. |
| **Size** | 3–5 passes |
| **Depends on** | SET-17 started; 0424 baseline |
| **Parallel** | With SET-17 if grants disjoint |

### S1-SET-06 — 0425 book Prime page

| Field | Content |
| --- | --- |
| **Track** | **LATER** — overrides; not needed for first loop. |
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
| **Track** | **LATER** — refactor; set-prime deferred until scheduled (Prima run 2). |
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
| **Track** | **FRAMING** — honest return in the loop (not 05.06 guard). |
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
| **Track** | **LATER** — band door automation beyond first loop. |
| **Pages** | 0407, 0701 (trial `lab_0407`) |
| **Why now** | Band door truth; failed 05.01 with carried lab. |
| **Done when** | 0407 closed **passed**; `tests/lab_0407.rs` passes. |
| **Size** | 2–3 passes |
| **Depends on** | 0403; 0701 |
| **Parallel** | Wave with 0408 withdraw core (S1-SET-10) after 0404 |

### S1-SET-10 — Automate: 0408 withdraw + 0409 retire

| Field | Content |
| --- | --- |
| **Track** | **LATER** — retire **0409** stays on route (Prima Q2). |
| **Pages** | 0408, 0409 (init) |
| **Why now** | Withdraw MVP + retire; stage plan waves 4–7. |
| **Goals / MVP** | STAGE-PLAN §10.2 for each; 0409 on route per Prima ruling. |
| **Done when** | Both pages closed passed with lab trials. |
| **Size** | 5–7 passes |
| **Depends on** | 0406 or hand links until tool lands |
| **Parallel** | Single cmd.rs queue — **serial** |

### S1-SET-11 — 0406 needs links (both ways)

| Field | Content |
| --- | --- |
| **Track** | **LATER** — tool for face-08 links. |
| **Pages** | 0406 |
| **Why now** | Stops hand-written face 08 drift; needed for 0498. |
| **Done when** | Lab trial passes; verify catches one-way links. |
| **Size** | 3–4 passes |
| **Depends on** | 0404 closed; cmd.rs free |

### S1-SET-12 — Runner + grant pages (0411, 0412)

| Field | Content |
| --- | --- |
| **Track** | **LATER** — runner/grant enforcement. |
| **Pages** | 0411, 0412 |
| **Why now** | t424 Q1/Q8 seated in wf. |
| **Done when** | Both closed passed; trials pass. |
| **Size** | 4–6 passes |
| **Depends on** | cmd.rs queue after 0409/0406 |

### S1-SET-13 — G5: 0413 work-order view — **DONE**

| Field | Content |
| --- | --- |
| **Status** | **0413.05.02** signoff **passed**, close **passed** (Prima 2026-12-09 11:22 CST). |
| **Proof** | `packs` @ **0dc4f13**; same close batch as **0498.05.02**; report PR **#15**; check PR **#16**. **G5** met for framing. |
| **Note** | **0413.05.01** withdrawn (**S1-LATER-E** wrong pack start). |

### S1-SET-14 — 0414 builder name in pack

| Field | Content |
| --- | --- |
| **Track** | **LATER** — claim/name enforcement. |
| **Pages** | 0414 |
| **Why now** | t439u; reduces hand-edited prompts. |
| **Done when** | Closed passed; wrong-name claim elevates. |
| **Size** | 2–3 passes |
| **Depends on** | 0404 template v4 (S1-SET-08) |

### S1-SET-15 — Platform: 0416 Windows e2e + 0701 lab

| Field | Content |
| --- | --- |
| **Track** | **LATER** — platform parity hardening. |
| **Pages** | 0416, 0701 |
| **Why now** | Windows builder path; closes failed 05.01 carries. |
| **Done when** | `cargo test --test wf` green on Windows **and** Linux proof recorded. |
| **Size** | 2–4 passes |
| **Depends on** | 0415 passed (done) |

### S1-SET-16 — G6: Pack and return templates (design + seat) — **DONE**

| Field | Content |
| --- | --- |
| **Status** | **Closed** with SET-17 (Prima update 2026-12-09 11:02 CST). |
| **Proof** | Satisfied by **0498.05.01** pack shape; checker PR **#14**. |

### S1-SET-17 — G2: 0498 initialization and first packs — **DONE**

| Field | Content |
| --- | --- |
| **Status** | **0498.05.01** signoff **passed**, close **passed** (Prima on `packs`). |
| **Proof** | `packs` @ **e4ff150**; sub-lead report PR **#13**; independent check PR **#14** (`cursor/check-s1-framing-01-2026-12-09`, CHECK.md). |
| **Note** | First **complete framing loop** closed; further **0498** passes roll MVP §4 evidence (**SET-18**). |

### S1-SET-18 — G2: 0498 walkthrough execution — **in progress**

| Field | Content |
| --- | --- |
| **Track** | **FRAMING** — MVP §4 evidence on **0498** (**G2**). |
| **Pages** | 0498 (+ evidence files) |
| **Pass log** | **05.05** failed (check PR **#23**): return SHA not on origin; sub-lead borrowed names for check/close (seqs **112–118**; face **06** note). **05.06** withdrawn (**127**). **05.07** failed (PR **#25**): empty snapshot. **05.08** failed (PR **#27**): pathspec did not exclude artifacts; builder past step-5 gate. **05.09** **passed** @ **7f6a2790** (PR **#28** / **#29**): crit **3** scoped (**WF-CHAIN.md** on report branch post-return); crit **7** live named-record checks. |
| **MVP §4** | **1, 2, 3, 4, 5, 7, 8 proven**; **6** partial (**0424** / **SET-03**); **9, 10 open**; **11** end-only. |
| **Next pass** | **0498.05.10** — crit **9** (see **NEXT.md**). |
| **Done when** | Criteria **1–10** evidenced; **6** with **SET-03**; **11** separate (**t816u**). |
| **Depends on** | **SET-03** for crit. **6**; **05.10** then crit **10** page |

#### MVP §4 criteria **9** and **10** (framing-first, no hardening)

| Crit | Smallest real proof | Page / pass |
| --- | --- | --- |
| **9** One worker per page | One **wf refusal** on an active face while a **second page** log shows forward motion in the same window; cited by **named** log lines / refusal text in live `checks:` — **no** **0423.05.08** close, no lock test suite (**t813u**). Evidence pattern: **S1-LATER-K** (**WF-CHAIN.md** after return, step-5 gate). | **0498.05.10** on **0498** (scripted demo; parallel page e.g. **0413**). |
| **10** Second-field trial | See **[Crit 10 — reserved page](#crit-10--reserved-page-0405)** below. | **90.50.10.0405** (after **9**); **0498** does not grow. |

#### Crit 10 — reserved page **0405**

| Field | Content |
| --- | --- |
| **Page** | **90.50.10.0405** — band slot currently **unused** in **STAGE1-MAP** (was “Windows tests → lab”); reclaimed for crit **10** so **0498** stays the code/MVP tie-together only. |
| **Second field (concrete)** | A **non-code** shop job Matthew picks on face **01** title/why — e.g. a **recipe**, **body-shop procedure**, or **SOP checklist** — whose deliverable is **markdown/docs** under `docs/` (no `src/` grant). Same grammar: faces **01/04/05**, one seated pass, `wf board` line. |
| **Smallest proof** | `init_page` → face **01** goal → one pass **05.01** through **return** (builder only) → independent check → **Prima** signoff/close; return lists any word/step that did not fit the grammar; board shows the page once. |
| **Field pick** | Matthew names the job on **01** when Prima opens the page; planner does not invent the title. |

### S1-SET-19 — 0422 worker reports (Claude track)

| Field | Content |
| --- | --- |
| **Track** | **LATER** — not MVP blocker. |
| **Pages** | 0422 |
| **Why now** | Automation; **not** MVP blocker (G8). |
| **Done when** | Prima accepts or defers post-0498. |
| **Size** | 3–6 passes |
| **Parallel** | After 0498 or parallel if capacity |

### S1-SET-20 — 0427 build (post-Codex design)

| Field | Content |
| --- | --- |
| **Track** | **FRAMING** — shop clock after Codex design. |
| **Pages** | 0427 (`05.02+`) |
| **Why now** | Operational board + punch clock after design approved. |
| **Depends on** | S1-SET-04 complete |

---

## Critical path — framing first (t813u), then hardening

```mermaid
graph TD
  PIN[wf pin f8ae3863]
  G6[SET-16 templates G6]
  G2A[SET-17 0498 init]
  G3[SET-03 0424 board G3]
  CLK[SET-20 0427 clock]
  G5[SET-13 work-order G5]
  G4[SET-05 0418 G4 if needed]
  G2B[SET-18 MVP walk Matthew]
  L1[SET-01 Prime-close G1 LATER]
  L2[SET-02 guards running LATER]
  PIN --> G6
  G6 --> G2A
  G3 --> G2A
  G2A --> G2B
  G3 --> CLK
  G2A --> G5
  G2A --> G4
  G2B --> L1
  G2B --> L2
```

**Narrative:** **SET-16 → SET-17 → SET-18** is the framing spine (**G2**, **G6**, **G4**). **SET-03** (Codex **0424**) and **SET-20** (**0427**) run alongside for shop visibility (**G3**, **G7**). **SET-01**, **SET-02**, and the automate route sets wait until the loop works once. **Stage 1 done** remains **G1–G7 + 0498 §4** (**D131**); **G1** proof moves to **LATER** after framing.

---

## Set count

**20** page sets defined; **2** reserved (in-flight Codex); **18** assignable to sub-leads.

Model: Cursor (planner)