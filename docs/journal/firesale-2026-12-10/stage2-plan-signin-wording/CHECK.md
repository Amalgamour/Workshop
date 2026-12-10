# Stage 2 plan — sign-in vs lock-the-door wording check

Checker: Cursor (checker).  
Date: 10 Dec 2026.

## Scope

Read-only audit of `docs/journal/firesale-2026-12-10/stage2-plan/` on starting branch `firesale/stage2-plan-2026-12-10`.

No edits to the plan, work orders, or v17 design files.

## Starting branch tip

| Field | Value |
|---|---|
| Branch | `firesale/stage2-plan-2026-12-10` |
| Commit (full) | `d132c9b4ad3c2c83accf3498264e295b40f9cd5e` |
| Short | `d132c9b4` |

## Settled framing (2026-12-09, checker reference)

- Stage 2 has four goals; goal 3 is sign-in so the Workshop Manager knows who is working. It is **not** secured login.
- Matthew moved **lock the door** to a later stage (unnamed). Secured sign-in is later work and was **not** assigned to the lock-the-door stage.
- Writer list and machine account may belong with lock the door; that is **not** the same as sign-in waiting for lock the door.
- Framing first; do not propose hardening tonight. Matthew is not a gear.

## Stage 2 described as lock the door

**Count: 0.** No line in the plan or work orders says Stage 2 is lock the door or equivalent.

The plan consistently names Stage 2 as the Workshop Manager queue (for example `PLAN.md` lines 5, 39, 87).

## Real ties (sign-in / goal 3 / secured sign-in ↔ lock the door)

**Count: 0.**

A **real tie** here means the text schedules, defers, or equates goal 3, sign-in, or secured sign-in with building lock the door, or implies sign-in must wait on lock the door.

The queue builds unsecured sign-in in set 4 (`PLAN.md` set 4; `WO-S2-04-sign-in.md`) while S2-D12 keeps lock the door out of this stage (`PLAN.md` line 307; `PLAN.md` line 117).

### Near-miss (not counted as a real tie)

| File | Line | Text | Why not a real tie |
|---|---|---|---|
| `PLAN.md` | 361 | `The sign-in screen says the gate will refuse a books/ write.` | Gap table row describing **Stage 2 core drawing** vs wf today. It records source conflation; the work order explicitly does not add a `books/` refuse or writer list (`WO-S2-04-sign-in.md` line 44). |

## Lines coupling lock the door with sign-in themes (full inventory)

Grouped per checker instructions.

### A — Writer list / machine account only (lock the door stage; not sign-in deferral)

| File | Line | Quoted line |
|---|---|---|
| `PLAN.md` | 101 | `The cores' first lab themes were a refused books/ write and a writer list (S2-Q9). Those themes belong with lock the door.` |
| `PLAN.md` | 117 | `\| Lock the door \| Matthew moved it to a later stage (S2-D12). The core stays a drawing. No kernel page, no machine account, no writer list, no fsync pass. \|` |
| `PLAN.md` | 339 | `\| A-labs \| The first Stage 2 labs try the four goals. They do not try a books/ refuse or a writer list. \| S2-Q9 assumed the opposite. Matthew has not picked. This plan swaps them because S2-D12 moved the lock. \|` |
| `WO-S2-04-sign-in.md` | 44 | `5. The page source and the grant contain no clock server, no key, and no writer list.` |
| `WO-S2-04-sign-in.md` | 58 | `- S2-D12. The writer list and the machine account stay with lock the door.` |
| `WO-S2-06-goal-labs.md` | 20 | `These labs replace the cores' first lab themes (refuse a direct books/ write, and a writer list). Those themes moved with lock the door.` |
| `SAME-DAY.md` | 99 | `\| Machine account, writer list, books/ refuse, fsync \| Matthew moved lock the door to a later stage. The later stage is not named. \|` |

Note: `PLAN.md` line 101 and `WO-S2-06-goal-labs.md` line 20 also mention the **lab swap** and goal labs in adjacent sentences; only the writer-list / lock-the-door clause is classified in section A.

### B — Separation lines (lock later; sign-in in Stage 2; anti-tie)

