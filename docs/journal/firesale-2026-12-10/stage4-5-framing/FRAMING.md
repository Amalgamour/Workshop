# Stage 4 & Stage 5 core design — framing survey

**Fire-sale framing · 2026-12-10**  
**Read at:** `06a75717` on `cursor/stage2-cores-2026-12-09`  
**Scope:** Plain-words survey only. No locks, guards, storage engines, or enforcement. Core HTML pages were not edited.

**Sources read:** `docs/design/cores/stage4/` and `stage5/` (assumptions, core lists, `QUESTIONS-FOR-PRIMA.md`, all listed core pages), plus cross-checks to `docs/design/ROADMAP-2026-11-18.md`, `docs/spec/DIRECTOR-RULINGS.md`, `docs/spec/Axioms.md`, and Stage 2 overview (for the 2026-12-09 lock-the-door ruling).

---

## Cross-cutting

### What “framing” means here

Both stages are **proposal, not seated** (`STAGE4-CORE-LIST.md`, `STAGE5-CORE-LIST.md`). Design cores are drawn; **execution passes (`05.NN`) are parked** until Matthew unparks (`S4-A2`, `S5-A2`). Drawings show *what* to prove later—not live enforcement.

### Matthew’s 2026-12-09 shift on Stage 2 (stale wording elsewhere)

**Recorded decision (Matthew, 2026-12-09):**

- Stage 2 works toward the **Workshop Manager** (board, sign-in, wf connected into it). — `docs/design/cores/stage2/Stage 2 Overview Core Design.html` (`S2-D11`, `S2-D13`; Matthew t832u).
- **“Move lock the door to a later stage.”** — same file (`S2-D12`). **Which later stage is not named.**

**Still says Stage 2 = lock the door (stale relative to that ruling):**

| Location | Wording |
|----------|---------|
| `docs/design/ROADMAP-2026-11-18.md` §3 | `### Stage 2. Lock the door (K8 step 1)` |
| `docs/design/ROADMAP-2026-11-18.md` §3 Stage 5 | `Why here: needs the locked door (2) and safe storage (4)` |
| `docs/design/cores/stage5/Stage 5 Overview Core Design.html` | Banner: `Needs Stage 2 lock + Stage 4 safe storage` |

Stage 4/5 cores mostly say **depends on Stage 3 first proof** (Stage 4 Overview) or the stale Stage 2 lock line (Stage 5 Overview). The **Lock the Door** core page itself is updated: *“Later stage, not Stage 2 (Matthew, 2026-12-09).”* — `docs/design/cores/stage2/Lock the Door Core Design.html`.

### Conflict to keep on the record (do not pick a winner)

| Source A | Source B |
|----------|----------|
| Roadmap Stage 5 **needs locked door (stage 2)** | Matthew **2026-12-09:** lock the door **moves to a later stage**; Stage 2 = Workshop Manager |
| Stage 5 Overview dependency strip cites **Stage 2 lock** | Stage 2 Overview: lock is **not** a Stage 2 goal |

Framing reader needs Matthew to say whether Stage 5’s **prerequisite** is still “lock” (and **which stage id** holds K8) or only Stage 3 + Stage 4.

### Status of Matthew’s words vs other material

| Label on cores | Meaning in this survey |
|----------------|-------------------------|
| **Decided → Matthew's words** | Quote traced to `DIRECTOR-RULINGS.md` or Matthew-dated note (t*u). |
| **Decided** with `ROADMAP … plan text` | Roadmap/Codex prose **seated on the core as decided id**; not always a verbatim Matthew quote. |
| **Proposal (spec · Matthew decides)** | `CORE-AND-TOOLS-SPEC.md` proposed answer until ruled. |
| **Prima assumption** | `STAGE4-ASSUMPTIONS.md` / `STAGE5-ASSUMPTIONS.md`. |

---

## Stage 4 — Safe storage

### What the stage is trying to do

**Roadmap name:** *Safe storage* (`ROADMAP-2026-11-18.md` §3).  
**Plain goal:** After Stage 3’s first proof, make **storage trustworthy**: small files instead of monolithic books, **hash-chained signposts**, a **five-step commit** so nothing is “booked” until the book line lands, **recovery after power-cut**, **face 00 field rules**, **start-up check**, and a **system journal** (location/detail still open).

**Page space:** `3000–3999`; N0 `3000`, N4 `3400`, N7 `3700` (`S4-D7`, `STAGE-PAGE-SPACES.md` §4).

**Unlock (roadmap plan text on cores as `S4-D10`):** *“the storage Matthew ruled for, on a proven base; Part F re-run on it.”*

