# Morning draft missing-branches — independent checker

**Checker:** Cursor (checker).  
**Checker branch:** `firesale/morning-draft-missing-branches-check-2026-12-10`.  
**Note under review:** `docs/journal/firesale-2026-12-10/morning-draft-missing-branches/NOTE.md` on `firesale/morning-draft-missing-branches-2026-12-10` @ `8c9f832b04fed9126d0d20d9c73c71a8fbbd1230` (not edited).  
**Draft read (not edited):** `docs/journal/firesale-2026-12-10/morning-report-plain-scoped/DRAFT.md` on `firesale/morning-report-plain-scoped-2026-12-10` @ `ca13914e80065882980cf49c94db08bd56029512`.

## Verdict: **fail**

The note’s **name rule** (a branch counts as named only when the full `firesale/…` string appears in `DRAFT.md`) is applied consistently. All **19** finished-work rows are correctly **unnamed** by that rule (zero of the 19 branch strings appear in the draft).

The note **fails** as a gap list for Matthew-facing copy because the **finished work** section treats many **already narrated** results—and two branches that **should stay out**—as morning-report omissions.

### Fail reasons (finished-work list)

| Issue | Branches | Why it fails |
|-------|----------|----------------|
| Stale-lock material should not drive Matthew copy | `stale-lock-wording-2026-12-10`, `stale-lock-proposals-2026-12-10` | The scoped draft cites `firesale/stale-stage2-wording-2026-12-10` for the standing-doc inventory. It does **not** surface the stale-lock wording inventory or checker proposals. Those belong out of the delivered report, not in “finished work still missing.” |
| Superseded intermediate | `book-setup-goals-fix-2026-12-10` | The draft names the **passed** copy on `firesale/book-setup-goals-fix-2-2026-12-10` and states the first fix **failed**. Treating `book-setup-goals-fix` as unfinished report work double-counts a goal comparison already covered. |
| Prose already covers the result | **16** other finished-work rows (see table) | Under the note’s own framing, “unnamed” ≠ “undescribed.” The draft describes the same overnight results in prose without pinning most goal/framing branch strings. |

---

## Origin and split counts (`NOTE.md`)

| Metric | NOTE value | Checker |
|--------|----------:|---------|
| Origin `firesale/*` heads @ 2026-12-10 02:56:08 EST | 186 | **Accept** — snapshot stamp is documented; live `origin` head count now differs (187 at check time). |
| Named in scoped `DRAFT.md` | 57 | **57 ± 1** — `rg` finds **58** distinct `` `firesale/…` `` strings on draft @ `ca13914e`, including the draft’s self-branch line; substantive named pins align with **57**. |
| Unnamed on origin | 129 | **OK** — 186 − 57 = 129. |
| Unnamed — finished work | 19 | **Listed** — 19 rows under finished work. |
| Unnamed — checkers / reviews | 71 | **OK** — list length 71. |
| Unnamed — index / night summary | 4 | **OK** — list length 4. |
| Unnamed — stay out | 35 | **OK** — list length 35; 19 + 71 + 4 + 35 = 129. |

---

## Nineteen finished-work branches vs scoped draft (prose)

**Described in draft:** **17** of **19** (result already narrated for Matthew-facing copy).  
**Not described:** **2** (`stage1-aid`, `wf-hostile-groups`).

