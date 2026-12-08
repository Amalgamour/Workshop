# WM demo 01: the smallest Workshop Manager Matthew can open and click

state: PROPOSAL. A design for a demo build. Not law. Not seated. No pass is opened or closed by this file.
written: Tue Dec 8, 2026, about 10:50 AM CST (11:50 AM EST), by Prima (Lead/Prime), from Matthew's t785u (relayed by the parent session).
for: Matthew (to read and try), and a Grok Build cloud agent (to build it).
repo: Amalgamour/Workshop. Build branch: `gbtest/wm-demo-01` (test branch, never merged).
work order that runs it: `docs/plan/workorders/WO-GROK-BUILD-TEST-01-2026-12-08.md`.

Plain words. Short lines. Times are CST, with EST beside them.

---

## 1. Why this demo exists

Matthew has never had a working piece he can open and review himself (t785u).
He wants the smallest working slice of the Workshop Manager (WM) that he can click through.
Then he improves it over review rounds, the way Hemi Wars was improved by play-tests.

His own picture of the WM (t541u): "a gui I can sit at and use with models being able to see and use the Workshop manager. With pages as the cars and 05 as the workorders on them."

So: **pages are the cars. 05 passes are the work orders.**

This demo is also the real test of Grok Build (WO-GROK-BUILD-TEST-01, test B).

## 2. Sources read, and what each gave this design

Rule used: a decision already made wins over a draft, over v17 wording, and over this file. Conflicts are listed in section 3. They are flagged, not settled.

