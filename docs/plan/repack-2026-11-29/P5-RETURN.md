# P5 return — Stage 1 repack and ops kit

## 1. Header

- Pack id: P5
- Branch: `cloud/stage1-repack-kit-2026-11-29`
- Start SHA (origin/prima/build at switch): `24a8485b7dee15feb5b07c0fe7e5dfbd555a36bc`
- Commits pushed on this branch (oldest first):
  - `19bf8eaad96759c38b4274047872b0b5477749a2` — P5 Stage 1 repack kit: withdraw whys, drafts, pin, commands, board, readiness, master directory
  - `03c2f102138317867fa58396f66e6e53e457cbde` — P5 return: Stage 1 repack kit handback
  - `54997ee573c2aa0199f2f8e249b162c3f79b8dd3` — P5 return: record return commit SHA in header
  - `fefdca6152d9167b694bc6454dcfca79446b225d` — P5 return: list all kit and return commits in header
  - `767f84213af357af507d02abbc9d5782baca9ab9` — P5 return: sync header commit list to git log
  - `9bde65ebe61cc4abe00ebaf68bce0cb2ddcc910c` — P5 return: finalize commit list without self-SHA chase
  - `d8e73e04814666343059beaed10ea48f36231b53` — P5 return: simplify header commit list
- plus one more commit that only refreshes this commit list
- Finished: 2026-11-29 about 1:42 PM EST
- Files on this branch:

| File | Link |
| --- | --- |
| WITHDRAW-WHYS.md | https://github.com/Amalgamour/Workshop/blob/cloud/stage1-repack-kit-2026-11-29/docs/plan/repack-2026-11-29/WITHDRAW-WHYS.md |
| 0426-05.02-DRAFT.txt | https://github.com/Amalgamour/Workshop/blob/cloud/stage1-repack-kit-2026-11-29/docs/plan/repack-2026-11-29/0426-05.02-DRAFT.txt |
| 0418-05.02-DRAFT.txt | https://github.com/Amalgamour/Workshop/blob/cloud/stage1-repack-kit-2026-11-29/docs/plan/repack-2026-11-29/0418-05.02-DRAFT.txt |
| 0701-05.05-DRAFT.txt | https://github.com/Amalgamour/Workshop/blob/cloud/stage1-repack-kit-2026-11-29/docs/plan/repack-2026-11-29/0701-05.05-DRAFT.txt |
| PIN-MOVE-CHECKLIST.md | https://github.com/Amalgamour/Workshop/blob/cloud/stage1-repack-kit-2026-11-29/docs/plan/repack-2026-11-29/PIN-MOVE-CHECKLIST.md |
| PRIMA-PROXY-STEPS.md (was DIRECTOR-COMMANDS.md) | https://github.com/Amalgamour/Workshop/blob/cloud/stage1-repack-kit-2026-11-29/docs/plan/repack-2026-11-29/PRIMA-PROXY-STEPS.md |
| STAGE1-BOARD-2026-11-29.md | https://github.com/Amalgamour/Workshop/blob/cloud/stage1-repack-kit-2026-11-29/docs/plan/repack-2026-11-29/STAGE1-BOARD-2026-11-29.md |
| 0498-READINESS.md | https://github.com/Amalgamour/Workshop/blob/cloud/stage1-repack-kit-2026-11-29/docs/plan/repack-2026-11-29/0498-READINESS.md |
| MASTER-DIRECTORY.md | https://github.com/Amalgamour/Workshop/blob/cloud/stage1-repack-kit-2026-11-29/docs/MASTER-DIRECTORY.md |
| P5-RETURN.md | https://github.com/Amalgamour/Workshop/blob/cloud/stage1-repack-kit-2026-11-29/docs/plan/repack-2026-11-29/P5-RETURN.md |

## 2. MVP result

**met**

- Every file below exists on the branch: proof `ls docs/plan/repack-2026-11-29/` shows the nine kit files plus this return; `docs/MASTER-DIRECTORY.md` refreshed. Commit `19bf8eaa`.
- Each draft text uses the field names `wf draft --file` reads and has no blank field: proof python field check on the three DRAFT.txt files — all REQUIRED keys filled (`outcome`, `repo`, `start`, `may touch`, `checks`, `stop if`) plus `overview`, `axioms`, `w01+`.
- Each command for Matthew is exact, cites the ruling it rests on, and marks missing t-numbers UNKNOWN: proof `DIRECTOR-COMMANDS.md` (t628u; M1 UNKNOWN; proposed grant UNKNOWN) and `WITHDRAW-WHYS.md` (t629u / M2).
- `docs/MASTER-DIRECTORY.md` matches `git ls-remote --heads origin` at map time: proof 32 heads listed, 32 matched, 0 missing; base SHA `24a8485b…`.
- This return is pushed on the branch: proof the return commit and the link in the Header.

