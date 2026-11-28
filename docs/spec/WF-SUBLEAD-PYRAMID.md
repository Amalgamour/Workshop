# WF sub-lead pyramid (design proposal)

Proposal only. No code in this file.
Pins: `prima/build` `092c9d86`; `origin/returns` `3092d492`; kit pin named in plan `a823ee284574be3d9f6247925b9088137a27a539`.
Ruled ask: Matthew t625u (28 Nov 2026). Proof shape: t624u. Codex pack rule: t623u. Axiom 9: no self-close.

## 1. Goal (Matthew)

Matthew (t625u), verbatim:

> so you assign a page with a lead return it creates pages its workers run and return to it. i want a sub-lead design added to our wf as its our fractal pyramid design

Plain restatement (Prima):
Prima assigns a lead page to a sub-lead.
The sub-lead creates child pages.
Workers run those child pages and return to the sub-lead.
The sub-lead returns on the lead page to Prima with proof and what it did (t624u; `docs/plan/SUB-LEADS.md:76-79`).
Same shape at every level (axiom 2 fractal; `docs/spec/Axioms.md:15`).
The sub-lead never closes or signs off its own build (axiom 9; `docs/plan/SUB-LEADS.md:71`).

## 2. How wf works today (one page)

Source: `origin/returns` `3092d492` (`src/`, `AGENTS.md`).

**Roles** (`AGENTS.md:34-38`):
Builder: `claim`, `return`.
Checker: `check` (never a pass it built).
Prime: `draft`, `pack`, `signoff`, `close`, face writes including 08.
Person: `init-page`, `grant`, `set-prime`.

**Pass order** (`src/page.rs:393`; DESIGN on returns §5):
`draft` → `pack` → `claim` (tail open) → `return` → `check` (tail review) → `signoff` → `close`.

**Commands (cited):**
- `pack`: only page Prime (`src/cmd.rs:362-364`, `:436`).
- `claim`: first claim wins; builder role (`src/cmd.rs:441-453`).
- `return`: only claim holder; may-touch enforced (`src/cmd.rs:670-715`).
- `check`: refused if checker is the claim holder (`src/cmd.rs:960`, `:1008`).
- `signoff`: only page Prime (`src/cmd.rs:1022-1064`).
- `close`: needs prior signoff by then-Prime; writes close record (`src/cmd.rs:1069-1094`). Role gate for *who* may call `close` is UNKNOWN in code (AGENTS says Prime; `close` does not call `must_be`).
- `publish-pack`: push `pages/<page>` to branch `packs` (`src/cmd.rs:806-823`).
- `init-page`: only the person; sets prime + grant (`src/cmd.rs:182-211`).

**Log kinds** (`src/page.rs:199-203`):
`init`, `prime`, `grant`, `face`, `draft`, `pack`, `claim`, `withdraw`, `return-refused`, `return`, `check`, `signoff`, `close`, `elevate`, `answer`, `finding`, `halt`, `resume`, `lockout`, `release`.
No parent/child/sub-lead kind.

**Real page log** (`.workshop/logs/90.50.10.0419/log.jsonl` on `3092d492`):
Pass 1 and 2 each run init→…→pack→claim→return→check→signoff→close (entries 1–22). Flat one-page loop. No child link.

**Where the pyramid cannot run today**
1. No written parent↔child page link in the log (kinds list above; axiom 8 needs a written link).
2. Only Person may `init-page` (`src/cmd.rs:191`); a sub-lead cannot create child pages in wf.
3. `pack` is only the page’s Prime (`src/cmd.rs:364`); track scope is policy in `SUB-LEADS.md`, not enforced in wf.
4. A return stays on that page; nothing aggregates child close records into a lead-page return.
5. `publish-pack` has no actor/track gate in code (`src/cmd.rs:808-823`); policy forbids sub-leads (`SUB-LEADS.md:72`).
6. No rule that the parent level closes the level below across pages; each page’s Prime signs that page.

## 3. Design (fractal)

Reuse SeqAddr page ids only (`docs/spec/seqAddr.md:10-22`; work shape `DD.SS.BB.PPPP` in `src/addr.rs:106-108`).
No new numbering scheme.
Children are normal pages in the same book (example band `90.50.10.NNNN`).

### Naming
On the lead page, Prima records:
- `sublead`: actor name (example Codex).
- `children`: list of full page addresses.
Log kind (new): `assign` (or face 08 text plus a matching log kind — see Q1).
Each child page records `parent:` lead address (back-link; axiom 8).

### Who packs a child
The sub-lead, as Prime of that child page, packs that child’s track only.
Grant and may-touch stay inside the child’s grant.
Pack outside the named track is refused.

### Where a child return goes
Worker claims and returns on the child page.
Return lands for that child’s Prime (the sub-lead) and that child’s checker.
Same ping as today (`src/cmd.rs:715`).

### Who checks children
The sub-lead’s checker (example Grok-Check), never the worker, never the sub-lead as builder of that pass (`src/cmd.rs:960` kept).
The sub-lead does not check a pass it claimed.

### Lead-page return proof
Sub-lead is Builder on the lead page (claims the lead pass Prima packed).
Return `proof:` must name, for each child:
- child address + pass,
- close `record_hash` (from child `close` entry),
- check verdict,
- return commit SHA,
- test command output (or path to it).
Missing child close → lead return refused or elevated (axiom 7).