**Built list (roadmap plan text as `S4-D1`):** recovery + power-cut; small files (R26, R27); page index + chain hash (B5); five-step write (B6); locked face 00 (R36); start-up check (K5); journal (K1/K2 in list—still spec proposals on the Journal core).

**Depends (on Overview):** Stage 3 first proof; design only; passes parked.

### Core pages (read order from `STAGE4-CORE-LIST.md`)

#### 1. Stage 4 Overview Core Design.html

- **For:** Thousand map, roadmap built strip, storage stack read order, link to full core list.
- **Matthew / Director (verbatim):** None on this page’s Decided cards.
- **Decided (not Matthew verbatim):** `S4-D1`, `S4-D10` — `ROADMAP-2026-11-18.md` §3.
- **Prima / open:** `S4-A2` parked passes; batch 2 draws K1, K2, C28, K5 as proposals (`QUESTIONS-FOR-PRIMA.md`).

#### 2. Small Files Core Design.html

- **For:** R26/R27—live store is small files; whole book is export; face 04 human-readable, other faces can be code.
- **Matthew's words:**  
  - `S4-D2` R26: *“Yes we can keep small files then have the ability to export books later.”* — `docs/spec/DIRECTOR-RULINGS.md` R26 (t171u).  
  - `S4-D3` R27: *“So no it doesn't need to be. It can just be code. for every face other then 04.”* — `DIRECTOR-RULINGS.md` R27 (t171u).

#### 3. Five-Step Write Core Design.html

- **For:** B6—one write walks fixed steps; booking only when book line lands; ties to delivery id rule.
- **Matthew's words:** `S4-D5` / R37 item 2: *“a delivery id can't change its content”* — `DIRECTOR-RULINGS.md` R37 (Director’s words batch t204u).
- **Proposal:** K4 same-id-after-crash — `CORE-AND-TOOLS-SPEC.md` §K4.

#### 4. Recovery and Power-Cut Test Core Design.html

- **For:** Boot keeps committed work; unfinished tails vs damage; explicit power-cut proof theme.
- **Matthew's words:** None verbatim; `S4-D8` is roadmap excerpt *“recovery rule and power-cut test”* (`ROADMAP` §3).
- **Proposal:** B6 roll-back (never book unfinished tails) — spec §B6, `S4-A5`.

#### 5. Page Index and Chain Hash Core Design.html

- **For:** B5—derived signposts + running chain hash; face 00 holds type + face list; positions in index (R32).
- **Matthew's words:** `S4-D4` / R32 item 3: *“I agree”* — `DIRECTOR-RULINGS.md` R32 (face list in 00; places in index).

#### 6. Locked Face 00 Core Design.html

- **For:** R36 split locked vs open registry fields; gate refuses locked changes; C28 lists fields (proposal).
- **Matthew's words:** `S4-D6` R36: *“Ok so on face 00 think of it like windows registry…”* — `DIRECTOR-RULINGS.md` R36 (t200u).
- **Proposal:** C28 locked/open field list — `CORE-AND-TOOLS-SPEC.md` §B7 / C28.

#### 7. Start-up Check Core Design.html

- **For:** K5—before trust returns: chains, rebuild signposts, repair tails, read/write policy during boot.
- **Matthew's words:** None seated; K5 drawn as **proposal** (answer reads marked `9`, refuse writes) — spec §K5, `S4-A4`.

#### 8. Journal Core Design.html

- **For:** K1 location + K2 min floor—system journal outside books, chained small files, points at face 09.
- **Matthew's words:** `S4-D9` / R37 item 9: *“Design with a min and a max, so we can shift the amount of logging we do up or down…”* — `DIRECTOR-RULINGS.md` R37.
- **Proposal:** K1 where journal lives; K2 min floor event types — spec §K1, §K2.

#### 9. NN00 Register Core Design.html

- **For:** Stage 4 thousand register pattern (NN00 at 3000/3400/3700); carries Stage 2 pattern language.
- **Decided:** `S4-D7` §4 map — `STAGE-PAGE-SPACES.md`.  
- **Prima:** `S4-A1` open N0 at 3000 first; `S4-A3` example desk `90.50.10`; `S4-A7` N4 job range TBD.

#### 10. NN01 Master Core Design.html

- **For:** Masters 3001/3401/3701 frame what B5/B6/safe storage must prove.
- **Decided:** `S4-D10` unlock (roadmap plan text); `S4-A2` parked passes.

#### 11. Band Open Core Design.html