| File | Line | Quoted line |
|---|---|---|
| `PLAN.md` | 25 | `… The cores' band-open screen and sign-in screen are ahead of that pin. … Lock the door stays later. …` |
| `PLAN.md` | 39 | `Stage 2 works toward the Workshop Manager. Matthew, 9 Dec 2026 (t832u), approved four goals. He moved lock the door to a later stage. The later stage is not named.` |
| `PLAN.md` | 45 | `3. Add sign-in, so the Workshop Manager knows who is working.` |
| `PLAN.md` | 90 | `\| 90.50.10.1404 \| Added job. Serves goal 3. \| Sign-in, so the view knows who is working. \| Add sign-in. Done when the view shows a local name, marked not secured, …` |
| `PLAN.md` | 307 | `\| S2-D12 \| Lock the door is a later stage. This queue does not build it. \|` |
| `PLAN.md` | 314 | `\| D139, D143, D145 \| Sign-in is local and not secured. Cloud waits. \|` |
| `PLAN.md` | 435 | `Why it matters. S2-Q9, a Prima assumption, named a books/ refuse and a writer list. You later moved lock the door out of Stage 2. This plan's labs try the board, the sign-in, and the walk instead.` |
| `WO-S2-04-sign-in.md` | 10 | `Goal 3. Add sign-in, so the Workshop Manager knows who is working.` |
| `WO-S2-04-sign-in.md` | 51 | `- D139. Sign-in is used now and is not secured. Make it work first.` |
| `WO-S2-06-goal-labs.md` | 57 | `- S2-D12. Lock-the-door labs are not this set.` |
| `SAME-DAY.md` | 82 | `\| 3. Sign-in: who is working \| 1404 \| A local name marked not secured, and a separate list of open claims \| WO-S2-04 \| 1703 \|` |
| `SAME-DAY.md` | 94 | `\| Prove a name before it counts as "who is working" \| D139 says make sign-in work before it is secured. D142 parks keys. \|` |

### C — Secured sign-in / keys later (not named as lock the door)

| File | Line | Quoted line |
|---|---|---|
| `WO-S2-04-sign-in.md` | 12 | `The Workshop Manager shows a person. It does not prove the person. Proof is a later stage (D139, D142).` |
| `WO-S2-04-sign-in.md` | 53 | `- D142. Keys stay in a later stage.` |
| `PLAN.md` | 121 | `\| Keys, cloud sign-in, per-builder key \| D139, D142, D143, D145. Local and unsecured first. Cloud waits. \|` |
| `PLAN.md` | 315 | `\| D142 \| Keys stay later. \|` |
| `PLAN.md` | 467 | `Why it matters. D150 gives the punch clock to Codex-2. D139 says sign-in works before it is secured. …` |

### D — Gap table: books/ / writer list deferred (not goal 3 schedule)

| File | Line | Quoted line |
|---|---|---|
| `PLAN.md` | 374 | `\| Only the compute writes books/. Writer list outside books/. fsync. \| Not in wf. Left for the later stage. Named here so the gap is visible. Not scheduled. \|` |

## Swap proposals until Matthew says yes

| File | Line | Quoted line |
|---|---|---|
| `PLAN.md` | 101 | `… The lab pages below try the four goals. That swap is a proposal. See the questions.` |
| `WO-S2-06-goal-labs.md` | 20 | `… The swap is a proposal until Matthew says yes. If he says no, this order stops and the old themes stay unbuilt anyway, because t813u says we do not add that lock in this stage.` |

Related (proposal language, not the lab-theme swap):

| File | Line | Quoted line |
|---|---|---|
| `WO-S2-01-plan-band.md` | 18 | `Each line is still a proposal until Matthew keeps it or changes it.` |
| `PLAN.md` | 52 | `**Proposal** on a face 01 line means Prima's suggested MVP. It is not a ruling.` |
| `PLAN.md` | 133 | `Face 01 lines above are proposals. Prime writes the real face 01 with wf face-write after Matthew says the passes may open.` |

### Does the swap proposal put Matthew in the build path?

**Recorded: yes, as approver — not as a gear.**

- `WO-S2-06-goal-labs.md` line 20 stops set 6 if Matthew says no to the lab-theme swap; it does **not** say later sign-in or goal 3 work waits on Matthew to unpark anything.
- `PLAN.md` Q6 (`PLAN.md` lines 433–439) uses a **suggested default (a)** on silence for goal-themed labs; that differs from WO-S2-06’s hard “until Matthew says yes” gate (see questions for Prima).
- Matthew appears elsewhere as **go / yes** for passes opening and band open (`PLAN.md` lines 165, 239, 290; `WO-S2-07-band-open.md` line 7), which is product ownership, not builder execution.

## Questions parked for Prima

1. **Lab swap gate vs Q6 default.** Should set 6 follow `WO-S2-06` line 20 (explicit yes on the swap) or Q6’s default (a) on silence?
2. **PLAN.md line 361.** Should the gap row stay as-is to document core conflation, or should face 01 / plan text explicitly divorce “sign-in screen” from `books/` refuse in the drawing citation?
3. **Q10 option (b)** (`PLAN.md` line 469). Waiting on 0427’s clock for “who is working” is not lock the door, but it would defer goal 3’s default in set 4 — is (b) only a foil option?

## Checker result

| Metric | Value |
|---|---|
| Real ties (sign-in / goal 3 / secured ↔ lock the door) | **0** |
| Stage 2 is lock the door | **0** |
| Writer-list / machine-account-with-lock lines (section A) | **7** |

Plan and work orders align with settled framing: goal 3 is unsecured sign-in in this queue; lock the door and writer list / machine account are later; no line makes sign-in wait on lock the door.