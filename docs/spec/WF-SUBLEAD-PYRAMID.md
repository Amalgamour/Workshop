# WF sub-lead pyramid (design proposal)

Proposal only. No code in this file.
Pins: `prima/build` `f2225ab3`; `origin/returns` `3092d492` (kit pin `a823ee284574be3d9f6247925b9088137a27a539`: `pack` `src/cmd.rs:357-358`, `signoff` `:796-797`, `close` `:842` — Prima named `:855` for close on returns; tip `3092d492` has `close` at `:1069`).
Ruled ask: Matthew t625u (28 Nov 2026). Proof shape: t624u. Codex pack rule: t623u. Axiom 9: no self-close.
Director answers: 28 Nov 2026, 12:53 PM EST (below).

## Director answers (Nov 28, 2026)

Matthew, verbatim (12:53 PM EST):

- Q1: `Link with the log entry and show it on face 08`
- Q2: `The parent creates only the listed child pages`
- Q3: `No but it must state why a page isn't closed.`
- Q4: `Yes, it closes its children, never its own page`

Prima confirmed: `wf close` has no `must_be` role check (a823 `src/cmd.rs:842`; tip `3092d492` `:1069`), while `pack` and `signoff` require prime (a823 `:358`, `:797`). Fix that in the build.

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
- `pack`: only page Prime (`src/cmd.rs:362-364`, `:436` on tip).
- `claim`: first claim wins; builder role (`src/cmd.rs:441-453`).
- `return`: only claim holder; may-touch enforced (`src/cmd.rs:670-715`).
- `check`: refused if checker is the claim holder (`src/cmd.rs:960`, `:1008`).
- `signoff`: only page Prime (`src/cmd.rs:1022-1064`).
- `close`: needs prior signoff by then-Prime; writes close record (`src/cmd.rs:1069-1094`). **Gap (confirmed):** no `must_be` for Prime; AGENTS says Prime may close.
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
4. A return stays on that page; nothing requires child proof (or a reason for an open child) on a lead return.
5. `publish-pack` has no actor/track gate in code (`src/cmd.rs:808-823`); policy forbids sub-leads (`SUB-LEADS.md:72`).
6. No rule that the parent level closes the level below across pages; each page’s Prime signs that page.
7. `close` lacks the Prime `must_be` that `pack` and `signoff` already have.

## 3. Design (fractal)

Reuse SeqAddr page ids only (`docs/spec/seqAddr.md:10-22`; work shape `DD.SS.BB.PPPP` in `src/addr.rs:106-108`).
No new numbering scheme.
Children are normal pages in the same book (example band `90.50.10.NNNN`).

### Naming (Q1)
On the lead page, Prima records an `assign` log entry:
- `sublead`: actor name (example Codex).
- `children`: list of full page addresses.
wf shows that link on face 08 (printed view from the log; no hand edit of the link).
Each child page records `parent:` lead address (back-link; axiom 8).

### Who creates children (Q2)
The parent (lead Prime / sub-lead as parent of the next level) creates only the child pages listed on that assign.
Any other address is refused.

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

### Lead-page return proof (Q3)
Sub-lead is Builder on the lead page (claims the lead pass Prima packed).
A lead return may name open children.
For every listed child it must either:
- name proof of a close (`record_hash`, check verdict, return commit SHA, test output or path), or
- state a written reason why that child is not closed.
wf rejects a lead return that has an open (not-closed) child with no reason.

### Who closes what (Q4)
Parent closes the level below.
No one closes their own page/build (axiom 9).
- Child page: sub-lead (child Prime) closes its children after checker pass — never its own lead page.
- Lead page: Prima signs off and closes — never the sub-lead (`SUB-LEADS.md:71`).
- `close` itself requires page Prime (`must_be`), matching `pack` and `signoff`.
- `publish-pack` stays parent-of-track / Prima only.

### Three levels (same rules)

| Level | Page | Prime | Builder | Checker | Closes this page |
| --- | --- | --- | --- | --- | --- |
| L0→L1 | lead (ex. 0701) | Prima | Codex (sub-lead) | Grok-Check | Prima |
| L1→L2 | child (ex. 0702) | Codex | Grok-A | Grok-Check | Codex (as parent) |
| L2→L3 | grandchild (ex. 0703) | Grok-A as sub-sub-lead | worker | that level’s checker | Grok-A (as parent) |

At every level: assign (log + face 08) → create only listed children → pack own track → workers return up → checker other than builder → parent closes children → actor returns up with child close proofs or reasons for open children → never signoff/close own page.

## 4. Smallest wf changes

Keep Rust core thin.