| # | Branch | Described in prose? | Draft quote (if yes) |
|---|--------|---------------------|----------------------|
| 1 | `firesale/board-spike-two-column-header-2026-12-10` | **Yes** | **Two-column proposal (on the proposal branches at the first pins, not applied there):** replace **Held / lock** with **two** headers — **Claimed by** and **Lock held by**. |
| 2 | `firesale/book-page-kinds-compare-2026-12-10` | **Yes** | **Page kinds and book compare** — trial how NN job kinds read against book rows. |
| 3 | `firesale/book-setup-goals-fix-2026-12-10` | **Yes** (via fix-2; do not list as gap) | Checked copy: … on `firesale/book-setup-goals-fix-2-2026-12-10` … A **first** copy fix still failed on **three more** cites. The **second** copy **passed**. |
| 4 | `firesale/goal1-framing-2026-12-10` | **Yes** | **Per-goal framing** — trial notes and checkers on goal 1, goal 2, goal 2 fix-2, goal 4, and sign-in framing spell each goal in plain words for WM copy. |
| 5 | `firesale/goal2-framing-2026-12-10` | **Yes** | (same per-goal line) |
| 6 | `firesale/goal2-framing-fix-2-2026-12-10` | **Yes** | (same per-goal line; also checks summary cites goal2 fix-2) |
| 7 | `firesale/goal2-framing-fix-2026-12-10` | **Yes** (superseded by fix-2 in copy) | (same per-goal line — goal 2 fix-2 is the settled pin; intermediate fix branch not required in report) |
| 8 | `firesale/goal4-framing-2026-12-10` | **Yes** | (same per-goal line) |
| 9 | `firesale/live-board-book-header-2026-12-10` | **Yes** | ## Later note — live board book header (proposed only) … book table header … **Held / lock** … claims labels already match the settled wording. |
| 10 | `firesale/page-kinds-2026-12-10` | **Yes** | The note compares … trial journals from **book setup**, **page kinds**, **book–page-kinds compare**, and **template compute**. |
| 11 | `firesale/research-pass-cycle-list-2026-12-10` | **Yes** | The pass-cycle inventory marks **sixteen** broader **Omit** rows. **Do not use 16** as the pass-cycle mismatch count. Only **two** template lines are cycle-list gaps. |
| 12 | `firesale/signin-framing-2026-12-10` | **Yes** | Five are in `signin-framing/NOTE.md`. … **Per-goal framing** … sign-in framing … ## Live board vs sign-in framing (note) |
| 13 | `firesale/signin-live-board-2026-12-10` | **Yes** (corrected pin in draft) | The **live board** and the **sign-in framing** agree on an **unsecured local name**, **Who is looking**, kept **separate** from **Claimed by**, which comes from the log. |
| 14 | `firesale/stage1-aid-2026-12-10` | **No** | (no optional Stage 1 short-aid line; draft covers checklist, aid-path, snags, newcomer, hostile pass, wf map) |
| 15 | `firesale/stage6-7-framing-2026-12-10` | **Yes** | **Stage 6–7 and 8–9 surveys** extend the same plain-words inventory for later bands. |
| 16 | `firesale/stage8-9-framing-2026-12-10` | **Yes** | (same line) |
| 17 | `firesale/stale-lock-proposals-2026-12-10` | **N/A — stay out** | Draft uses **Stale Stage 2 / lock inventory** — `firesale/stale-stage2-wording-2026-12-10` … Do not list stale-lock proposals as missing finished work. |
| 18 | `firesale/stale-lock-wording-2026-12-10` | **N/A — stay out** | (same — cite stale-stage2-wording only) |
| 19 | `firesale/wf-hostile-groups-2026-12-10` | **No** | Draft reports `firesale/wf-hostile-2026-12-10` stress pass and “wf hostile findings are recorded” but does not narrate the **hostile-groups** overnight grouping branch. |

### Known-case spot checks

| Case | Result |
|------|--------|
| Per-goal framing without goal branch strings | **Pass** — per-goal paragraph covers goals 1, 2, fix-2, 4, sign-in. |
| Page kinds + book compare | **Pass** — dedicated spike subsection + book-setup-goals note prose. |
| Stage 6–7 and 8–9 surveys | **Pass** — single survey sentence in Stage 3+ section. |
| Sign-in framing + open-pass inventory | **Pass** — `signin-framing/NOTE.md` in claims inventory; live-board vs sign-in section. |
| Stale-lock vs stale-stage2-wording | **Fail note** — stale-lock branches must not sit in finished-work; draft pins stale-stage2-wording. |
| book-setup-goals-fix vs fix-2 | **Fail note** — draft names fix-2; fix-1 is failed intermediate. |
| board-spike-two-column-header vs apply | **Pass** — proposal prose + **Later results — fixture board two-column apply**. |

---

## Open question (recorded; not for Matthew)

**Question:** Should `NOTE.md` split “unnamed on origin” from “undescribed in Matthew prose,” so finished-work rows exclude prose-covered pins and stay-out stale-lock branches?

**Why it matters:** The current finished-work list reads like **seventeen** report gaps when only **two** prose gaps remain (`stage1-aid`, `wf-hostile-groups`), and it asks Prima to surface material that should stay out.

**Options:** (1) Retitle sections to **unnamed branch strings** vs **prose gaps**. (2) Move prose-covered branches to a third bucket **unnamed but narrated**. (3) Keep one list but drop stale-lock, superseded fixes, and prose-covered rows from finished-work.

**Recommended default:** (1) — keeps the strict name rule without mislabeling copy completeness.

---

*Model: Cursor (checker)*