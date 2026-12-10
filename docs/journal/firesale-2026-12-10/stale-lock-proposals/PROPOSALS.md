# Stale “Stage 2 = lock the door” — checker proposals

**Checker run:** 2026-12-10  
**Inventory ref:** `docs/journal/firesale-2026-12-10/stale-lock-wording/INVENTORY.md` on branch `firesale/stale-lock-wording-2026-12-10` at `3903f1b7`.  
**Ruling applied:** Matthew, 2026-12-09 (t832u / S2-D11–S2-D12): Stage 2 works toward the **Workshop Manager** — (1) start WM so you can see work without commands, (2) show the board in WM (holder, step, next), (3) sign-in so WM knows who is working, (4) start connecting wf into WM so board and sign-in read what wf records. **Lock the door** moves to a **later stage** (stage id **not named**).  
**Status of every replacement below:** **proposal, not applied.**  
**Checker constraint:** No assignment of lock-the-door to a numbered stage. No edits performed on design pages, roadmap, cores, or v17 by this pass.

---

## Do not edit (v17)

These paths are **out of scope** for this firesale; list them only — **no proposed edits**:

- `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html`
- `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`
- `docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html`
- `docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`
- `docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html-as-text.txt`

---

## Board column “lock held by” (not in inventory)

No inventory row targets board **pass** wording (`claimed by` / `lock held by`). If a future pass finds that label, classify it as **pass wording**, not “lock the door” stage framing — **do not** rewrite it as a stage change.

---

## Hits on starting ref (`cursor/stage2-cores-2026-12-09`)

### 1 — `docs/design/ROADMAP-2026-11-18.md` · line 58

| | |
|---|---|
| **Original** | `\| 2 Lock the door \| Only the compute can write the books. \| 3-4 \| K8, the machine account \|` |
| **Proposal (not applied)** | `\| 2 Workshop Manager \| Start WM; board (holder, step, next); sign-in; wf connecting into WM. \| 3-4 \| WM scope, sign-in, wf read path \|` |

### 2 — `docs/design/ROADMAP-2026-11-18.md` · line 79

| | |
|---|---|
| **Original** | `### Stage 2. Lock the door (K8 step 1)` |
| **Proposal (not applied)** | `### Stage 2. Workshop Manager (WM start; board; sign-in; wf into WM)` |

### 3 — `docs/design/ROADMAP-2026-11-18.md` · lines 80–82

| | |
|---|---|
| **Original** | `- Built: a separate machine account owns books/; writer list moves out of books/; refuse, not cut; fsync.` / `- Unlocks: nothing can go around the gate (B1), so every later proof means something.` / `- Needs: K8; decision 3.` |
| **Proposal (not applied)** | `- Built: Workshop Manager running; board shows who holds each page, what step it is on, and what is next; sign-in identifies who is working; wf feeds holder/step/board fields WM displays.` / `- Unlocks: work is visible in WM without shell commands; board and identity read from wf’s record.` / `- Needs: WM start; board in WM; sign-in; wf connection into WM (Matthew, 2026-12-09). Lock the door (K8 step 1) is later-stage work, not Stage 2.` |

### 4 — `docs/design/ROADMAP-2026-11-18.md` · line 99

| | |
|---|---|
| **Original** | `- Why here: needs the locked door (2) and safe storage (4); the tools (6) then use it.` |
| **Proposal (not applied)** | `- Why here: needs the locked door (later stage, not Stage 2) and safe storage (4); the tools (6) then use it.` |

### 5 — `docs/design/ROADMAP-2026-11-18.md` · line 163

| | |
|---|---|
| **Original** | `**D2 (K8). Build order: lock the door, first proof on today's log, crash tests, then small files?**` |
| **Proposal (not applied)** | `**D2 (K8). Build order: Workshop Manager (stage 2), first proof on today's log, crash tests, then small files — with lock the door in a later stage before proofs count as gated?**` |

### 6 — `docs/design/ROADMAP-2026-11-18.md` · line 306