- **For:** Prime `wf build` opens bands; **N0 at 3000 first**; copy safe-storage draft into N0 when opened.
- **Prima:** `S4-A1`, `S4-A6` (SEQ-FILE-PLAN framing pages in N0 band—no seated page numbers).

#### 12. Stage 4 Labs Core Design.html

- **For:** N7 `3700–3799`—trial B5/B6 smoke themes after N0 spec (`S4-A8`).

### Stage 4 — Prima assumptions index (`STAGE4-ASSUMPTIONS.md`)

| Id | Short |
|----|--------|
| S4-A1 | N0 at 3000 before other bands |
| S4-A2 | Design OK; passes parked |
| S4-A3 | Example desk `90.50.10` |
| S4-A4 | K5 per spec proposal until Matthew rules |
| S4-A5 | B6 recovery roll-back per spec proposal |
| S4-A6 | N0 may hold SEQ-FILE-PLAN framing (no seated numbers) |
| S4-A7 | N4 job range inside 3400 TBD |
| S4-A8 | Labs: B5/B6 smoke themes |
| S4-A9 | K1/K2 on Journal as spec proposals |
| S4-A10 | C28 on Locked Face 00 as spec proposal |

### Stage 4 — gaps that block a clean framing read

1. **Prerequisites:** Overview says Stage 3; roadmap Stage 4 “Needs” lists K5, K1, K2, C28—several still **proposal-only** on cores.
2. **Journal on disk:** K1 proposal on core; `STAGE5-ASSUMPTIONS.md` says journal path stays abstract until seated (cross-stage).
3. **Id collision hygiene:** `QUESTIONS-FOR-PRIMA.md` asks whether `S4-D10` on NN01 unlock vs `S4-D5` on Five-Step (R37 delivery id) is the intended split.
4. **B6 detail:** Full crash table lives in spec; Recovery core summarizes—reader must jump to `CORE-AND-TOOLS-SPEC.md` §B6 for depth.
5. **Stage 2 wording in diagrams:** NN00/Band Open reference “Stage 2 pattern” (register/band open)—fine for geometry; don’t read that as “Stage 2 = lock.”

### Stage 4 — questions already open (`QUESTIONS-FOR-PRIMA.md`)

- Batch 1: none.  
- Batch 2: K5, K1, K2, C28 drawn—**await Matthew rules** (recorded as answered for Prima batch 2, not Director seated).  
- Optional: `S4-D10` id split; journal path on Band Open when N0 opens; confirm Stage 5 hold until Stage 4 batch 2 reviewed.

---

## Stage 5 — Talk through the compute

### What the stage is trying to do

**Roadmap name:** *Talk through the compute* (`ROADMAP-2026-11-18.md` §3).

**Matthew (t288u, `S5-D1`):** *“I think we need a system like the grok bots ability to talk to each other for but we have the compute to do. So we keep the hold system honest from breaking or drifting.”*

**Plain goal:** Bot coordination **only through the compute**, on the **hash-chained page log**, with **grants** (axiom 1), so a person can read every bot-to-bot word—fixing chat loss on the WF bench.

**Page space:** `4000–4999`; N0 `4000`, N4 `4400`, N7 `4700` (`S5-D3`).

**Built (roadmap plan text `S5-D2`):** messages as log entries; sender/recipient/what it answers; bots read from compute only; **Prima proposal:** pass-scoped messages on that page’s log.