## 3. Tasks

### 1. Set up

**(1) Why:** So the pack work sits on its own branch from today's prima/build tip, not on a stale or shared branch. That keeps lineage clear (Axiom 6), frames the grant (Axiom 5), and avoids mixing with live pages (Axiom 1 Authority).

**(2) Did:** done.
`git fetch origin`. Tree clean. `git ls-remote origin refs/heads/cloud/stage1-repack-kit-2026-11-29` printed nothing.
`git switch -c cloud/stage1-repack-kit-2026-11-29 origin/prima/build`.
Base SHA recorded: `24a8485b7dee15feb5b07c0fe7e5dfbd555a36bc`.
Done when met.

**(3) Issues:** none.

### 2. Read the predecessors

**(1) Why:** So the drafts and withdraw text rest on what was packed and what broke before, not on memory. That serves Axiom 6 Lineage and Axiom 7 Missing: read the prior pack and note before writing the next pass.

**(2) Did:** done.
Lines used:
- 0426 PACK.md @ packs `c697e035`, lines 1–39 (prime Claude L4; grant L11; may touch L22; jobs L16–21; start L8).
- 0424 PACK.md @ packs `c697e035`, lines 1–32 (grant L11; jobs L16–17; may touch L18).
- 0418 PACK.md @ packs `c697e035`, lines 1–34 (grant L11; outcome 05.00 L13; jobs L16–17; start L8; branch L9).
- X6-0418-NOTE.md @ returns, lines 1–39 (cannot run L1; grant table L9–15; H3 L17–23; grant-add Q2 L38).
- CODEX-QUEUE.md X4 L30, X5 L31, X6 L17; notes L40–41.
- Week page section 5 L72–117 (pin move L96–101); section 9 L200–240.
- STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md Part A table L31–64; leftover L75–83; open Qs L85–97.
Done when met.

**(3) Issues:** none.
Did not read work-page section 6 (checker key) before this return.

### 3. WITHDRAW-WHYS.md

**(1) Why:** So the day the wf fix lands, Matthew or Prima can withdraw each held pack with one exact command and a why that cites a ruling. That serves Axiom 4 Why (reason+ref), Axiom 1 Authority (who runs it), and Axiom 6 Lineage (close the old pass before the next).

**(2) Did:** done.
Wrote `docs/plan/repack-2026-11-29/WITHDRAW-WHYS.md` in commit `19bf8eaa`.
Three commands (0426, 0424, 0418), each with why `stale start, repack after wf fix (t629u)`, runner, and precondition (0426 needs set-prime first).
Done when met.

**(3) Issues:** none.
M2 itself has no t-number in repo text; why cites t629u as the pack example form.

### 4. 0426-05.02-DRAFT.txt

**(1) Why:** So Prima can pack 0426.05.02 the same day without rewriting the golden-test grant. That serves Axiom 5 Frame (ready draft text) and Axiom 9 Trial (the golden proof stays the check).

**(2) Did:** done.
Wrote `docs/plan/repack-2026-11-29/0426-05.02-DRAFT.txt` in `19bf8eaa`.
Prima as Prime in overview. Same may-touch as 05.01 (`tests/page_0426.rs`). DW4 in stop if and overview. All REQUIRED fields filled.
Done when met.

**(3) Issues:** none.
Start is `START SET AT DRAFT BY PRIMA` (0424.05.02 return / live pin).

### 5. 0418-05.02-DRAFT.txt

**(1) Why:** So 0418.05.02 is ready with M5's 05.00 board and the X6 grant gaps named, but held until the R9 exception is approved. That serves Axiom 1 Authority (do not run without the ruling) and Axiom 7 Missing (name the files that must join the grant).

**(2) Did:** done.
Wrote `docs/plan/repack-2026-11-29/0418-05.02-DRAFT.txt` in `19bf8eaa`.
Board `05.00` in outcome. Hold in `stop if`. All REQUIRED fields filled.
Grant additions named for authority (X6): `crates/seqaddr-core/tests/tails.rs`, `crates/seqaddr-core/tests/resolve_validate.rs`, `crates/seqaddr-core/src/addr.rs` (and grammar.rs if H3 needs a parser change).
Done when met.

**(3) Issues:** none.
May-touch in the draft still lists only the original five paths; new paths need Matthew grant before pack.

### 6. 0701-05.05-DRAFT.txt

**(1) Why:** So the 0701 lab trial of 0408.05.02 will pass --why and prove draft-after-withdraw once the fix lands. That serves Axiom 9 Trial and Axiom 4 Why (the lab must use the new why form).

