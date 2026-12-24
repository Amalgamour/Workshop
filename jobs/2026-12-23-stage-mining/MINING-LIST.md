# Stage mining list — old roadmap and stages 2–9

**Job:** `jobs/2026-12-23-stage-mining/`  
**Branch:** `work/cursor` (deliverable only — no other file changes)  
**Pins read:** `prima/build` @ `9a6af4c6ee2f7f9b10fa0c7e48db144047902114` (cores, roadmap, `stage2/`…`stage9/`, `NIGHT-INDEX-2026-12-09.md`); `prima/recovery` @ `384e28ee35b270a4589b10a5a15791998960806d` (`STAGE-PLAN-90.50.10.md`, `PRIME-FAILURES-LOG.md` read first).  
**Official cores for KEEP / already-covered:** Workstation **v3.2** (`docs/design/cores/workstation/Workstation Core Design.html`); Layered Intelligence **v2.1** (`docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html`). Citations below use their section ids (§0a, WS-G2, LI-P1, …).  
**Labels:** **Prime v1.3** = under review; **Workshop core** = proposal (`docs/design/cores/workshop/`); **Pack** = approved; **Redraft** = seated.  
**Level words (this list):** L0 Director (authority and responsibility for outcomes); L1 LLM; L2 refined deterministic compute; L3 SLM; L4 basic compute.  
**wf / board:** Retired. No wf mechanics or PR #66 full-screen board carry-forward.  
**Built today (reference only, not edited):** workstation gate on branch `workstation` — `events.jsonl`, research flag / `close-evidence`, worker paths; do not treat `DRAFT-REQUIREMENTS-MATRIX.md` counts as final.  
**Recheck:** This file was reread once against WS v3.2 and LI v2.1 HTML on the build pin before push.

---

## HTML page inventory (must match tree)

| Stage | HTML count | Files (`docs/design/cores/stageN/`) |
|------:|-----------:|-------------------------------------|
| 2 | 7 | Band Open; Lock the Door; NN00 Register; NN01 Master; Sign-in and Writer; Stage 2 Labs; Stage 2 Overview |
| 3 | 8 | Band Open; First Proof; Guardianship Rule List; NN00 Register; NN01 Master; Review Tool; Stage 3 Labs; Stage 3 Overview |
| 4 | 12 | Band Open; Five-Step Write; Journal; Locked Face 00; NN00 Register; NN01 Master; Page Index and Chain Hash; Recovery and Power-Cut Test; Small Files; Stage 4 Labs; Stage 4 Overview; Start-up Check |
| 5 | 9 | Band Open; Bots Read from Compute; Message as Log Entry; NN00 Register; NN01 Master; Pass Messages on Page Log; Stage 5 Labs; Stage 5 Overview; Who May Message Whom |
| 6 | 14 | Band Open; Book Export; Copy Check; Elevation Desk; Handbacks; Journal and Day View; Menus; NN00 Register; NN01 Master; Preflight; Retire and Promote; Stage 6 Labs; Stage 6 Overview; WF Inside Compute |
| 7 | 10 | Band Open; Body-shop Portal; NN00 Register; NN01 Master; Question Inbox; Stage 7 Labs; Stage 7 Overview; Status Strip; Work Board; Workshop on Matthew's Machine |
| 8 | 12 | Band Open; Brands on Every Read; Compute Runs the Work; Desks Shelves and Books; Inheritance Down the Chain; Lessons Promoted to Shelf Guidance; NN00 Register; NN01 Master; Seeded Defaults and Local Changes; Several Models on One Page; Stage 8 Labs; Stage 8 Overview |
| 9 | 8 | Band Open; Every Bot Gives Input; Game Book; Matthew Picks the Game; NN00 Register; NN01 Master; Stage 9 Labs; Stage 9 Overview |
| **Σ** | **80** | All paths accounted for in rows below |

