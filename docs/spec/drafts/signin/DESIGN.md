# DRAFT — Core sign-in and the work card (rev 2)

**DRAFT. Not seated.** Phase 1 of `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (WO).
Builder: Claude. Branch base: `prima/build` at `35cc5d31ac8a0464537602e3b2e38f98a4447e02`.
Research: `RESEARCH.md` (RES). Questions: `QUESTIONS.md`. Tests: `TEST-PLAN.md`.
A guess is marked **UNKNOWN**. A missing piece is marked `7`.

**Rev 2 (2026-12-01)** rewrites rev 1 (`f5627346`) to match Matthew's rulings D1–D50 in the Workshop Core Design, v15. That's the file Matthew holds. The recorded copy on `prima/build` (`docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md`) was still v4 when this was written. In this file, **CD Dn** means Core Design decision n. The changes from rev 1 are in §0.

Cite keys:
- **SEQ**: `docs/spec/seqAddr.md` on `prima/build`
- **FMT**: `docs/spec/format.md`
- **wf**: `origin/returns` `a7f2175b`, unless a line says pin `3a88c649`

---

## 0. What changed from rev 1, and why

| Rev 1 said | Rev 2 says | Ruling |
|---|---|---|
| a hosted service on a VPS | the clerk runs on Matthew's PC first; a VPS comes later, once it's proven | CD D11, D16 |
| the service writes slot pages, and wf writes wf pages (two writers, Q7) | sign-in is part of the compute clerk, the one writer | CD D1 |
| one page per builder ("slot page"), with work cards `05.NN` and sessions `06.NN` on it | no page per builder. A builder is **registered** on the book's `0010` and the band's `NN00`, and **works** on a pass counter `05.NN` of a work page in a band slot | CD D12, D13, D17, D22, D27 |
| keys, with the secret hashed on the server | an **honor system** for now: sign-in records who you are and your authority level; security comes later | CD D44 |
| a secret-pattern scan | the guardian's job, added later | CD D30, D49 |
| a redacted mirror on GitHub | no mirror | CD D47 |
| a builder may stop without a return | **a return is always required**, even when the work fails the MVP | CD D28 |
| card states of its own | the settled counter tails: `draft`, `pack`, `open`, `return`, `review`, bare | CD D32, D36 |
| who sees paths: person and Prime | by **authority level**; models never see addresses and work from page number and title | CD D40, D42, D43, D46, D50 |
| later wf passes (Q8) | not Claude's concern; wf changes are Prima's | CD D29, D48 |

---

## 1. The idea in eight lines

1. **Matthew registers** a person or model at the book's registry (`0010`) and in the band it works in (`NN00`), with one **authority level** (CD D15, D17, D46, D50).
2. A **lead** checks the punch clock, then assigns a pass. The check and the reserve are one step.
3. The builder **signs in** by name. It's an honor system: the clerk records the name and level and checks them against the registries (CD D44).
4. The builder **punches in** to start work. The clerk writes the time from its own clock.
5. The builder **punches out** to pause. That is **not** a return.
6. The builder **always files a return**, even on a failure (CD D28). During construction the return is filed in wf (CD D4), and the clerk finds it there and checks that it matches.
7. Only that match moves the work to **ready for check**.
8. The clerk **never writes a wf page.** wf stays the authority for claim, return, check and close until the clerk takes those over (CD D4).

---

## 2. Authority split

Why: axiom 1. Two live claims with no lawful connection must halt, not choose, so we name which record is authority for what before building.

| Question | Authority now | Why |
|---|---|---|
| Who is acting, and at what level? | the clerk, from the registries (`0010`, `NN00`) | registration is Matthew's grant (CD D15). The honor system trusts the declared name for now (CD D44) |
| What time is it? | the clerk's clock | wf time is the caller's clock, and `WF_NOW` can set it (`src/log.rs:32-43`) |
| Who is assigned to which pass? | the clerk | wf has no assign act (`src/page.rs:199-200`) |
| Is a builder working or paused? | the clerk | wf has no session kind |
| Who holds the claim? Was a return filed? Checked? Closed? | **wf**, until the clerk takes over claim and return | CD D4 |
| What machine, folder, binary, git author? | nobody yet | client-reported, and marked so (§4) |

Rule: when the clerk shows a wf fact, it shows **where it read it** (page, entry seq, origin commit). It never states a wf fact on its own say-so (axiom 8).

The clerk is the only writer of everything it holds (CD D1). Rev 1's Q7 (two writers versus `FMT` §1.2) is withdrawn.

---

## 3. In SeqAddr terms

Why: t661u and axiom 2. A table of builders with its own ids would be a second id scheme. Registrations, passes and sessions are pages, counters and entries.

### 3.1 Registries: who may work where

| Where | Holds | Ruling |
|---|---|---|
| `DD.00.00.0010` (desk) | who may be granted into books on this desk | CD D19, D22 |
| `DD.SS.00.0010` (shelf) | who may be granted into books on this shelf | CD D22 |
| `DD.SS.BB.0010` (book) | who may work in this book, with their level | CD D13, D22 |
| band sentinel `NN00` | who works in this band (the project) | CD D12, D17 |

- To work, a builder needs entries at **both** the book (`0010`) and the band (`NN00`) (CD D17, D27).
- **Matthew registers.** Matthew, or Prima as his recorded proxy, revokes (CD D3, D15). A new registration waits for Matthew's own yes.
- **A desk revoke blocks the books and shelves under it** (CD D31). A revoke is a new entry, so nothing is deleted.
- Desk `00` is the kernel, and holds locked work that's ready. Registries are found on the local desk, not the kernel desk (CD D19).
- Names in an address are always lowercase (CD D25). A name is the same in sign-in and in wf, and the match ignores case (CD D14).

**Authority levels** (one per registration):

| For | Levels | Ruling |
|---|---|---|
| people | user, power user, lead, director | CD D46 |
| models | worker, checker, sub-lead, lead | CD D50 |

No model gets the director level.

### 3.2 Where the work sits

A band started at `12NN` (CD D12, D18, D21, D26):

| Page | Role |
|---|---|
| `1200` | band sentinel, with the entry and the band's registrations |
| `1201` | stage, goals, MVP and spec ("where everything is"); the budget lives here once budgets are switched on (CD D20, D23) |
| `1202`–`1297` | open slots: one piece of work per page |
| `1298` | the project's closing page in this band |
| `1299` | end sentinel: bridges to a continuation in the next ideal open hundred band |

On a work page (CD D39):

| Face | Holds | Written by |
|---|---|---|
| `01` | goals and MVP to deliver; marked complete by the lead when the MVP is met | lead |
| `04` | the why | lead |
| `05.NN` | **passes**, starting at `05.01` and counting up. The assignment, the claim, every hand-in and the return are entries on that pass counter (CD D9, D27) | clerk |
| `06.NN` | **notes and sessions**, each its own counter, so more can always be added. Each entry says its kind (CD D8) | clerk |
| `08` | links: the pass's link to its wf page during construction | clerk |

- A pass counter's tail is the settled counter tail (SEQ §4, `seqAddr.md:128`): `draft → pack → open → return → review →` bare (CD D32, D36). An assignment is an entry while the tail is still `pack`. The claim moves it `pack → open`.
- Old counters never move. A new pass is a new counter.

### 3.3 The work-card template

- The fields the clerk records for a pass and a session are a **template** in the template book (CD D2, D37, D38). The template book is seated at `00.00.02` in time, but where it's built doesn't matter yet (CD D24, D41).
- The fields go on **face 02, each with its check beside it** (CD D7). Face 03 holds how to act and what to pull, 04 the why, and 08 the map. The model sees the check beside each field (CD D10).
- Each field keeps one proposed line, **`trust:`** (`verified`, `cross-checked` or `reported`), so a record never claims more than it shows (§4.1). This is still a proposal for the kernel, not a seated name.

Example field (face 02 of the work-card template):

```
## wf binary sha
owner: model
kind: model-answer
data: SHA
required: optional
when: punch-in
lands-on: 06
trust: reported
check: sha form (64 hex)
```

A client-reported hash is **not** a SHA fact. It's a model answer with `trust: reported`. SHA facts filled by the compute stay that way (KINDS §3 on the template-fields branch).

### 3.4 The back-link hole

The pass links to its wf page during construction. The link back from wf is missing (`7.8`), and the clerk can't write wf pages. Any wf change is Prima's (CD D29, D48), so this file only names the hole.

---

## 4. Sign-in: what we know versus what we're told

Why: the Nov 30 folder check. Grok-4 used Grok-3's `wf.exe`, Grok-5 ran a Nov 19 wf, and Grok-3's `BUILT-FROM` named the pin while its source was a823 (WO §1, evidence 2). Under the honor system (CD D44) this matters more, not less: the record has to say plainly what was checked.

### 4.1 Three trust marks

| Mark | Means | Example |
|---|---|---|
| `verified` | the clerk knows it from its own acts | server time; that the name is on `0010` and `NN00` |
| `cross-checked` | read from a source the client doesn't control at that moment, and it matched | the wf return entry on origin; the commit exists on that branch |
| `reported` | the client said it, and nobody checked | the declared name itself (honor system), folder, machine, binary hash, git author |

The declared name is `reported` until security is added (CD D44). Its registration is `verified`.

### 4.2 Fields at sign-in and punch-in

| Field | Trust | Who sees it |
|---|---|---|
| name and level | name `reported`; registration and level `verified` | everyone |
| server time of each act | verified | everyone |
| model name and version | reported | everyone |
| machine name, folder, git author name and email | reported | power user, lead, director (CD D43) |
| wf binary sha256, wf built-from | reported | everyone |
| git branch and HEAD | reported; HEAD becomes `cross-checked` if found on origin | everyone |
| client clock time | reported, shown beside server time | everyone |

### 4.3 What models see

- Models get the **content only**. Addresses are never shown to them. They work from **page number and title** (CD D40, D42).
- So a model's view of its pass shows "page 1203, *Kernel template: return face*", not `10.11.21.1203.05.01`.
- Whether a person sees an address depends on their level. An average user never does, and power users can inspect it (CD D43).

### 4.4 No secrets in records

- The honor system has no secrets to store (CD D44).
- Nothing in a record, view, prompt or return may hold a token, password or key. Checking that before a write is approved is the guardian's job, which is added later (CD D30, D49). Until then, the basic checker reviews returns (CD D33).

---

## 5. States, mapped to the counter tails

| State shown | Tail on `05.NN` | Moves in by |
|---|---|---|
| draft | `draft` | the lead starts the pack |
| ready | `pack` | the lead hands in the pack |
| assigned | `pack` (an entry, not a tail move) | assign (§7) |
| working | `open` | the claim and punch-in |
| paused | `open` (no open session) | punch-out with pause |
| return reported | `open` | return report (§6.4) |
| ready for check | `return` | the match (§6.5) |
| reviewed | `review` | the check |
| closed | bare | the lead closes; when the MVP is met, the lead marks face 01 complete (CD D39) |

Rules:
- **Punch-out is not a return.**
- **A return is always required** (CD D28). On a failure, the builder switches to hand-written work or reports the issue, finishes whatever else in the pack can still be done, and files a return saying what failed. There is no "stopped without a return" state.
- **A pushed commit is not a return.** The view shows "commit seen on branch, no return" and stays where it is.
- If the MVP isn't met, the next pass opens as `05.NN+1` (CD D39).
- Nothing moves backward by deleting a step. Each move is a new entry (axiom 6).

---

## 6. Punch-in, punch-out, and the return match

### 6.1 Punch-in

- Sent at the start of work on a pass, with a request id, the page, the pass and the reported fields (§4.2).
- The clerk writes the time and opens a session counter `06.NN`.
- If this builder already has an open session on the same pass, the reply is that session, and no second interval is opened.
- If the builder isn't registered at both the book and the band, or is revoked, the punch-in is refused (C0, §7.3).

### 6.2 Heartbeat

- Sent every 5 minutes while working (ESTIMATE). It updates "last seen" on the session and is not a log entry each time.
- After 30 minutes with no heartbeat (ESTIMATE), the view shows **silent since T**. Nothing is released.

### 6.3 Punch-out

- Ends the session with server time. A pause needs no reason.
- It never touches wf and never counts as a return.

### 6.4 Return report

- Sent with the page, pass, branch, commit and return path, all `reported`.
- The view shows "return reported by grok-4 at T: waiting for the wf return".

### 6.5 The match (during construction)

The clerk reads the wf log for the page on origin and looks for a `return` entry for the pass. All of these must match:

| Evidence | Must equal |
|---|---|
| page, pass | the pass's page and counter |
| actor | the builder's name, ignoring case (CD D14), or a recorded proxy (CD D3) |
| pack hash | the pack entry for that pass |
| branch, commit | the report, and the commit exists on that branch |
| return file | the report, and the file exists at that commit |

- **All match:** the tail moves `open → return`, and the view links the return file at the exact commit. All of these fields are `cross-checked`.
- **Not found yet:** the view says "waiting; last looked at T".
- **Found, but a field differs:** the view shows "mismatch" naming the field. The lead is told, and the clerk never fixes it.
- A failed or partial return matches the same way. Its body says what failed (CD D28, D32).

Once the clerk takes over claim and return (CD D4), the return is a hand-in to the clerk itself, and this match becomes the clerk's own record.

---

## 7. The lead's punch-clock check

Why: t707u ("before you assign work you check the punch clock for who is working and where"), catch 1 (two returns at once replaced one another) and catch 3 (two leads given work that needed the same files).

### 7.1 One step: read, check, reserve

1. The lead reads the board. The reply carries the **clock seq**.
2. The lead sends an assign with a request id, the builder, the page, the pass and the clock seq it read.
3. In **one transaction**, the clerk:
   - refuses with "clock moved; read again" if the seq isn't the latest
   - runs every conflict check (§7.3)
   - writes the assignment with any warnings in the same entry, or writes nothing if a refusing conflict hits
   - gives the assignment a rising **fencing number**
4. A retry with the same request id gets the same reply.

### 7.2 Two leads at once

Both read seq 41. The clerk takes one writer at a time (SQLite `BEGIN IMMEDIATE`), so the first gets seq 42. The second is refused with "clock moved", reads again, and then sees C2.

### 7.3 Conflicts

| # | Conflict | Now | Why |
|---|---|---|---|
| C0 | the name isn't registered at the book and the band, or is revoked at any level above | **refuse** | registration is Matthew's grant (CD D15, D17, D31). Refusing reads the record; it isn't security |
| C1 | the builder has an open session on another pass | warn | one worker, one pass |
| C2 | the pass is already assigned to another live builder | warn | one worker per pass |
| C3 | wf shows the pass claimed by another actor | warn | wf would refuse that claim anyway |
| C4 | wf shows the pass not packed, or closed | warn | the clock's copy of wf can lag |
| C5 | another live pass shares files | warn | wf `pack` already refuses overlap |
| C6 | two builders report the same folder | warn | reported data never refuses |
| C7 | a reported wf binary hash isn't on the known list | warn | reported data never refuses |
| C8 | the builder has been silent for 30 minutes | warn | silence proves nothing |
| C9 | the request id was reused with a different body | **refuse** | a broken retry, not a conflict |
| C10 | no budget for the task | planned, off | budgets are switched on after the critical path works (CD D15, D23) |

Under the honor system (CD D44), everything except C0 and C9 warns. Turning warnings into refusals is part of security, added later.

### 7.4 Disconnect, stale assignment, PC restart

| Case | The view shows | What never happens |
|---|---|---|
| a builder goes silent | "silent since T" | the session isn't closed, and the wf claim isn't released |
| an assignment is never started (24 hours, ESTIMATE) | "assigned, not started since T" | it isn't cancelled automatically |
| the PC sleeps, reboots or the clerk restarts | "clerk down from T1 to T2; times in that gap unknown", from a `host-start` entry | open sessions aren't closed or guessed |
| restored from the backup copy | "restored from backup taken at T; later entries missing", from a `restore` entry | missing entries aren't rebuilt from memory (axiom 7) |

**A stale clock record never releases a wf claim by itself.** The clerk has no code path that writes to wf.

---

## 8. One lineage (axiom 6)

- Clerk entries have the same shape as wf's: `seq`, `time` (server), `actor`, `role`, `kind`, `data`, `prev` (`src/log.rs:96-99`).
- When an entry relies on a wf entry, it points at it: page, seq, a hash of the exact line, and the commit it was read at.
- Nothing is edited. A correction is a new entry that names the old one.
- A record never claims more than it shows. "working" means a session is open, "return reported" means the builder said so, and "ready for check" means the wf return at commit C matches.

---

## 9. The board on paper

What Matthew (director) sees. Times are examples, and the addresses are shown because his level allows it (CD D43):

```
Punch clock                        clock seq 57   clerk up since 09:02 EST (local)
-------------------------------------------------------------------------------
builder  level    page/pass                 tail    state            notes
grok-3   worker   10.11.21.1204.05.02       open    working          heartbeat 14:52
grok-4   worker   10.11.21.1205.05.01       open    return reported  waiting for wf return (looked 14:53)
grok-5   worker   10.11.21.1203.05.03       open    paused           "waiting on Prima"
claude   worker   10.11.21.1206.05.01       return  ready for check  wf entry 39 @ 1a2b3c4d  [open return file]
!  grok-4: reported wf hash is not the pin's known hash (reported)   [C7]
```

What grok-4 (worker) sees for its own pass, with no addresses (CD D40, D42):

```
Page 1205 - "Kernel template: return face" - pass 1 - open - return reported 14:41
Goals and MVP: (face 01 content)    Why: (face 04 content)
Waiting for your wf return to appear. Last looked 14:53.
```

---

## 10. Fit and conflicts

| Design | Fit |
|---|---|
| FMT §1.2, one compute | fits: the clerk is the one writer (CD D1). Rev 1's two-writer conflict is gone |
| SEQ face 06, "one counter per session" | fits: sessions and notes are `06.NN` (CD D8) |
| SEQ counter tails | fits: states map onto the tails (CD D36) |
| KINDS §3, SHA compute-filled | a client-reported hash stays `trust: reported`, so it isn't a SHA fact (§3.3) |
| Guardian (draft) | a concept for now, built later (CD D30). The basic checker runs checks (CD D33) |
| `crates/compute/src/identity.rs` plain tokens | not used under the honor system. When security is added, keys should replace plain tokens (RES §5) |
| wf `lockout` | untouched. The clock never releases it |

---

## 11. Later (not this pass)

- **VPS**, once the clerk is proven locally (CD D11). Cloud builders join then. Until then they keep using wf on GitHub (CD D16).
- **Security**: keys in place of declared names, refusals in place of warnings, and the guardian with its secret scan (CD D30, D44, D49). RES §5 keeps the key design ready.
- **Budgets** (C10), switched on after the critical path works (CD D23).
- **wf changes** (auto-release, back-link): Prima's (CD D29, D48).

---

## 12. UNKNOWN in this file

1. Whether our wf builds are reproducible, which decides how useful C7 is.
2. Whether wf at the pin has a `--version` or `BUILT-FROM` the client can read.
3. Which branch holds a sub-lead page's log, for the match (§6.5).
4. The proxy record shape for a return Prima files on a builder's behalf.
5. Where the backup copy goes on Matthew's PC (QUESTIONS.md S2).