**(2) Did:** done.
Wrote `docs/plan/repack-2026-11-29/0701-05.05-DRAFT.txt` in `19bf8eaa`.
w01 adds `--why`; w02 adds draft-after-withdraw; may touch `tests/lab_0408.rs` only.
Done when met.

**(3) Issues:** none.
Codex tree commit `42304af` line 46 is the broken withdraw call this draft fixes.

### 7. PIN-MOVE-CHECKLIST.md

**(1) Why:** So the pin move can run as numbered steps with who, proof, and cite, using today's SHAs. That serves Axiom 6 Lineage (old pin to new pin) and Axiom 8 Connection (Windows and Linux both prove it).

**(2) Did:** done.
Wrote `docs/plan/repack-2026-11-29/PIN-MOVE-CHECKLIST.md` in `19bf8eaa`.
Four steps from week page L96–101. Old pin `a823ee28…`. Chain start `f1e2481a…`. Each step has who, proof, cite. Linux decides (catch 16).
Done when met.

**(3) Issues:** none.
Live pin record place still UNKNOWN (default face 08 of 90.50.10.0400).

### 8. DIRECTOR-COMMANDS.md

**(1) Why:** So Matthew has the exact person-only commands that unblock the chain, each tied to a ruling or marked UNKNOWN. That serves Axiom 1 Authority and Axiom 7 Missing (no invented t-numbers).

**(2) Did:** done.
Wrote `docs/plan/repack-2026-11-29/DIRECTOR-COMMANDS.md` in `19bf8eaa`.
Three commands: 0407 grant (t628u); set-prime 0426 (M1, ref UNKNOWN); proposed grant of `tests/page_0423.rs` to 0408 (proposal, ref UNKNOWN).
Syntax from `src/lib.rs` L24–25 on `pass/90.50.10.0423.05.03`.
Done when met.

**(3) Issues:** none.

### 9. STAGE1-BOARD-2026-11-29.md

**(1) Why:** So Prima can see every Stage 1 page in one board: running, ready, waiting, or done, with cites. That serves Axiom 3 Leads (one view of the work) and Axiom 8 Connection (page to status).

**(2) Did:** done.
Wrote `docs/plan/repack-2026-11-29/STAGE1-BOARD-2026-11-29.md` in `19bf8eaa`.
25 pages (status 24 + 0426). Running 0, Ready 1 (0423), Waiting 17, Done 7. Each has a cite.
Done when met.

**(3) Issues:** none.
Column choice for closed-failed pages (0404, 0407) put in Done with a note; 0408 stays Waiting for 05.02.

### 10. 0498-READINESS.md

**(1) Why:** So 0498's eleven acceptance lines each map to a page or pass and a closed/open state. That serves Axiom 5 Frame (MVP proof path) and Axiom 7 Missing (what is not closed yet).

**(2) Did:** done.
Wrote `docs/plan/repack-2026-11-29/0498-READINESS.md` in `19bf8eaa`.
11 rows from MVP section 4 L89–137. Each has cite and state (No / Partly).
Done when met.

**(3) Issues:** none.
0 of 11 fully closed today.

### 11. Refresh MASTER-DIRECTORY.md

**(1) Why:** So the master directory matches today's remote heads and the new docs since 978bc1a. That serves Axiom 6 Lineage and Axiom 8 Connection (find the right branch and file).

**(2) Did:** done.
Rewrote `docs/MASTER-DIRECTORY.md` in `19bf8eaa`.
Base SHA `24a8485b…`, date 2026-11-29, latest work page WORK-PAGE-2026-11-29.md.
32 remote heads listed once. Diff since 978bc1a listed. Section 5 kept and extended (items 9–11 new).
No secret file contents copied.
Done when met.

**(3) Issues:** none.
Older cloud scratch heads from the Nov 28 map are gone from origin (noted as odd thing 9).

### 12. Write and push this return

**(1) Why:** So Prima and Matthew get one return that proves what was done, what was not, and what authority is needed next, even if a task fails. That serves Axiom 4 Why, Axiom 9 Trial, and Axiom 7 Missing.

**(2) Did:** done.
This file. Committed by path with trailer. Pushed to `cloud/stage1-repack-kit-2026-11-29` only.
Done when met when the push lands.

**(3) Issues:** none.

## 4. Not done

None. All twelve tasks done.

## 5. Issues found

