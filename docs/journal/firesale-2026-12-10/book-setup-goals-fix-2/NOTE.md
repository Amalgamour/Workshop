# Stage 2 goals vs trial fire-sale docs — comparison note

**Status:** trial only. Not seated. Not merged.  
**Branch:** `firesale/book-setup-goals-fix-2-2026-12-10`  
**Base:** `firesale/book-setup-2026-12-10` at `8b673f9af325a503ca6c347d83124ef1b42dc004`  
**Matthew’s four Stage 2 goals (2026-12-09):**

1. Start the Workshop Manager, so you can see the work without running commands.
2. Show the board in the Workshop Manager: who holds each page, what step it’s on, and what’s next.
3. Add sign-in, so the Workshop Manager knows who is working.
4. Start connecting wf into the Workshop Manager, so the board and sign-in read what wf records.

**Sources read (by branch):**

| Path | Branch |
| --- | --- |
| `docs/journal/firesale-2026-12-10/book-setup/WALKTHROUGH.md` | `firesale/book-setup-2026-12-10` @ `8b673f9a` |
| `docs/journal/firesale-2026-12-10/page-kinds/CATALOG.md` | `firesale/page-kinds-2026-12-10` |
| `docs/journal/firesale-2026-12-10/book-page-kinds-compare/COMPARE.md` | `firesale/book-page-kinds-compare-2026-12-10` |
| `docs/journal/firesale-2026-12-10/template-compute/NOTE.md` | `firesale/template-compute-2026-12-10` |

---

## Settled framing (this note keeps)

- **Stage 2** is the **Workshop Manager** (board, sign-in, starting wf read-path interconnect).
- **Lock the door** moved to a **later unnamed stage**. Do not assign it to a stage number or name here.
- **Goal 3** is **sign-in display**, not **secured login**. Secured sign-in is later work, not Stage 2. Do not say sign-in waits for lock the door.
- **Claimed by** and **lock held by** are separate columns/fields (D152 pattern in cited design).
- The **claims table** lists every live pass that still has a claim, **including return and review**.
- **Stored tail** in the log stays **`pack`** where seqAddr uses that word; **packed** and **ready** are **display** words.
- Missing page **`0000`** → container is **not valid**.
- Do not override recorded rulings. Where a trial doc conflicts with a ruling or with this framing, the conflict is recorded here; the ruling is not rewritten.

---

## Goal 1 — Start the Workshop Manager (see work without commands)

### What the trial docs already support

| Source | Lines | Support |
| --- | ---: | --- |
| `WALKTHROUGH.md` | 25–27 | Stage 2 is the Workshop Manager; WM **reads** wf truth first; goals named explicitly (board, sign-in, connect wf). |
| `WALKTHROUGH.md` | 138–150 | WM screens (board, page, work order, who is working) are **views** on logs; Stage 2 writes are **none** for those views. |
| `WALKTHROUGH.md` | 192–203 | Build stack: Manager views sit above template book and wf; build order: **derivation** → **read-only WM** → sign-in display → … → lock the door **later**. |
| `CATALOG.md` | 19, 335–343 | Stage 2 aims at WM; §E tables the same read-only WM views (board, page, work order, claims + clock). |
| `template-compute/NOTE.md` | 75–77, 98, 108 | PACK/board/WM screens are **derived**; `log.jsonl` is truth; wf is clerk/writer; WM reads in Stage 2. |
| `COMPARE.md` | 44–58, 61 | Walk-through and catalog **agree** on WM read-only Stage 2 and build-order implication. |

Underlying design cited by the fire-sale docs (`docs/design/wm-research/RESEARCH.md` §5.1, `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` §5–7) already describes a **local Node WM demo** reading a `packs`-shaped folder—i.e. a browser UI instead of terminal `wf` commands. The journal trials point at that shape without re-implementing it.

### What the docs leave for later

| Source | Lines | Later work |
| --- | ---: | --- |
| `WALKTHROUGH.md` | 203 | After read-only WM: seated templates, wf loads template faces, WM actions **through wf**, then lock the door in a later stage. |
| `CATALOG.md` | 319, 405–411 | Whether board-derive (**Shape C**) is code-only or a seated template page (**H2** parked in catalog). |
| `template-compute/NOTE.md` | 110 | Loading template faces from **`00.00.02`** instead of kit files is a **later** build step; Stage 2 can ship read-only WM before that. |
| `COMPARE.md` | 63, 97 | Catalog-only survey items (**T1**–**T5**, **0424**, **9999**) are additive proposals, not Goal 1 scope. |

WM-DEMO (cited, not a fire-sale journal) defers live GitHub refresh, real clock, hash-chain verify in WM, hosting, and writing to wf (`WM-DEMO-01` §5 “Deferred”). Goal 1 in the trials is **framed** as “see work”; implementation depth is in WM-DEMO, not re-specified in the four journals.