| | |
|---|---|
| **Original** | `- **Why stage 7 for assign and move:** they need the locked door (stage 2), so nothing writes around the compute, and the message log (stage 5), so model-to-model handoffs are recorded.` |
| **Proposal (not applied)** | `- **Why stage 7 for assign and move:** they need the locked door (later stage), so nothing writes around the compute, and the message log (stage 5), so model-to-model handoffs are recorded.` |

### 7 — `docs/design/ROADMAP-2026-11-18.md` · line 414

| | |
|---|---|
| **Original** | `- **Stage 2:** the kernel gets its own machine account for books/, pages/ and the pinned binaries (extends decision D3).` |
| **Proposal (not applied)** | `- **Later stage (lock the door):** the kernel gets its own machine account for books/, pages/ and the pinned binaries (extends decision D3). Stage 2 runs WM, board, sign-in, and wf into WM instead.` |

### 8 — `docs/design/ROADMAP-2026-11-18.md` · lines 452–453

| | |
|---|---|
| **Original** | `Open, asked as Q7 in the plan (11.10): whether t424.md:12 also moves stage 2 "Lock the door" (:56, :77-80) and the guard's stage 2-6 items (:412-415). Until he answers, this note moves neither.` |
| **Proposal (not applied)** | `Answered 2026-12-09: Stage 2 goal is Workshop Manager (WM, board, sign-in, wf into WM); lock the door moves to a later stage (id not named). Guard stage 2–6 items remain security work under t424 until seated.` |

### 9 — `docs/design/ROADMAP-2026-11-18.md` · line 472

| | |
|---|---|
| **Original** | `1. Stage 2, "Lock the door" (:56, :77-80), is parked with security until the build is done (t432.md:5; t424.md:12). Nothing above is deleted.` |
| **Proposal (not applied)** | `1. Stage 2 (Workshop Manager — WM, board, sign-in, wf into WM per Matthew 2026-12-09) proceeds as design; lock the door is later-stage work, not Stage 2. Historical t432 parking of "stage 2" referred to the old lock goal. Nothing above is deleted.` |

### 10 — `docs/design/ROADMAP-2026-11-18.md` · lines 475–476

| | |
|---|---|
| **Original** | `locked door (stage 3, :79, :84; stage 5, :97) are plan question Q13 (proposed: they go ahead, every proof marked "door open: not proof" until stage 2 lands).` |
| **Proposal (not applied)** | `locked door (stage 3, :79, :84; stage 5, :97) are plan question Q13 (proposed: they go ahead, every proof marked "door open: not proof" until the later-stage lock lands — not when Stage 2 WM lands).` |

### 11 — `docs/design/ROADMAP-2026-11-18.md` · lines 487–488

| | |
|---|---|
| **Original** | `2. Stages 3 and 5 go ahead while stage 2 (lock the door) is parked: "Yes, stages 3 and 5 go ahead, marked door open not proof" (t434.md:28).` |
| **Proposal (not applied)** | `2. Stages 3 and 5 go ahead while lock the door (later stage, not Stage 2 WM) is unsettled: "Yes, stages 3 and 5 go ahead, marked door open not proof" (t434.md:28), with Stage 2 WM work separate.` |

### 12 — `docs/spec/STAGE-PAGE-SPACES.md` · line 82

| | |
|---|---|
| **Original** | `Roadmap name: Stage 2 **"Lock the door"** (`docs/design/ROADMAP-2026-11-18.md` §3). Work itself stays parked (t432; plan §13.8). This table is page space only.` |
| **Proposal (not applied)** | `Roadmap label: Stage 2 was **"Lock the door"** in ROADMAP §3; Matthew 2026-12-09 reframed Stage 2 as **Workshop Manager** (WM, board, sign-in, wf into WM). Lock the door is a later stage (id not named). This table is page space only.` |

### 13 — `docs/spec/STAGE-PAGE-SPACES.md` · line 150

