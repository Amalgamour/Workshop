# DRAFT — Core sign-in and the work card

**DRAFT. Not seated.** Phase 1 of `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (WO).
Builder: Claude. Base: `prima/build` at `35cc5d31ac8a0464537602e3b2e38f98a4447e02`.
Research and sources: `RESEARCH.md` (cited as RES). Questions: `QUESTIONS.md` (Q1-Q9).
A guess is marked **UNKNOWN**. A missing piece is marked `7`.

Cite keys:
- **SEQ**: `docs/spec/seqAddr.md` on `prima/build`.
- **FMT**: `docs/spec/format.md`.
- **KINDS**: `docs/spec/template-fields/KINDS.md` on `claude-build/template-fields-2026-11-29` (draft).
- **TF**: `docs/spec/drafts/TEMPLATE-FIELDS.md` (draft).
- **GL**: `docs/spec/drafts/GUARDIAN-LAYER.md` (draft).
- **wf**: `origin/returns` `a7f2175b` unless a line says pin `3a88c649`.

This design is not about template identity. `IDENTITY.md` on the template-fields branch is about a template's SeqAddr and title. Here "identity" means **which builder slot is acting**. The two do not mix (WO §4).

---

## 0. The idea in seven lines

1. A **person registers a builder slot**. The slot gets a key. The key's secret never appears in any record.
2. An **assigner** (Prima, or later the compute) **checks the punch clock**, then assigns a wf pass to a slot. Check and reserve are one step.
3. The builder **punches in** at the start of work. The **server** writes the time.
4. The builder **punches out** to pause or stop. That is **not** a return.
5. The builder **reports** a return. The service then **finds the wf return on origin** and checks it matches.
6. Only that match moves the card to **ready for check**.
7. The service **never writes wf**. wf stays the authority for claims, returns, checks and close (t709u).

---

## 1. Authority split (t709u)

Why: axiom 1 says two live claims with no lawful connection must halt, not choose. So we name, before building, which record is authority for what.

| Question | Authority | Why |
|---|---|---|
| Who is this caller? | the service (key → slot) | the server decides; a body field is ignored (RES §5) |
| What time is it? | the service's clock | wf time is the caller's clock and `WF_NOW` can set it (`src/log.rs:32-43`) |
| Who is assigned to which pass? | the service | wf has no assign act (`src/page.rs:199-200`) |
| Is a builder working, paused or stopped? | the service | wf has no session kind |
| Who holds the claim? | **wf** | `claim` entry on the page log |
| Was a return filed? | **wf** | `return` entry on the page log |
| Was it checked, signed off, closed? | **wf** | `check`, `signoff`, `close` entries |
| What machine, folder, binary, git author? | **nobody yet** | client-reported; marked so (§3) |

Rule: when the service shows a wf fact, it shows **where it read it** (page, entry seq, origin commit). It never states a wf fact on its own say-so (axiom 8: a pointer points; the source governs).

---

## 2. In SeqAddr terms

Why: t661u ("a child and functional part of the seqaddr design ... not a breakaway fork") and axiom 2. A table of slots in a database with its own ids would be a second id scheme. So the slots, the cards and the sessions are pages, counters and cards.

### 2.1 The slot page

- **One page per builder slot.** Example title: `grok-4`. Address: `DD.SS.BB.?NNN`. The band is **open** (Q3). Like `IDENTITY.md` §5, no hundreds digit is picked here.
- **Identity** is the page address plus title (SEQ §1.5, §3). The slot name alone is never the id, because a name can be reused after a slot is retired.

| Face | Holds | Default card type (SEQ §5.3) | Written by |
|---|---|---|---|
| `00` | stamp: address, title (slot name), state (`live`, `suspended`, `retired`), type; registry: lead (in charge), registered-by, live key ids | stamp | person (title, state); service (key ids, derived fields) |
| `01` | agents card: how this slot punches in, which variable holds its key (the name, never the value), its stop rules | rule | person or Prime |
| `04` | the why of the slot, for a person | why | person or Prime |
| `05` | **work cards, as counters** `05.NN`: one per assignment. `05.00` is the board of this slot's cards | task | service |
| `06` | **sessions, as counters** `06.NN`: one per punch interval. SEQ §5.1 already says face 06 is "one counter per session" | note | service |
| `08` | links: each `05.NN` card links to its wf pass (for example `90.50.10.0418.05.01`); the slot links to the work-card template page | link | service |
| log | one hash-chained log, like `log.jsonl` | | service only |

- A work card `05.NN` and a session `06.NN` are linked both ways on the slot page: the session names its card; the card lists its sessions.
- Counters run 01-98, then overflow by SEQ §7.1. A busy slot moves to a continuation page. Old counters never move.
- The **page type** is `workflow` until a type is ruled (same choice as `IDENTITY.md` §6). UNKNOWN whether a `slot` type is wanted later (Q3).

### 2.2 The link to the wf pass (and a hole)

- The card's face 08 link names the wf pass. That is one direction.
- Axiom 8 and SEQ §7 say a one-way link is invalid. The back-link would be on the wf page. **The service may not write wf pages** (WO §4).
- So in the first build the back-link is **missing (`7.8`)**. The board says so on every card: "back-link from wf: missing".
- Later fix (not this pass): a wf `claim` and `return` may carry the slot page address and session counter. Then wf itself writes the back-link. This is a wf change for Prima to pack after Matthew's go (Q8).

### 2.3 The work-card template

- The fields of a work card are defined on a **template page**, as face 02 cards, one per field (TF §1; KINDS §1). The template's id is its SeqAddr plus title, for example `DD.SS.BB.?NNN` + `work card`. Band open (Q3).
- Each field card has the KINDS lines: `owner`, `kind`, `data`, `required`, `who-may-fill`, `when`, `lands-on`, `checks`, `axioms`.
- **One new line is proposed: `trust:`.** Choices: `verified`, `cross-checked`, `reported` (§3). KINDS has no line that says whether a value was checked. This is the only difference from KINDS (axiom 2: write only the difference). It is a proposal for the kernel to seat, not a seated name.

Example field card (face 02 of the work-card template):

```
## Wf Binary Sha
side: record
owner: model
kind: model-answer
data: SHA
required: optional
who-may-fill: builder
when: punch-in
lands-on: 06
repeat: per-session
trust: reported
checks: sha-form
axioms: 7.9
```

- `side: record` is the KINDS value for non-work templates (KINDS §1).
- `when:` takes new step names (`register`, `assign`, `punch-in`, `heartbeat`, `punch-out`, `return-report`, `return-match`). KINDS lists wf steps only. This is a second, small difference, also a proposal.
- `data: SHA` that is client-reported breaks KINDS §3 ("SHA and timestamp are only ever compute-filled"). The fix: a client-reported SHA is **not** a SHA fact; it is a model answer whose data is SHA-shaped, with `trust: reported`. The compute-filled SHA facts stay compute-filled. This must be written down so KINDS §3 is not silently overridden (axiom 2 needs a named override; Q7).

---

## 3. Register and sign-in: what we know vs what we are told

Why: WO §2.5 and the Nov 30 folder check. Grok-4 used Grok-3's `wf.exe`. Grok-5 ran a Nov 19 wf. Grok-3's `BUILT-FROM` named the pin while its source was a823 (WO §1 evidence 2). A record that mixes "the server knows" with "the client said" claims more than it shows (axiom 6; WO §2.7).

### 3.1 Three trust marks

| Mark | Means | Example |
|---|---|---|
| `verified` | the service knows it from its own acts | which key was used; server time |
| `cross-checked` | the service read it from a source the client does not control at that moment, and it matched | the wf return entry on origin; the commit exists on origin on that branch |
| `reported` | the client said it; nobody checked | folder, machine, binary hash, git author |

"Independently verified" in WO terms means `verified` or `cross-checked`.
`cross-checked` against GitHub is only as strong as GitHub's own access rules (GitHub is a stand-in: Matthew's ruling, recorded in the guardian review F2). The board says what it was checked against.

### 3.2 Fields at sign-in and punch-in

| Field | Trust | Filled by | Who may see it (default, Q5) | Note |
|---|---|---|---|---|
| slot (page address + title) | verified | service, from the key | everyone | the actor |
| key id | verified | service | everyone | never the secret |
| registered-by | verified | service, from the person's own key | everyone | axiom 1 |
| server time of each act | verified | service | everyone | the only time used for order |
| source IP address | verified (as seen) | service | person and Prime only | shows where the request came from; a VPN or NAT hides more |
| model name and version (for example `grok-4.5`) | reported | client | everyone | self-described (RES §2.4) |
| machine name (for example `WHITE01`) | reported | client | person and Prime only | |
| folder (for example `C:\Users\misg\workshop\grok4`) | reported | client | person and Prime only | a local path; can show a user name |
| wf binary sha256 | reported | client (hashes its own wf) | everyone | a client can hash a file it did not run |
| wf built-from commit | reported | client (`BUILT-FROM` or `wf --version`, UNKNOWN which exists at the pin) | everyone | Grok-3's case shows this can be wrong |
| git branch, HEAD commit | reported at punch-in; HEAD becomes cross-checked if found on origin | client; service checks origin | everyone | |
| git author name and email | reported | client (`git config user.name/user.email` in that folder) | person and Prime only | catch 11 and `601ec387`: wrong even when the trailer is right |
| client clock time | reported | client | everyone | shown beside server time; a big gap is a warning |

### 3.3 Stronger verification (later steps, each with its limit)

1. **Known binary list.** The box builds wf at the pin and publishes its sha256. A reported hash that matches is still `reported` (the client could send the known hash), but a **mismatch is a real warning**. Limit: Rust builds on different machines may not give the same bytes. UNKNOWN whether our builds are reproducible.
2. **Commit cross-check.** For any commit the client names, the service checks it exists on origin and is on the named branch. Moves HEAD to `cross-checked`. Limit: proves the commit exists, not that this machine made it.
3. **Signed commits.** If each slot signs commits with its own key, GitHub shows "verified" for that signer. Then git author becomes `cross-checked`. Limit: one more secret per slot to keep safe.
4. **The compute runs wf.** FMT §1.2: "Only the compute writes to disk." If wf runs inside the hosted compute, the binary, the folder and the time are the compute's own, and become `verified`. That is the real fix. It is the long-term target, not this build.
5. **A person approves each new machine** (device flow, RES §2.5). Moves "this key is used on the machine Matthew approved" closer to verified.

### 3.4 Who sees local paths and Git identities

Default (Q5): **person and Prime only.** Builders and the public board see the slot, the card, the states, the times, the wf links and the trust marks, but not paths, machine names, IPs or emails.
Why: a local path can hold a user name; an email is personal data; neither is needed to hand off work. The mirror (RES §7) drops them too.

### 3.5 Revoke

- A person (or Prima as proxy if Q4 allows) revokes a key id. A new log entry, server time, why.
- Effect is immediate. Later requests with that secret are refused and logged as "revoked key id k_…" (never the secret).
- Open sessions under that key are **not** closed by the revoke. The card shows "key revoked at T; session left open for a person". The wf claim is untouched.
- Suspending a slot (stamp state `suspended`) refuses all its keys at once.

### 3.6 No secrets in records or views

- No secret in any log entry, card, view, mirror, prompt or return. Only key ids.
- The service drops the `Authorization` header before any request logging.
- Reported fields are checked for secret-like text before they are stored (a pattern scan, like the secret rule raised in the guardian review F8). A match is refused with "looks like a secret; not stored". UNKNOWN which patterns (Q9).

---

## 4. The work card and its states

Why: WO §2.2. And axiom 2: wf's board already has Ready, Working, Waiting check (README on `returns`, lines 85-93). The card maps to those columns where it can.

| Card state | Means | Moves in by | wf board column it sits beside |
|---|---|---|---|
| **assigned** | an assigner gave this pass to this slot | `assign` (§6) | Ready (packed, not claimed) |
| **working** | an open session exists | `punch-in` | Working (if the wf claim is seen) |
| **paused** | no open session; builder means to come back | `punch-out --pause` | Working (the wf claim still holds) |
| **stopped** | no open session; builder gave it up, with a why | `punch-out --stop` | Working, until Prime acts in wf |
| **return reported** | the builder says a return was filed | `return-report` | Working, until wf shows the return |
| **ready for check** | the matching wf return was found on origin (§5) | `return-match` (service) | Waiting check |
| (after) **checked**, **closed** | read from wf; the card is done | wf entries read by the service | Checked, Closed |

Rules:
- **Punch-out is not a return.** Pause and stop write a session end. Nothing else.
- **A builder can stop without a return.** The card goes to `stopped`. The wf claim stays. Only Prime (wf `withdraw` today works only on a pass with no claim, `src/lib.rs:30`; a claimed pass needs an elevate or a later wf act) or a person decides what happens to the pass. `7`: wf has no lawful "un-claim" today. This design does not invent one.
- **A pushed commit is not a return.** The service may see a new commit on the builder's branch. The card shows "commit seen on branch, no wf return" and stays where it is.
- `paused` and `stopped` come back to `working` with a new punch-in. A `stopped` card can restart only if an assigner reassigns it (a new `assign` step; the old one stays).
- A card never moves backward by deleting a step. Each move is a new entry (axiom 6).

Allowed moves:

```
assigned -> working
working  -> paused | stopped | return reported
paused   -> working | stopped | return reported
stopped  -> assigned (only by a new assign)
return reported -> ready for check (only by a match)
return reported -> working (builder punches in again: the report was early or wrong)
ready for check -> checked -> closed (read from wf only)
any -> cancelled (assigner, with a why; never touches wf)
```

---

## 5. Punch-in, punch-out, and the return match

### 5.1 Punch-in

- Sent at the **start of work on a pass**. Body: request id, page, pass, and the reported fields (§3.2).
- The server writes the time. A client time is kept only as `reported`.
- If this slot already has an open session for the same pass, the reply is that session (idempotent; no second interval).
- If this slot has an open session on **another** pass, the reply warns (first build) or refuses (later) (§6.3, C1).
- If the pass is not assigned to this slot: warn (first build). The session is still recorded, so the board shows real work (an honest record of an unassigned start beats a hidden one).

### 5.2 Heartbeat

- Sent while working, every 5 minutes (ESTIMATE).
- Writes only "last seen". Not a log entry each time (to keep the log small); the latest heartbeat time is a field on the session. UNKNOWN whether Matthew wants every heartbeat in the log.
- No heartbeat for 30 minutes (ESTIMATE): the board shows **silent since T**. The state does not change. Nothing is released.

### 5.3 Punch-out (pause or stop)

- Body: request id, session counter, `pause` or `stop`, and a why (required for `stop`; KINDS `why-answer`).
- Ends the session with server time.
- Never touches wf. Never moves the card to return reported.

### 5.4 Return reported

- Body: request id, page, pass, branch, commit, return file path.
- All `reported`. The card moves to **return reported**.
- The board line: **"return reported by grok-4 at T: waiting for the wf return on origin"**.

### 5.5 The match (ready for check)

The service fetches origin and reads `pages/<page>/log.jsonl` on the branch where that page's log lives (`returns`, `packs` or `prima/build`: CORE-RUN.md:9-10; UNKNOWN for sub-lead branches, see Q6). It looks for a `return` entry for the pass.

All of these must match:

| Evidence | Read from | Must equal |
|---|---|---|
| page | the log's own path and init entry | the card's page |
| pass | the return entry's pass | the card's pass |
| actor | the return entry's actor | the slot's wf name (Q2), or a recorded proxy (see below) |
| pack hash | the return entry and the pack entry for that pass | each other (wf's own `pack:` check) |
| branch | the return entry | the reported branch |
| commit | the return entry | the reported commit; and it exists on origin on that branch |
| return file | the return entry | the reported path; and the file exists at that commit |
| wf claim | the claim entry before it | same actor as the return |

Results:
- **All match**: card moves to **ready for check**. The card shows: page, pass, entry seq, origin commit of the log read, and a link to the return file at the exact commit, for example `https://github.com/Amalgamour/Workshop/blob/<commit>/.workshop/returns/<page>.05.NN.md`. All `cross-checked`.
- **Not found yet**: stays **return reported**, line: "waiting for the wf return on origin; last looked at T".
- **Found, but a field differs**: stays **return reported**, line: "**mismatch**: wf return has branch X, report says Y". Raised to the assigner. Never fixed by the service.
- **Found, but by another actor**: "wf return filed by Prima as proxy for grok-4" if a proxy record exists (the guardian review Q1 answer: add a named proxy record; its shape is still open). Without a proxy record: mismatch.