### Who closes what
Parent closes the level below.
No one closes their own build (axiom 9).
- Child page: sub-lead (child Prime) may signoff/close after checker pass — that is the worker’s build, not the sub-lead’s lead build.
- Lead page: Prima signs off and closes — never the sub-lead (`SUB-LEADS.md:71`).
- `publish-pack` stays parent-of-track / Prima only.

### Three levels (same rules)

| Level | Page | Prime | Builder | Checker | Closes this page |
| --- | --- | --- | --- | --- | --- |
| L0→L1 | lead (ex. 0701) | Prima | Codex (sub-lead) | Grok-Check | Prima |
| L1→L2 | child (ex. 0702) | Codex | Grok-A | Grok-Check | Codex (as parent) |
| L2→L3 | grandchild (ex. 0703) | Grok-A as sub-sub-lead | worker | that level’s checker | Grok-A (as parent) |

At every level: assign children → pack own track → workers return up → checker other than builder → parent closes below → actor returns up with child close proofs → never signoff/close own lead pass.

## 4. Smallest wf changes

Keep Rust core thin.

1. **Log kind `assign`** — data: `sublead`, `children[]`, optional `parent` on child init/face. Why: written connection (axiom 8). Serves 1, 2, 8.
2. **`init-page` (or thin `spawn`)** — allow parent-page Prime to init a named child with `--parent <lead>` and `--prime <sublead>` inside the assign list; Person still required for first lead, or Person pre-grants. Why: “creates pages”. Serves 1, 5. (Exact actor: Q2.)
3. **`pack` gate** — refuse pack if actor is not page Prime, or page not on actor’s assigned track (parent assign / own prime). Why: track-only pack (t623u). Serves 1.
4. **`return` proof check on lead** — if page has `assign.children`, require each child’s closed pass hash in return proof (or structured field). Why: t624u. Serves 6, 9.
5. **`signoff` / `close` gate** — refuse if actor is claim holder of that pass; refuse if actor is the assigned sub-lead on a page where they are Builder (lead pass). Allow Prime of a child to close that child. Why: axiom 9; parent closes below. Serves 9, 1.
6. **`publish-pack` gate** — refuse unless actor is page Prime’s parent authority or Person/Prima policy list; never the child-track sub-lead alone. Why: resolve `SUB-LEADS.md:72` vs pack-own-track. Serves 1.

No new pass state machine. Same tails.

## 5. Safety

- **Own close:** Builder cannot signoff; claim holder cannot close; lead assignee cannot close lead page (change 5). Matches axiom 9 and `check`’s self-refuse (`src/cmd.rs:960`).
- **Pack off-track:** pack only as Prime of an assigned child / own track (change 3). Quiet second page still forbidden (`SUB-LEADS.md:34`).
- **Reach above:** no `set-prime` on parent; no `publish-pack` to `packs`; no push to `main` / `prima/build` / other team lanes (`SUB-LEADS.md:72`). Elevate to parent only.
- **Today’s pack vs publish-pack:** `SUB-LEADS.md:65-72` lets Codex pack its track, forbids publish-pack and packs push. This design keeps that split: local/returns pack by sub-lead Prime; `publish-pack` stays Prima/parent (change 6).

## 6. Test plan

| Test | Asserts |
| --- | --- |
| `assign_writes_both_ways` | Lead `assign` + child `parent` link; unknown kind refused before change |
| `sublead_inits_named_child_only` | Child in assign list ok; other address refused |
| `pack_own_track_only` | Sub-lead packs child ok; packs sibling outside assign refused |
| `worker_return_to_child_prime` | Return on child; lead log unchanged |
| `checker_not_builder` | Claim holder `check` refused (keep `src/cmd.rs:960`) |
| `child_close_by_parent_prime` | Child Prime signoff+close ok after check |
| `sublead_cannot_close_lead` | Lead claim holder / sub-lead Builder signoff or close refused |
| `lead_return_needs_child_closes` | Lead return without child `record_hash` refused |
| `publish_pack_refuses_sublead` | Sub-lead `publish-pack` refused |
| `fractal_three_levels` | L0–L2 table path: assign→pack→return→check→parent close→upward proof at each level |

## 7. Open questions for Matthew

1. **Link surface:** new log kind `assign` only, or also require face 08 text? **(default: log kind `assign` + auto-print face 08 view from it; Prime may not hand-edit 08 for this link.)**
2. **Who inits children:** Person only (today), or parent Prime `spawn` for addresses already on the assign list? **(default: parent Prime may `spawn` / init only listed children; Person still inits the lead page.)**
3. **Must every child be closed before the lead return is accepted?** **(default: yes — all listed children need a `close` record named in proof.)**
4. **May a sub-lead signoff/close its child pages** (parent-closes-below), while still never closing the lead page? **(default: yes — matches fractal table; still never own lead build.)**

## UNKNOWN

- Whether `wf close` is intended to be Prime-only in code (AGENTS says yes; `src/cmd.rs:1069` has no `must_be`).
- Exact Director wording file for t625u on disk (this ask is from the agent task text; not found as `docs/review/*t625u*` on `092c9d86`).
- Whether face 08 already has a machine schema for parent/child (today free text via `face_write` `08`; `src/cmd.rs:243`).
