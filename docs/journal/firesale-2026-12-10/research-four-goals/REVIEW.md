# Research review: four Stage 2 WM goals

**Checker:** Cursor (trial branch review, report only)  
**Starting point:** `cursor/wm-research-2026-12-09` @ `8827b915befd1e2031049654bb3082734df2d974`  
**Research read:** `docs/design/wm-research/RESEARCH.html`, `docs/design/wm-research/RESEARCH-TEMPLATES.html`  
**Cross-check:** `docs/design/cores/stage2/Stage 2 Overview Core Design.html` on `origin/cursor/stage2-cores-2026-12-09` @ `06a75717687a097686251e6c04cec28207bdae7b` (proposal, not seated)  
**Settled baseline (Matthew, 2026-12-09):** four WM goals; lock the door moved to a later stage (unnamed); Goal 3 is sign-in awareness, not secured login; Matthew is not a process gear (rulings + Stage 1 go/hold/redo only; Stage 1 still needs his wf verification, not done). Pass cycle: **packed** before issue; **ready** after issue until claimed; **open** after claim; stored tail stays **pack** after pack and after issue. Claims table: every live pass that still has a claim (including return and review); **claimed by** = current pass claim; **lock held by** = separate lockout.

Both research HTML files are marked **proposal, not seated**.

---

## Goal 1 — Start the Workshop Manager (see work without running commands)

**Verdict: Helps.**

`RESEARCH-TEMPLATES.html` maps Goal 1 directly to WM demo 01 as a local read-only UI over a wf log snapshot:

> **Goal 1, start the Workshop Manager.** Build WM demo 01 as it is designed: a local, read-only page over a wf log snapshot.  
> — `docs/design/wm-research/RESEARCH-TEMPLATES.html`, line 161

`RESEARCH.html` aligns on read-only WM in the build stack (layer 5 reads log; Stage 2 write path stays on wf):

> **Reads log · board UI**  
> — `docs/design/wm-research/RESEARCH.html`, lines 113–114 (diagram subtext)

> **read only (S2)**  
> — `docs/design/wm-research/RESEARCH.html`, line 120

**Silent on:** explicit “no terminal required” acceptance test; Stage 1 Matthew wf verification status (templates doc notes Stage 1 G6 not started but not the verification gap).

---

## Goal 2 — Show the board (holder, step, next)

**Verdict: Helps.**

`RESEARCH.html` states the board row model:

> **1 · Board** … Show holder, step, next. Log is truth; WM displays  
> — `docs/design/wm-research/RESEARCH.html`, line 81

`RESEARCH-TEMPLATES.html` repeats Goal 2 and ties display to wf derivation:

> **Goal 2, show the board.** Use wf's own rules for holder, step, and next. Test against `wf board` output.  
> — `docs/design/wm-research/RESEARCH-TEMPLATES.html`, line 161

Board policy language also supports **next**:

> "make policies explicit" = show **next** on every row: who owes the next move.  
> — `docs/design/wm-research/RESEARCH-TEMPLATES.html`, line 38

**Conflicts (partial):** pass-cycle wording in `RESEARCH-TEMPLATES.html` drops **packed** and **open** in places (see Conflicts). Neither HTML spells the **claims table** rules (live passes through return/review; claimed by vs lock held by) beyond a short D152 reference.

**Silent on:** stored tail stays **pack** after pack and after issue.

---

## Goal 3 — Add sign-in (WM knows who is working; not secured login)

**Verdict: Helps.**

Explicit Goal 3 mapping and non-secured wording:

> **Goal 3, add sign-in.** A name picker marked "not secured", then the local punch clock (D139, D146).  
> — `docs/design/wm-research/RESEARCH-TEMPLATES.html`, line 161

> **6  Sign-in and clock     who is working          (local, not secured first)**  
> — `docs/design/wm-research/RESEARCH-TEMPLATES.html`, lines 152–153 (layer stack)

`RESEARCH.html` lists a read-only “Who is working” screen:

> **Who is working** | Claims + clock (sample) | None  
> — `docs/design/wm-research/RESEARCH.html`, line 182

Research **flags** stale “lock first” industry habit and keeps sign-in in Stage 2:

> **t832u:** lock the door moved to a later stage. Sign-in is local and not secured first (D139, D143, D145).  
> — `docs/design/wm-research/RESEARCH-TEMPLATES.html`, line 164 (conflict row K5)

> **t832u:** sign-in is a Stage 2 goal; locking is later. The line is stale.  
> — `docs/design/wm-research/RESEARCH-TEMPLATES.html`, line 164 (conflict row K8, re Stage 2 core list item 6)

**Silent on:** claims table shape for sign-in/clock merge; secured login correctly deferred but not tied to a named later stage.

---

## Goal 4 — Connect wf (board and sign-in read what wf records)

**Verdict: Helps.**

> **2 · wf stays clerk** … Stage 2 connects wm to wf. Claim, return, check, close stay on the log.  
> — `docs/design/wm-research/RESEARCH.html`, line 82

> **Goal 4, connect wf.** The Workshop Manager reads the live wf log instead of a snapshot.  
> — `docs/design/wm-research/RESEARCH-TEMPLATES.html`, line 161