How fast: the service looks on a schedule (ESTIMATE: every 60 s while any card is return reported), or on a GitHub push webhook later. "Live" is an ESTIMATE until TEST-PLAN.md T5 measures it.

---

## 6. The assigner's punch-clock check

Why: t707u ("before you assign work you check the punch clock for who is working and where"), and catch 1 (two returns at once replaced one another) and catch 3 (two leads given work that needed the same files).

### 6.1 One step: read, check, reserve

1. The assigner reads the clock: `GET /board`. The reply carries the **clock seq** (the seq of the last entry).
2. The assigner sends `assign` with: request id, slot, page, pass, the clock seq it read, and the mode (`warn` or `refuse`).
3. The service, **in one transaction**:
   - refuses with "clock moved; read again" if the clock seq is not the latest (compare-and-set, RES §2.2);
   - runs every conflict check (§6.3);
   - in `warn` mode, writes the assignment **with** the warnings in the same entry;
   - in `refuse` mode, writes nothing if any refusing conflict hits, and answers with the conflicts;
   - gives the assignment a **fencing number** (rising, never reused).
4. The reply is the entry. A retry with the same request id gets the same reply.

### 6.2 Two assigners at once

- Prima and the compute (or two Prima chats) both read clock seq 41 and both assign.
- The store takes one writer at a time (SQLite `BEGIN IMMEDIATE`, or one Durable Object). The first gets seq 42.
- The second still says "I read seq 41". It is refused: "clock moved (now 42); read again". It must read again and will then see the first assignment as conflict C2.
- This holds in **both** modes. In warn mode, the warning is shown to the second assigner before anything is written. So "warn" never means "missed".

