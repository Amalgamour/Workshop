# How the workflow actually works (today, not the plan)

Written by Prima (chief engineer) on Tue Dec 1, 2026, from the repo and from the wf source at pin `3a88c649`. Every claim cites a file. Where I could not confirm something, I say so.

**Read this first:** there are TWO systems, and they are not joined yet.

1. **wf** is the workflow tool. It runs today. It keeps one page per piece of work, issues packs, takes returns, runs checks, and records sign-off. It is its own small Rust program. Its source is NOT on `prima/build`. It is on the `workflow` branch of the same GitHub repo (`Amalgamour/Workshop`), and the version everyone runs is pinned at commit `3a88c649`. Copies of its README, help text and templates are in `04-workflow-sources/wf-tool-at-pin-3a88c649/`.
2. **The Workshop stack** (on `prima/build`) is the Rust core, the compute, the page reader, the kernel books and the Next.js reader. See `crates/seqaddr-core`, `crates/compute`, `crates/seqpage`, `kernel/`, `books/`, `app/`.

The v17 design overview (`02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`) is the plan to join them: one front door, one guardian, one clerk that writes. **It is not built.** Until the clerk takes over claim and return, wf on GitHub is the authority (`README.md`, `02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`).

---

## 1. The people and models

| Who | What they do in the workflow | Source |
|---|---|---|
| **Matthew** | The Director. Person. Holds all authority (axiom 1). Gives grants, answers questions, and rules. | `01-axioms/Axioms.md`, `02-design/rulings/DIRECTOR-RULINGS.md` |
| **Prima** | Chief engineer and Prime (team lead) on pages. Plans each pass, issues packs, signs off, closes, publishes. | `04-workflow-sources/wf-tool-at-pin-3a88c649/wf-README.md` ("Who does what") |
| **Builders** | Grok-3, Grok-4 and Grok-5 are Grok builders. Grok-1 and Grok-2 are Codex's. A builder does one pass of work. | `05-status/BUILDER-BOARD.md` |
| **Checker** | Checks a returned pass. It is never the builder. Checker-1 is a Grok model that also drafts packs. | `wf-README.md`; `src/cmd.rs:1010` at the pin |
| **Observer** | Watches Prime for drift. A working path, not a ruling. | `wf-README.md` ("Checker and observer are working paths (T7, T8)") |
| **Claude** | Design only. Writes design drawings. Never writes code (t724u). | `02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` |

## 2. A page, its faces, and its counters

- A **page** is one unit of work. wf pages are folders `pages/<address>/` with a hash-chained log `log.jsonl`. **The log is the only truth.** Every other file on the page is a *view* printed from the log. People never edit views. If someone does, wf refuses to run until `wf verify <page> --fix` reprints them. (`wf-README.md`, "The picture"; `src/lib.rs` at the pin: the `edited` check before any write.)
- Page addresses look like `90.50.10.0404`: desk 90, shelf 50, book 10, page `0404`. A page number reads as `NDNN`; the second digit is the **band** (`0400` = dev band, `0700` = lab band). (`02-design/background/seqAddr.md` §6.1; `§11` for the lab band.)
- **Faces.** wf knows exactly nine faces, `00` to `08` (`src/page.rs:8`). What each one is, as wf prints it (`src/render.rs`, the `views` function):

