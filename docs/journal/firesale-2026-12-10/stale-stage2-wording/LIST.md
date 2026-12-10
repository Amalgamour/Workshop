# Stale Stage 2 wording — checker list

**Run:** 2026-12-10  
**Survey ref:** `cursor/stage2-cores-2026-12-09`  
**Ruling:** Matthew, 2026-12-09 (t832u): Stage 2 = Workshop Manager (four goals); **lock the door** moves to a **later stage** (unnamed). Goal 3 sign-in is **not** secured login.

**Kinds:** `proposal` = Stage 2/3 core HTML or core-adjacent lists under `docs/design/cores/`; `older roadmap` = `docs/design/ROADMAP-2026-11-18.md`; `trial note` = firesale journal notes or version-change logs (not seated design).

Firesale branches fetched for journal framing notes; duplicate copies of the same path on other firesale branches match the starting ref and are not listed twice.

---

## A. Still names Stage 2 as lock the door (or Stage 2 built list = gate)

| Branch | Path | Line | Quoted words | Kind |
|--------|------|-----:|--------------|------|
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 58 | `\| 2 Lock the door \| Only the compute can write the books.` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 79 | `### Stage 2. Lock the door (K8 step 1)` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 80 | `Built: a separate machine account owns books/; writer list moves out of books/; refuse, not cut; fsync.` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 81 | `Unlocks: nothing can go around the gate (B1), so every later proof means something.` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 163 | `**D2 (K8). Build order: lock the door, first proof on today's log, crash tests, then small files?**` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 164 | `Proposed: yes (stages 2, 3, 4).` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 414 | `- **Stage 2:** the kernel gets its own machine account for books/, pages/ and the pinned binaries (extends decision D3).` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 452 | `whether t424.md:12 also moves stage 2 "Lock the` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 453 | `door" (:56, :77-80) and the guard's stage 2-6 items (:412-415).` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 472 | `1. Stage 2, "Lock the door" (:56, :77-80), is parked with security until the build is` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 476 | `ahead, every proof marked "door open: not proof" until stage 2 lands).` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 487 | `2. Stages 3 and 5 go ahead while stage 2 (lock the door) is parked: "Yes, stages 3 and` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/NIGHT-INDEX-2026-12-09.md` | 37 | `**Matthew / roadmap:** Stage 2 goal and K8 step 1 — compute-only writes (\`ROADMAP-2026-11-18.md\` §3).` | trial note |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/Lock the Door Core Design.html` | 239 | `AFTER STAGE 2 LOCK` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/Lock the Door Core Design.html` | 251 | `writer list file lives outside books/ (roadmap Stage 2 bullet)` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/Lock the Door Core Design.html` | 281 | `Roadmap Stage 2 built list (framing). Source: ROADMAP-2026-11-18.md §3 Stage 2 bullets.` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/Lock the Door Core Design.html` | 283 | `"a separate machine account owns books/; writer list moves out of books/; refuse, not cut; fsync"` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/NN01 Master Core Design.html` | 250 | `Lock the door on books writes` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/Stage 2 Overview Core Design.html` | 241 | `Red only compute writes after lock.` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/Stage 2 Labs Core Design.html` | 263 | `(1) Gate refuses direct \`books/\` write. (2) Writer list outside \`books/\`.` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/STAGE2-ASSUMPTIONS.md` | 17 | `First labs: direct-write refuse + writer list outside books (S2-Q9)` | trial note |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/STAGE2-CORE-LIST.md` | 36 | `roadmap text still says Stage 2 work is parked until the build is done` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/QUOTE-AUDIT-2026-12-09.md` | 32 | `Roadmap Stage 2 built list (framing). Source: ROADMAP-2026-11-18.md §3 Stage 2 bullets.` | trial note |

---

## B. Pins locked door to stage 2 (dependencies / Stage 3 story)

| Branch | Path | Line | Quoted words | Kind |
|--------|------|-----:|--------------|------|
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 99 | `needs the locked door (2) and safe storage (4); the tools (6) then use it.` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 306 | `they need the locked door (stage 2), so nothing writes around the compute` | older roadmap |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage3/STAGE3-CORE-LIST.md` | 19 | `guard + Stage 2 dependency.` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage3/First Proof Core Design.html` | 238 | `Needs Stage 2 locked door and guard called.` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage3/Review Tool Core Design.html` | 256 | `Needs Stage 2 locked door; guard called on return (separate core)` | proposal |
| `firesale/stage3-framing-2026-12-10` | `docs/journal/firesale-2026-12-10/stage3-framing/FRAMING.md` | 18 | `Stage 2 "lock the door" first, guard called on jobs and returns` | trial note |

---

## C. Lock / gate wording still inside Stage 2 sign-in or coupled to Stage 2 timing

| Branch | Path | Line | Quoted words | Kind |
|--------|------|-----:|--------------|------|
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/Sign-in and Writer Core Design.html` | 230 | `After lock only compute writer for books.` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/Sign-in and Writer Core Design.html` | 234 | `compute only (Stage 2)` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/Sign-in and Writer Core Design.html` | 285 | `Sign-in and writer framing for locked door.` | proposal |

---

## D. Later work waits on Matthew unpark (Stage 2 passes / build)

| Branch | Path | Line | Quoted words | Kind |
|--------|------|-----:|--------------|------|
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/PRIMA-ANSWERS.md` | 9 | `\`05.NN\` builder passes stay parked until Matthew unparks.` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/QUESTIONS-FOR-PRIMA.md` | 15 | `Stage 2 builder passes stay parked until Matthew says otherwise (t829u, t830u).` | proposal |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/stage2/STAGE2-ASSUMPTIONS.md` | 7 | `\`05.NN\` passes stay parked (t829u, t830u)` | trial note |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/NIGHT-INDEX-2026-12-09.md` | 41 | `**Open for Matthew:** unpark Stage 2 builder passes` | trial note |
| `cursor/stage2-cores-2026-12-09` | `docs/design/cores/NIGHT-INDEX-2026-12-09.md` | 213 | `Parked on design pages until Matthew unparks seated passes` | trial note |
| `cursor/stage2-cores-2026-12-09` | `docs/design/ROADMAP-2026-11-18.md` | 473 | `done (t432.md:5; t424.md:12). Nothing above is deleted.` | older roadmap |

---

## E. Goal 3 described as secured sign-in (or “Goal 3 secured sign-in”)

No hit on `cursor/stage2-cores-2026-12-09` Stage 2 cores names goal 3 as secured login. `Stage 2 Overview Core Design.html` goal 3 card (line 231) matches Matthew’s unsecured wording.

| Branch | Path | Line | Quoted words | Kind |
|--------|------|-----:|--------------|------|
| `firesale/goal2-framing-2026-12-10` | `docs/journal/firesale-2026-12-10/goal2-framing/NOTE.md` | 36 | `Goal 3 secured sign-in` | trial note |

*(Firesale `signin-framing` and `wm-board-review` journals record **not** secured / out of scope for goal 3; not counted as stale hits.)*

---

## Summary

| Metric | Count |
|--------|------:|
| Section A | 23 |
| Section B | 6 |
| Section C | 3 |
| Section D | 6 |
| Section E | 1 |
| **Total hits** | **39** |

Checker: report only; no design, core, spike, wf, or v17 edits.