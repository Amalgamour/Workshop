# Work order: Phase 2 — build the sign-in service and test it locally

state: work order. Not a pack. Not law. No builder has been started.
made: Mon Nov 30, 2026, about 4:12 PM EST, by Prima.
source: Matthew, t723u (4:11 PM EST): the sign-in service must be built and tested on his computer before he buys the whc.ca VPS.
lead: Prima. Recommended builder: Claude (who designed Phase 1). A Grok builder is the alternative. Matthew picks.

This page follows the shape of `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (t706u).

---

## 1. Why

Matthew (t723u, 4:11 PM EST):

> Do we have the signup designed and tested? We want it ready for setting up on a service. We should set it up on my computer first. So we can test locally before we go for the purchase of VPS.

Phase 1 is done: research and design only. Claude's branch `claude-build/signin-core-2026-11-30` tip `f5627346aa6d9228938c7112e363685a18ff7267`, from `prima/build` `35cc5d31`. Five files under `docs/spec/drafts/signin/`. Prima's review **PASS** (with notes) at `bf01be6d`. No sign-in service code exists yet. The TEST-PLAN was written, not run.

He has chosen to prep for a WHC self-managed VPS 2G (Q1, t719u–t722u), and will talk with his wife and set up hosting himself later this week. **Nothing is bought yet.** This Phase 2 builds and tests the service **locally** (his Windows PC, and the Linux box), with the same Rust binary later going to that VPS. It does not buy, sign up, or stand up a host.

---

## 2. Goal (Phase 2)

Build the Rust sign-in service from Claude's DESIGN, so it runs locally on Matthew's Windows PC and on the Linux box. The same binary is what we later deploy to the whc.ca VPS (Ubuntu). Prove it with the Phase 1 test plan before any purchase.

The hosted-service idea stays: this local process is the source of **live work-card state** while we test. wf stays the authority for claims, filed returns, checks, and close. A punch-out is not a return. A pushed commit alone is not a filed return. A stale clock record must never release a wf claim by itself (t709u).

---

## 3. MVP

From DESIGN.md and the Phase 1 rulings, the first local build must do all of this:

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

1. **Matthew's go-ahead (done).** t723u, 4:11 PM EST: build and test on his computer first, before the VPS purchase.

2. **This work order (this pass).** Prima writes this page on `prima/build`. No builder is started from this commit.

3. **Matthew reviews, picks the builder, pastes the prompt in §10.**
   Default builder: Claude. Alternative: a Grok builder. See §8.

4. **The builder implements the DESIGN on a new branch.**
   Who: the builder Matthew picks, under Prima.
   How:
   - Read the Phase 1 files at tip `f5627346`, and the rulings, end to end. Do not invent a second design.
   - Branch from current `origin/prima/build`, for example `claude-build/signin-local-2026-11-30` (or `grokN/signin-local-2026-11-30`).
   - Write only under **`crates/signin/`** (proposed default path: the crate has its own `Cargo.toml` and is built by that path, so the workspace `Cargo.toml` need not change) and **`docs/spec/drafts/signin-local/`** (notes and RETURN.md). Do not edit the Phase 1 drafts under `docs/spec/drafts/signin/`. Do not edit wf `src/`, `returns`, `packs`, or other crates.
   - One Rust binary, SQLite WAL, HTTPS + JSON as RESEARCH.md §4 and the TEST-PLAN assume. Endpoint names may follow DESIGN.md §5–§6; the test pass lines do not change if names move.
   - Apply the Phase 1 rulings in §7. For still-open Card 2 questions, use the defaults in §7 until Matthew says otherwise.
   - Set a true git author for the builder (catch 65: the Phase 1 tip was authored Mathias; catch 63: do not leave a test identity on). Push only the granted branch. No force. RETURN.md cites the base commit and branch only. The final SHA and immutable links go in the builder's reply, not inside that file.

5. **The builder proves the binary on both OSes.**
   Build and run on Windows (Matthew's PC, PowerShell 5.1, `curl.exe`) and on the Linux box. TEST-PLAN.md says the full suite runs on both; Linux decides on a disagreement (catch 16). See §6 for a Windows-wrapper risk.

6. **A checker who did not build it runs T1–T11.**
   Axiom 9, and TEST-PLAN.md's opening: the builder of the service must not be its judge. Prima names the checker after the return. Secrets stay in environment variables and are never printed or pasted into a report.

7. **Prima reviews the return**, then Matthew can look at the local board (see §9). The VPS purchase stays his, later this week, only after this local work is in good enough shape to deploy.

---

## 5. Out of scope (Phase 2)

- Buying, signing up for, or standing up the whc.ca VPS, or any other host. No spend. No contact with a vendor from this pass.
- Generating SSH keys, or asking Matthew for a password.
- Editing wf to add the back-link or to refuse a claim without a session (Q8: later packs, refusal only after T1–T11 pass).
- Building the shop-board GUI (later, on the same host).
- Seating the Phase 1 design as law, or opening a live wf page for this service.
- Writing to `returns`, `packs`, or `prima/build` from the service. A test wf page, if T4/T5/T7 need one, lives on a **scratch branch** Prima names (never those three).
- Putting tokens, passwords, or keys in any log, card, view, export, commit, or prompt.
- Starting a builder from this work-order commit.

---

## 6. Acceptance tests

The Phase 1 TEST-PLAN is the test list. It was not run, because nothing was built. Phase 2 is done when a checker who did not build the service has run these against a local host, on Windows and on Linux, and the pass lines hold. Timing numbers in the plan stay **ESTIMATE** until measured.

Sources (immutable):

- Design: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/DESIGN.md
- Test plan: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/TEST-PLAN.md
- Research: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RESEARCH.md
- Questions: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/QUESTIONS.md
- Phase 1 return: https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RETURN.md
- Prime review: https://github.com/Amalgamour/Workshop/blob/bf01be6d7335baa688d00c4bd3a8350facd2b53e/docs/checks/SIGNIN-PHASE1-PRIME-REVIEW.md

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

These were already in the Phase 1 design. The local build must still prove them:

| # | Point | Proved by |
|---|---|---|
| 1 | Punch-out is not a return. Card states as above. A builder can stop without a return. A push is not a filed return. Ready-for-check needs the matching wf return. The board shows the card while evidence is pending. | DESIGN §4–§5; T5, T7 |
| 2 | Two assigners; warn vs refuse; check + reserve one operation; disconnect / stale / restart; stale clock never releases a wf claim. | T2, T3, T4, T10 |
| 3 | Authenticated slot + server time vs client-reported machine / folder / binary hash / git identity, each marked; revoke; no secrets. | T8, T9, T11; DESIGN §3 |
| 4 | Complete handoff, with delay, duplicates, mismatch, and retry rules. | T5 (local form now, full host form later), T6, T7 |
| 5 | RETURN.md cites base and branch only; the final SHA and immutable links stay in the builder's reply. | The Phase 2 RETURN.md |

### Windows-local testing risk (catch 66)

This is a risk for how we run tests on Matthew's PC, not a failure of the (not yet written) sign-in service.

On 0707.05.05, Checker-1's full-suite wrapper ended with `echo`, so the script **exited 0 while cargo had failed** (wf **127 passed, 6 failed**). The six names were listed, but the exit code hid the failure, and the return said the numeric cargo exit was not captured. Catch 66; Prima confirmed in `docs/checks/0707.05.05-PRIME-REVIEW.md` §6.

Phase 2 runs must capture **cargo's own exit** (for example, in cmd: `cargo test ...; echo cargo exit %ERRORLEVEL%`; in sh: `echo cargo exit $?`) and paste that number beside the names. Do not end a wrapper with a bare `echo`. Run on both OSes; Linux decides on a disagreement (catch 16).

---

## 7. Decisions already made, and Card 2 defaults

Full write-up: `docs/checks/SIGNIN-PHASE1-RULINGS.md`. WHC checkout prep (not this pass): `docs/plan/hosting/WHC-VPS-SETUP-PREP.md`.

**Card 1 (Matthew, t717s3210, 3:36 PM EST), plus the later Q1 ruling:**

- **Q1.** Prep for the WHC self-managed VPS 2G (about C$18.99/mo, CAD). He will set it up himself later this week, after talking with his wife. A local home server may come later. DigitalOcean Toronto is the fallback. **Nothing is bought. This Phase 2 is the local build and test that must come first** (t723u).
- **Q7.** A. One writer per page, as a temporary named override of `format.md` §1.2. The later goal stays one compute that runs both.
- **Q4.** For now (testing), Prima may register slots and revoke keys. Later, he authorizes or revokes from the shop board.
- **Q5.** Builders may also see their own paths, machine names, and git emails, not other builders'. (This is the widget-card B he answered, recorded in the rulings. It is not Claude's original QUESTIONS.md B, which was "every signed-in slot sees everything.")
- **Q6.** A. A lead pulls a redacted export. No GitHub write key on the host (or on this local process).
- **Q8.** A. Both later wf packs; claim refusal only after T1–T11 pass. Not in this Phase 2 code.

**Shop board (t718u, 3:39 PM EST).** Customer-management software, run like an auto body shop. A Kanban board of pages and work orders shows the signed-in model, pulled from this sign-in service. For now Prima assigns slot names in prompts. Models punch in and out; each pack becomes a return tied to the slot. Later he authorizes or revokes from the board. The GUI itself is **not** this Phase 2 MVP. This service must still expose the live card state the board will read.

**Card 2 still open (Q2, Q3, Q9).** Until Matthew answers, this build **assumes the Phase 1 defaults** (and says so in the return):

- **Q2 default A:** one name for the slot and `WF_AS`; the match ignores case. Keep wf's current case (for example `Grok-4`). UNKNOWN whether names should be lowercase everywhere (`identity.rs:23-24`).
- **Q3 default A:** leave the band open. Use test addresses on a scratch book, marked draft. Do not pick a hundreds digit.
- **Q9 default A:** short secret-pattern scan (`ghp_`, `github_pat_`, `sk-`, `xai-`, and a private-key block). A match is refused and not stored.

---

## 8. Recommended builder

**Default: Claude**, on Matthew's PC, in a worktree under `D:\Git\claude` (not `D:\Git\claude` itself: catch 13). Branch prefix `claude-build/`.

Why: Claude wrote the DESIGN, RESEARCH, TEST-PLAN, and QUESTIONS. Building from its own design is one reading, not a second invention (axiom 2). The Phase 1 review already passed that design.

**The checker must not be Claude** (axiom 9; TEST-PLAN.md opening). Prima will name a checker after the return.

**Alternative: a Grok builder**, if Claude is occupied. It reads the same design tip `f5627346` and this work order, and uses a `grokN/signin-local-2026-11-30` branch. Same grant, same tests, same RETURN.md rule.

A 👍 on this page means: proceed with Claude as the builder, and with the Card 2 defaults above.

---

## 9. Local run guide (for later, after it is built)

Prima or the assigned workers run setup. **Do not ask Matthew to run commands unless it is unavoidable.**

What workers do:

1. Install what the binary needs (Rust, and a local TLS front if HTTPS on localhost needs one). He should not be asked to install a toolchain.
2. Build the crate: `cargo build --manifest-path crates/signin/Cargo.toml` (or the path the builder actually used).
3. Start the service against a local SQLite file. Leave it running, or leave a start/stop shortcut that a worker uses.
4. Hand him only a **local board URL** (and, if needed, a bookmark or shortcut). He opens it in a browser, the way he would later open the VPS board.
5. For punch-in tests, workers or the builder use `curl` (TEST-PLAN.md already has PowerShell and bash shapes). He does not have to type those.

If something is unavoidable on WHITE01 (for example, only he can allow a firewall prompt, or start a process after a reboot when no worker session is open), ask **one short step**, in plain words, with a shortcut already made. Do not paste a recipe of cargo or systemd commands into the chat for him to retype.

UNKNOWN: whether the first local tests may use plain HTTP on `127.0.0.1` only, or must be HTTPS as TEST-PLAN.md writes. Default: follow the plan (HTTPS). If localhost TLS blocks the first run, the builder says so and does not silently switch.

---

## 10. Builder prompt (paste as one block)

```
Builder: Claude (default; Matthew's PC, worktree under D:\Git\claude, not D:\Git\claude itself — catch 13).
If Matthew picked a Grok builder instead, use that builder's folder and a grokN/signin-local-2026-11-30 branch, and keep every other rule.

This is Prima, Matthew's chief engineer. This is Phase 2: build and test the sign-in service locally. Do not start until this prompt is pasted. Do not buy, sign up for, or stand up a host. Do not spend money. Do not generate SSH keys. Do not contact a vendor. Do not edit wf sources, and do not write wf pages on returns, packs, or prima/build.

Matthew (t723u, Mon Nov 30, 2026, 4:11 PM EST): the sign-in service must be built and tested on his computer first, before he buys the whc.ca VPS. "Do we have the signup designed and tested? We want it ready for setting up on a service. We should set it up on my computer first. So we can test locally before we go for the purchase of VPS."

Phase 1 is design only, already reviewed PASS. Read these end to end before writing code. Do not invent a second design.

Work order (this pass):
https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/workorders/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md

Phase 1 files, tip f5627346aa6d9228938c7112e363685a18ff7267:
https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/DESIGN.md
https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/TEST-PLAN.md
https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RESEARCH.md
https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/QUESTIONS.md
https://github.com/Amalgamour/Workshop/blob/f5627346aa6d9228938c7112e363685a18ff7267/docs/spec/drafts/signin/RETURN.md

Prime review:
https://github.com/Amalgamour/Workshop/blob/bf01be6d7335baa688d00c4bd3a8350facd2b53e/docs/checks/SIGNIN-PHASE1-PRIME-REVIEW.md

Rulings (Card 1, shop board, Q1 host, Card 2 still open):
https://github.com/Amalgamour/Workshop/blob/prima/build/docs/checks/SIGNIN-PHASE1-RULINGS.md

What to build
- A Rust binary from DESIGN.md, runnable on Windows 10/11 (PowerShell 5.1, curl.exe) and on Linux. The same binary is what we later deploy to a WHC Ubuntu VPS. You are not deploying it.
- MVP: register and revoke a slot (Prima may do both in this test pass); punch in and punch out (pause or stop); card states assigned, working, paused or stopped, return reported, ready for check; punch-clock check before assign, warn-first, with check and reserve in one SQLite transaction; SQLite WAL; a redacted export; no GitHub write key; the service never writes wf. wf stays authority. Ready-for-check only on a matching wf return (page, pass, pack hash, branch, commit SHA).
- Punch-out is not a return. A builder can stop without a return. A pushed commit is not a filed return. A stale clock record must never release a wf claim by itself.
- Trust marks: verified, cross-checked, reported, as DESIGN.md §3. Q5 ruling: builders may see their own paths, machine names, and git emails, not other builders'. Matthew and Prima see them all. Do not use Claude's original QUESTIONS.md Q5-B ("every signed-in slot sees everything").
- Q7 is a temporary named override: one writer per page. Q8 wf changes are not this pass. Q2, Q3, Q9 are still open: use defaults A (one slot name, match ignores case; leave the band open; short secret-pattern scan). Say in the return that those three are assumed defaults.
- Shop board GUI is not this pass. Expose the live card state the board will later read.

Branch and files
- From origin/prima/build, branch claude-build/signin-local-2026-11-30 (or grokN/signin-local-2026-11-30).
- Write only under crates/signin/ (proposed path: the crate has its own Cargo.toml and is built by that path) and docs/spec/drafts/signin-local/ (notes and RETURN.md).
- Do not edit docs/spec/drafts/signin/ (Phase 1 drafts). Do not edit wf src/, other crates, returns, or packs.
- Set your git author to the builder, not the machine user (catch 65) and not a leftover test identity (catch 63). Push only this branch. No force.
- RETURN.md cites the base commit and branch only. Put the final SHA and immutable file links in your reply, not in that file.

Tests
- TEST-PLAN.md T1–T11 are the acceptance tests. You may run them while you build. A checker who is not you will rerun them (axiom 9).
- Run on Windows and Linux. Capture cargo's own exit code; do not end a wrapper with a bare echo (catch 66: Checker-1's wrapper exited 0 while cargo had failed, wf 127 passed / 6 failed). Linux decides on a disagreement (catch 16).
- T5 in this phase is the local handoff (service on his PC or the Linux box; the lead opens the local board and the exact return link; no SHA relayed). The full cloud-to-VPS handoff waits until a host exists.
- If T4/T5/T7 need a test wf page, use only a scratch branch Prima has named, never returns, packs, or prima/build. If that branch is not named yet, say so and do not invent a write onto a protected branch.
- Never print or commit a secret. Test keys live in environment variables.

What to hand back
- The branch, the base SHA, and (in the reply only) the tip SHA and immutable links.
- How to start the binary on Windows and on Linux, in a short note a worker can run, not a recipe for Matthew.
- Which T1–T11 you ran, on which OS, with cargo's exit code, and any UNKNOWN or ESTIMATE left.
- Confirmation that no host was stood up and no Phase 1 draft was edited.
```

---

## 11. Status

| When (EST) | Who | What |
|---|---|---|
| Mon Nov 30, 2026, 4:11 PM | Matthew (t723u) | The sign-in service must be built and tested on his computer before he buys the whc.ca VPS. |
| Mon Nov 30, 2026, 4:12 PM | Prima | Wrote this work order. No builder started. Recommended builder: Claude. Card 2 defaults assumed until he answers. |

After Matthew's review: he pastes §10 (or names a Grok builder). Then the builder works, a different checker runs T1–T11, Prima reviews, and only then does the later VPS setup use this binary.