Single-writer rule supports read path from wf only:

> **One writer.** Everything goes through wf. The board and clock never write wf.  
> — `docs/design/wm-research/RESEARCH-TEMPLATES.html`, line 159

**Silent on:** incremental cutover details (snapshot → live); acceptable lag/reload behavior.

---

## Lock the door / sign-in wording inside research

Research generally **moves lock the door later** and **does not** make secured sign-in a Stage 2 gate:

| Location | Wording |
|----------|---------|
| `RESEARCH.html` line 86 | Build order … **Lock the door is a later stage (S2-D12).** |
| `RESEARCH.html` lines 205–210 | Diagram “LATER STAGE” box: **lock the door**; figcaption: **Lock the door moved out of Stage 2 (S2-D12).** |
| `RESEARCH.html` line 239 | **Lock the door is a later stage, not Stage 2.** |
| `RESEARCH-TEMPLATES.html` line 162 | **Later:** … **lock the door**, hosting. |
| `RESEARCH-TEMPLATES.html` line 164 (K5, K8) | Separates industry “lock sign-in first” and stale core-list line from t832u / D139. |

**No research line found** that assigns **lock the door** as a Stage 2 goal. Sign-in is not tied to “after the door locks” in the research body (K8 calls that stale **elsewhere**).

**Stage 2 Overview** (proposal, not seated) matches the four goals and S2-D12 on the branch cited above; its pass-cycle caption still shortens to `draft → ready → return → review → closed` (overview line 272), which is weaker than Matthew’s packed/ready/open sequence — research checker note only, not seated law.

---

## Conflicts with settled decisions

1. **Pass cycle shortened (packed / open omitted)** — `RESEARCH-TEMPLATES.html` line 36: work order states listed as `draft, ready, return, review, or closed` with no **packed**, **ready-after-issue**, or **open** after claim. Conflicts Matthew’s packed → ready (until claimed) → open sequence. Same file line 164 (K3 “What we keep”) lists `draft, ready, return, review, closed` only. **`RESEARCH.html` line 153** is aligned: `draft → packed → ready (issued, not claimed) → open → return → review → closed`.

2. **Claim vs lock conflation** — `RESEARCH-TEMPLATES.html` line 40: “filing a return drops the **claim and lock** in the same step.” Settled display treats **claimed by** and **lock held by** as separate fields; dropping both in one sentence blurs that separation even if wf may record both on return.

3. **“What Matthew sees” framing** — `RESEARCH.html` line 174: section title centers Matthew as the viewer. Acceptable for WM demo narrative if builders/models use the app; does not by itself make him a gear. Research does **not** state that Matthew must run wf for Stage 1 verification (still outstanding).

4. **Board columns vs pass words** — `RESEARCH-TEMPLATES.html` line 38: columns Draft, Ready, Working, … mixes board views with pass cycle; K3 says Assigned/Working are views, but line 36 omits **open** as a pass state. Risk of implementers mapping columns to wrong tail without `RESEARCH.html` line 153.

5. **Build order emphasis** — `RESEARCH.html` line 86: `Derive board → read-only WM → sign-in view → …` before live wf (Goal 4). Not a ruling conflict; snapshot-first matches `RESEARCH-TEMPLATES.html` line 161 then 161 (Goals 1 then 4).

6. **Sign-in as move condition** — `RESEARCH-TEMPLATES.html` line 44: `condition = sign-in and grant` for gated moves. Describes post-Stage-2 enforcement shape; does not override “not secured” for Goal 3 display, but could be read as early lockout if built too soon.

---

## Open questions for Prima

- Reconcile **pass cycle** text across `RESEARCH-TEMPLATES.html` (lines 36, 164 K3) with Matthew’s packed / ready / open tails and **pack** stored tail after issue (`RESEARCH.html` line 153 is the model to propagate).
- Specify **claims table** in WM demo terms: all live claimed passes through return/review; columns **claimed by** vs **lock held by** (research only cites D152 in passing, line 42).
- **Which later stage** owns lock the door (research and overview both leave unnamed; `RESEARCH-TEMPLATES.html` line 169).
- **Q30** template page numbering and **N2** assignment/session faces (already listed research open items, line 169).
- **Goal 1 → Goal 4** cutover: when snapshot WM is “done” vs live log required.
- **Stage 1 verification:** research notes G6/templates gaps (line 33) but not Matthew wf sign-off; track without adding Matthew as a build-time dependency.

---

## Summary verdicts

| Goal | Verdict |
|------|---------|
| 1 Start WM | **Helps** — read-only WM / demo 01 over log snapshot. |
| 2 Board | **Helps** — holder, step, next; **partial conflict** on pass-state wording in templates doc. |
| 3 Sign-in | **Helps** — local, not secured; **silent** on claims table UI detail. |
| 4 Connect wf | **Helps** — live log read; wf stays clerk. |

**Conflict list (action for Prima, not Matthew):** shortened pass cycle in `RESEARCH-TEMPLATES.html`; claim/lock single-step wording; column/state ambiguity; enforce Goal 3 “not secured” if building gate conditions early.

---

*Report only. No research, Stage 2 core, or v17 design files edited.*