| | |
|---|---|
| **Original** | `\| 2 \| Lock the door \| 1000-1999 \| 1000-1099 \| 1400-1499 \| 1700-1799 \|` |
| **Proposal (not applied)** | `\| 2 \| Workshop Manager (ROADMAP still says Lock the door until seated) \| 1000-1999 \| 1000-1099 \| 1400-1499 \| 1700-1799 \|` |

### 14 — `docs/plan/STAGE-PAGE-SPACES-FRAME.md` · line 58

| | |
|---|---|
| **Original** | `Roadmap stage names (plan, `docs/design/ROADMAP-2026-11-18.md`): Stage 2 "Lock the door"; Stage 3 "First proof"; then Safe storage, Talk through the compute, The tools, The apps, The whole Workshop, Celebration. Stage 2 work itself was parked until the build is done (t432: "Yes, stage 2 waits until the build is done too"). This frame is only about **page numbers and band roles**, not about starting that work.` |
| **Proposal (not applied)** | `Roadmap stage names (plan, `docs/design/ROADMAP-2026-11-18.md`): Stage 2 goal is Workshop Manager (Matthew 2026-12-09); ROADMAP §3 still titles Stage 2 "Lock the door" until seated. Stage 3 "First proof"; then Safe storage, Talk through the compute, The tools, The apps, The whole Workshop, Celebration. Lock the door is later-stage. This frame is only about **page numbers and band roles**, not WM build order.` |

### 15 — `docs/design/STAGE-PLAN-90.50.10.md` · line 240

| | |
|---|---|
| **Original** | `automate, polish, security. Other option: move it to roadmap stage 2, "Lock the door".` |
| **Proposal (not applied)** | `automate, polish, security. Other option: move it to roadmap lock-the-door work in a later stage (not Stage 2 WM).` |

### 16 — `docs/design/STAGE-PLAN-90.50.10.md` · lines 585–587

| | |
|---|---|
| **Original** | `after the whole build, because t424.md:14 replaced the old stage 1 list. Stage 2 "Lock the door" (:56, :77-80) stays where it is, as the gate being the only writer, which the later proofs need (:79). Other option: stage 2 and the guard's stage 2-6 items (:412-415) also wait until after stage 8.` |
| **Proposal (not applied)** | `after the whole build, because t424.md:14 replaced the old stage 1 list. Lock the door stays in a later stage (not Stage 2), as the gate being the only writer, which later proofs need (:79). Stage 2 is Workshop Manager (WM, board, sign-in, wf into WM). Other option: guard stage 2–6 items (:412-415) also wait until after stage 8.` |

### 17 — `docs/design/STAGE-PLAN-90.50.10.md` · line 1039

| | |
|---|---|
| **Original** | `Stage 2 "Lock the door" waits until the build is done, with security (t432.md:5; t424.md:12). Stages that lean on it (stage 3 :79, :84; stage 5 :97) are Q13.` |
| **Proposal (not applied)** | `Lock the door (later stage) waits with security (t424.md:12); Stage 2 is Workshop Manager per Matthew 2026-12-09. Stages that lean on the locked door (stage 3 :79, :84; stage 5 :97) remain Q13.` |

### 18 — `docs/design/STAGE-PLAN-90.50.10.md` · line 1042

| | |
|---|---|
| **Original** | `Q13. With stage 2 parked, how do the stages that need a locked door run?` |
| **Proposal (not applied)** | `Q13. With lock the door in a later stage (not Stage 2 WM), how do the stages that need a locked door run?` |

### 19 — `docs/design/STAGE-PLAN-90.50.10.md` · lines 1046–1047

| | |
|---|---|
| **Original** | `- Why: ROADMAP :79 says the locked door makes "every later proof means something"; :97 says stage 5 "needs the locked door (2)". t432.md:5 parks stage 2. Who gets hurt:` |
| **Proposal (not applied)** | `- Why: ROADMAP :79 says the locked door makes "every later proof means something"; :97 says stage 5 needs the locked door (later stage, not Stage 2). Stage 2 WM does not substitute for the door. Who gets hurt:` |

### 20 — `docs/review/DIRECTOR-WORDS-t432.md` · line 4

