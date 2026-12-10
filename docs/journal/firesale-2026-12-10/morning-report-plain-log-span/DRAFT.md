# Morning report — overnight fire sale (plain draft)

**For:** Matthew, Director.  
**Writer:** Cursor (builder).  
**Branch:** `firesale/morning-report-plain-log-span-2026-12-10`.  
**Source input:** grant entry count draft on `firesale/morning-report-plain-grant-count-2026-12-10` @ `958cdf9d935cab99b6ccd2ab96ee7e03cbd49ab8`.  

**This is a draft.** Prima will review it before anything is delivered.  
**This is not the delivered morning report.**  
**Nothing from the fire sale is merged or seated.**

---

## Standing picture

Stage 2 is the **Workshop Manager**.

You approved **four goals on 2026-12-09**.

Goal 1 is start the Workshop Manager so work can be seen **without commands**.

Goal 2 is **show the board**.

Goal 3 is **sign-in** so the Workshop Manager knows **who is working**.

Goal 4 is **start connecting wf** into the Workshop Manager.

Sign-in in this stage is **not** secured login.

**Secured sign-in** is **later work**. It is **not** Stage 2.

**Lock the door** moved to a **later stage**. That stage is **not named here**. It is **not** Stage 2.

The Stage 2 overview and core list on `cursor/stage2-cores-2026-12-09` @ `06a75717` are **a proposal**. They are **not seated**.

On `docs/design/cores/NIGHT-INDEX-2026-12-09.md` at that commit, **line 37** is the Matthew / roadmap Stage 2 line. **Line 213** is the unpark summary row. That row is index metadata only.

The **pass cycle** is **draft** → **packed** → **ready** → **open** → **return** → **review** → **closed**.

The **claims table** lists every **live** pass that still has a **claim**. That includes **return** and **review**. It is **not** only passes whose tail is **open**.

**Claimed by** and **lock held by** stay **separate** fields.

Staff carry queued Workshop Manager work and checker passes without putting you in the operator loop.

Your touchpoints are **new rulings**, **your own Stage 1 verification**, and **Stage 1 go / hold / redo** after that.

**Criterion 11** is **open**.

---

## Open for you, by stage

### Stage 1

You still need your own **Stage 1 verification** by **running wf**. That verification is **not done**. **Criterion 11** is still open.

After that, your touch on Stage 1 is **go, hold, or redo**.

New rulings are your other required touchpoints.

### Stage 2 — settled framing

Stage 2 is the **Workshop Manager**. That means the **board**, **sign-in**, and **wf** starting to connect into it.

The **four approved goals** still stand. This is **settled** in this draft. It is not an open question here.

**Lock the door** moved to a **later** stage. That later stage is **unnamed** in this copy.

**Secured sign-in** is **later work**, not Stage 2.

---

## Stage 1

The **Stage 1 framing loop works on Linux through round 10**. Pin: `cursor/wf-work-session-2026-12-09` @ `180d292ad50fed8731697539d3bbaed93e930c5f`.

**You still verify Stage 1 yourself** on Windows PowerShell.

This draft does **not** report that verification as done.

Your **go**, **hold**, or **redo** on Stage 1 is **still open**.

Overnight trial journals support your check. They do not replace it.

---

## Scale on origin

As of **2026-12-10 02:52:19 EST**, origin has **184** remote `firesale/*` branch heads.

The count keeps rising while the fire sale continues.

Almost all of it is **trial journals**, **checker passes**, and **scratch spikes**.

No seated fixes landed on shipped `wf` source from this set.

Earlier morning drafts used lower counts as the sale added branches. **184** is the count for this draft.

---

## Later results — claims wording (plan and framing docs)

An inventory on `firesale/open-pass-claims-wording-2026-12-10` @ `aec395441f54c571638df538acd851f50ca1148f` found **16** lines in the Stage 2 **plan corpus** and **sign-in framing note** that still limit the claims list to **open passes** or **open claims** only. Eleven lines are in `stage2-plan`. Five are in `signin-framing/NOTE.md`. The wording check **passed**. No missed limiting line showed up in that corpus.

`PLAN.md` **line 372** is the **weakest** of the sixteen. It says `Open claims are in the log.` Do not infer stored tail `open` from that phrase alone.

Proposed replacement copy lives on `firesale/open-pass-claims-wording-fix-2026-12-10` @ `6ebf81c66623fe38e105e2d923cadef2c722ca89`. The fix check **passed**. **Fifteen** lines have full proposed replacements. Line 372 is **conditional**. The **Stage 2 plan**, **work orders**, **SAME-DAY.md**, and **sign-in framing note** were **not changed** on those branches. **Proposed copy only.**

Lock-the-door and secured-sign-in framing were **not reopened** in that fix pass.

Treat any **WM board fixture** line that says **open-claims table** as **spike UI history**, not the product rule.

---

## Later results — board spike claims labels

On `firesale/wm-board-spike-2026-12-10` @ `f1a70ad969c9a7c1f9a684422a7401d1dc723a28`, the **who-is-working table** is labeled as **open passes** or **open claims**. The **data path** already uses **live** passes with a **claim** (`live(x) && x.claim`). Return and review passes with a claim already appear in fixture data. The mismatch is **mostly labels, class names, and report sentences**. It is **not** filtering logic.

Wording list `firesale/board-spike-claims-wording-2026-12-10` @ `cb6f5c87939ea4c7388288aa02146c7b18d18180` passed check on `firesale/board-spike-claims-wording-check-2026-12-10` @ `e6f013628ed69753acf24b95c9159e845ca5d91f`.

Label-fix proposals on `firesale/board-spike-claims-label-fix-2026-12-10` @ `7c286af546805e45b3ab54362e4aad75ef732474` passed check. **Six** user-facing or report changes retarget the claims section toward **live passes with a claim**. A **seventh** proposal would change only the **book** table header from **Held / lock** to **Claimed by / lock held by**. That is **still one column** with a slash between two phrases. It is **not** two columns. **Spike source unchanged. Proposed copy not applied.**

The claims table in the spike shows **Claimed by** only. It has no lock column.

The book table merges claim and lock in one column titled **Held / lock**. Data keeps **claimed by** and **lock held by** separate.

---

## Later results — book header columns (proposed only)

A two-column layout trial bridges from the board-claims addendum.

**As shipped in the spike at `f1a70ad`:** the book table still has **one** header, **Held / lock**. It has **one** body cell that stacks **claimedBy** and **lockHeldBy**.

**Label-fix seventh item (not applied):** one `<th>` titled **Claimed by / lock held by**. Still **one column**.

**Two-column proposal (on the proposal branches at the first pins, not applied there):** replace **Held / lock** with **two** headers — **Claimed by** and **Lock held by**. That maps existing row fields. **Next** and **Log** shift right. Unreadable-row `colspan` would need +1 in a future implementation pass. This supersedes the merged slash header **for book layout** if implementers adopt two columns. The **six** claims-table label replacements from the label-fix note stay as written there. A **later trial on a separate branch** applied this layout on the fixture path (`firesale/board-spike-two-column-apply-2026-12-10`; see **Later results — fixture board two-column apply**).

Spike HTML, JS, CSS, spike `REPORT.md`, and design docs remain **unchanged** on the **proposal** trial branches named in this section. The **later apply** branches on the fixture path **did** change spike HTML and JS.

---

## Later note — live board book header (proposed only)

On the **live** board at its **original** pin (`firesale/wm-live-board-2026-12-10` @ `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3`), the book table header is still **one column**: **Held / lock**.

A **proposed** two-column layout has separate headers **Claimed by** and **Lock held by** on `firesale/live-board-two-column-header-2026-12-10` @ `670f157846e6ad6cf488063a8bd0a119fca7c524`. On the **header-proposal** branch that layout is **proposal copy only**. The **original** live board pin @ `d588d3ac` is **unchanged** there. A **later trial on a separate branch** applied the two-column book header on the live path (`firesale/live-board-two-column-apply-2026-12-10`; see **Later results — live board two-column apply**).

The live board **claims** labels already match the settled wording. That includes **Passes with a claim (from log)**.

The two-column header checker **failed on one gap**. It named the unreadable-book-row `colspan` change but **not** the book **empty-state** `colspan`.

A later colspan note (`firesale/live-board-empty-colspan-2026-12-10` @ `17ef4ffd0e53f66cb08b06e7ee01e619700b26e2`) fills that gap. Its checker **passed**.

After **one extra book column**, proposed `colspan` values are: book empty state **5 → 6**; unreadable book row **4 → 5**; claims empty state stays **4**. That colspan note is **proposal only** on its branch. The **original** live board pin @ `d588d3ac` stayed **unchanged** until the **later apply trial** on `firesale/live-board-two-column-apply-2026-12-10`, which implements those colspan shifts.

---

## Stage 1 — hands-on path and checklists

**Original checklist** — `firesale/stage1-checklist-2026-12-10` gives a PowerShell walk for `wf work` on page `10.10.10.9091`.