Non-HTML stage collateral (one row each in table): `STAGE*-CORE-LIST.md`, `STAGE*-ASSUMPTIONS.md`, `QUESTIONS-FOR-PRIMA.md`, stage reviews, stage2 `CHANGES-v*`, `PRIMA-ANSWERS*.md`, stage9 `MORNING-INVENTORY-2026-12-09.md`.

---

## Mining table

Columns: **Source** · **What (plain)** · **Decision** · **Reason** · **Core section (KEEP only)**

| Source | What | Decision | Reason | Core section |
|--------|------|----------|--------|--------------|
| `docs/prime/PRIME-FAILURES-LOG.md` (recovery pin) | Running tally of brief/design misses (K1–K5); F-001 board off-design; F-017 matrix row naming | KEEP (process) | Prima rule: read before briefs; reinforces “mine, don’t paste scrap” and design-first handoffs | — (team process; informs mining, not a core section) |
| `docs/design/ROADMAP-2026-11-18.md` §1 | Vision: person authorizes, models propose, **compute only writer**; SeqAddr; wf loop in diagram | LEAVE | wf-centric transport; seated product is `workstation` + gate book, not wf loop | WS §0a (gate book) supersedes picture |
| `docs/design/ROADMAP-2026-11-18.md` §2 | Nov 18 “where we are” snapshot (tests, gaps) | LEAVE | Marked **stale** in file | — |
| `docs/design/ROADMAP-2026-11-18.md` §3 stages 0–1 | WF daily use, halted state, `wf bench` | LEAVE | wf retired; Stage 1 band plan is historical | — |
| `docs/design/ROADMAP-2026-11-18.md` §3 stage 2 | Goal name **Lock the door** (K8): machine account, only compute writes books | KEEP (idea, later) | Still needed for **gate hardening** eventually; not in current ws framing pass | WS §0a defers locks (`t813u`); no seated lock spec yet — treat as **future gate kernel** input (see Gaps) |
| `docs/design/ROADMAP-2026-11-18.md` §3 stages 3–4 | First proof (face 09, review tool); safe storage (five-step write, index, recovery) | KEEP (fragments) | Official cores name closeout/research but not storage proof mechanics | WS-G3 (closeout); LI §2 (guardian proof); storage detail **gap** |
| `docs/design/ROADMAP-2026-11-18.md` §3 stage 5 | Bot messages only through compute, hash-chained | KEEP | Honest relay between agents; not spelled out in WS/LI transport cards | WS §4b (extend relay semantics) |
| `docs/design/ROADMAP-2026-11-18.md` §3 stages 6–7 | Tools + reader apps (menus, board, status strip) | LEAVE (apps layer) | Reader/work-board UX not seated in ws/LI; full-screen board rejected | WS M06; failures F-001 |
| `docs/design/ROADMAP-2026-11-18.md` §3 stages 8–9 | Compute runs work; celebration game | LEAVE | North-star motivation only; no current core section requires game book | — |
| `docs/design/STAGE-PLAN-90.50.10.md` §1–3 | Stage 1 wf band 0400–0499; loop→automate→polish→security order | LEAVE | wf page band; independence/needs-link ideas useful historically | WS §4b issue/pull/return already distinct |
| `docs/design/STAGE-PLAN-90.50.10.md` §4 pages 0404–0407+ | wf lint design-review line; Windows tests; bidirectional needs; door self-describes band | LEAVE | All `wf` / `src/cmd.rs` mechanics | Pack/WS: design review spirit → builder must read designs (K5); enforcement via Clerk later |
| `docs/design/cores/NIGHT-INDEX-2026-12-09.md` | Index of stage HTML + Prima vs Matthew labels | LEAVE | Meta index; content mined via per-page rows | — |
| `docs/design/cores/INDEX.md` | Catalog of seated cores; wf archived | LEAVE, already covered | Confirms wf retirement and official ws/LI versions | INDEX (reference) |
| **Shared boilerplate** `stage2`–`stage9`: `NN00 Register`, `NN01 Master`, `Band Open`, `Stage N Labs` (32 HTML files) | NN00 compute-owned register; NN01 band master; Prime opens band from templates; stage-scoped lab band N7 | KEEP (Workshop) | Page-space ceremony not in official WS/LI; needed when **Workshop core** seats bands | **Workshop core (proposal)** — band open / NN00 / NN01 (cite when seated); labs band pattern |
| `stage2/Stage 2 Overview Core Design.html` | Stage 2 thousand-band map; MVP slice toward **Workshop Manager** | KEEP | Names product direction for manager shell | **Workshop core (proposal)** § manager / desk framing |
| `stage2/Lock the Door Core Design.html` | Compute-only writes; refuse bypass; fsync; writer list off books | LEAVE (timing) | Matthew moved lock off Stage 2; ws **framing first** (`t813u`) | Conflict C-2; revisit with gate kernel |
| `stage2/Sign-in and Writer Core Design.html` | Gate sign-in; writer list enforcement with lock | LEAVE, already covered (sign-in) / deferred (writer list) | Local ws sign-in + identity confirm seated; punch/writer list deferred | WS §1, §0a; WS-O2, WS-D8 |
| `stage2/STAGE2-CORE-LIST.md` + meta (`ASSUMPTIONS`, `QUESTIONS`, `REVIEW*`, `CHANGES`) | Designer assumptions (design while Stage 1 in flight); open Prima questions | LEAVE | Process paper; assumptions not Matthew rulings | — |
| `stage3/Stage 3 Overview Core Design.html` | Stage 3 **first proof** band; Part F intent | KEEP | Proof bundle still a gate acceptance target | LI §2 + WS §4b (verification story) |
| `stage3/First Proof Core Design.html` | One edit, one review, restart-visible; base fingerprint | KEEP | Codex-style inspectable proof | WS §4b transport; LI §2 guardian/search read-only checks |
| `stage3/Review Tool Core Design.html` | Face 09 bound to exact reviewed version | KEEP | Prevents hand-wavy review | LI §2 (L3 shape) + gate accept semantics |
| `stage3/Guardianship Rule List Core Design.html` | G01–G12 draft rules; wf→guard→log picture | KEEP | Enumerated guardian law for L3 SLM when seated | LI §2 guardian twin; LI-P2 failure modes |
| `stage3/Stage 3 Labs` + `STAGE3-*` meta | Labs scaffolding; GUARDIAN-LAYER Q1–Q10 open | LEAVE (meta) / KEEP (G list above) | Seating waits Matthew confirm | LI-O2 |
| `stage4/Stage 4 Overview Core Design.html` | Safe storage stage ring | KEEP (theme) | Informs future gate storage hardening | Gaps § storage |
| `stage4/Small Files Core Design.html` | R26/R27 folder-per-page, file-per-face layout | KEEP | Not described in ws/LI cores | Future **gate / SeqAddr implementation** (Workshop proposal aligns) |
| `stage4/Five-Step Write Core Design.html` | B6 write path: temp → fsync → re-read → booked | KEEP | Durability primitive for books | Future gate kernel (pairs with lock door) |
| `stage4/Recovery and Power-Cut Test Core Design.html` | Crash mid-write; delivery id survives | KEEP | Acceptance test for storage stage | Future gate kernel |
| `stage4/Page Index and Chain Hash Core Design.html` | B5 page index + hash chain | KEEP | WS says log is truth; index spec still open | WS-D6 (log truth); implementation gap |
| `stage4/Locked Face 00 Core Design.html` | R36 face 00 fields compute-locked | KEEP | Band/page head integrity | Workshop / gate faces |
| `stage4/Start-up Check Core Design.html` | K5 rebuild verification at startup | KEEP | B11-style self-check | LI §2 + gate |
| `stage4/Journal Core Design.html` | Kernel journal face pattern | LEAVE, partially covered | WS §2d workbook / condensed book for Director | WS §2d workbook |
| `stage4/STAGE4-*` meta | Reviews, assumptions | LEAVE | Designer process | — |
| `stage5/Stage 5 Overview Core Design.html` | Bot messaging through compute | KEEP | Aligns with roadmap stage 5 quote (t288u) | WS §4b (message relay extension) |
| `stage5/Message as Log Entry Core Design.html` | Each message is log entry; hash-chained; immutable | KEEP | Concrete shape for honest bot relay | WS §4b + gate `events.jsonl` SoT (built, not fully specified in core HTML) |
| `stage5/Who May Message Whom Core Design.html` | Grant matrix: who may message whom (axiom 1) | KEEP | Capability ≠ permission (PR-61) | LI-P0; Pack grants |
| `stage5/Bots Read from Compute Core Design.html` | Bots pull messages from compute, not peer | KEEP | Prevents drift | WS §4b |
| `stage5/Pass Messages on Page Log Core Design.html` | Pass-scoped message placement on page log | KEEP | Anchors relay to pass/work | WS §4b; page/pass addressing |
| `stage5/STAGE5-*` meta | Reviews | LEAVE | — | — |
| `stage6/Stage 6 Overview Core Design.html` | Tools ring: desks, menus, journal views | LEAVE (mostly) | Tooling spread across future apps/gate | WS mentions menu shell only lightly |
| `stage6/Menus Core Design.html` | Face 03 menus; coverage line; keyword→menu | KEEP | Models need short menus not whole books | **Workshop core (proposal)** + WS framing (command menu optional WS-O12) |
| `stage6/Copy Check Core Design.html` | Copy consistency check fed by menus | KEEP | L2 deterministic check | LI §2 L2 rules; future Clerk |
| `stage6/Elevation Desk Core Design.html` | Hard cases climb toward L0 | KEEP | Operationalizes climb rule | LI-P3 |
| `stage6/Preflight Core Design.html` | Pre-hand checks before issue | KEEP | Fits issue gate | WS §4b **issue** step |
| `stage6/Retire and Promote Core Design.html` | Deliberate promotion/retire (T12) | LEAVE, already covered | Protected promotion not inside ws loop | LI lifecycle §3 record/promote; LI-O5 |
| `stage6/Handbacks Core Design.html` | Structured handbacks (B12) | KEEP | Pack-at-once hand includes hand-back field list | WS §2 target TUI; M04/M05 |
| `stage6/Journal and Day View Core Design.html` | Day view + journal for Director | LEAVE | App-layer; ws workbook is slimmer story | WS §2d |
| `stage6/Book Export Core Design.html` | T11 whole-book export | LEAVE, partially covered | Public/private workbook twins seated | WS §2d; Redraft seated |
| `stage6/WF Inside Compute Core Design.html` | Migrate wf commands into Rust core | LEAVE | wf retired; **do not** port wf command surface | WS §0b historical only |
| `stage6/STAGE6-*` meta | Reviews | LEAVE | — | — |
| `stage7/Stage 7 Overview Core Design.html` | Reader app + Matthew's machine deployment | LEAVE | Out of ws/LI core scope for now | Gaps § apps |
| `stage7/Work Board Core Design.html` | Kanban work board on compute | LEAVE | Full-screen / shop board off-design; PR #66 reference only | WS M06; F-001 |
| `stage7/Status Strip Core Design.html` | Persistent status strip in reader | LEAVE | App UX | — |
| `stage7/Question Inbox Core Design.html` | Director question inbox | KEEP (light) | L0-facing queue for open questions | **Workshop core (proposal)** Director desk |
| `stage7/Body-shop Portal Core Design.html` | Portal for body-shop / repair flows | LEAVE | Niche app; not cited in official cores | — |
| `stage7/Workshop on Matthew's Machine Core Design.html` | Local Workshop install; workers call gate | KEEP | Deployment target for ws hosts | WS §1 loop; Gaps § multi-host |
| `stage7/STAGE7-*` meta | Reviews | LEAVE | — | — |
| `stage8/Stage 8 Overview Core Design.html` | Whole Workshop automation per project | LEAVE | Aspirational; compute-runs-work | WS gate book + Workshop proposal |
| `stage8/Compute Runs the Work Core Design.html` | Compute prompts builders, files close | LEAVE, already covered | Transport chain seated | WS §4b; §0a gate book |
| `stage8/Desks Shelves and Books Core Design.html` | Desk/shelf/book hierarchy | KEEP | Structural vocabulary for pages | **Workshop core (proposal)** |
| `stage8/Inheritance Down the Chain Core Design.html` | Defaults inherit kernel → desk | KEEP | Seeded defaults pattern | `stage8/Seeded Defaults…` + Workshop |
| `stage8/Seeded Defaults and Local Changes Core Design.html` | Seed + local override rules | KEEP | Avoids fork drift | Workshop + Pack versioning |
| `stage8/Brands on Every Read Core Design.html` | Provenance brand on reads | KEEP | Traceability (related to invention/provenance research) | Pack / gate read path |
| `stage8/Several Models on One Page Core Design.html` | Multi-model coordination on one page | LEAVE, partially covered | Grants + pass isolation preferred today | WS worker isolation (built); LI-P0 |
| `stage8/Lessons Promoted to Shelf Guidance Core Design.html` | Promote lessons to shelf | LEAVE, already covered | Deliberate promotion under L0 | LI §3 promote |
| `stage8/STAGE8-*` meta | Reviews | LEAVE | — | — |
| `stage9/Stage 9 Overview Core Design.html` | Celebration game stage | LEAVE | Motivation / morale; not design input now | — |
| `stage9/Game Book Core Design.html` | Game built as Workshop pages | LEAVE | Dependent on seated Workshop | — |
| `stage9/Every Bot Gives Input Core Design.html` | All roles contribute to game design | LEAVE | Team ritual | — |
| `stage9/Matthew Picks the Game Core Design.html` | L0 chooses game | LEAVE, already covered | L0 authority | LI-P0 |
| `stage9/MORNING-INVENTORY` + `STAGE9-*` meta | Batch review inventory | LEAVE | Process | — |