### 6.3 Conflicts: warn first, refuse later (Q5, WO §7 Q5 default A)

| # | Conflict | First build | Later | Why that split |
|---|---|---|---|---|
| C0 | slot not registered, suspended, or key revoked | **refuse** | refuse | auth, not a judgment call |
| C1 | slot has an open session on another pass | warn | refuse | one worker, one pass (ROSTER "Rules") |
| C2 | pass already assigned to another live card | warn | refuse | one worker per page (ROSTER) |
| C3 | wf shows the pass claimed by another actor | warn | refuse | wf would refuse that slot's claim anyway |
| C4 | wf shows the pass not packed, or closed | warn | refuse | the clock's copy of wf can lag; refuse only when the read is fresh |
| C5 | another live card's pass shares files (wf grant overlap) | warn | warn | wf `pack` already refuses overlap; the clock does not outrank wf |
| C6 | two slots report the same folder | warn | warn | reported data never refuses (§3) |
| C7 | reported wf binary hash not on the known list for the live pin | warn | warn | reported data never refuses |
| C8 | slot silent (no heartbeat 30 min) | warn | warn | silence is not proof of anything |
| C9 | the request id was used for a different body | **refuse** | refuse | a broken retry, not a conflict |

A warning is written into the assign entry. It is shown on the card until a person or the assigner acknowledges it with a new entry.

