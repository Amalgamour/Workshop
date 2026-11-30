# Work order: Phase 2 — build the sign-in service and test it locally

state: work order. Not a pack. Not law. No pack has been issued, and no builder has been started.
made: Mon Nov 30, 2026, about 4:12 PM EST, by Prima.
updated: Mon Nov 30, 2026, about 4:44 PM EST, by Prima: recorded Checker-1's issue rules (relayed t725u, approved by Matthew 👍 4:43 PM EST) as adopted for the 0427 packs.
source: Matthew, t723u (4:11 PM EST), local build and test before the VPS purchase; t724u (4:18 PM EST), Grok builders only, Claude's design is input ideas only.
lead: Prima. Builders: Grok-3, Grok-4, Grok-5, via wf-issued packs. Packer: Checker-1. Claude is not a builder on this work.

> **Note, Nov 30 2026, about 5:45 PM EST (Prima):** the target architecture is now `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md` (**proposal, not seated**). There, sign-in runs through the one clerk, not as a second writer. This work order is unchanged: it is a construction step, and wf stays the authority until the clerk takes over claim and return. Whether this local service later folds into the clerk is open for Matthew (`docs/plan/DOC-ALIGNMENT-2026-11-30.md`).

This page follows the shape of `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (t706u).

---

## 1. Why

Matthew (t723u, 4:11 PM EST):

> Do we have the signup designed and tested? We want it ready for setting up on a service. We should set it up on my computer first. So we can test locally before we go for the purchase of VPS.

And (t724u, 4:18 PM EST):

> No you build it with the groks If you need to setup a branch of work for this that is file. If you need to build packs use checker. But you take it's ideas and have groks build it. Claude doesn't get to write our code. It can't be trusted.

Phase 1 is design only. Claude's branch `claude-build/signin-core-2026-11-30` tip `f5627346aa6d9228938c7112e363685a18ff7267`, from `prima/build` `35cc5d31`. Five files under `docs/spec/drafts/signin/`. Prima's review **PASS** (with notes) at `bf01be6d`. **Those files are input ideas**, not seated law, and not a spec Claude implements. No sign-in service code exists yet. The TEST-PLAN was written, not run.

The first version of this work order (commit `32b56b25`) recommended Claude as the default code builder. That was a mistake (catch 68). This page now follows t724u.

He has chosen to prep for a WHC self-managed VPS 2G (Q1, t719u–t722u), and will talk with his wife and set up hosting himself later this week. **Nothing is bought yet.** This Phase 2 builds and tests the service **locally** (his Windows PC, and the Linux box), with the same Rust binary later going to that VPS. It does not buy, sign up, or stand up a host.

---

## 2. Goal (Phase 2)

Grok builders, under Prima, build the Rust sign-in service, taking Claude's Phase 1 DESIGN as **input ideas**. The service must run locally on Matthew's Windows PC and on the Linux box. The same binary is what we later deploy to the whc.ca VPS (Ubuntu). Prove it with the Phase 1 test plan before any purchase.

The hosted-service idea stays: this local process is the source of **live work-card state** while we test. wf stays the authority for claims, filed returns, checks, and close. A punch-out is not a return. A pushed commit alone is not a filed return. A stale clock record must never release a wf claim by itself (t709u).

If a Phase 1 draft conflicts with a ruling or an axiom, the pack and the builder raise it. They do not silently follow the draft.

---

## 3. MVP

From the Phase 1 ideas (DESIGN.md) and the Phase 1 rulings, the first local build must do all of this:

- A person (for this test pass: Prima, per the Q4 ruling) can **register** a slot and **revoke** a key. The secret is shown once, stored only as a hash, and never appears in a log, card, view, or export.
- A builder can **punch in** and **punch out** (pause or stop). Punch-out is not a return. A builder can stop without filing a return.
- Work cards move through **assigned**, **working**, **paused** or **stopped**, **return reported**, and **ready for check**, as DESIGN.md §4.
- Before assign, the assigner **checks the punch clock**. Check and reserve are **one transaction**. First build is **warn-first** on conflicts C1–C8; C0 (auth) and C9 (broken retry) refuse from the first build (DESIGN.md §6.3).
- The store is **SQLite in WAL mode**. Each accepted write is on disk before the reply.
- A lead can pull a **redacted export** (no paths, IPs, emails, or secrets). The service holds **no GitHub write key** (Q6 A).
- **wf stays authority.** The service never writes a wf page. Ready-for-check happens only when the matching wf return is found (page, pass, pack hash, branch, commit SHA).

Not in this MVP (later, already ruled): the shop-board GUI, wf back-link and claim-refusal packs (Q8), buying or standing up the VPS, a local home server.

---

## 4. What must be done, and how

t676u: Prima states the MVP, the linking material, and what to think about. Checker-1 designs and builds the packs with wf. Prima reviews, then wf issues. Grok-3, Grok-4, and Grok-5 build the issued packs. Claude writes no code and no packs.

1. **Matthew's go-ahead (done).** t723u, 4:11 PM EST: build and test on his computer first, before the VPS purchase. t724u, 4:18 PM EST: Groks build it; Checker-1 packs if needed; Claude does not write the code.

2. **This work order.** Prima writes and revises this page on `prima/build`. No pack is issued, and no branch is created, from this commit.

3. **Matthew reviews this page** (the proposed page, pack split, and branches in §8, the Checker-1 prompt in §10, and the issue rules in §7). A 👍 on the packer prompt means Prima may issue Checker-1 that prompt.

4. **Checker-1 designs and builds the 05.01 pack only, for now** (t676u), from the prompt in §10, following the adopted issue rules in §7. It names the `prima/build` tip the pack starts from, and it names `--branch`. It may adjust the §8 proposal, with a why. It does not issue the pack, does not create a branch, does not start a Grok builder, and does not draft 05.02 or 05.03 yet.

5. **Prima reviews the 05.01 draft**, then **wf issues** it, one pack at a time. 05.02 and 05.03 wait for the previous close. After a close, Checker-1 retargets the next pack's start and the `git diff --exit-code` SHA, and names `--branch`. For 05.02, it also names the T4/T7 scratch ref in the issue note.

6. **The named Grok builder implements that pack** on the pack's branch, on Windows (Matthew's PC, PowerShell 5.1, `curl.exe`) and so the same code can be built on the Linux box. TEST-PLAN.md: the suite runs on both OSes; Linux decides on a disagreement (catch 16). See §6 for a Windows-wrapper risk. Git author is the builder, not a machine user (catch 65) and not a leftover test identity (catch 63). Push only the granted branch. No force. RETURN.md cites the base commit and branch only. The final SHA and immutable links go in the builder's reply, not inside that file.

7. **A checker who did not build that pack** runs the tests that pack claims. That checker is not Checker-1 and not the builder (adopted issue rules, §7; axiom 9). Prima's proposed slots are in §8.4. Secrets stay in environment variables and are never printed or pasted into a report.

8. **Prima reviews each return.** After the local MVP is in good enough shape, Matthew can look at the local board (see §9). The VPS purchase stays his, later this week.

---

## 5. Out of scope (Phase 2)

- Claude writing any of the service code, or any pack, or any grant. Claude's Phase 1 files stay input ideas, unread as law.
- Buying, signing up for, or standing up the whc.ca VPS, or any other host. No spend. No contact with a vendor from this pass.
- Generating SSH keys, or asking Matthew for a password.
- Editing wf to add the back-link or to refuse a claim without a session (Q8: later packs, refusal only after T1–T11 pass).
- Building the shop-board GUI (later, on the same host).
- Seating the Phase 1 design as law, or opening a live wf page for this service, in this work-order commit.
- Writing to `returns`, `packs`, or `prima/build` from the service. A test wf page, if T4/T5/T7 need one, lives on a **scratch branch** Prima names (never those three).
- Putting tokens, passwords, or keys in any log, card, view, export, commit, or prompt.
- Creating work branches, packing, or starting a Grok builder from this work-order commit. The names in §8 are proposals only.
- Giving Grok-5 a new open pack while `0424.05.02` is still open.

---

## 6. Acceptance tests

The Phase 1 TEST-PLAN is the test list (input ideas, still the list we mean to prove). It was not run, because nothing was built. Phase 2 is done when a checker who did not build the service has run these against a local host, on Windows and on Linux, and the pass lines hold. Timing numbers in the plan stay **ESTIMATE** until measured.

Sources (immutable):

- Design: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/DESIGN.md
- Test plan: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/TEST-PLAN.md
- Research: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RESEARCH.md
- Questions: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/QUESTIONS.md
- Phase 1 return: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RETURN.md
- Prime review: https://github.com/Amalgamour/Workshop/blob/bf01be6d7335baa688d00c4bd3a8350facd2b53e/docs/checks/SIGNIN-PHASE1-PRIME-REVIEW.md
- Rulings: https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/SIGNIN-PHASE1-RULINGS.md

| Test | What it proves | Local Phase 2 note |
|---|---|---|
| **T1** | Assign on a clear clock writes one entry, fencing number, server time. | Run as written against the local host. |
| **T2** | Conflicts C0–C9: warn vs refuse as DESIGN.md §6.3. | Run as written. C5–C8 stay warn-only in this build. |
| **T3** | Two assigners at once: check and reserve are one step; exactly one assign is written. | Run as written (50 times each mode). |
| **T4** | A stale clock record never releases a wf claim. Cancelling a card does not write wf. | Needs a test wf page on a scratch branch (TEST-PLAN UNKNOWN; Prima names it when the checker is issued). Never `returns`, `packs`, or `prima/build`. |
| **T5** | Complete handoff: punch-in, pause, work, wf return, return-report, board shows the states, lead opens the return file at the exact commit, no one relays a SHA. | **Local form in this phase:** the service runs on WHITE01 (or the Linux box); a builder on the other machine, or a second process, punches in to that host; Matthew (or the lead) opens the local board and the return link with no SHA passed in chat. D1/D2 are measured and labeled measured. The full "cloud builder → VPS → lead on WHITE01" form waits until the VPS exists. That later form is still required before we call the host live. |
| **T6** | Retries do not create a second work interval or a second return record. | Run as written. |
| **T7** | Delayed, missing, or mismatched wf return; commit-only is not a return; proxy row if a proxy record exists. | Run as written, on the scratch test page. |
| **T8** | Secrets stay out of logs, dumps, the mirror, the board, and card JSON. Secret-like reported fields are refused. | Run as written. Never print a test secret. |
| **T9** | Revoke: old key refused; session stays open; new key works. | Run as written. Prima may register and revoke in this test pass (Q4 ruling). |
| **T10** | Process restart and restore from backup: sessions stay; `host-start` / `restore` entries name the gap. | Local process restart, and a restore from the hourly-style backup, are required. A full machine reboot is good if it is safe to do; it is not a reason to ask Matthew to type commands (see §9). |
| **T11** | Who sees what. | Apply the **Q5 ruling**, not Claude's original Q5-B wording: builders may see **their own** paths, machine names, and git emails, not other builders'. Matthew and Prima see them all. The redacted export has none of them. |

### Codex's five t709u points

The local build must still prove these (they were folded into Phase 1 as ideas, and Matthew asked that they be kept):

| # | Point | Proved by |
|---|---|---|
| 1 | Punch-out is not a return. Card states as above. A builder can stop without a return. A push is not a filed return. Ready-for-check needs the matching wf return. The board shows the card while evidence is pending. | DESIGN §4–§5; T5, T7 |
| 2 | Two assigners; warn vs refuse; check + reserve one operation; disconnect / stale / restart; stale clock never releases a wf claim. | T2, T3, T4, T10 |
| 3 | Authenticated slot + server time vs client-reported machine / folder / binary hash / git identity, each marked; revoke; no secrets. | T8, T9, T11; DESIGN §3 |
| 4 | Complete handoff, with delay, duplicates, mismatch, and retry rules. | T5 (local form now, full host form later), T6, T7 |
| 5 | RETURN.md cites base and branch only; the final SHA and immutable links stay in the builder's reply. | Each pack's RETURN.md |

### Windows-local testing risk (catch 66)

This is a risk for how we run tests on Matthew's PC, not a failure of the (not yet written) sign-in service.

On 0707.05.05, Checker-1's full-suite wrapper ended with `echo`, so the script **exited 0 while cargo had failed** (wf **127 passed, 6 failed**). The six names were listed, but the exit code hid the failure, and the return said the numeric cargo exit was not captured. Catch 66; Prima confirmed in `docs/checks/0707.05.05-PRIME-REVIEW.md` §6.

Phase 2 runs must capture **cargo's own exit** (for example, in cmd: `cargo test ...; echo cargo exit %ERRORLEVEL%`; in sh: `echo cargo exit $?`) and paste that number beside the names. Do not end a wrapper with a bare `echo`. Run on both OSes; Linux decides on a disagreement (catch 16).

---

## 7. Decisions already made, and Card 2 defaults

Full write-up: `docs/checks/SIGNIN-PHASE1-RULINGS.md`. WHC checkout prep (not this pass): `docs/plan/hosting/WHC-VPS-SETUP-PREP.md`.

**Card 1 (Matthew, t717s3210, 3:36 PM EST), plus the later Q1 ruling:**

- **Q1.** Prep for the WHC self-managed VPS 2G (about C$18.99/mo, CAD). He will set it up himself later this week, after talking with his wife. A local home server may come later. DigitalOcean Toronto is the fallback. **Nothing is bought. This Phase 2 is the local build and test that must come first** (t723u).
- **Q7.** A. One writer per page, as a temporary named override of `format.md` §1.2. The later goal stays one compute that runs both. *Proposed resolved by core design, pending seat (Nov 30, Prima): sign-in through the one clerk removes this exception. Ruling A stands for this Phase 2 until Matthew seats it.*
- **Q4.** For now (testing), Prima may register slots and revoke keys. Later, he authorizes or revokes from the shop board.
- **Q5.** Builders may also see their own paths, machine names, and git emails, not other builders'. (This is the widget-card B he answered, recorded in the rulings. It is not Claude's original QUESTIONS.md B, which was "every signed-in slot sees everything.")
- **Q6.** A. A lead pulls a redacted export. No GitHub write key on the host (or on this local process).
- **Q8.** A. Both later wf packs; claim refusal only after T1–T11 pass. Not in this Phase 2 code.

**Shop board (t718u, 3:39 PM EST).** Customer-management software, run like an auto body shop. A Kanban board of pages and work orders shows the signed-in model, pulled from this sign-in service. For now Prima assigns slot names in prompts. Models punch in and out; each pack becomes a return tied to the slot. Later he authorizes or revokes from the board. The GUI itself is **not** this Phase 2 MVP. This service must still expose the live card state the board will read.

**Who builds (t724u, 4:18 PM EST).** Claude does not write our code. Claude's Phase 1 design is input ideas only. Prima's Grok builders (Grok-3, Grok-4, Grok-5) build the service. If packs are needed, Checker-1 designs and builds them (t676u). Prima reviews and wf issues.

**Issue rules for the 0427 packs (Checker-1's proposal, relayed by Matthew at t725u, 4:42 PM EST; approved by Matthew 👍 at 4:43 PM EST; adopted).** These are not a Matthew-authored ruling. They are Checker-1's proposed issue rules, which Matthew okayed. Adopted wording:

> Issue one pack at a time. 05.01 first, from the prima/build tip she names. 05.02 and 05.03 wait for the previous close, then she retargets start and the git diff --exit-code SHA. She names --branch. She names the T4/T7 scratch ref in the 05.02 issue note. A checker who did not build the pack runs the tests. Checker-1 does not build the service and does not check these packs.
>
> No branch was created. No pack was issued. No sign-in code was written by Checker-1 or by Claude.

"She" is Checker-1, as pack builder and issue-proposer. Prima still reviews and wf issues (t676u).

**Independent test checker (Prima's proposal, for Matthew to keep or change).** For each pack, a Grok who did not build that pack runs the tests: **Grok-4 checks 05.01** (Grok-3 builds); **Grok-3 checks 05.02** (Grok-4 builds); **Grok-4 checks 05.03** (Grok-3 builds). Checker-1 does not check these packs. Grok-5 is not asked while `0424.05.02` is open (and `0408.05.05` is already next). Prima reviews the check; she is not the named test checker unless no other Grok is free.

Why: axiom 9, the builder of the service must not be its judge, and a second Grok is a real trial. Checker-1 already designed the pack, so it should not also judge the build. Grok-5 already holds an open pass (roster: one worker, one pass).

**Card 2 still open (Q2, Q3, Q9).** Until Matthew answers, this build **assumes the Phase 1 defaults** (and each pack says so in the return):

- **Q2 default A:** one name for the slot and `WF_AS`; the match ignores case. Keep wf's current case (for example `Grok-4`). UNKNOWN whether names should be lowercase everywhere (`identity.rs:23-24`).
- **Q3 default A:** leave the band open for **slot pages and the work-card template**. Use test addresses on a scratch book, marked draft. Do not pick a hundreds digit for those. This is separate from the proposed Stage 1 **work page** in §8, which is the page the packs live on.
- **Q9 default A:** short secret-pattern scan (`ghp_`, `github_pat_`, `sk-`, `xai-`, and a private-key block). A match is refused and not stored.

---

## 8. Proposed page, pack split, and branches (not created in this pass)

These are proposals for Checker-1 and Matthew to confirm. Nothing below is packed, branched, or granted yet.

### 8.1 Work page

**Propose `90.50.10.0427`, title `sign-in`.**

Why: sign-in is core work, so it belongs in Stage 1, band 0400-0499, on a new page in order after the last used number. `0424` is book-board (Grok-5's open `0424.05.02`). `0425` is book-prime (not started, already named). `0426` is already in use. `0498` is the tie-together page. `0499` is the band's continuation, not a job slot. Slot-page addresses stay open (Q3); this page is only the **wf work page** for building the service (axiom 2: do not invent a second place for the same work; axiom 1: a new page number is a proposal until it is issued).

Checker-1 must confirm `0427` is unused when it drafts the first pack, and stop if it is not.

Proposed grant for every pack on this page, unless a pack has a tighter reason: `crates/signin/` (the crate has its own `Cargo.toml` and is built by that path) and `docs/spec/drafts/signin-local/`. Do not edit Phase 1 drafts under `docs/spec/drafts/signin/`. Do not edit wf `src/`, `returns`, `packs`, or other crates. That keeps these packs off the files in the held follow-ons.

### 8.2 Pack split

The grant is the same crate, so the packs must be **sequential** (axiom 2; wf `pack` refuses overlapping files unless Prime names `--overlap-ok`). Do not issue two of these at once.

| Pack | Scope | Tests it should make runnable | Proposed builder | Why that builder |
|---|---|---|---|---|
| **0427.05.01** | Crate skeleton, SQLite WAL, register and revoke, punch in and out, states assigned / working / paused / stopped, no secrets in records, local start notes for a worker. | T8 (as far as punch-in fields), T9, T10 (process restart) | **Grok-3** | No open pack. Its held follow-on `0404.05.06` waits on P3 and grants `src/page.rs` and `tests/wf.rs`, not this crate. |
| **0427.05.02** | Assign: punch-clock check, check and reserve in one transaction, conflicts C0–C9, two assigners, warn-first. After 05.01 is closed. | T1, T2, T3, T4, T6 | **Grok-4** | No open pack. Its held follow-on `0423.05.08` waits on P3 and grants `src/cmd.rs` and `tests/page_pack_delegate.rs`, not this crate. Note: its rebuild on pin `3a88c649` is not yet confirmed (roster). |
| **0427.05.03** | Return-report and match, redacted export, who-sees-what (Q5 ruling), secret scan (Q9 default). After 05.02 is closed. | T5 (local form), T7, T8 remainder, T11 | **Grok-3**, after 05.01 is done and 05.02 is closed — unless Grok-5 is free of `0424.05.02` *and* of the already-queued `0408.05.05` | **Do not give Grok-5 a new open pack while `0424.05.02` is open** (roster: one worker, one pass; DESIGN C1). After P3 it already has `0408.05.05` next. So 05.03 defaults to Grok-3, a second look at the crate after Grok-4's assign pass. |

Held follow-ons to steer around, not to pack into this work: `0404.05.06` (Grok-3), `0423.05.08` (Grok-4), `0408.05.05` (Grok-5, after P3), and Grok-5's **open** `0424.05.02` (P3). The proposed grants do not touch those files.

Why this split, against the axioms:

- **Axiom 1:** Matthew granted who may write the code (t724u: the Groks, not Claude). A page and a pack are how that grant is written down.
- **Axiom 2:** one writer per pass, and one grant of files; sequential packs on one crate so two writers do not share `crates/signin/` at once. A named split is the difference from "one giant pack."
- **Axiom 6:** each pack leaves a return and a SHA; the next pack starts from that tip. We do not pretend later work was in the first pass.
- **Axiom 9:** Checker-1 designs the packs but does not build the service and does not check these packs; a Grok who did not build that pack runs its tests (§8.4). Splitting lets each pack be tried on its own.

Checker-1 may change the split, the builders, or the page, if it gives a why. It must not overlap an open or held follow-on's files, and it must not assign Grok-5 a second open pack.

### 8.3 Branches (names only, not created)

- Each issued pack gets its own builder branch, the standing way, for example `grok3/signin-0427-05-01-2026-11-30`. Checker-1 **names `--branch`** in the pack draft (adopted issue rules). Prima issues after review. Builders push only that branch. No force.
- An optional integration branch, `grok/signin-local-2026-11-30`, may be created later from `origin/prima/build` when the first pack is issued, if Prima wants a single place to land closed packs. **Not created in this pass.**

### 8.4 Independent test checker (proposal)

Adopted rule: a checker who did not build the pack runs the tests. Checker-1 does not check these packs.

Prima's proposed slots, unless Matthew says otherwise:

| Pack | Builds | Checks the tests |
|---|---|---|
| 0427.05.01 | Grok-3 | **Grok-4** |
| 0427.05.02 | Grok-4 | **Grok-3** |
| 0427.05.03 | Grok-3 | **Grok-4** |

Grok-5 is not asked while `0424.05.02` is open. Prima reviews each check and is not the named test checker unless no other Grok is free. Why: axiom 9 (a trial by someone who did not build it); Checker-1 already packed, so it should not also judge; Grok-5 already holds an open pass.

---

## 9. Local run guide (for later, after it is built)

Prima or the assigned workers run setup. **Do not ask Matthew to run commands unless it is unavoidable.**

What workers do:

1. Install what the binary needs (Rust, and a local TLS front if HTTPS on localhost needs one). He should not be asked to install a toolchain.
2. Build the crate: `cargo build --manifest-path crates/signin/Cargo.toml` (or the path the pack actually used).
3. Start the service against a local SQLite file. Leave it running, or leave a start/stop shortcut that a worker uses.
4. Hand him only a **local board URL** (and, if needed, a bookmark or shortcut). He opens it in a browser, the way he would later open the VPS board.
5. For punch-in tests, workers or the Grok builder use `curl` (TEST-PLAN.md already has PowerShell and bash shapes). He does not have to type those.

If something is unavoidable on WHITE01 (for example, only he can allow a firewall prompt, or start a process after a reboot when no worker session is open), ask **one short step**, in plain words, with a shortcut already made. Do not paste a recipe of cargo or systemd commands into the chat for him to retype.

UNKNOWN: whether the first local tests may use plain HTTP on `127.0.0.1` only, or must be HTTPS as TEST-PLAN.md writes. Default: follow the plan (HTTPS). If localhost TLS blocks the first run, the pack or the builder says so and does not silently switch.

---

## 10. Checker-1 prompt (paste as one block)

```
Builder: Checker-1. This is Prima, Matthew's chief engineer.

