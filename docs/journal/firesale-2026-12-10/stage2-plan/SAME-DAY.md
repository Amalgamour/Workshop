# Same-day start sheet — Stage 2

Status: extra phase of the 10 Dec 2026 plan. Not a pack. Not a pass.
Plan: `PLAN.md` in this folder.
Use this the morning Matthew gives Stage 1 a go, if he also lets Stage 2 passes open (plan question Q1).

This sheet does not run wf. The command lines are the shape Prime will type that morning. They are not a reason to type them today.

## 1. Before anyone inits a page

1. Read plan questions Q1 through Q11. If he answered one the other way, change that set before it starts. Do not guess past his answer.
2. Stay on a branch he named for the build. This plan branch is the queue. It is not the build branch.
3. Use pin `f8ae3863` for sets 1 through 6. Those sets need `init-page`, `face-write`, `assign-set`, the pass loop, and `wf board`. They do not need `wf build`.
4. Leave sets 7 and 8 unstarted until question Q7 is a yes, and until he names the tree that has `wf build`.
5. One sub-lead name, one door. Revoke the live set on that door before the next set.
6. Prime writes faces 01, 04, 06, and 08. The sub-lead drafts the pass. A different person checks. Prime signs off and closes.
7. Stage files by path. Do not use `git add -A`. Do not print a token, a password, or a key.

## 2. What "go" starts, in order

| Step | Who | Set | Door | Passes |
|---|---|---|---|---|
| 1 | Prime inits 1000 and 1001, then the five doc pages | 1 | 1000 | 5 |
| 2 | Prime inits 1400 and 1401, then 1402 and 1405 | 2 | 1400 | 4 |
| 3 | Revoke set 2. Init 1403 if needed. | 3 | 1400 | 4 |
| 4 | Revoke set 3. Init 1404. | 4 | 1400 | 3 |
| 5 | Revoke set 4. Init 1406. | 5 | 1400 | 3 |
| 6 | Init 1700 and 1701, then 1702, 1703, 1704. A new sub-lead name. | 6 | 1700 | 3 |
| 7 | Only after a yes. Init 1407 and 1408 on the named tree. | 7 | 1400 | 4 |
| 8 | Only after set 7. Init 1705. Another new name. | 8 | 1700 | 3 |

Sets 1 through 6 are 22 passes. That is the slice that shows the four goals.

## 3. Command shape (do not run on this plan branch)

Replace `<ref>` with the words-file id he gives that morning. Do not invent one.

Init a door:

```
wf init-page 90.50.10.1000 --title "Stage 2 plan register" --person matthew --prime prima --grant "docs/stage2/plan-notes/" --grant-ref <ref> --as prima
```

Write the proposal face, after he has kept or edited the line:

```
wf face-write 90.50.10.1002 01 --file face-01.txt --as prima
```

Assign the set. Omit `--blanks`. `--blank-paths` must still be non-empty. wf refuses an empty list. The face 06 note says this set inits no blank.

```
wf assign-set 90.50.10.1000 --sub-lead <name> --pages "90.50.10.1002,90.50.10.1003,90.50.10.1004,90.50.10.1005,90.50.10.1006" --blank-paths "docs/stage2/plan-notes/" --ref <ref> --as prima
```

Revoke, before the next set on the same door:

```
wf assign-set 90.50.10.1400 --revoke --ref <ref> --as prima
```

Proposed blank-paths by set, when there are no blanks:

| Set | `--blank-paths` |
|---|---|
| 1 | `docs/stage2/plan-notes/` |
| 2 | `apps/wm/shell/` |
| 3 | `apps/wm/board/` |
| 4 | `apps/wm/signin/` |
| 5 | `apps/wm/walk/` |
| 6 and 8 | `tests/stage2/` |
| 7 | `src/build.rs` |

These folders are proposals (question Q5). If he picks another folder, use that folder in both `--grant` and `--blank-paths`.

## 4. Goal trace

| Goal | Page | Proof on the day | Work order | Lab |
|---|---|---|---|---|
| 1. See the work without a command | 1402 | A local page opens and shows one real title from the log | WO-S2-02 | the walk, 1704 |
| 2. Board: who, step, next | 1403 | Rows use "claimed by" and "lock held by". Empty and unreadable logs each get a plain line | WO-S2-03 | 1702 |
| 3. Sign-in: who is working | 1404 | A local name marked not secured, and a separate list of open claims | WO-S2-04 | 1703 |
| 4. The view reads wf | 1405 | One named field matches `wf board` for the same page, at a named commit | WO-S2-02 | 1702 |
| All four, in one path | 1406 | Four pass-or-fail lines | WO-S2-05 | 1704 |

1002 holds the goals. 1003 holds the map. 1401's done-when is this table in one sentence.

## 5. Leave for later (report only)

These are hardening ideas. They are not passes in this queue. t813u: frame first. Do not build the lock.

| Idea | Why it is only a report |
|---|---|
| Prove a name before it counts as "who is working" | D139 says make sign-in work before it is secured. D142 parks keys. |
| Refuse a rewritten log, not only an unreadable one | wf's own readme says the chain shows the log is consistent, not that it was never rewritten. The view shows unreadable. It does not add a seal. |
| Refuse to copy the browser name into `--as` | This queue never copies it. A later refuse would be a guard. The report is enough for now. |
| One rule when the same sub-lead name is on two doors | Today the first door found wins. This queue avoids the case. It does not change wf. |
| Allow `assign-set` with an empty `--blank-paths` | Today the command refuses that. This queue passes a real path and says no blank is init'd. |
| Machine account, writer list, `books/` refuse, fsync | Matthew moved lock the door to a later stage. The later stage is not named. |

## 6. Do not open these

| Item | Reason |
|---|---|
| 1099, 1499, 1799 | Question Q4. Default is to leave them empty. |
| Hundreds other than 1000, 1400, and 1700 | Note 6. No work for them yet. |
| 0701 and the rest of 0700 | t434. Stage 1 labs stay. |
| 0427 punch clock | D150. Codex-2 owns that design. |
| Stage 7 pages on 6000–6999 | Later stage. |
| `gbtest/wm-demo-01` | A picture. Not the tree this queue extends, unless question Q5 says otherwise. |
| The live book, for band-open practice | Set 7 uses a practice root. |

## 7. Done for the day the go arrives

The day is a success when set 1 is assigned and its first pass is issued, or when a question blocks that and the block is written down.

It is not a success condition that all 22 passes close that day. The queue is what makes the later passes start without a new plan.
