# WO-PUNCH-CLOCK-01: the first complete handoff on a local punch clock

state: PROPOSAL. Decisions M1, M2, M3, M4 and M6 answered by Matthew (card t778s3529, Dec 8 2026, 9:49 AM CST; D146-D150). M5 open. Still PROPOSAL until Codex-2 drafts the 0427 design and the 05.01 pack. Work order only. Not a pack. Not law. Nothing is issued, claimed or created by this commit.
written: Tue Dec 8, 2026, about 9:45 AM CST, by Prima (Lead/Prime), from Matthew's request t777u (9:39 AM CST) and his cloud ruling t778u (9:43 AM CST, D145).
**Origin: t777u was text from Codex's Hemi Wars session, pasted by mistake (t779u). The punch clock scope stands only as Matthew confirmed it on t778u and t778s3529.** Matthew kept this work order as Codex-2's next track after 0424 (card t779s3535, Dec 8 2026 9:51 AM CST).
for: Codex-2, the Workshop management sub-lead. Hemi Wars stays in its own lane and is not touched here.
repo: Amalgamour/Workshop. Base: `prima/build` at `6cee2002`. wf live pin: `3a88c649` (also the tip of `workflow`, D132).
the real pack: issued later by wf from the template (D130 shape) into page `90.50.10.0427`, face 05.NN. Not by hand.

Plain words. Short lines. Times are CST.

---

## 1. Goal and MVP

**Goal.** One complete handoff, recorded so well that a fresh reader can rebuild it without the chat.

**Milestone (t777u, narrowed by t778u / D145).** Two local workers, each a different model with its own name, each run one small authorized pack. Each worker:

1. signs in to the local punch clock,
2. registers the page, pass and pack,
3. starts work, and later stops work,
4. files a return with the commit and evidence (through wf).

Then a checker who did not build reviews each return. Then a fresh reader rebuilds both runs from the records alone.

**Local only (D145).** The punch clock runs as a small local server on Matthew's PC. He starts it each work day while he is online. Both trials run against it. Building that local server is part of this work. A hosted server (VPS) is a later stage. No cloud sign-in in this work order (D143 stands).

**MVP. In:**
- A small local punch-clock server (Rust, SQLite WAL), started by hand.
- Sign in / sign out. Not secured yet (D139). Names are the slot names Prima assigns (t718u).
- Register page + pass + pack hash + branch + start commit, checked against the wf log.
- Start and stop work. Same request twice gives the same answer, one record.
- A plain read-only status per pass, with three separate lines (see §4): worker stopped / return filed / checker accepted. Each line links to its evidence.
- A redacted event export per pass, so the record can be committed and read without the server (Q6 ruling A).

**MVP. Out (deferred, t777u):**
- The shop board / dashboard GUI (t718u). Only the status text it will later read.
- Keys, the front door, a hosted server, cloud sign-in (D142, D143, D145).
- The clock writing anything into wf. wf stays the authority for claim, return, check and close.

**Recorded rulings this must not override.** Only Lead/Prime closes and runs publish-pack (D141). A sub-lead never closes. Claude writes no code (t724u). Packs live in 05.NN and are issued by wf (D130). Why-first and the decline outlet apply. Q7 ruling A: one writer per page; the clock never writes a wf page. Tiered ceremony (D135) is a direction only, so full ceremony applies and there is never zero check.

## 2. Stage (read first)

The Stage 1 doc (D131) lists "Front door, sign-in, per-builder keys, punch clock" under **later stages**. Matthew's t777u/t778u ask to build a local punch clock now. Matthew ruled **yes, local only is in Stage 1** (card t778s3529, D146). Keys, front door and hosting stay later.

## 3. Sub-lead authority (Codex-2)

Sources: SUB-LEADS.md (t623u, t624u), D134, D141, axiom 9.

| Action | Codex-2 | Who does it instead |
|---|---|---|
| Own the 0427 sign-in / punch clock design, and draft the 05.01 pack text (and later 05.02, 05.03) | **May.** Owns it (M6, D150). Drafts go in `reports/codex-2/0427-01/` on `codex-2/0427-01`. | - |
| Pick builders and the checker for its track, and tell them what to run | **May** (dispatch, t623u). Names set by Matthew (D149). | - |
| Review a return before the checker (read, comment, ask for a fix) | **May.** Not a verdict. | - |
| Write a manual-step ledger row | **May** | - |
| `wf draft` / `wf pack` | **May not.** Hands the draft to Prima for review. | Prima (Prime-only steps) |
| `wf publish-pack` | **May not** (D141, Prime only) | Prima |
| `wf claim` / build code on its own track | **May not** (it leads; builders build, G7) | Assigned Grok builder |
| `wf check` (the verdict) | **May not** on its own track | Independent checker (not the builder, not Codex-2) |
| `wf signoff`, `wf close`, accept a pass | **May not** (D141) | Prima, as Lead/Prime |
| Seat a pack or template, break a lock, override a lockout | **May not** | Prime or Matthew, with a recorded reason |
| Change a rule | **May not** | Matthew only |