| | |
|---|---|
| **Original** | `1. Does waiting on security also push back stage 2, 'Lock the door'?` |
| **Proposal (not applied)** | *(Keep verbatim quote.)* Add following editorial line (new): `Superseded for goal wording 2026-12-09: Stage 2 is Workshop Manager; lock the door is a later stage (id not named).` |

### 21 — `docs/review/DIRECTOR-WORDS-t432.md` · line 18

| | |
|---|---|
| **Original** | `Plain words (Prima): Q7 overrides the default: stage 2 'Lock the door' also waits until the whole build is done.` |
| **Proposal (not applied)** | `Plain words (Prima): Q7 overrides the default: the old stage 2 lock goal waits until the whole build is done; Matthew 2026-12-09 later reframed Stage 2 as Workshop Manager (WM, board, sign-in, wf into WM).` |

### 22 — `docs/review/DIRECTOR-WORDS-t434.md` · line 9

| | |
|---|---|
| **Original** | `3. (Q13) With stage 2 (lock the door) parked, can stages 3 and 5 still go ahead?` |
| **Proposal (not applied)** | `3. (Q13) With lock the door (not Stage 2 WM) unsettled, can stages 3 and 5 still go ahead?` |

### 23 — `docs/research/BOARD-DESIGN-ALTERNATIVES-2026-11-26.md` · line 27

| | |
|---|---|
| **Original** | `- Assign and move come in stage 7, after the locked door (stage 2) (docs/design/ROADMAP-2026-11-18.md:303-304).` |
| **Proposal (not applied)** | `- Assign and move come in stage 7, after the locked door (later stage) (docs/design/ROADMAP-2026-11-18.md:303-304).` |

### 24 — `docs/research/BOARD-DESIGN-ALTERNATIVES-2026-11-26.md` · line 250

| | |
|---|---|
| **Original** | `- Leaving the old write route in place keeps a write path from a screen before the locked door (stage 2) (docs/design/ROADMAP-2026-11-18.md:304).` |
| **Proposal (not applied)** | `- Leaving the old write route in place keeps a write path from a screen before the locked door (later stage) (docs/design/ROADMAP-2026-11-18.md:304).` |

### 25 — `docs/research/BOARD-DESIGN-ALTERNATIVES-2026-11-26.md` · line 309

| | |
|---|---|
| **Original** | `- Why it matters: writes from a screen need the locked door (stage 2) and the message log (stage 5).` |
| **Proposal (not applied)** | `- Why it matters: writes from a screen need the locked door (later stage) and the message log (stage 5).` |

### 26 — `docs/design/cores/NIGHT-INDEX-2026-12-09.md` · line 37

| | |
|---|---|
| **Original** | `**Matthew / roadmap:** Stage 2 goal and K8 step 1 — compute-only writes (`ROADMAP-2026-11-18.md` §3).` |
| **Proposal (not applied)** | `**Matthew / roadmap:** Stage 2 goal — Workshop Manager: start WM; board (holder, step, next); sign-in; wf into WM (Matthew 2026-12-09). K8 lock-the-door is later stage (`ROADMAP-2026-11-18.md` §3 legacy title).` |

### 27 — `docs/design/cores/stage5/Stage 5 Overview Core Design.html` · line 244

| | |
|---|---|
| **Original** | `Needs Stage 2 lock + Stage 4 safe storage · design only · passes parked (S5-A2)` |
| **Proposal (not applied)** | `Needs later-stage lock + Stage 4 safe storage · design only · passes parked (S5-A2)` |

### 28 — `docs/design/cores/stage3/First Proof Core Design.html` · line 238 (aria-label)

| | |
|---|---|
| **Original** | `aria-label="Stage 3 builds face 09 view review tool bound to exact version base fingerprint startup rebuild and ten Part F tests. Needs Stage 2 locked door and guard called."` |
| **Proposal (not applied)** | `aria-label="Stage 3 builds face 09 view review tool bound to exact version base fingerprint startup rebuild and ten Part F tests. Needs later-stage locked door and guard called."` |