| Source | What it gave the WM |
|---|---|
| Hemi Wars report, `space/reports/WORKSHOP-MODEL-REPORT-FOR-PRIMA.md` at `7b209541` (and our findings file `docs/plan/HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md`, D130) | The review-round habit. Eight lessons, see section 9. Biggest one: the person watching the board lags the worker, so show claim, return, commit and check evidence in one place, and tell "progress" apart from "return filed". |
| v17 overview (`docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`, full text `core-design-v17.txt`), adopted t767u, not to be edited | The "work-order view": face 01 goals and MVP, face 04 why, face 05 counter 05.01, 05.02 and up. Watch the checks run, see what is on each face, see every earlier pass. Built from the log, so it cannot show what the record does not hold. wf stays the clerk (CD-D4). |
| CD-D11 to CD-D58, confirmed D144; `docs/plan/V17-RULINGS-TO-CONFIRM-2026-12-07.md` | CD-D39 (pass counter), CD-D9 (runs are entries on the pass log), CD-D42 (cite a page by number and title), CD-D43/D44/D51 (who sees what, honor system for now), CD-D52/D53 (face 00 is the registry), CD-D55 (close and publish stay Prime-only in wf). |
| Stage 1 goals G1-G7, D131 (`docs/plan/STAGE-1-GOALS-AND-ASSESSMENT-2026-12-07.md`) | G3 (board shows holder, step, next) and G5 (read-only work-order view, built only from the log, nothing in it can write) are the two goals this demo shows. |
| DECISIONS-INDEX D131-D152 | D131 goals. D139/D143/D145 sign-in is local and unsecured first. D146 punch clock states. D150 Codex-2 owns the clock design. D151 pin at `1034432b`. D152 labels "claimed by" and "lock held by". D136 speed is later. |
| seqAddr (`docs/spec/seqAddr.md`), face 00 (`docs/spec/face00.md`) | Address `DD.SS.BB.PPPP.FF.NN`. Page is the 4-digit part. Faces 00-08. Counter 05.NN. Tails: `draft`, `pack`, `open`, `return`, `review`; bare means closed. Desk 10 is user space. Short form is for users. |
| wf at the live pin, `workflow` tip `1034432b` (`src/page.rs`, `src/board.rs`, `src/status.rs`), run by Prima on Dec 8 | The exact rules for step and next, and a live `wf board` over 22 pages. The WM copies these rules, and the test compares to wf's own output. |
| Book board 0424, D152 | Column words: Draft, Ready, Working, Waiting check, Checked, Closed. Row fields: claimed by, lock held by, step, next. |
| `docs/plan/workorders/WO-PUNCH-CLOCK-01-2026-12-08.md` (Codex-2's track, D146-D150) | States: off clock, on clock (standby), on clock (working). Who, and what is done and not done. Local only. Clock never writes wf. Three status lines per pass: worker stopped, return filed, checker accepted. |
| `docs/plan/BUILDER-BOARD.md` (hand-written, last Nov 30) and `WORKER-ROSTER.md` | The builder list and who is on what. Both are hand-written and stale. The WM builds the same view from the log instead. |
| MVP-GOAL-PROPOSAL.md (t541u answers) | "GUI Workshop manager is the long-term direction, not MVP." Now overtaken by t785u. See conflict C1. |

## 3. Conflicts found (flagged, not resolved)

Matthew rules on each. The default in the last column is what this design does until he does.

| # | Conflict | The two sides | What this design does meanwhile |
|---|---|---|---|
| C1 | When does a GUI Workshop manager start? | Stage 1 doc and MVP-GOAL say it is a later stage and "not MVP". Matthew's t785u asks for the smallest working slice now. | Build the demo now, as a read-only viewer. It is not in the G1-G7 done tests. The newest word from Matthew wins. A note on the Stage 1 doc is his to approve. |
| C2 | Who designs the punch clock | D150 says Codex-2 owns the clock design so Prima does not spend usage on it. This demo has a "who is working" screen. | The screen only shows (a) real claims from the wf log and (b) a clearly marked SAMPLE clock file. It does not design or build the clock server. Codex-2's WO decides the real shape. |
| C3 | "Nothing in the view can write" (G5) vs a way for Matthew to leave feedback | G5 says the work-order view cannot write. The review loop needs notes. | Notes go to the WM's own file (`apps/wm-demo/wm-notes/notes.jsonl`). The WM never writes under the data folder or to wf. Matthew rules if even that is unwanted. |
| C4 | Cloud sign-in | CD-D58 in v17 says cloud Groks must be able to sign in. D143/D145 say local only for now. | Local only. D143/D145 win. No sign-in server here. |
| C5 | Sign-in and access levels | CD-D44/D51: levels, workers see one book. D139: sign-in unsecured first. | One name picker, no password, marked "not secured". Stored in the browser. Only Matthew's view is built. Levels are deferred. |
| C6 | Who sees full addresses | CD-D42/D43: cite by page number and title; ordinary users never see addresses. Matthew is the Director. | Show "page 0424 book-board" large. Show the full address small, in a tooltip and the detail view. Matthew may say hide it. |
| C7 | Label `holder` vs "claimed by" | `wf board` at `1034432b` still prints `holder` (the relabel is a later Codex-2 pass, D152). | The WM uses D152 words. The golden file from wf says `holder`. The test maps `holder` to "claimed by" and says so. |
| C8 | Face 09 | v17/R28: page log is face 09. wf knows faces 00-08 only. | The WM shows "Page log" as its own tab, not "face 09". |
| C9 | Where the data comes from | The `returns` branch log lags `packs` (0424: returns ends at entry 22, packs at 40). | Snapshot from `packs` at `7346621b` (the log wf publishes). Labelled with its commit. |
| C10 | Usage | Keep Grok Bot under 30% of the weekly meter. The demo is a builder job. | Prima writes the design and prompt only. The cloud agent builds. Matthew reads the meter before and after. |

## 4. What the space looks like

One local web page. Left rail with five screens. A strip across the top that always says where the data comes from.

```
+----------------------------------------------------------------------------------+
| WORKSHOP MANAGER  demo 01   [ REAL DATA: packs 7346621b, Dec 8 2026 ]   Who: [Matthew v] (not secured) |
+------------+---------------------------------------------------------------------+
| 1 Board    |  BOOK BOARD  90.50.10   22 pages    (read only)                     |
| 2 Page     |  page  title            step     claimed by  lock held by  next     |
| 3 Work     |  0404  returns state..  Ready    nobody      none          a builder claims it   |
|   order    |  0423  one-worker       Ready    nobody      none          a builder claims it   |
| 4 Who is   |  0424  book-board       none     nobody      none          Prime writes a 06 note |
|   working  |  ...                                                                |
| 5 Review   |  counts: Draft 0 | Ready 1 | Working 0 | Waiting check 0 | Checked 0 | Closed 5 |
|   notes    |  [click a row to open its page]                                     |
+------------+---------------------------------------------------------------------+
```

```
PAGE (the car)                                  WORK ORDER (the pass)
+------------------------------------+          +-------------------------------------------+
| 0424  book-board        [live]     |          | 0424 . pass 05.02      CLOSED passed      |
| person matthew  prime prima        |          | claimed by Grok-5    lock held by none    |
| may touch: src/board.rs, ...       |          | steps: Ready > Working > Waiting check    |
| faces: 00 01 02 03 04 05 06 07 08  |          |        > Checked > [Closed]               |
|  (filled ones are links)           |          | runs (from the log, oldest first):        |
| passes:                            |          |  #24 claim   Grok-5                       |
|  05.01 withdrawn                   |          |  #27 return  Grok-5  (branch, commit)     |
|  05.02 closed passed  ->           |          |  #31 check   prima-check  pass            |
| page log (tab)                     |          |  #38 signoff prima  passed                |
+------------------------------------+          |  #39 close   prima                        |
                                                | evidence: commit 1034432b, return file    |
                                                | earlier passes: 05.01 withdrawn           |
                                                | connected pages: from face 08 and PACK.md |
                                                | pack text (PACK.md) [open]                |
                                                +-------------------------------------------+
```

```
WHO IS WORKING                                      REVIEW NOTES
+---------------------------------------------+     +----------------------------------------+
| Real, from the wf log                       |     | Round 1.  Screen: [Board v]            |
|  Grok-5   claimed 0408.05.05 (Ready, none)  |     | This is [keep|change|missing|wrong v]  |
| SAMPLE clock (the clock is not built yet)   |     | [ text box .......................... ]  |
|  Grok-3   on clock (working)  0427.05.02    |     | [Save note]                            |
|  Grok-4   on clock (standby)                |     | Notes this round: 4   [Download ROUND-01.md] |
|  Grok-5   off clock                         |     +----------------------------------------+
| Done / not done (done = closed in wf only)  |
+---------------------------------------------+
```

### What each screen shows

1. **Board.** One row per page, from `pages/*/log.jsonl`. Columns: page number and title, step, claimed by, lock held by, next, entries, last entry time (CST and EST), and counts per column. Click a row for the page. This is G3 and D152.
2. **Page.** The car. Title, person, prime, grant (may touch), halt if any. A strip of faces 00-08 that shows which exist. Pass list with tail and outcome. A "Page log" tab with every entry, in order.
3. **Work order.** The pass. Steps bar. The runs on the pass in log order (claim, return, check, signoff, close, refused returns, questions), each with entry number, who, time and a plain line. Lock events (lockout and release) show as small grey lines, not as runs. Evidence: branch, commit, return file, pack hash, as the log holds them. Earlier passes. Connected pages found on face 08 and the pack text. The pack text itself. This is G5.
4. **Who is working.** Two blocks that are never mixed. Real: who holds an open pass in wf, from the log. Sample: the on-clock state of each name, from a marked sample file, using Matthew's three words. Plus a done / not done list per pass. "Done" means closed in wf. The WM never marks work done by itself (axiom 1; punch-clock WO section 4).
5. **Review notes.** A small form: round number, screen, kind (keep, change, missing, wrong), text. Saved to the WM's own notes file. Shown back as a list. A button makes `ROUND-NN.md` for Prima.

## 5. First slice, and what waits

### In slice 1 (round 0 build)

- Local server: `node apps/wm-demo/server.js`. Opens at `http://127.0.0.1:4170`. Local address only.
- The five screens above, at the depth described.
- Real data from the snapshot, read-only. Sample data fallback with a loud banner.
- Step, claimed by, lock held by and next derived from the log with wf's own rules (section 6).
- Tests, including a golden test against wf's output.
- A RUN.md Matthew can follow in a minute, and a CLICK-THROUGH.md of ten steps.
- A return report on the branch.

### Deferred (later rounds or later stages)

- Writing anything to wf (claim, return, check, close). wf stays the clerk (CD-D4).
- A real punch clock, sign-in, keys, levels, access rules (D142, D146, D150, CD-D44).
- Hash-chain checking in the WM (wf verify does it). Show "not checked by WM".
- Live refresh from GitHub. Slice 1 reads a folder. A "Refresh" button re-reads the folder.
- Page graph and connection map beyond a plain list.
- The template book view, face 02 checks beside fields (G6).
- Pack building, drafting, publishing.
- Speed work (D136). Record the load time, do not tune it.
- Look and polish. Matthew judges look in rounds. Grok builders are weak at art (Dec 7 assessment).
- Hosting, cloud, anything bought.

## 6. Data the WM reads

### Real data (default)

A folder with the same shape wf publishes on the `packs` branch:

```
<root>/pages/<DD.SS.BB.PPPP>/log.jsonl        the truth (one JSON object per line)
<root>/pages/<page>/00.md ... 08.md           the faces (views printed from the log)
<root>/pages/<page>/05.NN/PACK.md             the pack text for pass NN
```

The branch carries a frozen copy: `apps/wm-demo/data/snapshot-2026-12-08/`, taken from `packs` at `7346621b57c391bc72a77b1552d0e4a6f948005f` (22 pages). Matthew can point the WM at his own clone of `packs` instead: `node apps/wm-demo/server.js --root <folder>`.
The WM only reads. It opens files for reading and never creates, edits or deletes anything under the root.

Log entry shape: `{"actor","data","kind","prev","role","seq","time","time_s"}`. Kinds the log holds today: init, prime, grant, pack-delegate, face, draft, pack, claim, withdraw, return-refused, return, check, signoff, close, elevate, answer, finding, halt, resume, lockout, release.

### How to derive a pass (copy of wf `src/page.rs`, run Dec 8)

| log kind | pass tail afterwards |
|---|---|
| draft | draft |
| pack | pack (Ready) |
| claim | open (Working); claim holder is the actor |
| withdraw | withdrawn (final) |
| return | return (Waiting check) |
| check | review (Checked) |
| signoff | still review; remember the outcome |
| close | closed; outcome from the signoff |

Current pass = the highest-numbered pass whose tail is neither closed nor withdrawn.

- **step** = that pass's tail word, or `none`.
- **claimed by** = that pass's claim actor, or `none`. (wf prints this as `holder`. D152 renames it.)
- **lock held by** = the actor of the newest `lockout` entry whose `seq` is not named by a later `release` entry (`data.lockout` holds the seq it releases); else `none`. Example in the real log: 0424 entry 26 `lockout` by Grok-5 was held until entry 29, a `release` by matthew.
- **next** = by tail:
  - draft: `Prime releases it: wf pack <page> <NN>`
  - pack: `a builder claims it: wf claim <page> <NN>`
  - open: `<claimant> pushes the work, then wf return <page> <NN>`
  - return: `a checker (not the builder) runs wf check <page> <NN>`
  - review with a signoff: `wf close <page> <NN>`
  - review without: `Prime (<prime>) reads the check report, then wf signoff <page> <NN>`
  - no current pass: `Prime writes a 06 note, then wf draft <page>`
  - withdrawn is never current. A halt (no `resume` after it) shows `halted.` first.
- **column counts** = number of passes per tail (draft, pack, open, return, review, closed).

### Golden file (the answer key)

`apps/wm-demo/data/snapshot-2026-12-08/golden/` holds wf's own output on the snapshot: `book-board.txt` and `board-<page>.txt` for 0404, 0408, 0423, 0424. Built with wf from `workflow` `1034432b`. The WM test parses `book-board.txt` and checks, for all 22 pages: entries, step, next, counts, and claimed-by (golden word: `holder`). It does not compare `attention` or `age`, which depend on the clock.

### Sample data (fallback)

`--sample` reads `apps/wm-demo/data/sample/`: three made-up pages that between them hold every tail (draft, pack, open with a lock held, return, review, closed passed, closed failed, withdrawn, and one halted), plus `clock.json`. Every sample page title starts with `SAMPLE`. The banner turns yellow and says SAMPLE DATA. A real page never mixes with a sample one.

`clock.json` shape (a placeholder, not the real clock; Codex-2's WO defines the real one):

```
{"sample": true, "states": [{"name":"Grok-3","state":"on clock (working)","page":"90.50.10.0427","pass":2},
                            {"name":"Grok-4","state":"on clock (standby)"},
                            {"name":"Grok-5","state":"off clock"}]}
```

For the real snapshot, the clock block shows the sample file with a SAMPLE tag. It never claims a real name is on the clock.

## 7. Tech

- **Node, no packages.** Built-in modules only (`node:http`, `node:fs`, `node:path`, `node:test`). No `npm install`, no build step, no cloud.
- One `server.js`. A small `lib/` (read, derive, time). Plain HTML, CSS and a little JavaScript in `public/`. A JSON API under `/api/` that answers GET only.
- Binds to `127.0.0.1` only. Port 4170, `--port` to change.
- Runs on Windows (Matthew's PC) and Linux. No unix-only calls. Paths with `path.join`. Logs may have CRLF.
- Why Node: Hemi Wars ran its Node tests and Edge checks on Matthew's PC, so Node and Edge are there. **Unknown:** the Node version on his PC. The code must work on Node 18 or newer, and `RUN.md` says how to check (`node --version`).
- Why not Rust: wf is Rust, but a UI that Matthew changes every round should have no compile step.
- Files the build may write: `apps/wm-demo/` (all of it), and `reports/gbtest/wm-demo-01/`. Nothing else.
- Files it must not touch: `data/snapshot-2026-12-08/` (frozen input), `.workshop/`, `pages/`, wf `src/`, any other branch.

## 8. Acceptance tests

Each test has an id. The return lists every id as pass, fail or not run, with the proof (a command and its result line).
Tool result and Matthew's verdict are two separate facts (Hemi Wars lesson).

| id | Test | Proof |
|---|---|---|
| AT-01 | `node apps/wm-demo/server.js` prints the URL and listens on `127.0.0.1` only. No install step. | Output line; `--port` works. |
| AT-02 | The top strip names the data: "REAL DATA" with the snapshot commit, or a yellow "SAMPLE DATA". Sample rows say SAMPLE. | Test reads the page. |
| AT-03 | Board shows all 22 pages. For each: entries, step, next, six counts and claimed-by equal the golden file. | `golden.test.js`. |
| AT-04 | The word `holder` appears nowhere in the UI. Labels are "claimed by" and "lock held by". | Test searches `public/` and API text. |
| AT-05 | Sample page with an unreleased lockout shows "lock held by <name>". A released one shows none. | Test on sample data. |
| AT-06 | Page screen for `90.50.10.0424` shows faces 00-08 and passes 05.01 (withdrawn) and 05.02 (closed, passed). | Test or click. |
| AT-07 | Work-order screen for `90.50.10.0424` pass 05.02 shows the runs in log order with entry number, actor, time (CST and EST), and earlier passes. The run count equals the log. | Test compares to `log.jsonl`. |
| AT-08 | Read only. POST, PUT, DELETE to any `/api/` path give 405. Hashes of every file under the snapshot are the same before and after the whole test run. | Test. |
| AT-09 | Who-is-working shows the real claims block and the SAMPLE clock block apart, with the three exact state words. "Done" shows only for passes closed in the log. | Test or click. |
| AT-10 | A page whose log has a broken line shows "unreadable: <reason>" on the board. The WM does not crash. | Fixture test. |
| AT-11 | A review note saves to `apps/wm-demo/wm-notes/notes.jsonl`, shows in the list, and `ROUND-NN.md` downloads. Nothing under `data/` changes. | Test. |
| AT-12 | A log with CRLF line ends reads the same as one with LF. | Fixture test. |
| AT-13 | Every time shown has both labels, for example "10:49 AM CST (11:49 AM EST)", made from the UTC time in the log. | Test. |
| AT-14 | Board load time for 22 pages is printed in the return. Not a pass or fail (D136). | Number. |
| AT-15 | `node --test apps/wm-demo/test` passes. Count recorded. Each test name starts with its AT id. | Result lines. |
| AT-16 | RUN.md and CLICK-THROUGH.md exist. A fresh reader can start the WM from RUN.md alone. | Prima's check reads them cold. |
| AT-17 | The return report is on the branch (section 5 of the prompt) with every commit SHA. | File exists. |

Matthew's own acceptance (not a tool test): he opens it on his PC, follows CLICK-THROUGH.md, and says per screen: keep, change, missing or wrong.

## 9. Hemi Wars lessons, and how this design uses them

| Lesson (report at `7b209541`) | Use here |
|---|---|
| A tool check can pass while the work fails acceptance. | Two facts per round: tests passed, and Matthew's verdict. |
| Pin the full input set. A cold start guessed missing values. | The snapshot, the golden file, the rules table and the sample shape are all in the branch. The agent is told not to guess. If a value is missing it asks in the return, it does not invent. |
| The person watching can be behind the worker. | The Work-order screen puts claim, return, commit, check and close in one place, and separates "return filed" from "checked". |
| Record build time and fidelity separately. | The WO measures run time apart from acceptance. |
| Visual work needs the real surface at the real size. | CLICK-THROUGH asks Matthew to look at it in Edge at a normal window and a narrow one. |
| Trials need a stop line. | Three rounds, then Matthew decides: keep, hold, or redo. |
| Delayed or queued effects need cancel tests. | Not needed in slice 1 (nothing is queued). Noted for when the clock is added. |
| A sealed job needs a way to stop being dispatchable. | The board shows withdrawn passes apart from live ones. |

## 10. The review loop (each round)

1. **Build.** Round 0 is the cloud agent's first build. Later rounds are the same branch, one commit group per round.
2. **Try.** Matthew starts it on his PC (RUN.md) and follows CLICK-THROUGH.md. About ten minutes.
3. **Say.** On each screen he uses Review notes: keep, change, missing or wrong, plus a sentence. He can also type or paste into chat. Plain words are fine.
4. **Collect.** The notes download as `ROUND-NN.md`. Or Prima reads the chat. Prima turns it into the next prompt. Each change has a "why" from his words and a "done when".
5. **Rework.** A builder (cloud agent or Grok builder) does round N+1 on `gbtest/wm-demo-01`. Same security rules. Same acceptance list, plus the new "done when" lines.
6. **Check.** Prima's executor runs the tests and clicks the new items on the box. Result goes beside Matthew's verdict.
7. **Record.** One line per round in the WO: times, usage before and after, tests, acceptance, notes count, rework count.
8. **Decide.** After round 3, Matthew picks keep going, hold, or redo.

The demo never merges. If Matthew likes it, moving it into the real tree is a separate pass with its own pack, through wf (D140: nothing is registered until tested and vetted).

## 11. What I could not confirm

- Node version on Matthew's PC.
- Whether `Refresh` from a live `packs` clone is wanted in slice 1 (deferred).
- That the snapshot is the newest `packs` log on GitHub. It was `7346621b` when fetched about 10:40 AM CST.
- Anything about Grok Build cloud agent limits (run length, usage cost) beyond what the earlier P1 build showed.
- The exact `wf board` words after Codex-2's D152 relabel pass.

Model: Grok Bot (Prima)