**Who accepts a pass:** the independent checker's `wf check` verdict, then Prima's `wf signoff` and `wf close`. Nobody else.

**One active worker per writable lane.** wf already enforces this per page: a second claim on 0427 while one pass is open is refused (`open_claim_block`, `src/page.rs` at `3a88c649`). So the passes run one at a time, in order.

## 4. Which system is the authority for each event

wf at `3a88c649` writes these kinds to `.workshop/logs/<page>/log.jsonl`: init, prime, grant, pack-delegate, face, draft, pack, claim, withdraw, return-refused, return, check, signoff, close, elevate, answer, finding, halt, resume, lockout, release. It has **no** sign-in, register, start, stop or pause record. Those are new, and live in the clock.

| Event | Authority | Already in wf? | What the clock does |
|---|---|---|---|
| Sign in / sign out | **Clock** (new) | No | Writes it. Marked `reported` (not secured, D139). |
| Register page + pass + pack | **Clock** writes it; **wf** is the truth it checks against | wf `pack` entry has pass, `pack_hash`, `branch`, `start`, `return_file` | Refuses if any of them do not match the wf pack entry. |
| Start work | **Clock** for the time; **wf `claim`** for who holds the pass | `claim` (first claim wins) | Start is refused unless the wf log shows a claim on that pass by the same name. |
| Stop / pause | **Clock** (new) | No | Writes it. |
| Return filed | **wf `return`** | Yes: branch, commit, file, hash, changed files, jobs. Bad returns get `return-refused`. | Never writes it. Shows "return filed" only when it reads the wf entry. |
| Check verdict | **wf `check`** | Yes: verdict pass/fail, by a non-builder | Reads and shows it. |
| Accept / close | **wf `signoff` + `close`** by Prime | Yes | Reads and shows it. |

**On-clock states (Matthew, card t778s3529, D146).** Each registered name is in one of three states:

| State | Meaning |
|---|---|
| **Off clock** | Not signed in. |
| **On clock, standby** | Signed in, no work started (or work stopped, waiting for the next job). |
| **On clock, working** | Signed in and started a registered pass. |

His words: "It should show who's on the clock meaning active, either working or in standby for work. So it's easy to check who is working and isn't. What is done and isn't. It's an important part of the control and work layer for the workshop."

So the view has two parts. **Who:** each name with its on-clock state. **What:** each registered pass, done or not done, with the three lines of §4. "Done" means closed in wf. The clock never marks work done by itself (axiom 1).

**The three status lines** (for each pass, shown apart, never merged):
- *Worker stopped* -> link: clock event id + time.
- *Return filed* -> link: wf log entry number, commit SHA, return file path on its branch.
- *Checker accepted* -> link: wf `check` entry number and verdict; then *Closed* -> wf `close` entry number.

## 5. Trial pins

| Pin | T1 (local worker 1) | T2 (local worker 2) |
|---|---|---|
| Page and pass | `90.50.10.0427` 05.02 | `90.50.10.0427` 05.03 |
| Pack hash | TBD: printed by `wf pack` (Prima) | TBD: printed by `wf pack` (Prima) |
| Starting commit | TBD: `prima/build` tip after 05.01 closes (Prima names it at pack) | TBD: tip after 05.02 closes (Prima) |
| Worker identity | Proposed **Grok-3** (free since the 0426.05.01 withdraw). Set by Matthew (D149). | Proposed **Grok-4**. A different model and name. Set by Matthew (D149). |
| Machine | Matthew's PC, against his local clock | Matthew's PC (or his Linux box, same clock) - Matthew picks (M5) |
| Branch | Proposed `grok3/0427-t1-2026-12` (Prima names `--branch` at pack) | Proposed `grok4/0427-t2-2026-12` (Prima names it) |
| Allowed files | `docs/plan/punch-clock/RUN-LOCAL.md` and the return file only | `docs/plan/punch-clock/T2-NOTES.md` and the return file only |
| Checker | Proposed **Grok-5** (did not build). Codex-2 proposes, Matthew okays. | Proposed **Grok-5** |

