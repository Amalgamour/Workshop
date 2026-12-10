# Stage 2 queued plan — checker report

Date: 10 Dec 2026.  
Checker: Cursor (checker).  
Plan branch read: `firesale/stage2-plan-2026-12-10` (tip `d132c9b4`).  
Overview read: `cursor/stage2-cores-2026-12-09` at `06a75717` (`STAGE2-CORE-LIST.md` and related cores index).  
This report does not edit the plan, work orders, or core pages. It is not a pack and does not open a pass.

## Verdict in one breath

Sets 1 through 6 (22 passes) line up with Matthew’s four Stage 2 goals from 9 Dec 2026 (t832u). Lock the door is not built in the queue; it is deferred with S2-D12 and t813u. Sets 7 and 8 are band-open framing and correctly wait on a separate yes and on a wf tree that has `wf build`. The plan keeps Matthew as Director (rulings and Stage 1 go/hold/redo), not as someone who types wf. Several page numbers and every face 01 MVP line are proposals until he keeps or changes them. Eleven plan questions remain for him; one of them (Q8) is already settled by seated spec notes.

---

## Each goal — does the queue cover it?

| # | Goal (Matthew, t832u) | Covered? | Where in the queue | Caveat |
|---|------------------------|----------|-------------------|--------|
| 1 | Start the Workshop Manager so you can see the work without running commands | **Yes** | Page `1402`, set 2 (WO-S2-02), walk `1406`, lab `1704` | Shape is a **local browser page** (plan Q9, default a). That is Prima’s proposal, not a separate Matthew ruling. Depends on set 1 and on Q1 go. |
| 2 | Show the board: who holds each page, what step it is on, what is next | **Yes** | Page `1403`, set 3 (WO-S2-03), lab `1702` | Rows use **claimed by** and **lock held by** (D152). That is wf pass/claim display, not “lock the door.” |
| 3 | Add sign-in so the Workshop Manager knows who is working | **Yes** | Page `1404`, set 4 (WO-S2-04), lab `1703` | Local name, **not secured**, plus open claims from the log (D139, D145). Does not build 0427 clock (D150, D146). Meaning of “who is working” is still Q10 for Matthew. |
| 4 | Start connecting wf so the board and sign-in read what wf records | **Yes** | Page `1405` in set 2 (WO-S2-02), board and sign-in read log in later sets | First slice is one field matches `wf board`; board and sign-in blocks extend in sets 3–4. Pin `f8ae3863` (D161) is enough for sets 1–6. |

Set 1 (`1002`–`1006`) documents goals, map, questions, and templates. It does not replace dev work but the queue treats it as prerequisite for numbered dev pages.

---

## Matthew’s rulings — fit

| Ruling | Plan behavior |
|--------|----------------|
| Four goals (t832u, S2-D13) | Stated in PLAN phase 1; traced in SAME-DAY §4; walk on `1406`. |
| Lock the door later (S2-D12) | Section 1.4 excludes kernel gate, machine account, writer list, fsync. Labs swap away from S2-Q9 lock themes by proposal. SAME-DAY §5 lists hardening as **report only**, not passes. |
| Framing first (t813u, S2-D10) | No guards or refuses in passes; WO-S2-07/08 say band open is framing, not the books lock. |
| Passes parked on design (S2-Q1, t829u/t830u) | Plan Q1 still asks whether Stage 1 **go** also opens Stage 2 passes; night index warns not to treat park as automatic go-day open. |

---

## Page numbers and text that are proposals, not rulings

**Named in cores but still design-only / not seated:** `1000`, `1001`, `1400`, `1401`, `1700`, `1701` (overview and core list status: proposal).

**Job and lab numbers added by this plan (RQ8 was TBD; Matthew has not confirmed the block):**  
`1002`, `1003`, `1004`, `1005`, `1006`, `1402`, `1403`, `1404`, `1405`, `1406`, `1407`, `1408`, `1702`, `1703`, `1704`, `1705`.

**Desk prefix:** all addresses use `90.50.10` as a proposal (plan S2-Q2 / question Q2).

**Face 01 MVP lines:** every line in PLAN phase 1 tables marked proposal; Prime writes face 01 after go, not the sub-lead.