1. **Log kind `assign` + face 08 show** — data: `sublead`, `children[]`; print the link on face 08; child records `parent`. Why: Q1; axiom 8. Serves 1, 2, 8.
2. **`init-page` / thin `spawn`** — parent Prime creates only addresses on the assign list (`--parent <lead>`, `--prime <sublead>`). Why: Q2. Serves 1, 5.
3. **`pack` gate** — refuse pack if actor is not page Prime, or page not on actor’s assigned track. Why: track-only pack (t623u). Serves 1.
4. **`return` proof check on lead** — if page has `assign.children`, each child needs a close `record_hash` **or** a written open-reason; refuse open child with no reason (Q3). Why: t624u. Serves 6, 7, 9.
5. **`signoff` / `close` gate** — refuse if actor is claim holder of that pass; refuse if actor would close their own lead page; allow Prime of a child to close that child (Q4). Why: axiom 9. Serves 9, 1.
6. **`publish-pack` gate** — refuse unless actor is parent authority / Prima policy; never the child-track sub-lead alone. Why: `SUB-LEADS.md:72`. Serves 1.
7. **`close` `must_be` Prime** — add the same role check `pack` and `signoff` already use. Why: confirmed gap. Serves 1; AGENTS.md Prime row.

No new pass state machine. Same tails.

## 5. Safety

- **Own close:** Builder cannot signoff; claim holder cannot close; lead assignee cannot close lead page (change 5). `close` requires Prime (change 7). Matches axiom 9 and `check`’s self-refuse (`src/cmd.rs:960`).
- **Pack off-track:** pack only as Prime of an assigned child / own track (change 3). Quiet second page still forbidden (`SUB-LEADS.md:34`).
- **Reach above:** no `set-prime` on parent; no `publish-pack` to `packs`; no push to `main` / `prima/build` / other team lanes (`SUB-LEADS.md:72`). Elevate to parent only.
- **Today’s pack vs publish-pack:** `SUB-LEADS.md:65-72` lets Codex pack its track, forbids publish-pack and packs push. This design keeps that split: local/returns pack by sub-lead Prime; `publish-pack` stays Prima/parent (change 6).

## 6. Test plan

| Test | Asserts |
| --- | --- |
| `assign_writes_both_ways` | Lead `assign` + child `parent` link; face 08 shows it; unknown kind refused before change |
| `sublead_inits_named_child_only` | Listed child ok; other address refused |
| `pack_own_track_only` | Sub-lead packs child ok; packs sibling outside assign refused |
| `worker_return_to_child_prime` | Return on child; lead log unchanged |
| `checker_not_builder` | Claim holder `check` refused (keep `src/cmd.rs:960`) |
| `child_close_by_parent_prime` | Child Prime signoff+close ok after check |
| `sublead_cannot_close_lead` | Lead claim holder / sub-lead Builder signoff or close refused |
| `close_requires_prime` | Non-Prime `close` refused (`must_be`) |
| `lead_return_open_child_needs_reason` | Open child with no reason → lead return refused; with reason → accepted; closed child needs `record_hash` |
| ~~`lead_return_needs_child_closes`~~ | *(struck Nov 28, 2026: Q3 — open children allowed with a written reason)* |
| `publish_pack_refuses_sublead` | Sub-lead `publish-pack` refused |
| `fractal_three_levels` | L0–L2 path: assign→spawn listed→pack→return→check→parent close→upward proof or open-reason at each level |

## 7. Open questions for Matthew

~~1. **Link surface:** new log kind `assign` only, or also require face 08 text? **(default: log kind `assign` + auto-print face 08 view from it; Prime may not hand-edit 08 for this link.)**~~ *(struck Nov 28, 2026, 12:53 PM EST — Q1: "Link with the log entry and show it on face 08")*

~~2. **Who inits children:** Person only (today), or parent Prime `spawn` for addresses already on the assign list? **(default: parent Prime may `spawn` / init only listed children; Person still inits the lead page.)**~~ *(struck Nov 28, 2026, 12:53 PM EST — Q2: "The parent creates only the listed child pages")*

~~3. **Must every child be closed before the lead return is accepted?** **(default: yes — all listed children need a `close` record named in proof.)**~~ *(struck Nov 28, 2026, 12:53 PM EST — Q3: "No but it must state why a page isn't closed.")*

~~4. **May a sub-lead signoff/close its child pages** (parent-closes-below), while still never closing the lead page? **(default: yes — matches fractal table; still never own lead build.)**~~ *(struck Nov 28, 2026, 12:53 PM EST — Q4: "Yes, it closes its children, never its own page")*

## UNKNOWN

- ~~Whether `wf close` is intended to be Prime-only in code (AGENTS says yes; `src/cmd.rs:1069` has no `must_be`).~~ *(struck Nov 28, 2026 — Prima confirmed the gap; fix in the build frame.)*
- Exact Director wording file for t625u on disk (this ask is from the agent task text; not found as `docs/review/*t625u*` on `f2225ab3`).
- Whether face 08 already has a machine schema for parent/child (today free text via `face_write` `08`; `src/cmd.rs:243`) — Q1 says show the assign link there from the log.