This is a packer pass under t676u, not a code-building pass, and not a check pass. You design and build the 05.01 pack draft only, now. You do not write the sign-in service. You do not check these packs. You do not issue the pack, you do not create a branch, and you do not start a Grok builder. You do not draft 05.02 or 05.03 yet. Prima reviews, then wf issues, one pack at a time.

Matthew (t723u, Mon Nov 30, 2026, 4:11 PM EST): the sign-in service must be built and tested on his computer first, before he buys the whc.ca VPS.

Matthew (t724u, 4:18 PM EST): "No you build it with the groks If you need to setup a branch of work for this that is file. If you need to build packs use checker. But you take it's ideas and have groks build it. Claude doesn't get to write our code. It can't be trusted."

Your issue rules (relayed by Matthew at t725u, 4:42 PM EST; approved by Matthew 👍 at 4:43 PM EST; adopted for the 0427 packs) are:

Issue one pack at a time. 05.01 first, from the prima/build tip you name. 05.02 and 05.03 wait for the previous close, then you retarget start and the git diff --exit-code SHA. You name --branch. You name the T4/T7 scratch ref in the 05.02 issue note (not in this 05.01 draft). A checker who did not build the pack runs the tests. You do not build the service and you do not check these packs.

No branch was created. No pack was issued. No sign-in code was written by Checker-1 or by Claude. Keep that true in this pass.