### Short finding

The trial docs **align Goal 1 with a read-only Workshop Manager** over page logs (and optionally a frozen snapshot), **before** secured sign-in, template seating, or wf write-back. They do **not** seat a single deliverable name (e.g. `wm-demo`) in the journal paths; they **defer** polish, live refresh, and mutation.

---

## Goal 2 — Board: holder, step, next per page

### What the trial docs already support

| Source | Lines | Support |
| --- | ---: | --- |
| `WALKTHROUGH.md` | 136–137, 142–145 | Pass/display cycle and board columns; board reads every job page log; **no writes** in Stage 2; “Working” from **claim + clock**, not extra pass states. |
| `WALKTHROUGH.md` | 150 | **Ruling:** log is truth; board **displays** it; industry drag-the-card is **not** Stage 2. |
| `CATALOG.md` | 311–319, 335–339 | **D6 / Shape C:** derive **step, claimed-by, lock-held-by, next, bucket** from `log.jsonl`; must match `wf board` / WM-DEMO; board view **ruling G5**. |
| `CATALOG.md` | 18, 381 | Display pass cycle includes **packed / ready / open**; **stored tail** stays **`pack`**; **ready** = issued, not claimed. |
| `template-compute/NOTE.md` | 83–88 | Full display cycle for derivation; one template run per gated step. |
| `COMPARE.md` | 58, 61 | Agreement on WM read-only and board-from-logs. |

WM-DEMO §6 (cited by catalog and research) gives the concrete derive rules for **step**, **claimed by**, **lock held by**, and **next**, separate fields, golden tests against `wf board`.

### What the docs leave for later

| Source | Lines | Later work |
| --- | ---: | --- |
| `WALKTHROUGH.md` | 136 vs `CATALOG.md` 18 | **Conflict on record (D1 in COMPARE):** walk-through §7 (t828u) keeps shorter chain **draft → ready → return → review → closed**, which leaves out display words **packed** and **open**; catalog §9 and `template-compute/NOTE.md` (83–84) use **draft → packed → ready → open → return → review → closed** with stored tail **`pack`**—**packed** and **ready** are display words, not a different stored tail. |
| `CATALOG.md` | 441–449 (**H5**) | How the **board** shows **packed** / **open** (seven columns vs five + badges). |
| `CATALOG.md` | 405–411 (**H2**) | Seat **Shape C** in **`00.00.02`** or keep hybrid code + tests. |
| `WALKTHROUGH.md` | 251–259 (**Q-D**) | Stable job page addresses after **1401** for board rows (SeqAddr amendment). |
| `COMPARE.md` | 116–124 | Director compare **Q-G** asks for one pass-cycle sentence across journals; default is cite seated **t828u** when available. |

### Short finding

Goal 2 is **well covered** as **read-only derivation** from `pages/*/log.jsonl` with **claimed-by** and **lock-held-by** split. The trials **park** board vocabulary alignment (**H5**, **D1**) and **Shape C** seating; they do not replace WM-DEMO’s derive spec.

---

## Goal 3 — Sign-in so the Manager knows who is working

### What the trial docs already support

| Source | Lines | Support |
| --- | ---: | --- |
| `WALKTHROUGH.md` | 27, 147, 195–196 | Stage 2 includes **sign-in**; “Who is working” reads **claims + sign-in / clock**; sign-in/clock **local, not secured first** in Stage 2. |
| `WALKTHROUGH.md` | 188 | **Proposal:** sign-in session among first template shapes to seat in **`00.00.02`**. |
| `WALKTHROUGH.md` | 203 | Build order: read-only WM, then **sign-in display**. |
| `CATALOG.md` | 19, 289–297 (**D4** / **T4**) | **Session · punch:** clock UI recipe; clock store **separate from wf**; correlate with **page-pass claim** for “who is working”; **clock never writes wf** (ruling). |
| `CATALOG.md` | 213–221 (**B8**) | **`0427`**-style page tracks **building** the sign-in **service**; **runtime** sign-in is WM + clock, not that page. |
| `template-compute/NOTE.md` | 108, 123, 145–149 | **Shape D** punch/sign-in; authority split; clock display vs wf claim/return. |
| `COMPARE.md` | 73 (**D3**) | Walk-through **Q-C** and catalog **H3** differ only on **suggested default** for merged vs staged columns—not on clock ≠ wf. |

Secured login, keys, and access rules are explicitly **out of Stage 2** in cited WM-DEMO deferrals (D142, D146, D150 pattern referenced in walk-through stack).

### What the docs leave for later

| Source | Lines | Later work |
| --- | ---: | --- |
| `WALKTHROUGH.md` | 241–249 (**Q-C**) | Merged vs two columns for clock vs claim (parked; source parked it). |
| `CATALOG.md` | 417–425 (**H3**) | Default **(3):** claim-first until punch is live, then merge. |
| `template-compute/NOTE.md` | 146–149 (**P2**) | Same punch/claim column question; default claim-only then merge. |
| `CATALOG.md` | 360–369 (**F2**) | Model register book for slot names—proposal only. |