Why Grok-4 and not Codex-2 as worker 2: Codex-2 leads this track. If it also built a trial pass, the lead would be judging its own lane's work (axiom 9). A second Grok gives a true second worker.

## 6. The proposed first pack (0427.05.01: build the local punch clock)

Page proposal: **`90.50.10.0427`**, title "sign-in and punch clock". Checked Dec 8: 0427 has no log on `returns`, `packs` or `prima/build`. It was proposed for sign-in in `WO-SIGNIN-LOCAL-BUILD-2026-11-30.md`, but never issued. Same service, so the same page (axiom 2: one place for one job). Codex-2 confirms 0427 is still unused when it drafts, and stops if not.

Builder: Grok-3 (D148). Checker: Grok-5 (D148). Codex-2 designs and drafts the pack; Prima reviews, then runs wf pack, publish-pack, signoff and close (D150, D141).

**May touch:** `crates/signin/` (new crate; root `Cargo.toml` already has `members = ["crates/*"]`, checked at `6cee2002`) and `docs/spec/drafts/punch-clock/`. Not wf `src/`, `tests/wf.rs`, other crates, `returns`, `packs`, or `.workshop/`.

| Job | What | Why | Done when |
|---|---|---|---|
| w01 | Crate skeleton and store: SQLite in WAL mode, one append-only events table. | Records must survive a crash and never be rewritten (axiom 6). | Kill the process mid-write and restart: no event lost, none changed. Test named. |
| w02 | Local server Matthew starts by hand: one command, local address only, prints where it listens. | Matthew starts it daily (D145). | Start, stop, start again works on his PC. The command is in the run notes. |
| w03 | Sign in / sign out by slot name. Sets on-clock state: off clock -> on clock, standby. Marked `reported`. No secrets stored. | Who is at work, honestly labelled (D139, D146). | A record holds name, time, machine label and state; sign-in shows "on clock, standby"; sign-out shows "off clock"; a secret scan of the DB and export finds nothing. |
| w04 | Register page + pass + pack hash + branch + start. Reads the wf log (read-only) and refuses on any mismatch with a plain reason. | wf is the truth for what was packed. Stops work on the wrong pack. | Failure test 3 passes. |
| w05 | Start / stop with a request id. Start: standby -> working. Stop: working -> standby. Start needs a wf claim by the same name. | One record per real event, even on retry; easy to see who is working (D146). | Failure test 1 passes. Start shows "on clock, working"; stop shows "on clock, standby". |
| w06 | Read wf `return`, `check`, `close` for the pass; never write wf. | wf owns those events (§4). | Failure test 2 passes. A test proves the clock wrote no file under `.workshop/`. |
| w07 | Status text with (a) who: each name, off clock / on clock-standby / on clock-working, and (b) what: each registered pass, done / not done, with the three separate lines and links (§4). | Matthew: easy to check who is working and isn't, what is done and isn't (D146). | Shown for a test run at each step; "done" only when wf shows `close`. |
| w08 | Redacted export of one pass's events (JSON lines). | A reader needs the record without the server (Q6 A). | Export reads alone; holds no paths of other builders, no secrets. |
| w09 | Run the tests on Linux and on Matthew's PC, capturing cargo's own exit code, not a wrapper's. | Catch 66: a wrapper once said 0 while cargo failed. | Both counts and real exit codes are in the return. |
| w10 | Run notes for Matthew: start the server, check it is up, stop it. | He runs it daily. | Short, plain, tested once by a second reader. |

Passes 05.02 (T1) and 05.03 (T2) are tiny trial packs, issued one at a time after 05.01 closes (adopted issue rules, t725u/t727u). Their job is to be run under the clock, end to end. T1 writes the real run guide from doing it; T2 writes what it found different as a second worker.

## 7. Three failure tests

| # | Test | Expected outcome |
|---|---|---|
| 1 | Send the same start request twice (same request id). | One start record. The second call returns the first answer (same event id, same time). A start with a new id while already working is refused: "already working on 0427.05.NN since <time>". Valid state unchanged. |
| 2 | File the return (`wf return --push`), cut the network before the push ends, then retry. | wf keeps one `return` entry. A second `wf return` is refused before it writes (the pass is at 'return', not 'open'), so nothing is doubled. Recovery is the push wf prints (`git push origin HEAD:<branch>`). The clock shows one "return filed", from the one wf entry. |
| 3 | Register against the wrong pack hash, or the wrong branch. | The clock refuses with the field that is wrong and the value wf has: "pack hash does not match 0427.05.NN (wf has <hash>)". Nothing is written. At wf, a return on the wrong branch is refused and recorded as `return-refused` (a refusal entry); the pass stays 'open'. |