| Face | wf name | Who writes it in wf |
|---|---|---|
| 00 | stamp / registry root | printed by wf; nobody writes it (`src/cmd.rs:256`) |
| 01 | agents card (the page's goal and rules) | Prime replaces it |
| 02 | pseudo code | Prime replaces it |
| 03 | menu | printed by wf |
| 04 | dev space: sections `goals`, `decisions` (Prime) and `responses` (person) | append only, by those roles (`src/cmd.rs:251-256`) |
| 05 | work: the passes. Printed from the log | nobody writes it by hand |
| 06 | prime notes | Prime appends |
| 07 | labs | **"Labs are not built in wf v0"** (`src/render.rs`) |
| 08 | connections | Prime replaces |

- The design-side meaning of the faces (D24 in `02-design/rulings/DECISIONS-INDEX.md`): 01 law, 02 schema, 03 operate, 04 user why, 05 tasks, 06 notes, 07 reserved, 08 map. Face **09** is the page log (R28 in `DIRECTOR-RULINGS.md`). **wf has no face 09.** It keeps the log in `log.jsonl`. That is a difference between the design and the tool.
- **Counters.** Face 05 is a *counted* face. Each pass is `05.NN`, from `05.01` to `05.98` (the wf README cites R9 for this; `05.99` is not a valid pass). Face 06 notes also count (`06.NN`). In the design, a counter's tail says its state: draft, pack, open, return, review, and bare = closed. (`02-design/background/seqAddr.md` §4 and §5.7.)
- **Seating (R2, R20, R22 to R24).** Seating a face means promoting it from draft to its lasting form, after a hostile trial by a *different view* (axiom 9). During this build, R2 lets a face be seated without Matthew's review. A fresh session of the same model counts as a different view (R20). The seated 05 is the *best version of the page's pack*. The 05 counter keeps climbing; a better pack is seated as an update, never as a rewrite (R23, R24, axiom 6). Seating is done by the kernel builder and checker (`kernel/MAP.md`, `docs/trial/`), **not by wf.** wf does not seat.

## 3. The loop, one pass at a time

This is the order wf enforces. The README states the rule: "entry 1 is the only init; ... draft, pack, claim, return, check, signoff, close" and a log that breaks the order is *unreadable* (`wf-README.md`, the long paragraph after the command table).

1. **Prime reads** faces 04 and 06 and the last closed pass, and writes a note on 06.
2. **`wf draft <page> --file pack.txt`** (Prime). Prime writes the plan. wf *pins* what Prime read (hash of face 04, face 06 and the last closed 05, plus the axioms and design file hashes).
3. **`wf pack <page> <NN>`** (Prime, or a *pack-delegate*). wf checks the plan, then **prints the pack files** from wf's own templates: `PACK.md`, `PROMPT.md`, `AGENTS.md`, `BUILDER-PROMPT.md`, `RETURN-TEMPLATE.md` under `pages/<page>/05.NN/`. Each file says "Printed by wf from templates/pack.txt. Do not edit." See `04-workflow-sources/example-issued-pack/`.
   - **Correction to the usual shorthand:** the templates are inside wf (the `templates/` folder in the wf source, versions v1, v3, v4, v5 chosen per pack). The `packs` branch holds the **issued** packs (`pages/<page>/05.NN/*`) that wf published, not the templates themselves.
4. **`wf publish-pack <page> [<NN>]`** (Prime). wf commits `pages/<page>` by path and pushes to the `packs` branch (`src/cmd.rs`, `publish_pack`). It refuses unless the run folder is on `packs`, and never force-pushes. Builders read their pack from there.
5. **`wf claim <page> <NN>`** (builder). First claim wins (`src/cmd.rs`, `claim`). A pass may not be claimed while the page is halted or the pass withdrawn.
6. **The builder works** on its own branch, in the files named under `may touch`. It fills the return file `RETURN-TEMPLATE.md` and commits it under `.workshop/returns/`.
7. **`wf return <page> <NN> --branch B --commit SHA --file PATH`** (the claim holder). wf checks the return file's shape (and in the why-first form, §4) and that only allowed files changed. `--push` merges the commit into the shared `returns` branch for it (`wf-help-text.txt`). `wf intake` (Prima) takes new log entries from `returns` into the run folder, only when the local log is an exact prefix.
8. **`wf check <page> <NN>`** (a checker). wf makes a throwaway worktree at the returned commit, runs the pack's `checks:` commands there, compares changed files to `may touch`, and records pass or fail. The rule: *the builder may not check its own work* (`src/cmd.rs:1010`). A failed check can be re-checked; a passed one cannot.
9. **`wf signoff <page> <NN> --outcome passed|failed|blocked|needs-authority`** (**Prime only**, `src/cmd.rs`, `signoff` calls `must_be(p, who, "prime")`).
10. **`wf close <page> <NN>`**. wf writes the close record (outcome, hashes, checker, signer, check summary). It refuses unless Prime signed off, and refuses to close "passed" if face 01 changed after the signoff.
11. If the builder is stuck it goes up to Prime (`wf elevate`). If Prime is stuck it goes up to the person (`wf elevate --to person`, `wf answer`).

### Other commands that really exist (from the help text, `src/lib.rs` HELP at the pin)

`init-page`, `set-prime`, `set-pack-delegate`, `grant`, `face-write`, `draft`, `pack`, `claim`, `withdraw`, `return`, `check` (with `--dry-run`), `signoff`, `close`, `elevate`, `answer`, `halt`, `resume`, `lockout`, `try-out`, `release`, `status`, `observe`, `verify`, `publish-pack`, `intake`, `board`, `help`. The full text is in `04-workflow-sources/wf-tool-at-pin-3a88c649/wf-help-text.txt`.

- **`wf board`** is read-only. It prints the work-order board (Draft, Ready, Working, Waiting check, Checked, Closed) from the log only. See `04-workflow-sources/WF-BOARD.md`.
- **Every writing command needs `--as <name>`** (or `WF_AS`).

## 4. Why-first tasks and decline reports

Template version 5 (`templates-v5/`, `src/why_first.rs`) makes each job in a pack carry a *why before the work*. A job block has four lines: `why:`, `status:`, `did:`, `issues:`.

- Allowed statuses: `done`, `partly-done`, `declined`, `need`, `blocked` (`src/why_first.rs`, `STATUSES`).
- A builder **may decline** a bad or incomplete task. It writes the decline in `did` and `issues`. It does not mark it done.
- A return with a missing why is **refused at return**. wf checks the *shape*, not whether the why is true; "a fake why is for the checker to judge" (`templates-v5/prompt.txt`).
- A declined or partly-done job defaults to *carried* even on a passed outcome; passed sign-off of such a job needs named cards and a note (`src/cmd.rs`, `signoff`; tests in `tests/page_why_first.rs`).
- A Prime override of a decline (`override_decline`) is **not seated**: the log kind does not exist yet, so wf refuses it (`src/cmd.rs`, `override_decline`).
- Why this exists: axiom 4 (Why) and axiom 5 (Frame). See `01-axioms/Axioms.md`.

## 5. Branches and safety rules

- **`prima/build`** is where Prima commits docs, the Workshop stack and plans. Prima never merges into `main` and never force-pushes.
- **`workflow`** holds the wf tool source. **`packs`** holds issued packs and their logs. **`returns`** is the one shared branch for builder returns. Each builder works on its own branch such as `grok3/<task>-<date>`; Checker-1 uses `checker1/...`; Claude's design drawings go on `claude-build/...`.
- **Pinning.** Everyone runs a *copy* of the wf binary built from one commit (`3a88c649`), so builders cannot change the tool they are run by (`wf-README.md`, "Set it up"). Builders use their own `CARGO_TARGET_DIR`.
- **Stage by path.** Commits stage files by explicit path, never `git add -A`.
- **One writer per page.** wf takes a `.wf-lock` file per write (`src/lib.rs`, `Lock`).
- **Lockout / release** (`wf lockout`, `wf release`): one worker may hold a lock on face 01, 04 or 05 (`src/cmd.rs:607`, `src/page.rs:182`). `claim`, `check`, `signoff`, `close`, `pack` all refuse while someone else holds the face 05 lock. A lockout left held blocks the page. This happened on 0424 (Grok-5, entry 26). Only Prime *or the person* may override a held lock, and the override needs the book Prime page `90.50.10.0000`, which does not exist yet. Prima typed it as Matthew's proxy (`05-status/BUILDER-BOARD.md`, "Events today").
- **No secrets in the repo.** Tokens, keys and passwords are never committed. The reader-app token stays in the browser; the compute reads tokens from a gitignored `books/.identities` file (`crates/compute/src/identity.rs`).

## 6. What is built vs design vs scaffolding

| Piece | Status | Evidence |
|---|---|---|
| wf (pack, claim, return, check, signoff, close, board, lockout, why-first, pack-delegate, intake, publish-pack) | **Built and in daily use**, pinned `3a88c649` | `wf-README.md`, `wf-help-text.txt`; test counts in `05-STATUS.md` |
| seqaddr-core, compute (one-writer HTTP service, delivery ids, token identity), seqpage, ask, Next.js reader, kernel books | **Built**, tested | `README.md`; `05-STATUS.md` (431 tests pass on `f01eff6f`) |
| Seating (R2 trial, kernel builder) | **Built for the kernel books**, partly applied | `kernel/MAP.md`, `docs/trial/` |
| v17 core design: guardian, clerk, template book, 7 pack states, registry on face 00 + band NN00, sign-in / punch clock | **Design only. Not seated.** No guardian, clerk or sign-in code exists on `prima/build` | `02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` |
| Template book `00.00.02` ("templates") | **Design only** | v17 design |
| Per-builder key and cloud sign-in | **Design only.** Order is fixed by Matthew's 12:58 PM CST ruling: thin per-builder key first, cloud sign-in off until it exists | `02-design/rulings/SIGNIN-PHASE1-RULINGS.md` |
| Sign-in phase 2 packs (0427.05.01 to .03) | **Scaffolding**: drafted/queued, not issued or built when the last board was written (Nov 30 5:32 PM EST) | `05-status/BUILDER-BOARD.md` |
| Labs face 07 in wf | Not built in wf v0 | `src/render.rs` |
| Shop board / WMS from the sign-in design | Design only | `SIGNIN-PHASE1-RULINGS.md` §2 |

## 7. Honest gaps (things a reviewer should push on)

Each is something I could confirm from source or docs. None is a ruling; I am flagging, not deciding.

1. **"Close and publish-pack are Prime-only" is not enforced by code at the pin.** In `src/lib.rs:219` and `:244`, `publish-pack` and `close` only refuse a *pack-delegate* (`src/pack_delegate.rs:32`). `close` itself (`src/cmd.rs`, `close`) requires that Prime *signed off*, but does not check that the person running `close` is Prime. Any named actor who is not a delegate could run it. A pack to fix this (0423.05.08, new `tests/page_close_who.rs`) was issued but not claimed when the board was last written (`05-status/BUILDER-BOARD.md`). Matthew's ruling says Prime-only; the tool is behind it.
2. **Names are not proven.** wf trusts `--as <name>`. The README admits the log "does not prove who wrote the log; see the known gaps" (`wf-README.md`). The sign-in design (per-builder key, guardian, clerk) exists to close this. It is not built.
3. **"Checker" is not an enforced role.** The only code rule is "not the builder" (`src/cmd.rs:1010`). Anyone else can check.
4. **Face 09 and the registry rules are design, not wf.** R19, R25, R28, R30, R32, R34, R36 describe face 00 locked/open fields, `00.counter`, face 09 log and frozen registered pages. wf has none of them. They live in the kernel and `seqpage` side (`crates/seqpage/src/face00.rs`) only in part. I did not audit how much.
5. **Two addressing worlds.** wf pages are folders and a `log.jsonl`. SeqAddr pages are `.seq` / book lines. The v17 design says the clerk will take over claim and return. No migration plan is written beyond v17.
6. **Locks can strand a page.** A held face-05 lockout blocked 0424 until Matthew's override was typed by proxy. The Prime page `90.50.10.0000` that would let Prime clear it does not exist (`BUILDER-BOARD.md` "Queued plans" item 5).
7. **Stale pack target.** Pack `0418.05.01` still targets `prima/build` and an old folder; it should be withdrawn and repacked (`BUILDER-BOARD.md`).
8. **The v17 text lags some rulings.** `02-design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` lists nine leftover wordings. Recorded rulings win.
9. **The `override-decline` log kind is not seated** (`src/cmd.rs`, `override_decline`), so Prime cannot yet override a decline.
10. **wf's own test count was not reproducible cleanly in a fresh box.** See `05-STATUS.md`.
11. **The <10 ms retrieval goal is not written in any repo doc I searched.** The nearest evidence is a measured lookup prototype in `02-design/background/SEQ-FILE-PLAN-TEST.md` (pyramid lookup about 0.03 ms to 0.01 ms for a seek) and `SEQ-PROTO-RESULTS.md`. Nothing measures the compute's HTTP path against a 10 ms goal. (This is why the Gemini prompt asks about it.)
