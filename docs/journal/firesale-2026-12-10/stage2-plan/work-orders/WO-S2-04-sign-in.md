# WO-S2-04 — Sign-in

Status: draft work order. Not a pack. wf issues packs. Nothing here opens, claims, or closes a pass.
Date: 10 Dec 2026. Author: Prima.
Plan: `docs/journal/firesale-2026-12-10/stage2-plan/PLAN.md` phase 2, set 4.
Door: `90.50.10.1400`. Passes: 3, all on `90.50.10.1404`.

## Goals

Goal 3. Add sign-in, so the Workshop Manager knows who is working.

The Workshop Manager shows a person. It does not prove the person. Proof is a later stage (D139, D142).

## MVP

Face 01 on 1404: the view shows a local name, marked not secured, and a separate list of who holds an open pass in wf. The name is not a key. The punch clock stays on 0427's track.

## What must be done, and how

Wait until set 3 is closed and that page-set is revoked.

Prime:

1. Init 1404.
2. Proposed grant: `apps/wm/signin/`. One small mount file in the shell may be named in the pack. Do not edit board files.
3. Write faces 01, 04, and 06. Assign a page-set whose only job page is 1404. Omit `--blanks`. Still pass a non-empty `--blank-paths` (`apps/wm/signin/`). Note on face 06 that this set inits no blank.

Sub-lead:

1. `1404.05.01`. A name control on the local page. The page stores the name in the browser on this machine. Under the name, the words "not secured" are always visible. There is no password field. There is no key file. There is no account list in the repo.
2. `1404.05.02`. A second block, with its own heading: "Open passes in wf". Names come from claim entries in the log. This block does not read the browser name. The browser name does not read this block. If both show the same word, that is a coincidence the page does not merge.
3. `1404.05.03`. A third line, clearly marked as not built: the punch clock lives on `90.50.10.0427`. This page does not add off-clock, standby, or working states. It does not add a clock file. The return points at D146 and D150.

`wf work` on the later branch asks "Name?" and "Role?" for one session. That session is not this sign-in. Do not treat a `wf work` prompt as the Workshop Manager record. The pin D161 does not have `wf work` at all.

Do not write `--as` from the browser name. The name is not authority.

## Acceptance tests

1. The page shows a name field and the words "not secured". There is no password input in the page.
2. Clearing the site data clears the local name. The open-pass list does not change.
3. A fixture log with one open claim shows that name only in the open-pass block.
4. The open-pass block still shows the claim when the local name is blank.
5. The page source and the grant contain no clock server, no key, and no writer list.
6. After the tests, fixture logs are unchanged.
7. Checker is not the builder. Prime closes.

## Decisions this relies on

- S2-D13. Goal 3.
- D139. Sign-in is used now and is not secured. Make it work first.
- D143, D145. Local only. Cloud waits for a thin key. This page does not add the key.
- D142. Keys stay in a later stage.
- D146. The three clock states exist as a Stage 1 ruling. This page does not implement them.
- D150. Codex-2 owns the punch-clock design. Prima does not redesign it here.
- D141. Prime closes. A sub-lead never closes.
- D156. The sub-lead may work this page. It comes back with the proof.
- S2-D12. The writer list and the machine account stay with lock the door.
- t813u. Report the gap (a name is not proof). Do not build the proof.

## Links

1404 needs 1402. 1402 needs 1404 once this page exists. Prime adds that return link.

1404 needs 1703. Write 1404's side now.

1404 names 0427. It does not list 0427 as a page it may change.

## Stop

Stop when the three passes are closed. If the only way to finish a test is to add a password, a key, or a clock state, stop and write a question. Do not add them.