### 6.4 Disconnect, stale assignment, host restart

| Case | What the board shows | What changes | What never happens |
|---|---|---|---|
| Worker disconnects (no heartbeat) | "silent since T" | nothing; session stays open | session is not closed; wf claim not released |
| Worker comes back | silent mark goes; heartbeat resumes | last-seen time | no second session (same session counter) |
| Assignment never punched in (24 h, ESTIMATE) | "assigned, not started since T" (wf board uses 24 h for STALE too, README `returns` line 88) | nothing | not cancelled by itself |
| Assigner cancels a stale assignment | card `cancelled`, with the why | a new entry | wf claim not touched; if wf shows a claim, the cancel is refused in refuse mode and warned in warn mode |
| Host restarts | "host down from T1 to T2; times in that gap unknown" | a `host-start` entry | open sessions are not closed or guessed |
| Host lost; restored from backup | "restored from backup taken at T; entries after T are missing" | a `restore` entry | missing entries are not rebuilt from memory (axiom 7) |

**A stale clock record never releases a wf claim by itself.** The service has no code path that writes to wf. Releasing a claim stays a wf act by a person or Prime.

---

## 7. One append-only lineage (axiom 6)

Why: two stores that each tell part of the story can drift into two stories. Axiom 6: "A change that is not recorded did not happen. The past is not rewritten."