**Other proposals wired into passes:** grant folders (`apps/wm/…`, `docs/stage2/plan-notes/`, `tests/stage2/`) per Q5; `role: master` on `1006` per Q11; lab theme swap (goal trials vs S2-Q9 lock themes) per Q6.

**Left empty by proposal default, not ruled out forever:** `1099`, `1499`, `1799` (Q4).

---

## Anything that builds “lock the door”

**No pass in sets 1–8** creates a kernel gate, machine account, writer list, `books/` refuse, or fsync work. PLAN §1.4 and SAME-DAY §5–6 state that explicitly.

**Not lock-the-door (do not confuse):**

- Board column **lock held by** (pages `1403`, set 3) — D152 wording for wf lock state on a pass.
- Sign-in **not secured** and **no writer list** (page `1404`) — framing per D139, S2-D12.
- Band open sets 7–8 — opens bands from templates; WO-S2-07 cites t813u: not the books lock.

**If Matthew chose plan Q6 option (b)** — labs about refuse/writer **without** building the lock — the plan still would not schedule kernel work, but it would steer lab pages back toward lock-the-door **themes**. That would fight S2-D12’s “later stage” spirit; default (a) avoids that.

**Hardening rows in SAME-DAY §5** (prove name, refuse rewritten log, etc.) are named and **not** turned into passes.

---

## Matthew must not be a gear

**No step requires Matthew to run wf.** Prime inits, writes faces, assigns and revokes sets, issues and closes. Sub-leads draft; checker is someone else (axiom 9, D159).

**Matthew touchpoints in the plan (intended):**

- New rulings: plan Q1–Q11; yes for band open (sets 7–8, Q7); Stage 1 go/hold/redo.
- Acceptance as Director: open the local view, follow the walk on `1406`, pass/fail lines — browser use, not terminal wf.

**Metadata only:** `wf init-page … --person matthew` in SAME-DAY is page person, not “Matthew runs init-page.”

**Morning inputs that are rulings, not commands:** words-file `<ref>`, build branch name, whether Q1 is (a).

---

## Parked questions an existing ruling already answers

| Plan Q | What the plan asks | Ruling or seated source | Effect |
|--------|--------------------|-------------------------|--------|
| **Q8** | Move Stage 1 labs off `0700`? | **Note 5** and **STAGE-PAGE-SPACES.md** (with **t434**): Stage 1 labs stay `0700–0799`; Stage 2+ labs use that stage’s **N7** (`1700–1799`). | Default **(a)** is already spec, not an open guess. Options (b) and (c) conflict with seated map. |
| **Q10**, option **(c)** | Use `wf work` session name as sign-in | **D161** (pin `f8ae3863`): no `wf work` on the pin; plan phase 4 gap table. | Option (c) is ruled out for the pin-based queue. |
| **Q6**, option **(b)** | Labs on S2-Q9 lock themes without building lock | **S2-D12**, **t813u**: lock enforcement is a later stage; Stage 2 frames first. | Describing gate refuse in labs does not build the lock, but it pulls Stage 2 labs toward a **deferred** goal; default (a) matches t832u goals. |
| **Q11**, option **(b)** | Seat `role: master` in wf now | No seating ruling; **S2-Q6** is a Prima assumption only. | *(Not fully answered — only option (b) is blocked as “no ruling to seat yet.”)* |

Partial pointers (not full answers to the whole question):

- **Q10** default (a): **D139**, **D145** — sign-in works local and unsecured before keys/cloud; supports browser name + claim list, does not pick (b) wait for 0427 by itself.
- **Q5** default (a): **D111** — code in the repo; does not name `apps/wm/` specifically.

---

## Open questions — no ruling covers these (four parts each)

These stay Matthew’s call. Wording matches the plan’s phase 5; the checker does not decide them.

### Q1. May Stage 2 passes open when Stage 1 is a go?

**Why it matters.** Cores still say builder passes are parked. If they stay parked, this plan waits. If the go opens them, Prime can init doors the same day.

**Options.** (a) The go opens Stage 2 passes. (b) Stage 2 stays parked until a separate sentence. (c) Only plan-band set 1 may open; dev and labs wait.

**Suggested default.** Plan uses (a) for same-day readiness; notes (b) as the safer read of S2-Q1 park until unpark.

---

### Q2. Do these pages live on desk `90.50.10`?