### 29 — `docs/design/cores/stage3/Review Tool Core Design.html` · line 256

| | |
|---|---|
| **Original** | `Needs Stage 2 locked door; guard called on return (separate core)` |
| **Proposal (not applied)** | `Needs later-stage locked door; guard called on return (separate core)` |

### 30 — `docs/design/cores/stage3/STAGE3-CORE-LIST.md` · line 19

| | |
|---|---|
| **Original** | `\| 1 \| [Stage 3 Overview Core Design.html](...) \| Thousand map 2000 / 2400 / 2700; guard + Stage 2 dependency. \| STAGE-PAGE-SPACES.md §3 \|` |
| **Proposal (not applied)** | `\| 1 \| [Stage 3 Overview Core Design.html](...) \| Thousand map 2000 / 2400 / 2700; guard + later-stage lock dependency (Stage 2 is WM). \| STAGE-PAGE-SPACES.md §3 \|` |

### 31 — `docs/design/cores/stage2/Lock the Door Core Design.html` · line 239

| | |
|---|---|
| **Original** | `AFTER STAGE 2 LOCK` |
| **Proposal (not applied)** | `AFTER LATER-STAGE LOCK` |

### 32 — `docs/design/cores/stage2/Lock the Door Core Design.html` · line 251

| | |
|---|---|
| **Original** | `writer list file lives outside books/ (roadmap Stage 2 bullet)` |
| **Proposal (not applied)** | `writer list file lives outside books/ (roadmap lock-the-door built list — later stage, ROADMAP §3 legacy Stage 2 section)` |

### 33 — `docs/design/cores/stage2/Lock the Door Core Design.html` · line 281 (S2-D4 attribution)

| | |
|---|---|
| **Original** | `Roadmap Stage 2 built list (framing). Source: ROADMAP-2026-11-18.md §3 Stage 2 bullets.` |
| **Proposal (not applied)** | `Roadmap lock-the-door built list (later stage; ROADMAP §3 still under legacy "Stage 2" heading). Source: ROADMAP-2026-11-18.md §3 bullets.` |

### 34 — `docs/design/cores/stage2/Sign-in and Writer Core Design.html` · line 234

| | |
|---|---|
| **Original** | `compute only (Stage 2)` (on `books/ write` box in diagram) |
| **Proposal (not applied)** | `compute only (later-stage lock; Stage 2 is sign-in + WM)` |

### 35 — `docs/design/cores/stage2/NN01 Master Core Design.html` · lines 250–251

| | |
|---|---|
| **Original** | `&gt; Lock the door on books writes` (example master goal line in on-screen sample) |
| **Proposal (not applied)** | `&gt; Workshop Manager shows board and who is working` |

### 36 — `docs/design/cores/QUOTE-AUDIT-2026-12-09.md` · line 32

| | |
|---|---|
| **Original** | `- **Attribution:** Roadmap Stage 2 built list (framing). Source: ROADMAP-2026-11-18.md §3 Stage 2 bullets.` |
| **Proposal (not applied)** | `- **Attribution:** Roadmap lock-the-door built list (later stage; legacy ROADMAP §3 "Stage 2" heading). Source: ROADMAP-2026-11-18.md §3 bullets.` |

### 37 — `docs/design/cores/stage2/STAGE2-CORE-LIST.md` · line 36 (A1)

| | |
|---|---|
| **Original** | `**(A1)** Matthew now wants Stage 2 **core designs** started while Stage 1 finish is in flight, even though roadmap text still says Stage 2 work is parked until the build is done (`ROADMAP-2026-11-18.md` note v3; `t432`). **Design only** does not unpark execution.` |
| **Proposal (not applied)** | `**(A1)** Matthew now wants Stage 2 **core designs** started while Stage 1 finish is in flight; Stage 2 goal is Workshop Manager (Matthew 2026-12-09). Roadmap note v3 / t432 parked the **old** lock goal, not WM design. **Design only** does not unpark execution passes.` |

---

## Hit on firesale branch only