Claude's Phase 1 design is input ideas only, not law, and not a spec Claude implements. Grok-3, Grok-4, and Grok-5 build the issued packs. You pack for them.

Read this work order end to end:
https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/workorders/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md

MVP (also in the work order §3; 05.01 covers the foundation slice in §8)
- Register and revoke a slot (Prima may do both in this test pass, Q4 ruling).
- Punch in and punch out (pause or stop). Punch-out is not a return. A builder can stop without a return.
- Card states for this pack: assigned, working, paused or stopped (return reported and ready for check wait for 05.03).
- SQLite WAL. No GitHub write key on the process. No secrets in records.
- The service never writes wf. wf stays authority.
- Same Rust binary, runnable on Matthew's Windows PC and on the Linux box, later deployable to a WHC Ubuntu VPS. Do not deploy or buy anything.

Linking material (read these; treat Phase 1 files as input ideas)
- Design: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/DESIGN.md
- Test plan (T1–T11): https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/TEST-PLAN.md
- Research: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RESEARCH.md
- Questions: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/QUESTIONS.md
- Phase 1 return: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RETURN.md
- Prime review: https://github.com/Amalgamour/Workshop/blob/bf01be6d7335baa688d00c4bd3a8350facd2b53e/docs/checks/SIGNIN-PHASE1-PRIME-REVIEW.md
- Rulings (Card 1, shop board, Q1 host, Q5 wording, Card 2 still open): https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/SIGNIN-PHASE1-RULINGS.md
- Codex's five t709u points: punch-out vs return and the card states; two assigners, warn vs refuse, check+reserve one operation, stale clock never releases a wf claim; reported vs verified fields, revoke, no secrets; complete handoff with delay, duplicates, mismatch, and retry rules; RETURN.md cites base and branch only, SHA in the reply.
- Catch 66: on 0707.05.05 a full-suite wrapper ended with echo, exited 0, and hid cargo's failure (wf 127 passed, 6 failed). The 05.01 pack must tell the builder to capture cargo's own exit and paste it beside the names. Linux decides on a disagreement (catch 16).
- Roster, so you do not overlap held work: 0404.05.06 held for Grok-3; 0423.05.08 held for Grok-4; 0408.05.05 queued for Grok-5 after P3; Grok-5's 0424.05.02 (P3) is open. https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md