**Return path trials** — `firesale/stage1-aid-path-2026-12-10` and its checker fix the aid path. The filed return lives under `practice-wf-work\game\.workshop\returns\`, not only under `practice-wf-work\.workshop\returns\`.

**Checklist path drafts** — `firesale/stage1-checklist-path-2026-12-10` and `firesale/stage1-checklist-path-2-2026-12-10` @ `13430a5e` align checklist lines to  
`practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md`. The path-2 checker **passed**.

**Snags list** — `firesale/stage1-snags-2026-12-10` records Windows and HOWTO friction for your run.

**Newcomer walk-through** — `firesale/newcomer-walkthrough-2026-12-10` @ `673e7029c95dcfafbe001810c418ac946140f7eb`. A Linux agent followed only the HOWTO on the same wf pin. The happy path worked with sample answers. PowerShell pasted into Git Bash failed before wf started. The job box hand path (`wf claim`, commit, `wf return`) does not work from those words alone. Existing `cargo test -p wf` on that checkout: **384 passed, 0 failed**. No new tests on that branch.

**Hostile wf pass** — `firesale/wf-hostile-2026-12-10` @ `60a3c9422065966b5b02abac617026e5cd1fd618` stress-tested the pin without editing `wf` source. The written Linux loop ran twice and exited 0. With git identity: **384 passed, 0 failed** on the main suite. The branch adds **10 ignored** defect tests in `tests/firesale_hostile.rs`. Topics include path escape, checks reading outside the tree, `may touch` dot-dot, and related items. Those are ranked in the report. **Six** block the framing loop.

**wf source map** — `firesale/wf-source-map-2026-12-10` @ `3d201190e368e4429230669a41dda45ef6e644a1` maps every `wf` command to `src/` files and line anchors. Map check **passed** the document read.

---

## Stage 2 — Workshop Manager goals and framing

**Queued build plan** — `firesale/stage2-plan-2026-12-10` @ `d132c9b4ad3c2c83accf3498264e295b40f9cd5e` (Prima). Six doors and masters, sixteen job and lab pages, eight sub-lead sets, twenty-nine passes. Sets 1–6 cover the four goals. Sets 7–8 wait on `wf build`, which is not on the pin. Trial plan material holds defaulted four-part questions. **Defaults are not rulings.** Plan structure check validated locally.

**Sign-in vs lock the door** — `firesale/stage2-plan-signin-wording-2026-12-10` audited the plan. **Zero** rows describe Stage 2 as lock the door. **Zero** real ties between sign-in / goal 3 and lock the door. Writer list and machine account stay with lock the door later (`PLAN.md` line 307; `WO-S2-04-sign-in.md` line 58).

**Per-goal framing** — trial notes and checkers on goal 1, goal 2, goal 2 fix-2, goal 4, and sign-in framing spell each goal in plain words for WM copy.

**Four goals combined** — `firesale/four-goals-framing-2026-12-10` failed on a stale goal 3 tie to lock the door. Copy-fix `firesale/four-goals-framing-fix-2026-12-10` @ `f9f923ee` and its checker **passed**. Use the fix copy for morning wording.

**Stale Stage 2 / lock inventory** — `firesale/stale-stage2-wording-2026-12-10` lists **39** hits across standing docs. Checker passed with weak flags on two overview lines. Do not “correct” NIGHT-INDEX **lines 37 and 213**.

**Stage 2 walk** — `firesale/stage2-walk-2026-12-10` names the step words a reader should see against cores and the plan.

**Book setup rehearsal** — `firesale/book-setup-2026-12-10` @ `8b673f9af325a503ca6c347d83124ef1b42dc004` trials NN00/NN01 register shape for desk `90.50.10` with checker.

Open-pass wording in plan docs is covered under **Later results — claims wording** above.

---

## Research

**WM research vs four goals** — `firesale/research-four-goals-2026-12-10` @ `6e11e1a16d89dfff146613839328a794ef66d4a2` reads pinned `RESEARCH.html` and `RESEARCH-TEMPLATES.html` on `cursor/wm-research-2026-12-09` @ `8827b915`. All four goals **help**. Partial gaps remain on template pass-cycle wording vs the main research doc. Partial gaps remain on claim display vs separate **claimed by** / **lock held by** columns. Research does **not** make secured sign-in a Stage 2 gate. Checker **passed**, with one nit on a Goal 3 layer-stack cite spanning lines 152–153.

**Why collector** — `firesale/why-collector-2026-12-10` @ `e154d06d43a13cd7a410e0ffbb589777f35c1bbf` compares plain-file, SQLite, and in-memory indexes for face-04 **why:** lines. Rust spike under `scratch/why-collector-spike/`: **26 tests, 0 failed**. Plain pages stay the source. Rebuild on two thousand pages is fast in the spike timings.

**Stage 4 storage research** — `firesale/storage-research-2026-12-10` @ `ba2e84af75cc016658a675670aff84d3ea1b02e6` surveys Git, Fossil, SQLite, and LMDB against drawn Stage 4 cores. The book line is the commit point. Torn tails roll back. Do not overwrite the only copy of a committed face view in place. No engine was built. Crash plan S0–S20 is written only.

**Storage stand-in runs** — `firesale/storage-crash-tests-2026-12-10` @ `307c75fd60f25a8d207b885b1616dc33a36b7edf` ran **16** scenarios on a Python stand-in. **5** skipped. **16** matched proposed boot rules. **0** mismatched. This is not a host power cut. It does not seat storage code.

**Doc audit** — `firesale/doc-audit-2026-12-10` @ `277737fbf4fe1a4acd38cecb176cb2aa2651ba8a` scanned **560** markdown and **4** html files. Link checker: **11** tests passed. Broken relative links dropped from **341** to **198** after safe fixes. Many stale pins and sub-lead clashes are ranked for builders. This pass did not rewrite standing orders.

**Gemini pack v17 copy** — the same audit branch rewrote **two lineage links** on the pack copy  
`docs/review/gemini-pack-2026-12-01/02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` to point at `docs/design/` v4 paths. **That branch must stay unmerged.** Canonical v17 under `docs/design/` was **not** changed. `firesale/doc-audit-v17-2026-12-10` inherits the same delta and is also **do not merge**.

**Research wording pass** — `firesale/research-wording-2026-12-10` and `firesale/wm-research-review-2026-12-10` cross-read WM research HTML for display words.

**Pass-cycle wording (follow-on)** — On pinned WM research (`cursor/wm-research-2026-12-09` @ `8827b915`), `RESEARCH.html` **line 153** has the **full** cycle: **draft, packed, ready, open, return, review, closed**.

`RESEARCH-TEMPLATES.html` **lines 36 and 164** are the **two** pass-cycle lists that leave out **packed** and **open**.

The pass-cycle inventory marks **sixteen** broader **Omit** rows. **Do not use 16** as the pass-cycle mismatch count. Only **two** template lines are cycle-list gaps.

Proposed copy on `firesale/research-pass-cycle-copy-2026-12-10` @ `b6fa5f496d24554a814adbb89d391bf4551fe5e1` would add **packed** and **open** to those **two** lines only. **Proposed only.** Research HTML files are **unchanged** on fire-sale branches.

In the same templates file, **line 40** states that filing a **return** **drops the claim and lock in the same wf step**. That is one release action. It is not one merged display field. **Line 42** keeps **claimed by** and **lock held by** **separate**.

---

## Stage 3 and later framing

**Stage 3 proof story — original stale** — `firesale/stage3-framing-2026-12-10` @ `c82f8be615812ae6ba50961ed3e0045eea256edd` still sequences lock the door as Stage 2 first at original line 18.

**Stage 3 copy fix** — `firesale/stage3-framing-fix-2026-12-10` @ `e32f5bb5630228eb2ea8d5c507611ffa64b632eb` leaves the original branch untouched. Copy line 20: Stage 2 is the Workshop Manager. Lock the door is a **later unnamed stage**. Then guards on jobs and returns. Then checker on a bound return. Then replayable log on face 09. No hand-typed canonical writes.

Checker on the copy fix — **Pass** on lock-the-door sequencing.

Use **copy-fix line 20** for morning sequencing on Stage 3. Do not use the original proof-story line 18.

**Stage 4 and 5 survey** — `firesale/stage4-5-framing-2026-12-10` reads drawn cores at `06a75717` and flags pages that still say Stage 2 equals lock the door.

**Stage 6–7 and 8–9 surveys** extend the same plain-words inventory for later bands.

**Template compute** — `firesale/template-compute-2026-12-10` and checker tie WM template layers to compute gates in research HTML. Trial only.

---

## Spikes and practice models

**Model Pong** — `firesale/pong-spike-2026-12-10` @ `c8602abefaeebf5905e7618cbfb83edaac575893`. Practice page `scratch/pong-spike/pong.html` follows the Nov 30 Paddle Rally numbers. After the reported commits: **52 tests, 402 assertions, 0 failed** (`node --test` on rules and replay). Not seated. No wf loop on this spike.

**WM board (fixture)** — `firesale/wm-board-spike-2026-12-10` @ `f1a70ad969c9a7c1f9a684422a7401d1dc723a28`. Static browser board from copied logs. **Claimed by**, step words, and **next** matched `wf board` for sixteen pages. Local name in `localStorage`, marked not secured. Claims section still labeled **open passes** while data lists **live** passes with a **claim**. See **Later results** sections above.

**WM live board** — `firesale/wm-live-board-2026-12-10` @ `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` extends the fixture spike to read `pages/*/log.jsonl` or HTTP `/api/board`. Still scratch. Not seated.

**Board field map** — `firesale/wf-board-fields-2026-12-10` documents book-line columns vs WM display.

**Page kinds and book compare** — trial how NN job kinds read against book rows.

---

## Live board vs four Stage 2 goals (note)

Note: `docs/journal/firesale-2026-12-10/live-board-goals/NOTE.md` on `firesale/live-board-goals-2026-12-10` @ `00adc8d216e499a5378dbec29b7f02cce9d141d6`. Its check **passed** on `firesale/live-board-goals-check-2026-12-10` @ `36f8e773fb844630f2ca5f88733bbcbbefece30d`.

Compared against the live board spike on `firesale/wm-live-board-2026-12-10`. Stage 2 remains the **Workshop Manager** and the **four approved goals**. **Lock the door** stays a **later unnamed stage**. **Secured sign-in** stays **later work**, not Stage 2.

**Goal 1 — partial.** The browser already shows **Workshop Manager — live board spike** without running a command (embedded snapshot on `file://`). The path is **scratch**. Live refresh in the browser needs HTTP and **`/api/board`**.

**Goal 2 — mostly.** The board shows **page**, **step**, **holder**, and **next**. On the live board at pin @ `d588d3ac`, the book header is still **one column**, **Held / lock**. A **later trial on a separate branch** split it into two columns (see **Later results — live board two-column apply**). The claims section is **Passes with a claim (from log)**. It lists **live** passes with a claim, including **return** and **review**.

**Goal 3 — partial.** **Who is looking** is a **local display name** in `localStorage`. The banner marks **Sign-in is not secured**. It is **not** tied to claims.

**Goal 4 — partial.** The board reads **`log.jsonl`**. Sign-in does **not** read wf records. There are **no writes**.

One line in the note says **Scope 2**; the cited wm-live-board report uses **this framing spike**. Do **not** treat **Scope 2** as a stage name.

---

## Live board vs sign-in framing (note)

Corrected note: `docs/journal/firesale-2026-12-10/signin-live-board-fix/NOTE.md` on `firesale/signin-live-board-fix-2026-12-10` @ `1a1e1c3bd3640fe140704ba29ade50c95a4b4590`. Its check **passed** on `firesale/signin-live-board-fix-check-2026-12-10` @ `1a5455caf745202256fe5524c227558454d07c97`.

The **live board** and the **sign-in framing** agree on an **unsecured local name**, **Who is looking**, kept **separate** from **Claimed by**, which comes from the log.

The framing asks for **more** than the live board has: a **role** field, **attribution** of later screen actions, and **optional lockout** display. Those stay **unsecured Stage 2** work.

The sign-in framing still says **open work** or **open passes**. That wording is **stale**. The settled claims rule is every **live** pass that still has a **claim**, including **return** and **review**.

Goal 3 is **not** secured login. **Secured sign-in** is **later work**, not Stage 2. **Lock the door** is a **later unnamed stage**. Sign-in itself does **not** wait for lock the door.

---

## Live board log events (note)

Corrected note: `docs/journal/firesale-2026-12-10/live-board-log-events-fix/NOTE.md` on `firesale/live-board-log-events-fix-2026-12-10` @ `2ebd10979af838f7b1500396ac365c4b30be49b0`. Its check **passed** on `firesale/live-board-log-events-fix-check-2026-12-10` @ `44d610464c879ebc1e5fcf5b2ad29cdceaaf329f`.

The original note on `firesale/live-board-log-events-2026-12-10` @ `d097e5bb8a1ab2a9e3201739fb2b71d6eb0264ca` failed its check **only** because **line 9** called **packed** and **ready** stored tail values. The corrected copy fixes that slip. That check **passed**.

**Goal 4** is starting to connect **wf** into the Workshop Manager so the board and sign-in read what **wf** records.

The live board fold reads **`log.jsonl`**. It handles **init**, **prime**, **draft**, **pack**, **issue**, **claim**, **unclaim**, **withdraw**, **return**, **check**, **signoff**, **close**, **elevate**, **answer**, **halt**, **resume**, **lockout**, and **release**.

**claim** sets **claimed by**. **lockout** and **release** set and clear **lock held by**. Those stay **separate**.

The **claims table** lists every **live** pass that still has a **claim**, including **return** and **review**.

Stored tail stays **pack** after **pack** and after **issue**. **packed** and **ready** are **display** words.

Fixture logs also contain **face** (85) and **grant** (4). The fold **ignores** both.

No log event feeds the local **sign-in** name. Sign-in does **not** read **wf** records.

**Trial only.** Not seated. Not merged.

---

## Later results — fixture board two-column apply (trial)

Earlier sections in this draft that say the two-column book layout was **proposed only** or **not applied** describe the **original** fixture and live-board spikes at their first pins. A **later trial** applied the two-column layout on a **separate branch**. Those earlier sentences are still accurate for the pins they name.

On `firesale/board-spike-two-column-apply-2026-12-10` @ `6b40eecc39901e1616ff2ddab99475e9d573fffd`, branched from `firesale/wm-board-spike-2026-12-10` @ `f1a70ad969c9a7c1f9a684422a7401d1dc723a28`, the **book** table header **Held / lock** is split into **two** headers: **Claimed by** and **Lock held by**. **claimedBy** and **lockHeldBy** render in **separate** body cells. Book **empty-state** `colspan` went **5 → 6**. **Unreadable** book row `colspan` went **4 → 5**.

That apply trial’s checker **passed** on `firesale/board-spike-two-column-apply-check-2026-12-10` @ `f3e3ce247c775c86a09e02a46729d3d6e4eb4a3f`. Prima reran `node scratch/wm-board-spike/check-board.mjs`: **16 ok, 0 fail, 16 rows**. That check compares **row data**, not **headers**.

Follow-on `firesale/board-spike-two-column-claims-2026-12-10` @ `25f16377f3058fb94388a46e1e2aa5c9282935b7` keeps the **two columns** and retargets **three** claims-section labels toward **live passes with a claim**. The claims heading is **Live passes with a claim in wf (from log)**. Its checker **passed** on `firesale/board-spike-two-column-claims-check-2026-12-10` @ `ab1649aab2ed1935bbe4462a11461f308d7026e2`.

The **original** fixture spike at `f1a70ad` and the **live** board spike at `d588d3ac` stay **unchanged** on those pins. For the **original** live pin, the book header is still **one column**, **Held / lock**. **Later results — live board two-column apply** in this draft reports the split on `firesale/live-board-two-column-apply-2026-12-10` @ `58d754883881a63550959ce9fa6a16823afde29a`.

The older **one-column** slash header **Claimed by / lock held by** (label-fix seventh item) is **not** the **settled** book layout. The **settled** book layout is **two columns**: **Claimed by** and **Lock held by**.

**Trial only.** Not seated. Not merged.

---

## Later results — live board two-column apply (trial)

Earlier sentences in this draft that say the **live** board book header is still **one column**, **Held / lock**, describe the **original** live board pin on `firesale/wm-live-board-2026-12-10` @ `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3`. This **later trial** is on a **separate branch**. Those earlier sentences stay accurate for that pin.

On `firesale/live-board-two-column-apply-2026-12-10` @ `58d754883881a63550959ce9fa6a16823afde29a`, branched from `firesale/wm-live-board-2026-12-10` @ `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3`, the **book** table header **Held / lock** is split into **two** headers: **Claimed by** and **Lock held by**. `board.js` renders **claimedBy** and **lockHeldBy** in **separate** body cells. Book **empty-state** `colspan` went **5 → 6**. **Unreadable** book row `colspan` went **4 → 5**.

The **claims** section is **unchanged**. It is still **Passes with a claim (from log)**. It still lists every **live** pass that still has a **claim**, including **return** and **review**.

**Sign-in** is **unchanged**: **local** and **unsecured**, **Who is looking**.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2. The **settled** book layout is **two columns**: **Claimed by** and **Lock held by**. The **one-column** slash label **Claimed by / lock held by** is **not** the settled layout.

Checker **passed** on `firesale/live-board-two-column-apply-check-2026-12-10` @ `c179b8065028e2df4865a6884f52b9372224c2b3`. Checker and Prima both ran `node scratch/wm-live-board/run-checks.mjs`: **2 passed, 0 failed**. `check-board.mjs`: **16 ok, 0 fail, 16 rows**.

**Trial only.** Not seated. Not merged.

---

## Later results — live board sign-in log names (trial)

Earlier sentences in this draft that say **sign-in** does **not** read **wf** records describe the **live** board at earlier pins, including **Later results — live board two-column apply** @ `58d754883881a63550959ce9fa6a16823afde29a`. This **later trial** is on a **separate branch**. Those earlier sentences stay accurate for the pins they name.

On `firesale/live-board-signin-log-names-2026-12-10` @ `48a7f8ff82dce47a84d5e0ef52825577a3ae3652`, branched from `firesale/live-board-two-column-apply-2026-12-10` @ `58d754883881a63550959ce9fa6a16823afde29a`, the sign-in area lists **distinct actor names** taken from the **page logs** the board already reads. A label says these names come from **wf page logs** and are **not** the local display name.

The committed snapshot lists **twelve** names: **Claude**, **Codex**, **Cursor-1**, **Grok-1**, **Grok-2**, **Grok-3**, **Grok-5**, **Grok-Check**, **matthew**, **prima**, **prima-check**, and **wf**.

The **local sign-in** stays **unsecured** and is stored **only in the browser**. It is **not** written to any log and is **not** treated as a **claim**.

The **book** columns stay **Claimed by** and **Lock held by**, **separate**.

The **claims** section stays **Passes with a claim (from log)**.

Checker **passed** on `firesale/live-board-signin-log-names-check-2026-12-10` @ `8d66604f243422a0b5ffa10997729a25572217b8`. With fixture pages present: `run-checks.mjs` **3 passed, 0 failed**; `check-board.mjs` **16 ok, 0 fail, 16 rows**; `check-signin-log-names.mjs` **9 ok, 0 fail**.

An **empty** actor list shows a **blank line**, not a short empty message. **Minor.**

The list includes **wf**, which is a **log actor**, not a person. The label already says the names come from the **logs**.

**Goal 4** is starting to connect **wf** into the Workshop Manager so the board and sign-in read what **wf** records. This trial lets sign-in **show names wf recorded**. It does **not** make the **local** name a **wf** identity.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

---

## Later results — live board last log event (trial)

Earlier live board pins, including the sign-in log names trial at `48a7f8ff82dce47a84d5e0ef52825577a3ae3652`, showed the book **Log** column as the **entry count** and the **last time**. This **later trial** is on a **separate branch** and adds the **last event** **kind** and **actor**.

On `firesale/live-board-last-event-2026-12-10` @ `daae2630484579fe8b1eb6c66f772fa93d727d41`, branched from `firesale/live-board-signin-log-names-2026-12-10` @ `48a7f8ff82dce47a84d5e0ef52825577a3ae3652`, the book **Log** column still shows **how many** log lines the board read and the **time** of the last line. It also shows the **kind** of that last line. When the last line has an **actor**, the column shows that actor too.

Examples on desk **90.50.10**: page **0423** ends with **grant** by **matthew**; **0424** ends with **return** by **Grok-5**; **0426** ends with **pack** by **Claude**.

On **0423**, **grant** is the last log line. The fold still **ignores** **grant** when it derives **step**. That page’s **step** stays **none**. Showing **grant** in the **Log** column is still correct because it is the last log line.

**Step**, **Claimed by**, **Lock held by**, and **Next** are **unchanged**. **Claimed by** and **Lock held by** stay **separate**.

The **claims** section stays **Passes with a claim (from log)**.

**Sign-in** stays **unsecured**. The **names from wf page logs** list stays.

**Unreadable** book rows stay **unreadable**. They do **not** get a last-event line. **Empty** logs stay **unreadable**.

Checker **passed** on `firesale/live-board-last-event-check-2026-12-10` @ `e9b9faf8874dfa40aed0d18f2dc58404471e4929`. With fixture pages present: `run-checks.mjs` **4 passed, 0 failed**; `check-board.mjs` **16 ok, 0 fail, 16 rows**; `check-signin-log-names.mjs` **9 ok, 0 fail**; `check-last-event.mjs` **24 ok, 0 fail**.

**Goal 4** is starting to connect **wf** into the Workshop Manager so the board and sign-in read what **wf** records. This trial makes the board **show the last wf event** on each readable book row without changing how **step** is derived.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

---

## Later results — live board step tally (trial)

On `firesale/live-board-step-tally-2026-12-10` @ `0ae4cb31af395e121d7633e0c2118fb352e2cc4b`, branched from `firesale/live-board-last-event-2026-12-10` @ `daae2630484579fe8b1eb6c66f772fa93d727d41`, a **read-only** tally sits **above** the book board.

It shows **pass counts** summed across **readable** pages: **draft**, **packed**, **ready**, **open**, **return**, **review**, **closed**.

**Packed** and **ready** are **display** groups. The **stored tail** stays **pack** until **claim**.

It shows **pages by current step**.

**Unreadable** page logs are reported **separately**. They are **not** counted in either tally.

On the **fixture** with **16** pages: pass counts **draft** **0**, **packed** **1**, **ready** **0**, **open** **0**, **return** **3**, **review** **0**, **closed** **23**. Pages by step: **none** **12**, **packed** **1**, **return** **3**. **Unreadable** **0**.

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

The **claims** section stays **Passes with a claim (from log)**.

**Sign-in** stays **local** and **unsecured**. The **names-from-logs** list stays.

The **Log** column still shows **entry count**, **last time**, **last event kind**, and **actor** when present.

Checker **passed** on `firesale/live-board-step-tally-check-2026-12-10` @ `d43c56183d62e2b2190341f4da9e65ba8e1761e8`. With fixture pages present: `run-checks.mjs` **5 passed, 0 failed**; `check-board.mjs` **16 ok**; `check-signin-log-names.mjs` **9 ok**; `check-last-event.mjs` **24 ok**; `check-step-tally.mjs` **9 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-step-tally/NOTE.md` on `firesale/live-board-step-tally-2026-12-10` @ `0ae4cb31af395e121d7633e0c2118fb352e2cc4b`.

**Goal 4** is starting to connect **wf** into the Workshop Manager so the board and sign-in read what **wf** records. This trial adds **read-only rollups** above the book without changing book rows or how **step** is derived.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

---

## Later results — live board next acts (trial)

On `firesale/live-board-next-acts-2026-12-10` @ `f9f77d60ae89145414f0b4f09605571bb1f22e6a`, branched from `firesale/live-board-step-tally-2026-12-10` @ `0ae4cb31af395e121d7633e0c2118fb352e2cc4b`, a **read-only** **Pages by next act** list sits in the **tally panel** **above** the book table.

It groups **readable** pages by each row’s existing **Next** sentence. The **group label** drops the **page address** and the **wf** **pass number**. It does **not** invent new acts.

The book **Next** column still shows the **full** next sentence.

On the **fixture** with **16** pages and **0** **unreadable** pages:

- **a checker (not the builder) runs wf check** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0424**
- **Prime issues it: wf issue --as Claude** — **90.50.10.0426**
- **Prime writes a 06 note, then wf draft** — **12** pages (**90.50.10.0404**, **90.50.10.0407**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0701**, **90.50.10.0702**, **90.50.10.0703**, **90.50.10.0704**, **90.50.10.0705**)

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

The **step tally** stays.

The **claims** section stays **Passes with a claim (from log)**.

**Sign-in** stays **local** and **unsecured**. The **names-from-logs** list stays.

The **Log** column still shows **entry count**, **last time**, **last event kind**, and **actor** when present.

Checker **passed** on `firesale/live-board-next-acts-check-2026-12-10` @ `99efebcee92faa50d01614e41e07ac04e70c82b6`. With fixture pages present: `run-checks.mjs` **6 passed, 0 failed**; `check-board.mjs` **16 ok**; `check-signin-log-names.mjs` **9 ok**; `check-last-event.mjs` **24 ok**; `check-step-tally.mjs` **9 ok**; `check-next-acts.mjs` **10 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-next-acts/NOTE.md` on `firesale/live-board-next-acts-2026-12-10` @ `f9f77d60ae89145414f0b4f09605571bb1f22e6a`.

**Goal 4** is starting to connect **wf** into the Workshop Manager so the board and sign-in read what **wf** records. This trial adds **read-only next-act rollups** in the tally panel without changing book rows or how **step** is derived.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board claims next (trial)

On `firesale/live-board-claims-next-2026-12-10` @ `e6574f58be043f86a8e04717aae5b739a0650624`, branched from `firesale/live-board-next-acts-2026-12-10` @ `f9f77d60ae89145414f0b4f09605571bb1f22e6a`, the **Passes with a claim (from log)** table now has a read-only **Next** column.

Claims columns are **Page**, **Pass**, **Step**, **Claimed by**, **Next**.

Each row’s **Next** cell shows the **next** sentence already stored on that claim.

The **empty** claims row spans **five** columns.

On the **16-page** fixture there are **three** claimed passes:

- **90.50.00.0001**, pass **05.01**, **return**, claimed by **Cursor-1**, next: a checker (not the builder) runs wf check 90.50.00.0001 1
- **90.50.10.0403**, pass **05.01**, **return**, claimed by **Cursor-1**, next: a checker (not the builder) runs wf check 90.50.10.0403 1
- **90.50.10.0424**, pass **05.03**, **return**, claimed by **Grok-5**, next: a checker (not the builder) runs wf check 90.50.10.0424 3

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

The **step tally** and the **Pages by next act** list stay.

**Sign-in** stays **local** and **unsecured**. The **names-from-logs** list stays.

The **Log** column still shows **entry count**, **last time**, **last event kind**, and **actor** when present.

Checker **passed** on `firesale/live-board-claims-next-check-2026-12-10` @ `1ec763185c3c2f3067725ab46e1fef6d15ba5395`. With fixture pages present: `run-checks.mjs` **7 passed, 0 failed**; `check-board.mjs` **16 ok**; `check-signin-log-names.mjs` **9 ok**; `check-last-event.mjs` **24 ok**; `check-step-tally.mjs` **9 ok**; `check-next-acts.mjs` **10 ok**; `check-claims-next.mjs` **8 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-claims-next/NOTE.md` on `firesale/live-board-claims-next-2026-12-10` @ `e6574f58be043f86a8e04717aae5b739a0650624`.

**Goal 4** is starting to connect **wf** into the Workshop Manager so the board and sign-in read what **wf** records. This trial adds a read-only **Next** column on the **claims** table without changing book rows or how **step** is derived.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by claimed by (trial)

On `firesale/live-board-claimed-by-2026-12-10` @ `df0c996286fcbe4fc5c457c92977621ce6accab2`, branched from `firesale/live-board-claims-next-2026-12-10` @ `e6574f58be043f86a8e04717aae5b739a0650624`, the tally panel above the book board now has a read-only **Pages by claimed by** list, after **Pages by next act**.

It groups **readable** book rows by the existing **Claimed by** value. **none** is its own group.

**Lock held by** is separate and is **not** used for this list.

On the **16-page** fixture with **0** **unreadable** pages:

- **Cursor-1** — **90.50.00.0001**, **90.50.10.0403**
- **Grok-5** — **90.50.10.0424**
- **none** — **90.50.10.0404**, **90.50.10.0407**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0426**, **90.50.10.0701**, **90.50.10.0702**, **90.50.10.0703**, **90.50.10.0704**, **90.50.10.0705**

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

The **claims** table keeps its **Next** column. The **step tally** and **Pages by next act** stay.

**Sign-in** stays **local** and **unsecured**.

Checker **passed** on `firesale/live-board-claimed-by-check-2026-12-10` @ `5f1179216eaf62c1f738f7069e79226c41f24c89`. With fixture pages present: `run-checks.mjs` **8 passed, 0 failed**; `check-board.mjs` **16 ok**; `check-signin-log-names.mjs` **9 ok**; `check-last-event.mjs` **24 ok**; `check-step-tally.mjs` **9 ok**; `check-next-acts.mjs` **10 ok**; `check-claims-next.mjs` **8 ok**; `check-claimed-by.mjs` **10 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-claimed-by/NOTE.md` on `firesale/live-board-claimed-by-2026-12-10` @ `df0c996286fcbe4fc5c457c92977621ce6accab2`.

**Goal 2** is **show the board**: who holds each page, what step it is on, and what is next. This trial groups pages by who the log says **claimed** them.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by lock held by (trial)

On `firesale/live-board-lock-held-by-2026-12-10` @ `ebc75c5a6502958dce32ed4026b9acfcf0fed12c`, branched from `firesale/live-board-claimed-by-2026-12-10` @ `df0c996286fcbe4fc5c457c92977621ce6accab2`, the tally panel above the book board now has a read-only **Pages by lock held by** list, after **Pages by claimed by**.

It groups **readable** book rows by the existing **Lock held by** value. A missing lock is its own group labeled **none**.

**Claimed by** is separate and is **not** used for this list.

On the **16-page** fixture with **0** **unreadable** pages:

- **Grok-5** — **90.50.10.0424**
- **none** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0404**, **90.50.10.0407**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0426**, **90.50.10.0701**, **90.50.10.0702**, **90.50.10.0703**, **90.50.10.0704**, **90.50.10.0705**

**90.50.00.0001** and **90.50.10.0403** are claimed by **Cursor-1** and have no lock, so they stay in the lock **none** group.

**Pages by claimed by** stays: **Cursor-1** has **2** pages, **Grok-5** has **1**, **none** has **13**.

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Checker **passed** on `firesale/live-board-lock-held-by-check-2026-12-10` @ `ccba844e858866414ffbc29c9bc68e112b91b01e`. With fixture pages present: `run-checks.mjs` **9 passed, 0 failed**; `check-board.mjs` **16 ok**; `check-signin-log-names.mjs` **9 ok**; `check-last-event.mjs` **24 ok**; `check-step-tally.mjs` **9 ok**; `check-next-acts.mjs` **10 ok**; `check-claims-next.mjs` **8 ok**; `check-claimed-by.mjs` **10 ok**; `check-lock-held-by.mjs` **9 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-lock-held-by/NOTE.md` on `firesale/live-board-lock-held-by-2026-12-10` @ `ebc75c5a6502958dce32ed4026b9acfcf0fed12c`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by last event kind (trial)

On `firesale/live-board-last-event-kind-2026-12-10` @ `96e067f620b870e98641fd9b15a607056c3ae2e4`, branched from `firesale/live-board-lock-held-by-2026-12-10` @ `ebc75c5a6502958dce32ed4026b9acfcf0fed12c`, the tally panel above the book board now has a read-only **Pages by last event kind** list, after **Pages by lock held by**.

It groups **readable** book rows by the existing **last event kind**. It does **not** group by the last event **actor**.

**Last event kind** is **not** the **step**. A last log line can be **grant** even though the fold **ignores** **grant** for **step**.

On the **16-page** fixture, **unreadable** **0**:

- **close** — **90.50.10.0404**, **90.50.10.0407**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0419**, **90.50.10.0701**, **90.50.10.0702**, **90.50.10.0703**, **90.50.10.0704**, **90.50.10.0705** (**11**)
- **elevate** — **90.50.00.0001**, **90.50.10.0403** (**2**)
- **grant** — **90.50.10.0423** (**1**)
- **pack** — **90.50.10.0426** (**1**)
- **return** — **90.50.10.0424** (**1**)

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

The **step tally**, **Pages by next act**, **Pages by claimed by**, and **Pages by lock held by** stay.

Checker **passed** on `firesale/live-board-last-event-kind-check-2026-12-10` @ `b700067bb3e1467fbe75e2c75449e8c86982ddbd1`. With fixture pages present: `run-checks.mjs` **10 passed, 0 failed**; `check-board.mjs` **16 ok**; `check-signin-log-names.mjs` **9 ok**; `check-last-event.mjs` **24 ok**; `check-step-tally.mjs` **9 ok**; `check-next-acts.mjs` **10 ok**; `check-claims-next.mjs` **8 ok**; `check-claimed-by.mjs` **10 ok**; `check-lock-held-by.mjs` **9 ok**; `check-last-event-kind.mjs` **13 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-last-event-kind/NOTE.md` on `firesale/live-board-last-event-kind-2026-12-10` @ `96e067f620b870e98641fd9b15a607056c3ae2e4`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by last event actor (trial)

On `firesale/live-board-last-event-actor-2026-12-10` @ `80309fd6c00383fa88b55c9556763b7f4888832e`, branched from `firesale/live-board-last-event-kind-2026-12-10` @ `96e067f620b870e98641fd9b15a607056c3ae2e4`, the tally panel above the book board now has a read-only **Pages by last event actor** list, after **Pages by last event kind**.

It groups **readable** book rows by the existing **last event actor**. A missing actor would be labeled **none**.

The **last event actor** is **not** the claim holder and **not** the lock holder.

On the **16-page** fixture, **unreadable** **0**:

- **Claude** — **90.50.10.0426** (**1**)
- **Grok-5** — **90.50.10.0424** (**1**)
- **matthew** — **90.50.10.0423** (**1**)
- **prima** — **90.50.10.0404**, **90.50.10.0407**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0419**, **90.50.10.0701**, **90.50.10.0702**, **90.50.10.0703**, **90.50.10.0704**, **90.50.10.0705** (**11**)
- **wf** — **90.50.00.0001**, **90.50.10.0403** (**2**)

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by last event kind**.

Checker **passed** on `firesale/live-board-last-event-actor-check-2026-12-10` @ `4023fb5d2b5e992e432cbf331edc361150fb08a6`. With fixture pages present: `run-checks.mjs` **11 passed, 0 failed**; `check-last-event-actor.mjs` **13 ok**; earlier suites unchanged, including `check-last-event-kind.mjs` **13 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-last-event-actor/NOTE.md` on `firesale/live-board-last-event-actor-2026-12-10` @ `80309fd6c00383fa88b55c9556763b7f4888832e`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by prime (trial)

On `firesale/live-board-prime-2026-12-10` @ `a09cd626bac05292ecd20e7c6d37e46410c51aee`, branched from `firesale/live-board-last-event-actor-2026-12-10` @ `80309fd6c00383fa88b55c9556763b7f4888832e`, the tally panel above the book board now has a read-only **Pages by prime** list, after **Pages by last event actor**.

It groups **readable** book rows by the existing **prime**. A missing prime would be labeled **none**.

**Prime** is **not** **claimed by**, **not** **lock held by**, and **not** the **last event actor**.

On the **16-page** fixture, **unreadable** **0**:

- **Claude** — **90.50.10.0426** (**1**)
- **prima** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0404**, **90.50.10.0407**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0424**, **90.50.10.0701**, **90.50.10.0702**, **90.50.10.0703**, **90.50.10.0704**, **90.50.10.0705** (**15**)

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by last event actor**.

Checker **passed** on `firesale/live-board-prime-check-2026-12-10` @ `b19e767a367cd7673c12d11e6eff3bfc517d7344`. With fixture pages present: `run-checks.mjs` **12 passed, 0 failed**; `check-prime.mjs` **10 ok**; earlier suites unchanged, including `check-last-event-actor.mjs` **13 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-prime/NOTE.md` on `firesale/live-board-prime-2026-12-10` @ `a09cd626bac05292ecd20e7c6d37e46410c51aee`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by pass count (trial)

On `firesale/live-board-pass-count-2026-12-10` @ `1d2ff9a5af440efee4a87e7d3a0675783680dd3e`, branched from `firesale/live-board-prime-2026-12-10` @ `a09cd626bac05292ecd20e7c6d37e46410c51aee`, the tally panel above the book board now has a read-only **Pages by pass count** list, after **Pages by prime**.

It groups **readable** book rows by how many passes the row lists. An empty passes list would be labeled **0**.

Pass count is **not** the **step**, **not** **claimed by**, **not** **lock held by**, and **not** the **prime**.

On the **16-page** fixture, **unreadable** **0**:

- **1 pass** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0407**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0426**, **90.50.10.0704** (**8**)
- **2 passes** — **90.50.10.0404**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0703**, **90.50.10.0705** (**5**)
- **3 passes** — **90.50.10.0424**, **90.50.10.0702** (**2**)
- **4 passes** — **90.50.10.0701** (**1**)

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by prime**.

Checker **passed** on `firesale/live-board-pass-count-check-2026-12-10` @ `a1e882edda9b4a22d2b3e8c1b0763ab7ce558038`. With fixture pages present: `run-checks.mjs` **13 passed, 0 failed**; `check-pass-count.mjs` **12 ok**; earlier suites unchanged, including `check-prime.mjs` **10 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-pass-count/NOTE.md` on `firesale/live-board-pass-count-2026-12-10` @ `1d2ff9a5af440efee4a87e7d3a0675783680dd3e`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by latest pass holder (trial)

On `firesale/live-board-latest-pass-holder-2026-12-10` @ `a845bea019362324723b17f30c753c7dd619dc2e`, branched from `firesale/live-board-pass-count-2026-12-10` @ `1d2ff9a5af440efee4a87e7d3a0675783680dd3e`, the tally panel above the book board now has a read-only **Pages by latest pass holder** list, after **Pages by pass count**.

It groups **readable** book rows by the holder of the **last** pass in the row's **passes** list. An **empty**, **missing**, or **dash** holder is labeled **none**.

**Latest pass holder** is **not** **claimed by**. **Claimed by** is the **current live pass claim**. A **closed** pass can still have a **latest pass holder**.

On the **16-page** fixture, **unreadable** **0**:

- **Claude** — **90.50.10.0702**, **90.50.10.0705** (**2**)
- **Codex** — **90.50.10.0703**, **90.50.10.0704** (**2**)
- **Cursor-1** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0404**, **90.50.10.0415** (**4**)
- **Grok-1** — **90.50.10.0407**, **90.50.10.0416**, **90.50.10.0701** (**3**)
- **Grok-2** — **90.50.10.0408**, **90.50.10.0423** (**2**)
- **Grok-3** — **90.50.10.0419** (**1**)
- **Grok-5** — **90.50.10.0424** (**1**)
- **none** — **90.50.10.0426** (**1**)

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by pass count**.

Checker **passed** on `firesale/live-board-latest-pass-holder-check-2026-12-10` @ `562b8a77f05260c4a20c3fb9d9d97acac4639cfc`. With fixture pages present: `run-checks.mjs` **14 passed, 0 failed**; `check-latest-pass-holder.mjs` **16 ok**; earlier suites unchanged, including `check-pass-count.mjs` **12 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-latest-pass-holder/NOTE.md` on `firesale/live-board-latest-pass-holder-2026-12-10` @ `a845bea019362324723b17f30c753c7dd619dc2e`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by closed pass count (trial)

On `firesale/live-board-closed-count-2026-12-10` @ `15d09588bc95b0fc8d0a0f83ef3340f1f90108ff`, branched from `firesale/live-board-latest-pass-holder-2026-12-10` @ `a845bea019362324723b17f30c753c7dd619dc2e`, the tally panel above the book board now has a read-only **Pages by closed pass count** list, after **Pages by latest pass holder**.

It groups **readable** book rows by each row's existing **counts.closed**. A page with **zero** closed passes is its own group.

**Closed pass count** is **not** the **step** and **not** the total **pass count**. **Withdrawn** passes are **not** closed passes.

On the **16-page** fixture, **unreadable** **0**:

- **0 closed** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0426** (**3**)
- **1 closed** — **90.50.10.0407**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0424**, **90.50.10.0704** (**6**)
- **2 closed** — **90.50.10.0404**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0703**, **90.50.10.0705** (**5**)
- **3 closed** — **90.50.10.0702** (**1**)
- **4 closed** — **90.50.10.0701** (**1**)

**90.50.10.0424** has **3** passes but only **1** closed, because one pass is **withdrawn** and one is a **return**.

**90.50.00.0001** and **90.50.10.0403** have **1** pass but **0** closed.

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by latest pass holder**.

Checker **passed** on `firesale/live-board-closed-count-check-2026-12-10` @ `bbc7345a572e4e26335b3dcf4a0b254d2de7d258`. With fixture pages present: `run-checks.mjs` **15 passed, 0 failed**; `check-closed-count.mjs` **13 ok**; earlier suites unchanged, including `check-latest-pass-holder.mjs` **16 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-closed-count/NOTE.md` on `firesale/live-board-closed-count-2026-12-10` @ `15d09588bc95b0fc8d0a0f83ef3340f1f90108ff`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by last log date (trial)

On `firesale/live-board-last-log-date-2026-12-10` @ `303aabd4584d94b62abc3cab156382ec80e53bfb`, branched from `firesale/live-board-closed-count-2026-12-10` @ `15d09588bc95b0fc8d0a0f83ef3340f1f90108ff`, the tally panel above the book board now has a read-only **Pages by last log date** list, after **Pages by closed pass count**.

It groups **readable** book rows by the UTC calendar date of each row's existing **lastTime**. A missing or empty **lastTime** is labeled **none**.

**Last log date** is **not** the **page step**, **not** the **last event kind**, and **not** the **pass count**.

On the **16-page** fixture, **unreadable** **0**:

- **2026-11-19** — **90.50.00.0001**, **90.50.10.0403** (**2**)
- **2026-11-23** — **90.50.10.0404**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0426**, **90.50.10.0702**, **90.50.10.0703**, **90.50.10.0704**, **90.50.10.0705** (**9**)
- **2026-11-25** — **90.50.10.0407**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0701** (**4**)
- **2026-12-08** — **90.50.10.0424** (**1**)

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by closed pass count**.

Checker **passed** on `firesale/live-board-last-log-date-check-2026-12-10` @ `09e4409bad93576a16f01d3d7c387361046850f1`. With fixture pages present: `run-checks.mjs` **16 passed, 0 failed**; `check-last-log-date.mjs` **12 ok**; earlier suites unchanged, including `check-closed-count.mjs` **13 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-last-log-date/NOTE.md` on `firesale/live-board-last-log-date-2026-12-10` @ `303aabd4584d94b62abc3cab156382ec80e53bfb`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by log entry count (trial)

On `firesale/live-board-entry-count-2026-12-10` @ `36766fe48f3f3f7eb43f4a1a79d543d31793ff46`, branched from `firesale/live-board-last-log-date-2026-12-10` @ `303aabd4584d94b62abc3cab156382ec80e53bfb`, the tally panel above the book board now has a read-only **Pages by log entry count** list, after **Pages by last log date**.

It groups **readable** book rows by each row's existing **entries** value.

Log entry count is **not** the **pass count**, **not** the **closed pass count**, and **not** the **page step**.

On the **16-page** fixture, **unreadable** **0**:

- **8 entries** — **90.50.10.0426** (**1**)
- **9 entries** — **90.50.00.0001**, **90.50.10.0403** (**2**)
- **11 entries** — **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0704** (**3**)
- **12 entries** — **90.50.10.0407**, **90.50.10.0416** (**2**)
- **20 entries** — **90.50.10.0703** (**1**)
- **21 entries** — **90.50.10.0705** (**1**)
- **22 entries** — **90.50.10.0404**, **90.50.10.0419** (**2**)
- **23 entries** — **90.50.10.0423** (**1**)
- **29 entries** — **90.50.10.0702** (**1**)
- **42 entries** — **90.50.10.0701** (**1**)
- **57 entries** — **90.50.10.0424** (**1**)

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by last log date**.

Checker **passed** on `firesale/live-board-entry-count-check-2026-12-10` @ `71a55175f90ec83d7413914a2d0c0d9f50f58d22`. With fixture pages present: `run-checks.mjs` **17 passed, 0 failed**; `check-entry-count.mjs` **19 ok**; earlier suites unchanged, including `check-last-log-date.mjs` **12 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-entry-count/NOTE.md` on `firesale/live-board-entry-count-2026-12-10` @ `36766fe48f3f3f7eb43f4a1a79d543d31793ff46`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by first pass holder (trial)

On `firesale/live-board-first-pass-holder-2026-12-10` @ `65ff09df95573a9a70a2f497c959890fa7f412d9`, branched from `firesale/live-board-entry-count-2026-12-10` @ `36766fe48f3f3f7eb43f4a1a79d543d31793ff46`, the tally panel above the book board now has a read-only **Pages by first pass holder** list, after **Pages by log entry count**.

It groups **readable** book rows by the holder of the **first** pass, lowest **nn**. Empty, missing, or dash holder is labeled **none**.

**First pass holder** is **not** the **latest pass holder**, **not** **claimed by**, and **not** **lock held by**.

On the **16-page** fixture, **unreadable** **0**:

- **Claude** — **90.50.10.0702**, **90.50.10.0705** (**2**)
- **Codex** — **90.50.10.0703**, **90.50.10.0704** (**2**)
- **Cursor-1** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0404**, **90.50.10.0415**, **90.50.10.0701** (**5**)
- **Grok-1** — **90.50.10.0407**, **90.50.10.0416** (**2**)
- **Grok-2** — **90.50.10.0408**, **90.50.10.0423** (**2**)
- **Grok-3** — **90.50.10.0419** (**1**)
- **none** — **90.50.10.0424**, **90.50.10.0426** (**2**)

**90.50.10.0701** first pass holder is **Cursor-1**, while its latest pass holder is **Grok-1**. **90.50.10.0424** first pass holder is **none**, while its latest pass holder is **Grok-5**.

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by log entry count**.

Checker **passed** on `firesale/live-board-first-pass-holder-check-2026-12-10` @ `53f5b9f3b9e1b729ecf353876d6a2df9855519b2`. With fixture pages present: `run-checks.mjs` **18 passed, 0 failed**; `check-first-pass-holder.mjs` **17 ok**; earlier suites unchanged, including `check-entry-count.mjs` **19 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-first-pass-holder/NOTE.md` on `firesale/live-board-first-pass-holder-2026-12-10` @ `65ff09df95573a9a70a2f497c959890fa7f412d9`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by first log date (trial)

On `firesale/live-board-first-log-date-2026-12-10` @ `db6b549c6287ee61a82921b3df81ee7c62f40023`, branched from `firesale/live-board-first-pass-holder-2026-12-10` @ `65ff09df95573a9a70a2f497c959890fa7f412d9`, the tally panel above the book board now has a read-only **Pages by first log date** list, after **Pages by first pass holder**.

It groups **readable** book rows by the UTC date of the **first** log entry, the **init** entry.

**First log date** is **not** the **last log date**, **not** the **page step**, and **not** the **log entry count**.

On the **16-page** fixture, **unreadable** **0**:

- **2026-11-19** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0404**, **90.50.10.0415**, **90.50.10.0701**, **90.50.10.0702**, **90.50.10.0703** (**7**)
- **2026-11-23** — **90.50.10.0407**, **90.50.10.0408**, **90.50.10.0416**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0424**, **90.50.10.0426**, **90.50.10.0704**, **90.50.10.0705** (**9**)

**90.50.10.0404** first log date is **2026-11-19**, while its last log date is **2026-11-23**. **90.50.10.0701** first log date is **2026-11-19**, while its last log date is **2026-11-25**.

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by first pass holder**.

Checker **passed** on `firesale/live-board-first-log-date-check-2026-12-10` @ `3c3d08a9ecc500c5bac5c4ec5fad28775bbb974f`. With fixture pages present: `run-checks.mjs` **19 passed, 0 failed**; `check-first-log-date.mjs` **14 ok**; earlier suites unchanged, including `check-first-pass-holder.mjs` **17 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-first-log-date/NOTE.md` on `firesale/live-board-first-log-date-2026-12-10` @ `db6b549c6287ee61a82921b3df81ee7c62f40023`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by face entry count (trial)

On `firesale/live-board-face-count-2026-12-10` @ `5e15334790e3a1ac88b1ace9bdbce64b8cf868c2`, branched from `firesale/live-board-first-log-date-2026-12-10` @ `db6b549c6287ee61a82921b3df81ee7c62f40023`, the tally panel above the book board now has a read-only **Pages by face entry count** list, after **Pages by first log date**.

It groups **readable** book rows by how many log entries on that page have kind **face**.

Face entry count is **not** the **log entry count**, **not** the **pass count**, and **not** the **page step**.

On the **16-page** fixture, **unreadable** **0**:

- **3 face entries** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0407**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0704** (**6**)
- **4 face entries** — **90.50.10.0416** (**1**)
- **5 face entries** — **90.50.10.0404**, **90.50.10.0426**, **90.50.10.0703** (**3**)
- **6 face entries** — **90.50.10.0419**, **90.50.10.0705** (**2**)
- **7 face entries** — **90.50.10.0423**, **90.50.10.0702** (**2**)
- **10 face entries** — **90.50.10.0424** (**1**)
- **12 face entries** — **90.50.10.0701** (**1**)

**90.50.10.0426** has **5** face entries and **8** log entries. **90.50.00.0001** has **3** face entries and **9** log entries.

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by first log date**.

Checker **passed** on `firesale/live-board-face-count-check-2026-12-10` @ `3295ae4aec93df3625a4010f3427d2f659d2f5a7`. With fixture pages present: `run-checks.mjs` **20 passed, 0 failed**; `check-face-count.mjs` **19 ok**; earlier suites unchanged, including `check-first-log-date.mjs` **14 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-face-count/NOTE.md` on `firesale/live-board-face-count-2026-12-10` @ `5e15334790e3a1ac88b1ace9bdbce64b8cf868c2`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by claim entry count (trial)

On `firesale/live-board-claim-count-2026-12-10` @ `4215da7d229ebad296d3194f2fc64c8b957eeb82`, branched from `firesale/live-board-face-count-2026-12-10` @ `5e15334790e3a1ac88b1ace9bdbce64b8cf868c2`, the tally panel above the book board has a read-only **Pages by claim entry count** list, after **Pages by face entry count**.

It groups **readable** book rows by how many log entries on that page have kind **claim**.

Claim entry count is **not** the **pass count**, **not** **claimed by**, and **not** the **page step**.

On the **16-page** fixture, **unreadable** **0**:

- **0 claim entries** — **90.50.10.0426** (**1**)
- **1 claim entry** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0407**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0704** (**7**)
- **2 claim entries** — **90.50.10.0404**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0424**, **90.50.10.0703**, **90.50.10.0705** (**6**)
- **3 claim entries** — **90.50.10.0702** (**1**)
- **4 claim entries** — **90.50.10.0701** (**1**)

**90.50.10.0424** has **2** claim entries and **3** passes. **90.50.10.0426** has **0** claim entries and **1** pass.

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by face entry count**.

Checker **passed** on `firesale/live-board-claim-count-check-2026-12-10` @ `63b601e8110c1ac0b962eeb5bd06011c28456a3b`. With fixture pages present: `run-checks.mjs` **21 passed, 0 failed**; `check-claim-count.mjs` **17 ok**; earlier suites unchanged, including `check-face-count.mjs` **19 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-claim-count/NOTE.md` on `firesale/live-board-claim-count-2026-12-10` @ `4215da7d229ebad296d3194f2fc64c8b957eeb82`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by distinct log actors (trial)

On `firesale/live-board-distinct-actors-2026-12-10` @ `f97f46d702935e83e1adf761e077929a524993be`, branched from `firesale/live-board-claim-count-2026-12-10` @ `4215da7d229ebad296d3194f2fc64c8b957eeb82`, the tally panel above the book board has a read-only **Pages by distinct log actors** list, after **Pages by claim entry count**.

It groups **readable** book rows by how many different actor names appear in that page's log.

Distinct log actors is **not** **claimed by**, **not** **lock held by**, **not** **last event actor**, and **not** **prime**.

On the **16-page** fixture, **unreadable** **0**:

- **2 distinct log actors** — **90.50.10.0426** (**1**)
- **4 distinct log actors** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0704**, **90.50.10.0705** (**9**)
- **5 distinct log actors** — **90.50.10.0407**, **90.50.10.0424**, **90.50.10.0703** (**3**)
- **6 distinct log actors** — **90.50.10.0404**, **90.50.10.0702** (**2**)
- **7 distinct log actors** — **90.50.10.0701** (**1**)

**90.50.10.0701** has **7** distinct log actors and **claimed by** **none**. **90.50.10.0426** has **2** distinct log actors, **Claude** and **matthew**.

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by claim entry count**.

Checker **passed** on `firesale/live-board-distinct-actors-check-2026-12-10` @ `aa83ba3be7e6b0668b13e8eb7c2b48b4c848d868`. With fixture pages present: `run-checks.mjs` **22 passed, 0 failed**; `check-distinct-actors.mjs` **17 ok**; earlier suites unchanged, including `check-claim-count.mjs` **17 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-distinct-actors/NOTE.md` on `firesale/live-board-distinct-actors-2026-12-10` @ `f97f46d702935e83e1adf761e077929a524993be`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by distinct log kinds (trial)

On `firesale/live-board-distinct-kinds-2026-12-10` @ `97a6ce2d6e9199fa8e8ebf4504e5c61a588926e3`, branched from `firesale/live-board-distinct-actors-2026-12-10` @ `f97f46d702935e83e1adf761e077929a524993be`, the tally panel above the book board has a read-only **Pages by distinct log kinds** list, after **Pages by distinct log actors**.

It groups **readable** book rows by how many different **kind** values appear in that page's log.

Distinct log kinds is **not** the **log entry count**, **not** the **last event kind**, and **not** the **page step**.

On the **16-page** fixture, **unreadable** **0**:

- **4 distinct log kinds** — **90.50.10.0426** (**1**)
- **7 distinct log kinds** — **90.50.00.0001**, **90.50.10.0403** (**2**)
- **9 distinct log kinds** — **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0702**, **90.50.10.0703**, **90.50.10.0704**, **90.50.10.0705** (**7**)
- **10 distinct log kinds** — **90.50.10.0407**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0701** (**4**)
- **11 distinct log kinds** — **90.50.10.0404** (**1**)
- **15 distinct log kinds** — **90.50.10.0424** (**1**)

**90.50.10.0424** has **15** distinct log kinds and **57** log entries. **90.50.10.0426** has **4** distinct log kinds and **8** log entries.

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by distinct log actors**.

Checker **passed** on `firesale/live-board-distinct-kinds-check-2026-12-10` @ `01d9e6324cef91f16c11dcad29a24d9d767f2b65`. With fixture pages present: `run-checks.mjs` **23 passed, 0 failed**; `check-distinct-kinds.mjs` **18 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-distinct-kinds/NOTE.md` on `firesale/live-board-distinct-kinds-2026-12-10` @ `97a6ce2d6e9199fa8e8ebf4504e5c61a588926e3`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by elevate entry count (trial)

On `firesale/live-board-elevate-count-2026-12-10` @ `bfb88bb7fd8286510c2d4db02a675135265963bb`, branched from `firesale/live-board-distinct-kinds-2026-12-10` @ `97a6ce2d6e9199fa8e8ebf4504e5c61a588926e3`, the tally panel above the book board has a read-only **Pages by elevate entry count** list, after **Pages by distinct log kinds**.

It groups **readable** book rows by how many log entries have kind **elevate**.

Elevate entry count is **not** the **page step**, **not** the **last event kind**, and **not** the **pass count**.

On the **16-page** fixture, **unreadable** **0**:

- **0 elevate entries** — **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0426**, **90.50.10.0702**, **90.50.10.0703**, **90.50.10.0704**, **90.50.10.0705** (**10**)
- **1 elevate entry** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0404**, **90.50.10.0407**, **90.50.10.0424**, **90.50.10.0701** (**6**)

**90.50.10.0424** has **1** elevate entry and **step** **return**. **90.50.10.0404** has **1** elevate entry and last event kind **close**. **90.50.10.0426** has **0** elevate entries and **1** pass.

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by distinct log kinds**.

Checker **passed** on `firesale/live-board-elevate-count-check-2026-12-10` @ `3a60503e6ff04bec6965617e2b8a8a537764215b`. With fixture pages present: `run-checks.mjs` **24 passed, 0 failed**; `check-elevate-count.mjs` **14 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-elevate-count/NOTE.md` on `firesale/live-board-elevate-count-2026-12-10` @ `bfb88bb7fd8286510c2d4db02a675135265963bb`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by grant entry count (trial)

On `firesale/live-board-grant-count-2026-12-10` @ `e0af6c661e2262f01e5e4f145a6c54acdba9121a`, branched from `firesale/live-board-elevate-count-2026-12-10` @ `bfb88bb7fd8286510c2d4db02a675135265963bb`, the tally panel above the book board has a read-only **Pages by grant entry count** list, after **Pages by elevate entry count**.

It groups **readable** book rows by how many log entries have kind **grant**.

Grant entry count is **not** the **last event kind**, **not** the **page step**, and **not** **lock held by**.

On the **16-page** fixture, **unreadable** **0**:

- **0 grant entries** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0407**, **90.50.10.0408**, **90.50.10.0415**, **90.50.10.0416**, **90.50.10.0426**, **90.50.10.0701**, **90.50.10.0702**, **90.50.10.0703**, **90.50.10.0704**, **90.50.10.0705** (**12**)
- **1 grant entry** — **90.50.10.0404**, **90.50.10.0419**, **90.50.10.0423**, **90.50.10.0424** (**4**)

**90.50.10.0423** has **1** grant entry and last event kind **grant**. **90.50.10.0404** has **1** grant entry and last event kind **close**. **90.50.10.0424** has **1** grant entry, last event kind **return**, and **lock held by** **Grok-5**.

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by elevate entry count**.

Checker **passed** on `firesale/live-board-grant-count-check-2026-12-10` @ `1385b971485946154221d5b4a15d9832aa615ada`. With fixture pages present: `run-checks.mjs` **25 passed, 0 failed**; `check-grant-count.mjs` **15 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-grant-count/NOTE.md` on `firesale/live-board-grant-count-2026-12-10` @ `e0af6c661e2262f01e5e4f145a6c54acdba9121a`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

## Later results — live board pages by log span days (trial)

On `firesale/live-board-log-span-2026-12-10` @ `f20f87e6dd3bb419c6552b479ebbe8a246e18038`, branched from `firesale/live-board-grant-count-2026-12-10` @ `e0af6c661e2262f01e5e4f145a6c54acdba9121a`, the tally panel above the book board has a read-only **Pages by log span days** list, after **Pages by grant entry count**.

It groups **readable** book rows by the UTC calendar days from each row’s **first log date** to its **last log date**. The **same** calendar date counts as **0** log span days.

**Log span days** is **not** the **first log date**, **not** the **last log date**, and **not** the **log entry count**.

On the **16-page** fixture, **unreadable** **0**:

- **0 log span days** — **90.50.00.0001**, **90.50.10.0403**, **90.50.10.0408**, **90.50.10.0416**, **90.50.10.0426**, **90.50.10.0704**, **90.50.10.0705** (**7**)
- **2 log span days** — **90.50.10.0407**, **90.50.10.0419**, **90.50.10.0423** (**3**)
- **4 log span days** — **90.50.10.0404**, **90.50.10.0415**, **90.50.10.0702**, **90.50.10.0703** (**4**)
- **6 log span days** — **90.50.10.0701** (**1**)
- **15 log span days** — **90.50.10.0424** (**1**)

**90.50.10.0424** spans **15** log span days, **2026-11-23** to **2026-12-08**, and has **57** log entries. **90.50.10.0404** spans **4** log span days, **2026-11-19** to **2026-11-23**. **90.50.00.0001** spans **0** log span days.

The book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**. **Claimed by** and **Lock held by** stay **separate**.

Earlier lists stay, including **Pages by grant entry count**.

Checker **passed** on `firesale/live-board-log-span-check-2026-12-10` @ `8b55400e3181eb4419aa13cf61df9f978e61b9b5`. With fixture pages present: `run-checks.mjs` **26 passed, 0 failed**; `check-log-span.mjs` **18 ok**.

Note: `docs/journal/firesale-2026-12-10/live-board-log-span/NOTE.md` on `firesale/live-board-log-span-2026-12-10` @ `f20f87e6dd3bb419c6552b479ebbe8a246e18038`.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

---

## Later results — book setup goals (note)

Checked copy: `docs/journal/firesale-2026-12-10/book-setup-goals-fix-2/NOTE.md` on `firesale/book-setup-goals-fix-2-2026-12-10` @ `2084d67334146dfd7709f39665b0012099f43c27`. Checker **passed** on `firesale/book-setup-goals-fix-2-check-2026-12-10` @ `256402a6dffcf361354a02c8d86168a3c26ab7f5`.

The original note on `firesale/book-setup-goals-2026-12-10` @ `d60c720f17df88745e204524fad925337ecc26cd` failed its check on **wrong line cites**. A **first** copy fix still failed on **three more** cites. The **second** copy **passed**.

The note compares Matthew’s **four Stage 2 goals** to trial journals from **book setup**, **page kinds**, **book–page-kinds compare**, and **template compute**. Base rehearsal is `firesale/book-setup-2026-12-10` @ `8b673f9af325a503ca6c347d83124ef1b42dc004`.

**Goal 1.** The book-setup trials frame a **read-only Workshop Manager** over **page logs**, so work can be seen **without commands**.

**Goal 2.** The **board** is **read-only derivation** from the logs: **step**, **claimed by**, **lock held by**, and **next**. **Claimed by** and **lock held by** stay **separate**.

**Goal 3.** **Sign-in** is a **local display**, **not** secured login. It does **not** wait for **lock the door**.

**Goal 4.** **wf** writes the log. The **Workshop Manager** reads it. Stage 2 interconnect here is the **read path**, not WM writing back to **wf**.

`book-setup/WALKTHROUGH.md` keeps a **shorter** pass chain: **draft**, **ready**, **return**, **review**, **closed**. That chain leaves out the display words **packed** and **open**. The **display cycle** is **draft**, **packed**, **ready**, **open**, **return**, **review**, **closed**. The **stored tail** stays **`pack`**.

Stage 2 is still the **Workshop Manager** and the **four approved goals**. **Lock the door** is a **later unnamed stage**. **Secured sign-in** is **later work**, not Stage 2.

**Trial only.** Not seated. Not merged.

---

## Checks (summary)

Many checker branches **passed** in the same pattern. Examples include research-four-goals, Stage 3 framing copy-fix, Stage 2 plan sign-in wording, four-goals framing fix, goal2 fix-2, goal4, stage1 path-2, stale-stage2 inventory, wf-map, stage2-plan structure, template-compute, wm-live-board parity, newcomer-howto read, pong review, morning draft checks, claims addenda, board-claims addenda, board two-column header proposal, live board empty colspan, and research pass-cycle copy checks.

Trial index refreshes and night-summary journals inventory remote heads for Prima. Morning-catches lists stale phrases still worth fixing before copy seats.

---

## What is still proposal

Stage 2 overview HTML, WM research HTML, every `firesale/*` journal, every scratch spike, the Stage 2 queued plan, all open-pass, board label, and **research pass-cycle** **proposed** copy, and the two-column book header layout note are **trial**.

Lock the door and secured sign-in remain **later**.

The WM board spikes demonstrate direction on goals 1–4. They are not seated on page addresses. On the **original** fixture spike @ `f1a70ad`, spike UI still says **open passes** and the book header is still **one column** (**Held / lock**). On the **original** live board @ `d588d3ac`, the book header is still **one column** (**Held / lock**). **Later trials on separate branches** updated labels and split the book header on the fixture and live apply paths (see **Later results** sections above).

wf hostile findings are recorded for hardening. They are not fixes on `workflow`.

---

## When you are ready

Run **Stage 1 verification** on Windows when you choose.

Then **go**, **hold**, or **redo** on Stage 1.

New rulings from you still gate what seats next.

---

*Model: Cursor (builder)*