**Why it matters.** Every address and work order line uses that desk.

**Options.** (a) Keep `90.50.10`. (b) New desk for Stage 2. (c) New book on shelf 50.

**Suggested default.** (a). S2-Q2 was a Prima assumption, not a Matthew ruling.

---

### Q3. Are these page numbers the ones to reserve?

**Why it matters.** Cores left N4 job range TBD (RQ8). This plan fills `1002`–`1006`, `1402`–`1408`, `1702`–`1705`.

**Options.** (a) Reserve these numbers. (b) Reserve only six doors/masters; pick job numbers on the day. (c) Different block.

**Suggested default.** (a).

---

### Q4. Does the first band open also create NN99?

**Why it matters.** Note 2 names NN00 and NN99; wf does not create pointer pages; set 7 does not create `1099`, `1499`, `1799`.

**Options.** (a) Leave those three empty. (b) Prime inits pointer pages by hand in set 1. (c) Band open waits on wf change for pointers.

**Suggested default.** (a).

---

### Q5. Where does the Workshop Manager code live?

**Why it matters.** Grants and blank-paths for sets 2–6 depend on the folder.

**Options.** (a) `apps/wm/` in Workshop repo. (b) Continue `gbtest/wm-demo-01`. (c) Different repo.

**Suggested default.** (a). D111 only says “in the repo,” not this path.

---

### Q6. What do the first Stage 2 labs try?

**Why it matters.** S2-Q9 assumed `books/` refuse and writer list labs; lock moved later. Plan swaps to goal trials.

**Options.** (a) Labs try the four goals (set 6). (b) S2-Q9 themes on lab pages without building lock. (c) Open `1700`/`1701` only; add labs later.

**Suggested default.** (a).

---

### Q7. Is band open in this queue, and on which wf tree?

**Why it matters.** Sets 7–8 need `wf build` on work-session tip `e801b06f`, not on pin `f8ae3863`.

**Options.** (a) Queue sets 7–8; change work-session tree only after he names it; do not move pin in this plan. (b) Drop sets 7–8; Prime keeps hand init. (c) Move pin first (separate ruling like D161), then set 7.

**Suggested default.** (a). Sets 1–6 do not wait.

---

### Q9. Is the first view a local browser page?

**Why it matters.** Goal 1 is “without running commands.” Terminal `wf board` still needs a command.

**Options.** (a) Local browser page reading the log (sets 2–5). (b) Stay with `wf board` until Stage 7. (c) Extend 8 Dec demo.

**Suggested default.** (a).

---

### Q10. What counts as “who is working” in this stage?

**Why it matters.** D150 assigns punch-clock design to Codex-2; log knows claimants, not idle presence.

**Options.** (a) Local name, not secured, plus open-claims list; no clock states. (b) Wait for 0427 clock. (c) `wf work` session name — **ruled out on pin** (see table above).

**Suggested default.** (a).

---

### Q11. Do we seat `role: master` now?

**Why it matters.** S2-Q6 proposed `workflow` + `role: master`; wf has no such field; set 1 only writes words on `1006`.

**Options.** (a) Leave words as proposal on `1006`. (b) Seat type before NN01 init. (c) Drop role mark until later.

**Suggested default.** (a).

---

## Other checker notes

- **Sub-lead name on two doors:** plan refuses one name on two doors (wf lookup ambiguity). Set 6 uses a different name than sets 2–5 on `1400`.
- **`--blank-paths` must be non-empty** on pin: plan and SAME-DAY document workaround; not a Matthew question.
- **Self-check in PLAN header** claims local file read pass; this checker independently confirms structure (8 work orders, 8 sets, 29 passes, sets 3–8 in band) without running wf.
- **Sets 7–8** are optional to the four goals; correctly gated.

---

## References

- Plan: `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md`
- Same-day: `docs/journal/firesale-2026-12-10/stage2-plan/SAME-DAY.md`
- Work orders: `docs/journal/firesale-2026-12-10/stage2-plan/work-orders/WO-S2-01` … `WO-S2-08`
- Stage 2 overview: `docs/design/cores/stage2/STAGE2-CORE-LIST.md` on `06a75717`
- Prima answers (Stage 2): `docs/design/cores/stage2/PRIMA-ANSWERS.md`

Model: Cursor (checker)