- **The service log** has the same entry shape as wf: `seq`, `time` (server), `actor` (slot page address), `role`, `kind`, `data`, `prev` (`src/log.rs:96-99`, pin and `returns`). One chain per slot page, plus one chain for the clock (assignments and register).
- **Service entries point at wf entries**: `{"wf": {"page": "...", "seq": N, "line_sha": "...", "read_at_commit": "..."}}`. A hash of the exact wf line means a later reader can prove what was read.
- **wf entries do not point back yet** (`7.8`, §2.2).
- **Nothing is edited.** A correction (wrong page reported, wrong slot) is a new entry that names the old one.
- **A record never claims more than it shows.**
  - "working" means "an open session exists", not "work is being done".
  - "return reported" means "the builder said so".
  - "ready for check" means "the wf return on origin at commit C matches".
  - A reported field is never shown without its `reported` mark.

---

## 8. Board walkthrough on paper

What Matthew would see. Not a prototype. Times are examples.

```
Punch clock                          clock seq 57   host up since 09:02 EST
--------------------------------------------------------------------------
slot     card   pass                  state             since   notes
grok-3   05.04  90.50.10.0404.05.06   working           14:10   heartbeat 14:52
grok-4   05.07  90.50.10.0418.05.02   return reported   14:41   waiting for wf return on origin (looked 14:53)
grok-5   05.03  90.50.10.0423.05.08   paused            13:55   "waiting on Prima's answer"
claude   05.02  90.50.10.0706.05.05   ready for check   14:30   wf entry 39 @ returns 1a2b3c4d  [open return file]
checker1 --     --                    no card
!  grok-4: reported wf hash is not the pin's known hash (reported)            [C7]
!  grok-3 and grok-4 report the same folder (reported)                         [C6]
--------------------------------------------------------------------------
```