Each test is run once by the builder in 05.01 (automated) and once for real during T1 or T2 (the checker watches the record).

## 8. Acceptance evidence (what Prima needs to close the trial)

1. wf log for 0427 with, for 05.02 and 05.03: pack, claim, return, check (pass), signoff, close. `wf verify 90.50.10.0427` clean.
2. Pack texts and hashes on `packs` (`pages/90.50.10.0427/`).
3. Both return files and commits on their branches; changed files inside the allowed list.
4. Clock export for each pass: sign in, register, start, stop, sign out, with event ids, committed by the lead under `reports/90.50.10.0427/05.NN/`.
5. Status text for each pass at the end, showing the three lines with links.
6. Failure tests 1-3: test names, counts, real cargo exit codes (Linux and Matthew's PC), plus the real run records.
7. Checker's notes: a different model from the builder; the verdict is a wf `check`.
8. Cold handoff answers (§10) with cites, and the gap list.
9. The filled manual-step ledger (§9).
10. Secret scan of the DB export and return files: clean.

## 9. Manual-step ledger (template)

One row each time a person or a hand transfer is needed. Codex-2 keeps it; the return links it.

| # | Date/time CST | Step | Who (Matthew / Prima / model / hand transfer) | Why it was manual | Minutes | What would automate it |
|---|---|---|---|---|---|---|
| 1 | daily | Start the local punch-clock server on Matthew's PC | Matthew | No hosted server yet (D145) | | A hosted server, later stage |
| 2 | each pass | Paste the pack prompt to the worker | Matthew | No dispatch link to models | | Dispatch from the board |
| 3 | each pass | `wf pack` + `publish-pack`, then `signoff` + `close` | Prima | Prime only (D141) | | Stays manual by rule |
| 4 | each pass | Relay the return note from worker to Prima | Matthew | No inbox between models | | Return ping read by the clock |
| 5 | each pass | `wf intake` and commit the clock export | Prima | Clock may not write repo branches | | Lead export job |
| ... | | | | | | |

## 10. Cold handoff

**Who:** a fresh checker that saw none of the chat and did not build or check either pass (Codex-2 proposes; not Grok-3/4/5 if they took part).

**Gets only:** the two pack texts, the two return files and commits, the wf log for 0427, the two clock exports. Nothing else.

**Must answer, with a cite for each:**
1. Who worked on each pass, when they signed in, started, stopped?
2. What changed (files, commit)?
3. What was tested, and what was the result?
4. What remains open (jobs marked need/blocked, findings, elevations)?

**If they need the chat to answer:** each missing fact is written as a gap row: "needed X, not in records, should live in <clock / wf / pack / return>". The gap list goes in the 05.03 return and is the input for the next work order.

## 11. Decisions (Matthew answered card t778s3529, Dec 8 2026, 9:49 AM CST)

| # | Question | Answer | D row |
|---|---|---|---|
| M1 | Local punch clock in Stage 1? | **Yes, local only.** It must show who is on the clock (working or standby), who is not, and what is done and not done. | D146 |
| M2 | Replace or follow 0424? | **Follow.** "We are using book board. I think this is drift." D134 stands: Codex-2 does 0424 book board first. 0427 punch clock is Codex-2's **next** track after 0424. | D147 |
| M3 | Page 0427? | **Yes.** Nov 30 sign-in WO is input only. | D148 |
| M4 | Names? | Grok-3 builds 05.01 and runs T1; Grok-4 runs T2; Grok-5 checks. | D149 |
| M5 | Which machine? | **Open.** Default from D145: Matthew's PC hosts the clock. | - |
| M6 | Who designs and drafts? | **Codex-2** owns the sign-in / punch clock design and drafts the packs. Prima only reviews and runs the Prime-only steps (wf pack, publish-pack, signoff, close). | D150 |

Already recorded: **D145** (t778u): no cloud; local only.

## 12. Not verified in this pass

- That Grok-3, Grok-4 and Grok-5 can run on Matthew's PC against a local server. UNKNOWN.
- That `wf return --push` behaves as in test 2 when the network drops mid-push on Windows. Read from source, not run.
- How Codex-2 itself runs (local or cloud). It only drafts and reviews here, so it does not sign in to the clock.