What to think about, for this 05.01 draft only
- Confirm a work page. Prima's default is 90.50.10.0427, title sign-in, because 0424–0426 are already named or in use, and 0498/0499 are not job slots for this. Confirm 0427 is unused. Stop if it is not. Slot-page bands stay open (Q3). This page is only the wf work page for the build.
- Draft 05.01 only: foundation (crate, SQLite WAL, register/revoke, punch in/out, states assigned / working / paused / stopped, no secrets, local start notes). Proposed builder: Grok-3. Proposed tests to make runnable: T8 (as far as punch-in fields), T9, T10 (process restart). Proposed grant: crates/signin/ and docs/spec/drafts/signin-local/. Do not grant wf src/ or the held follow-on files.
- Name the origin/prima/build tip the pack starts from (fetch and read the tip; write the full SHA). Name --branch (a name only, for example grok3/signin-0427-05-01-2026-11-30). Do not create that branch.
- Note, but do not draft, that 05.02 and 05.03 wait for the previous close; after each close you will retarget start and the git diff --exit-code SHA, name --branch, and (for 05.02 only) name the T4/T7 scratch ref in the issue note.
- Name the independent test checker for 05.01. Prima's default is Grok-4 (work order §8.4). You do not check this pack. The builder does not check this pack.
- If a Phase 1 idea conflicts with a ruling or an axiom, name it in the pack. Do not silently make it law. Q5 is the rulings wording (builders see their own paths, not everyone else's), not Claude's original Q5-B. Card 2 Q2, Q3, Q9 stay assumed defaults A until Matthew answers.
- Shop-board GUI is not this MVP. The service must still expose the live card state the board will later read.
- RETURN.md for the builder pack cites base and branch only. The tip SHA goes in the builder's reply.
- Workers, not Matthew, run setup. The pack should leave start notes a worker can run.
- Do not create branches, issue packs, spend, or stand up a host.

What to hand back
- The 05.01 pack draft for Prima to review: page, pass, grant, builder, the prima/build start tip, --branch as a name only, done-when, named test checker, and what to think about. A why for any change from §8.
- Confirmation that no branch was created, no pack was issued, and no sign-in code was written by you or by Claude.
```

---

## 11. Status

| When (EST) | Who | What |
|---|---|---|
| Mon Nov 30, 2026, 4:11 PM | Matthew (t723u) | The sign-in service must be built and tested on his computer before he buys the whc.ca VPS. |
| Mon Nov 30, 2026, 4:12 PM | Prima | Wrote the first version of this work order, with Claude as the default builder. That was a mistake (catch 68). |
| Mon Nov 30, 2026, 4:18 PM | Matthew (t724u) | Claude does not write our code and cannot be trusted. Phase 1 design is input ideas only. Grok-3, Grok-4, and Grok-5 build it. If packs are needed, use Checker-1. Prima may set up a work branch. |
| Mon Nov 30, 2026, 4:19 PM | Prima | Revised this page: Grok builders via wf-issued packs; Checker-1 packer prompt; proposed page 90.50.10.0427 and a three-pack split. No branch created, no pack issued. |
| Mon Nov 30, 2026, 4:42 PM | Checker-1, relayed by Matthew (t725u) | Proposed issue rules: one pack at a time; 05.01 first from the prima/build tip she names; 05.02 and 05.03 wait for the previous close, then she retargets start and the git diff --exit-code SHA; she names --branch; she names the T4/T7 scratch ref in the 05.02 issue note; a checker who did not build the pack runs the tests; Checker-1 does not build the service and does not check these packs. No branch created, no pack issued, no sign-in code written by Checker-1 or Claude. This is Checker-1's proposal, not a Matthew-authored ruling. |
| Mon Nov 30, 2026, 4:43 PM | Matthew (👍) | Approved those issue rules. They will be used unless he says otherwise. |
| Mon Nov 30, 2026, 4:44 PM | Prima | Recorded the approved issue rules as adopted for the 0427 packs. Updated the §10 prompt to 05.01 only. Proposed independent test checkers in §8.4 (Grok-4 for 05.01 and 05.03, Grok-3 for 05.02). No branch created, no pack issued. |

After Matthew's review of this revision: he pastes §10, or says 👍 on the packer prompt, and Checker-1 drafts 05.01 only. Prima reviews and issues it. Grok-3 builds (default). Grok-4 runs the tests (default). Only after 05.01 closes do 05.02 and 05.03 get retargeted.