One card opened (`grok-4 05.07`):

```
Card grok-4 05.07 -> 90.50.10.0418.05.02 (link to wf page; back-link from wf: missing 7.8)
assigned   14:02  by prima  (fencing 31, clock seq 49, mode warn, no warnings)
session 06.11  in 14:05  out --  last seen 14:41
return reported 14:41  branch grok4/x  commit 9f8e...  file .workshop/returns/90.50.10.0418.05.02.md   [reported]
wf return  not seen on origin (looked 14:53, returns @ 77aa...)
reported at punch-in: model grok-4.5; wf sha 3c1f... (not on known list); branch grok4/x
person and Prime also see: folder, machine, git author, IP
```

The lead on another machine opens `[open return file]`. It goes to the GitHub blob at the exact commit. No one relays a SHA. No page files are copied (WO §2.6).

---

## 9. Fit with the other designs, and conflicts

| Design | How this fits | Conflict? |
|---|---|---|
| FMT §1.2 "one compute per repository ... only the compute writes" | The service is the compute for slot pages and the work-card template only. wf stays the writer of wf pages. | **Yes.** Two writers exist (service, wf), on different pages. FMT says one compute owns every book. Proposed reading: one writer **per page**, and later one compute that runs both. Needs Matthew (Q7). |
| SEQ §5.1 face 06 "one counter per session" | Sessions are `06.NN` on the slot page | none |
| SEQ §5.7 counted face 05 | Work cards are `05.NN` on the slot page, with their own tail words | Tail words differ from wf's pass tails. A page type carries its tails (SEQ §5.6). Proposed, not seated. |
| SEQ §10.1 rule 3 (0020-0099 system only) | Slot and template pages are not placed there | none; band open (Q3) |
| KINDS / TF (drafts) | Work-card fields are face 02 cards with owner, kind, data, choices, who fills | adds `trust:` and new `when:` steps; client-reported SHA vs KINDS §3 (§2.3) |
| GL (draft) G05, G12 | The service gives a real actor (key → slot) that G05 and G12 can use later | GL Q1 proxy record: this design needs it for a proxy-filed return (§5.5). Shape still open. |
| GL G10 "log every allow and deny" | Every assign, refusal and warning is an entry | none |
| WF-SUBLEAD-PYRAMID | A sub-lead can be an assigner for its own children | Who may assign which pages is UNKNOWN until the pyramid is seated (Q2) |
| PROJECT-MANAGEMENT-DESIGN (not merged) | The jobs board shows streams; the work card shows who holds a pass in a stream | none found; not merged, so not relied on |
| `crates/compute/src/identity.rs` | Same rule: the server sets the actor from the key | Its tokens are plain in `books/.identities`. The service stores hashes only. The two should merge later (Q7). |
| wf `lockout` | A lease without a timer, inside wf | none; the clock does not replace or release it |