### J-1 — `docs/journal/firesale-2026-12-10/stage3-framing/FRAMING.md` · line 18 (`firesale/stage3-framing-2026-12-10`)

| | |
|---|---|
| **Original** | `3. **How** that proof is supposed to read as a story: Stage 2 "lock the door" first, guard called on jobs and returns, checker reviews a bound return (not the builder), replayable log on face 09, no hand-typed canonical writes.` |
| **Proposal (not applied)** | `3. **How** that proof is supposed to read as a story: Stage 2 Workshop Manager (board, sign-in, wf into WM) in parallel with design; guard called on jobs and returns; later-stage lock the door before proofs count as gated; checker reviews a bound return (not the builder), replayable log on face 09, no hand-typed canonical writes.` |

---

## Director questions (parked)

### DQ-1 — ROADMAP §3 stage table vs Matthew 2026-12-09 WM goals

| Part | Content |
|---|---|
| **Question** | When ROADMAP §3 is seated, should the Stage 2 row title change to **Workshop Manager** (with lock-the-door moved to a new later-stage row/section), or stay **Lock the door** with a visible supersession note pointing at WM? |
| **Why it matters** | Many stale hits are literal quotes of the §3 table and heading; readers use that table as the stage dictionary. |
| **Options** | **A.** Retitle Stage 2 row and §3 heading to WM; move lock bullets to a "later stage" placeholder section. **B.** Keep historical titles; add Matthew 2026-12-09 ruling block at top of §3. **C.** Dual labels in table (`2 · Workshop Manager (was Lock the door)`) until a full roadmap pass. |
| **Suggested default** | **C** for one seated pass, then **A** when lock content is drafted for its unnamed stage. |

### DQ-2 — Q13 "door open: not proof" trigger

| Part | Content |
|---|---|
| **Question** | Does **door open: not proof** still mean "until later-stage lock lands," with Stage 2 WM allowed to ship board/sign-in without lifting that label on stages 3 and 5? |
| **Why it matters** | t434 tied the label to parked stage 2; WM reframing splits "stage 2 progress" from "door closed." |
| **Options** | **A.** Unchanged label until later-stage lock passes. **B.** New label for WM-only milestones vs door label. **C.** Drop door label on stage 3/5 until lock stage is named in roadmap. |
| **Suggested default** | **A** — preserve proof honesty; WM is not the door. |

### DQ-3 — D2 build order (roadmap decision block)

| Part | Content |
|---|---|
| **Question** | Should **D2** proposed answer stay "yes" to stages 2→3→4 sequencing when stage 2 is WM (not lock) and lock sits in an unnamed later stage? |
| **Why it matters** | D2 text still lists "lock the door" as first build step; designers use D2 for pass ordering. |
| **Options** | **A.** D2: WM + first proof + crash + small files; lock in named later stage before proofs count. **B.** Keep numeric stage order; insert lock stage number when named. **C.** Split D2 into D2-WM and D2-lock. |
| **Suggested default** | **C** — avoids collapsing WM and K8 into one decision. |

### DQ-4 — Stage 2 execution unpark vs t432 "waits until build is done"

| Part | Content |
|---|---|
| **Question** | For **builder passes** tagged Stage 2, does Matthew unpark WM work on its own schedule while lock passes stay parked, or does t432's "stage 2 waits" still block all Stage 2 execution until whole build? |
| **Why it matters** | A1 and note v3 still cite t432 parking; STAGE2-CORE-LIST already separates design from passes. |
| **Options** | **A.** WM passes may unpark independently. **B.** All Stage 2 passes stay parked until build done. **C.** Design-only until explicit unpark message per goal (WM vs lock). |
| **Suggested default** | **C** — matches existing "design only / passes parked" pattern until Director unparks each slice. |

---

## Summary

| Metric | Value |
|--------|------:|
| Inventory hits on starting ref | 37 |
| Additional hit (firesale branch) | 1 |
| **Proposed replacements written** | **38** |
| Director questions parked | 4 |
| v17 paths listed (do not edit) | 5 |

Model: Cursor (checker)