Real punch-clock **server** design is delegated in WM-DEMO to Codex-2; trials assume **SAMPLE** or local clock file until then.

### Short finding

Goal 3 is **sign-in display + identity for WM**, explicitly **not** secured login and **not** gated on lock the door. Trials document **split authority** (wf claim vs clock) and a **T4** template recipe; they **leave** production clock implementation and column-layout defaults to parked items.

---

## Goal 4 — Connect wf: board and sign-in read what wf records

### What the trial docs already support

| Source | Lines | Support |
| --- | ---: | --- |
| `WALKTHROUGH.md` | 22–25, 150 | Work book logs are read by everyone including WM; **wf** only writer to pass log; WM reads first. |
| `WALKTHROUGH.md` | 203 | Order: **stable derivation (board matches wf)** before read-only WM and sign-in. |
| `CATALOG.md` | 21, 318 | Derive layer must match **`wf board`** / WM-DEMO AT-03; only **wf** writes pass log. |
| `CATALOG.md` | 465–471 (**H7**) | Acceptance **proposal (A):** WM reads **same book path** wf writes. |
| `template-compute/NOTE.md` | 22–24, 75–77, 108 | wf clerk/writer; log truth; views not authority; Stage 2 WM does not replace wf. |
| `COMPARE.md` | 61 | Build stack order: derivation → read-only WM → sign-in → templates → wf loads → actions via wf later. |

### What the docs leave for later

| Source | Lines | Later work |
| --- | ---: | --- |
| `WALKTHROUGH.md` | 203 | **wf loads** seated templates; **WM actions through wf**; not Stage 2 interconnect end-state. |
| `template-compute/NOTE.md` | 110 | Template-face migration off kit files. |
| `CATALOG.md` | 465–471 (**H7**) | Optional **(B)** snapshot fallback, **(C)** write-back—later. |
| `COMPARE.md` | 97–99 | Catalog **H7** is additive; walk-through does not state acceptance line. |

Interconnect in Stage 2 is **read-path parity** (same logs, same derive rules), not bidirectional WM→wf APIs.

### Short finding

Goal 4 is documented as **read path first**: derivation aligned with **`wf board`**, WM reading **`log.jsonl`** (and faces/packs) that **wf** wrote. Trials **defer** template-book-driven compute and WM-initiated wf commands to later build-order steps.

---

## Conflicts (recorded, not settled here)

| ID | Tension | Ruling / framing kept |
| --- | --- | --- |
| **C1** | `WALKTHROUGH.md` §7 pass wording vs `CATALOG.md` §9 and `template-compute/NOTE.md` § “pass cycle” | **COMPARE.md** **D1** / **D5**; full seven-word display + tail **`pack`** in catalog and template-compute; walk-through **K3** shorter chain leaves out display words **packed** and **open**; **packed** and **ready** are display words; stored tail stays **`pack`**. |
| **C2** | **Claims table** framing (every live pass with a claim, **including return and review**) vs `WM-DEMO-01` §4 item 4 (real block: holders of an **open** pass only) | Settled framing in **this note** keeps the broader claims table; WM-DEMO text is **older demo spec**—trial journals cite WM-DEMO for derive fields but do not amend the claims-table rule here. |
| **C3** | Axioms desk **`00.axioms`** (**R6**) | **COMPARE.md** **D2**: walk-through omits; catalog **F1** tags proposal; both checks flagged gap. R6 not overridden. |

---

## Parked question (trial — not for Director list)

### Q — Claims block scope on “Who is working”

**Question:** Should the WM **claims table** follow settled framing (claim persists through **return** and **review** tails) or WM-DEMO’s “open pass only” real block until demo spec is updated?

**Why it matters:** Goal 3 and Goal 4 both surface **who is working**; builders need one rule for which passes appear while a claim is still live.

**Options:** (1) Adopt settled framing everywhere and treat WM-DEMO §4 as stale; (2) Keep WM-DEMO until a seated pass updates it; (3) Show two sub-lists: “building” (open) vs “still responsible” (return/review with claim).

**Recommended default:** **(1)** for Stage 2 goal alignment—update demo spec when implementation starts; until then, journals cite framing above and record **C2**.

---

## Read order for this trial

1. This **NOTE.md** (goals map + gaps).  
2. `book-setup/WALKTHROUGH.md` §8 and build stack.  
3. `page-kinds/CATALOG.md` §E, **D6**, **D4**, **H7**.  
4. `book-page-kinds-compare/COMPARE.md` **D1**–**D3**.  
5. `template-compute/NOTE.md` (one run + wf slice).

---

Model: Cursor (builder)