**Tally (mining table rows):** **KEEP 34** · **LEAVE 37** (includes one process KEEP for `PRIME-FAILURES-LOG`; shared boilerplate = 1 row covering 32 HTML files).

---

## Conflicts (not settled here)

### C-1 — Stage 2 goal name vs Matthew Dec 9 reframing

- **Old roadmap / stage2 list:** Stage 2 goal **“Lock the door”** (`docs/design/ROADMAP-2026-11-18.md` §3; `stage2/STAGE2-CORE-LIST.md` row 2 cites K8 step 1).
- **Matthew / night index:** “Stage 2 works toward the **Workshop Manager**. **Lock the door moved to a later stage.** Which later stage is not named yet.” (`docs/design/cores/NIGHT-INDEX-2026-12-09.md`; `STAGE2-CORE-LIST.md` header).

### C-2 — Lock the door vs framing-first (no locks yet)

- **Lock the Door core:** Separate machine account; only compute writes books; refuse bypass (`stage2/Lock the Door Core Design.html`; roadmap K8).
- **Seated workstation:** “No locks, guards, or cross-host hardening (`t813u`).” (WS v3.2 lead / historical §0b banner — framing-first.)

### C-3 — Sign-in + writer list vs ws sign-in-only behavior

- **Stage 2 Sign-in and Writer core:** Sign-in at gate; **writer list** moves with lock (`stage2/Sign-in and Writer Core Design.html`; roadmap K8).
- **Workstation core:** Local **`.ws/sign-in.log`**; **punch clock gone** in ws behavior (`t849u` / WS-D8); writer list / punch material **deferred** (WS-O2 cites Stage 2 tension D145–D150).