1. M1 set-prime t-number is UNKNOWN in repo text — blocks a ready-to-paste set-prime without Matthew filling the ref. File: `DIRECTOR-COMMANDS.md`.
2. Live pin record place still open (Q2). Default face 08 of 90.50.10.0400. Cite: week page; status Q2.
3. X6 grant gap: 0418.05.02 needs extra paths outside the old grant (`tails.rs`, `resolve_validate.rs`, `addr.rs`). Cite: X6 note L23, L38.
4. `tests/page_0423.rs:235` will break when withdraw requires `--why`; file outside 0408 grant. Cite: work page issue 5.
5. 0426 missing from Stage 1 PAGES.csv. Cite: status L34, L63.

## 6. Noticed beyond the tasks

1. Help text on `pass/90.50.10.0423.05.03` still shows `withdraw <page> <NN>` with no `--why` (src/lib.rs L30). Expected until P1 / 0408.05.02 lands.
2. Work page says withdraw of the three packs waits on the pin move; M2 text says hold until the wf fix. Both cited in WITHDRAW-WHYS order note.
3. Several new short-lived `plan/*`, `spec/*`, `codex/*` heads appeared since the Nov 28 map.

## 7. Authority needed next

| What | Where | Who | Why |
| --- | --- | --- | --- |
| Run 0407 grant | `wf grant 90.50.10.0423 --paths "tests/page_0407.rs" --ref t628u --as matthew` | Matthew | Unblocks packing 0423.05.04 |
| Give M1 t-number, then set-prime 0426 | `wf set-prime 90.50.10.0426 prima --ref <tNNNu> --as matthew` | Matthew | Unblocks Prima withdraw on 0426 |
| Approve or refuse grant of `tests/page_0423.rs` to 0408 | `DIRECTOR-COMMANDS.md` §3 | Matthew | Fixes page_0423 withdraw after --why |
| Approve R9 exception for board `05.00` | P4 draft / M5 | Matthew | Unblocks claim of 0418.05.02 |
| Grant X6 extra paths to 0418 if needed | `tails.rs`, `resolve_validate.rs`, `addr.rs` (± grammar.rs) | Matthew | Else 0418.05.02 must stop when those tests need edits |
| Rule where the live pin is recorded | default face 08 of 90.50.10.0400 | Matthew | Pin move step 3 |
| Pack 0424.05.02 draft text | other worker (page 0424) | Prima coordinates | This pack must not write it |

## 8. Look-back on the whys

- Task 1 why matched: own branch from today's tip.
- Task 2 why matched: drafts cite packs and X6.
- Task 3 why matched: exact withdraw commands with reason (ref).
- Task 4 why matched: golden-test draft ready; same grant.
- Task 5 why matched: hold + grant gaps named. Slightly narrow: also serves Frame (draft text), not only Authority/Missing.
- Task 6 why matched: --why + draft-after-withdraw in the lab draft.
- Task 7 why matched: numbered pin steps with SHAs.
- Task 8 why matched: person commands with UNKNOWN marks.
- Task 9 why matched: four-column board with 0426.
- Task 10 why matched: 11 rows mapped.
- Task 11 why matched: 32 heads, new base SHA.
- Task 12 why matched: this return.
- No why was reversed by the work. Doubt: none about why a task was in the pack; the outlet was not used.

## 9. Checker line

Checker: compare each task's Why against the pack's own reason in section 6 of docs/plan/WORK-PAGE-2026-11-29.md. Mark match, partial or miss, with one line on what differs.

## 10. Fixes after check

Independent check: **PASS WITH FIXES**.
Check file: `docs/plan/repack-2026-11-29/P5-CHECK.md` on `cloud/check-p5-2026-11-29` (`3ccb3cf6`).
Checked tip range for the original kit: `19bf8ea..600a30e` (kit + return + header polish). Do not chase SHAs further.

### Check findings (short)

1. Return header did not list every pushed SHA including tip; six polish commits after the handback only rewrote the SHA list.
2. `DIRECTOR-COMMANDS.md` still read as if Matthew types person-only `wf`. Matthew ruled (t641u, t642u) that Prima runs those as his proxy, under construction.
3. `MASTER-DIRECTORY.md` had drifted: origin grew past the map-time 32 heads (P5/P4 kit and check branches).

### What changed in this fix commit

1. `git mv` `DIRECTOR-COMMANDS.md` → `PRIMA-PROXY-STEPS.md`. Rewrote as Prima-proxy steps. Each command notes: run by Prima as Director proxy, under construction (t641u). Kept each ruling cite. Noted that the 0407 grant (t628u) and the 0426 set-prime (M1) are already being run by Prima today.
2. Refreshed `docs/MASTER-DIRECTORY.md` against live `git ls-remote --heads origin` (36 heads at refresh; added the new cloud kit/check branches; updated packs/returns dates).
3. This section only. Earlier return sections stay as lineage. Header file table points at the new proxy-steps name. Commits of the original pack are named by range `19bf8ea..600a30e`, not by re-listing every polish SHA.