---

## 10. Why each section exists (axiom check)

| Section | Axiom | Why |
|---|---|---|
| §1 authority split | 1 | two live claims must not be chosen between; name the authority first |
| §2 SeqAddr | 2, 8 | no second id scheme; links written, one hole named |
| §3 trust marks | 4, 6, 9 | never claim more than shown; a client's word has not faced trial |
| §3.4 who sees | 1 | personal data is shown only where a person granted it |
| §4 states | 6, 7 | each move is a new step; stop without return is a real state |
| §5 match | 8, 9 | a wf fact is read and linked, not repeated |
| §6 check | 1, 3 | the assigner leads, the compute enforces, warn before refuse |
| §6.4 stale | 1, 7 | silence is unknown, not a release |
| §7 lineage | 6 | one line back to what governs |
| §8 board | 5 | what done looks like, before building |

---

## 11. Later-phase notes (not this pass)

- **Scaffolding first** (WO §7 Q2 default A). wf does not refuse a claim without a session. The clock writes records only.
- **Local mirror** (WO §7 Q3 default A). A static page may mirror the board. The hosted service is the live source.
- A Grok Bot Page or Canvas may show the same board.
- A thin client (`wf punch ...` or a separate tool) instead of raw `curl`. If it goes into wf, it is a wf pack.
- wf back-link (§2.2) and wf reading the clock before claim (Q8).

---

## 12. UNKNOWN in this file

1. The band for slot pages and the work-card template (Q3).
2. Whether a slot's wf name (`WF_AS`) and slot page title are one name or mapped (Q2).
3. Whether our wf builds are reproducible (§3.3 item 1).
4. Whether wf at the pin has a `--version` or `BUILT-FROM` the client can read.
5. Which branch holds a sub-lead page's log, for the match (§5.5).
6. Whether every heartbeat should be a log entry (§5.2).
7. Secret-pattern list (§3.6).
8. The proxy record shape (GL Q1).