### C-4 — Intelligence level labels on old pages vs gate book

- **Old stage HTML / roadmap:** Draft **L1–L5** paper labels in several stage diagrams and `GUARDIAN-LAYER` drafts (see `stage3` meta).
- **Official cores (Dec 16–21 gate book):** **`L0`–`L4` only**; migration table in LI-P1 (WS §0a aligns).

### C-5 — Board / kanban vs guided TUI

- **Roadmap §1 diagram / stage 7 Work Board / stage 2 overview (historical):** Kanban-style boards integrating kernel pages (`STAGE-PLAN` goal line t423u; `stage7/Work Board`).
- **Director Dec 15 (M06) / WS v3.2:** Interactive **guided TUI** plain text a model can drive — **not** PR #66 **full-screen ratatui board**; board-only ids **rejected** (F-001).

### C-6 — wf as daily driver vs workstation-only future

- **ROADMAP / STAGE-PLAN / stage6 WF Inside Compute:** wf process, `wf` commands, pages under `90.50.10.04xx`.
- **INDEX + failures log + user stop rule:** **wf archived**; only **workstation** moves forward; wf inside compute is **not** ported.

---

## Gaps — cores or build ask for these; old stages + current build do not fully cover

1. **Seated pack-at-once UI** (queue after sign-in, empty return scaffold, whole-pack fill) — WS §2 / M03–M05; build still proves **grammar walk** (M08), not target TUI.
2. **Closeout manifest schema** — WS-G3 / LI L1 curation: L2 validation + compact manifest link; no manifest format in old stage HTML or pinned gate code spec in cores.
3. **Gate storage hardening bundle** — five-step write, page index/chain hash, power-cut test, locked face 00, machine-account lock: **KEEP** rows above, but **no** single seated core section or shipped gate implementation on the pin.
4. **`events.jsonl` gate SoT** — built on `workstation` branch; WS §4b names transport steps but core HTML at pin does not fully specify event schema / rebuild rules.
5. **Per-worker isolation (`workers/<id>/`)** — built; not in official WS/LI HTML at pin.
6. **L3 search packet + seated guardian SLM** — LI-O1, LI-O2; stage3 G01–G12 kept for law list, but no model/check pipeline seated.
7. **Workshop Manager product shell** — stage2 overview + Workshop **proposal**; no seated Workshop core on build pin.
8. **Inter-bot message relay** — stage5 KEEP set; cores mention honesty but not page-log message schema on gate.
9. **Research coupled groups / paired packs** — gate research rules seated (WS-G2); neither old stages nor build document coupled closeout (per recent paired-experiments study — do not re-litigate here).
10. **Reader app surfaces** (status strip, day view, work board) — explicitly out of ws MVP; stage7 mostly LEAVE.
11. **Multi-host guardian split** — LI-O2 asks whether guardian becomes a service; old stages silent; build single-process.
12. **Prime v1.3** still under review — level-0 authority wording was a failures-log miss (F-005); not resolved in this mining pass.

---

## Done / not done (job acceptance)

| Criterion | Status |
|-----------|--------|
| `jobs/2026-12-23-stage-mining/MINING-LIST.md` on `work/cursor` | **Done** when pushed |
| Every stage 2–9 HTML file accounted for (80 = folder count) | **Done** |
| KEEP rows cite real WS v3.2 / LI v2.1 / labeled proposal sections | **Done** |
| Conflicts and gaps in own sections | **Done** |
| Reread against official WS + LI cores | **Done** |
| No other files changed | **Done** (this file only) |
| No new PR / no public copies | **Pending** user / Prima (push only) |

**Not done if:** push fails; or a stage folder gains HTML after pin `9a6af4c6` without updating the inventory row.

---

Model: Cursor (Researcher)