**Unlock (`S5-D4`, roadmap plan text—labeled “Matthew's words” on Overview but provenance is roadmap verbatim):** *“today bots talk outside the record… After this, every word between bots can be checked by a person.”*

**Depends (conflicted):** Overview banner: Stage 2 lock + Stage 4 safe storage (see stale/conflict section). Roadmap: locked door (2) + safe storage (4) + later K14, grants, QD56.

### Core pages (read order from `STAGE5-CORE-LIST.md`)

#### 1. Stage 5 Overview Core Design.html

- **For:** Thousand, core chain (grant → message → page log → read via compute), t288u + roadmap built/unlock.
- **Matthew's words:** `S5-D1` (t288u quote above).
- **Decided (plan text):** `S5-D2`, `S5-D4`.
- **Prima in prose:** S5-A4 pass messages; S5-A6 page log authoritative; S5-A2 parked.

#### 2. Message as Log Entry Core Design.html

- **For:** One append-only chained line; fields; **same face 09 chain** as writes.
- **Decided:** `S5-D2` (subset of roadmap built)—plan text.
- **Prima:** `S5-A8` `kind: message`, no sibling stream; screen notes `S5-A9` GET /inbox view-only.
- **Proposal:** K14 verbatim relay before pass-on — spec §K14.

#### 3. Pass Messages on Page Log Core Design.html

- **For:** S5-P1—traffic about a pass lives on **that page’s log**; inbox/observer feed is **view only** (S5-A6).
- **Proposal:** `S5-P1` / `S5-A4`—roadmap Prima proposal; Matthew decides.

#### 4. Who May Message Whom Core Design.html

- **For:** Grants before append; compute enforces axiom 1; refuse with reason.
- **Decided:** Ax.1 full text — `docs/spec/Axioms.md` axiom 1 (governing prose, not Matthew quote).
- **Prima:** `S5-A7` grant **storage shape TBD**—design shows logged grant only.

#### 5. Bots Read from Compute Core Design.html

- **For:** No peer reads; delivery/inbox via compute; honest/drift framing tied to unlock narrative.
- **Decided:** `S5-D2` bullet “bots read… never from each other directly”—roadmap plan text.
- **Framing only:** QD56 HTTP one way in — `WORKING-PATH-QD53-QD57.md` (Stage 7 detail).

#### 6–8. NN00, NN01, Band Open

- **For:** Same fractal as prior stages at 4000/4400/4700; **N0 first** (`S5-A1`); masters frame message-log proof.
- **Decided:** `S5-D3` map; `S5-D4` on NN01 (roadmap unlock text); `S5-A2` parked.

#### 9. Stage 5 Labs Core Design.html

- **For:** N7 `4700–4799`—grant refuse, chain replay, deliver round-trip (`S5-A5`).

### Stage 5 — Prima assumptions index (`STAGE5-ASSUMPTIONS.md`)

| Id | Short |
|----|--------|
| S5-A1 | N0 at 4000 first |
| S5-A2 | Design OK; passes parked |
| S5-A3 | Example desk `90.50.10` |
| S5-A4 | Pass-scoped messages (S5-P1) |
| S5-A5 | Labs: grant refuse, replay, round-trip |
| S5-A6 | Page log authoritative; inbox projects |
| S5-A7 | Grant storage TBD |
| S5-A8 | Messages on face 09 same chain, `kind: message` |
| S5-A9 | `GET /inbox` enough; no push in Stage 5 framing |

### Stage 5 — gaps that block a clean framing read

1. **Prerequisite story** vs Matthew 2026-12-09 Stage 2 reframing (see conflicts).
2. **S5-P1** still roadmap Prima proposal—not Matthew seated.
3. **K14** open on Message core—relay citation shape TBD.
4. **Grant storage** explicitly TBD (`S5-A7`)—framing shows idea only.
5. **Overview “Matthew's words” header** includes `S5-D4` whose card cites **roadmap plan text**—easy to misread as t288u.
6. **Left out intentionally** (`STAGE5-CORE-LIST.md`): seated pass bodies, on-disk file split, MCP adapter (Stage 7).

### Stage 5 — questions already open (`QUESTIONS-FOR-PRIMA.md`)

- Blocking: **none** for framing (Prima 2026-12-09 answers recorded for S5-A6–A9, unlock on Overview, grant shape TBD).
- Stage 6 journal/day view should cite S5-A6 when drawn (forward note only).

---

## Cross-check against Director rulings and roadmap

| Topic | Ruling / source | Stage 4 core | Stage 5 core |
|-------|-----------------|--------------|--------------|
| Small files + export | R26 | Small Files `S4-D2` | — |
| Face 04 human-readable | R27 | Small Files `S4-D3` | — |
| Face 00 list vs index positions | R32 “I agree” | Page Index `S4-D4` | — |
| Registry locked/open | R36 | Locked Face 00 `S4-D6` | — |
| Delivery id immutable | R37.2 | Five-Step `S4-D5` | — |
| Journal min/max | R37.9 | Journal `S4-D9` | — |
| Talk via compute | t288u in roadmap | — | Overview `S5-D1` |
| Authority granted | Axiom 1 | — | Who May Message |
| Stage 2 identity | t832u Workshop Manager | — | **Not updated** on S5 Overview dependency |

**Roadmap still lists Stage 2 as “Lock the door”** while **Stage 2 Overview + Lock the Door core** reflect Matthew 2026-12-09—treat roadmap §3 Stage 2 title and Stage 5 “needs (2)” as **stale until roadmap is re-authored**, without overriding the December ruling.

---

## Summary findings

1. **Stage 4** is a coherent **storage-trust** stack (small files → five-step → recovery → index/chain → start-up, with journal and face-00 rules). Most **Director quotes** are seated on topic cores (R26, R27, R32, R36, R37.2, R37.9). **K1, K2, K5, C28, K4, B6 roll-back** remain **spec proposals** on the pages.
2. **Stage 5** is a coherent **conversation-trust** chain (grants → message lines on page log → read only via compute). **One clear Matthew quote** (`S5-D1` / t288u). **S5-P1 pass-on-page-log** is Prima/roadmap proposal. **S5-A6–A9** are Prima assumptions that close much framing but are not Director rulings.
3. **Largest framing hole:** dependency on **“Stage 2 lock”** in Stage 5 Overview and roadmap vs **Matthew 2026-12-09** moving lock to an **unnamed later stage** and making Stage 2 about the **Workshop Manager**.
4. **Second hole:** several **Decided** cards are **roadmap plan text**—useful for alignment but not the same as **Director's words** cards on Small Files / Journal / Locked Face 00.
5. **Execution:** both stages **parked for builder passes**; safe to read as design homework, not shipping scope.

---

## Director questions (parked — not decided here)

### Q1 — Which stage owns “lock the door” now?

**Question:** Matthew moved lock the door off Stage 2 on 2026-12-09 but did not name the target stage. What stage id should prerequisites cite?

**Why it matters:** Stage 5 Overview and roadmap still say Stage 2 lock; readers will plan build order wrong.

**Options:** (A) New later stage number on roadmap only. (B) Keep K8 under old “stage 2” id but rename stage 2 in roadmap to Workshop Manager and move K8 block. (C) Stage 5 depends only on Stage 3 + 4 until lock is re-seated elsewhere.

**Suggested default:** None—record conflict until Matthew names the stage; do not rewrite roadmap in this fire-sale.

---

### Q2 — Stage 5 prerequisite strip

**Question:** Should Stage 5 framing require “lock the door” at all, or Stage 3 first proof + Stage 4 safe storage only?

**Why it matters:** Matches (or not) the December Stage 2 reframing and what bots need before on-record messaging.

**Options:** (A) Keep lock as explicit need (update stage number when Q1 answered). (B) Drop lock from Stage 5 design cores; cite Stage 3+4 only. (C) Cite “proven gate / books write policy” without naming a stage.

**Suggested default:** None—wait for Q1 + Matthew.

---

### Q3 — Seat S5-P1 (pass messages on page log)?

**Question:** Adopt roadmap Prima proposal: messages about a pass land on that page’s log?

**Why it matters:** Central to Pass Messages core and inbox-as-projection story (S5-A6).

**Options:** (A) Yes, Director words card. (B) No—messages live elsewhere (specify). (C) Yes but only for certain message kinds.

**Suggested default:** None—proposal only today (`S5-P1`, `S5-A4`).

---

### Q4 — Rule on spec proposals K1, K2, K5, C28 (Stage 4)

**Question:** Matthew rules on K1, K2, K5, C28 as drawn on Journal, Start-up Check, and Locked Face 00 cores?

**Why it matters:** Roadmap lists them under Stage 4 built; cores still label them proposals.

**Options:** (A) Adopt spec proposed answers as stated. (B) Adopt with edits (new cards). (C) Reject/park individual items.

**Suggested default:** None—`QUESTIONS-FOR-PRIMA.md` already marks batch 2 as drawn awaiting Matthew.

---

### Q5 — S4-D10 id on NN01 unlock line

**Question:** Is it OK that NN01 uses decided id `S4-D10` for the Stage 4 unlock roadmap line while `S4-D5` holds R37 delivery id on Five-Step?

**Why it matters:** Indexing/decided-card hygiene for reviewers and later seating.

**Options:** (A) Yes, keep split. (B) Renumber unlock id on a future edit pass (not this fire-sale). (C) Merge ids (likely confusing).

**Suggested default:** None—optional Prima follow-up in `QUESTIONS-FOR-PRIMA.md`.

---

### Q6 — Journal path when N0 opens at 3000

**Question:** When Stage 4 N0 opens, should Band Open / wf copy mention journal path on disk, or stay abstract until seated?

**Why it matters:** K1 still proposal; `STAGE5-ASSUMPTIONS.md` says stay abstract cross-stage.

**Options:** (A) Abstract until Matthew seats K1. (B) Show example path in wf screen copy only. (C) Show path in Band Open core when N0 opens.

**Suggested default:** None—optional Prima item; (A) matches current assumptions.

---

*Survey author: Cursor (designer) · Model: Cursor (designer)*