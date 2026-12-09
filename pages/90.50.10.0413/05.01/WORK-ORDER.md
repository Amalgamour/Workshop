# WORK-ORDER 90.50.10.0413.05.01
View printed by wf from log.jsonl. Do not edit.

## 1 authority
words: not quoted; grant ref only
grant: src/render.rs, tests/lab_0413.rs, src/lib.rs, src/cmd.rs (t436u, t820u-framing-02-grant, t820u-cmd-gate)
prime: Prima  person: matthew

## 2 frame
pack entry 18  hash 73e20dcc2f30  locked at pack
outcome: 
overview: 
done when: lab_0413.rs green; verify --fix on packs 0498 prints 05.01/WORK-ORDER.md with closed pass sections; pack hashes unchanged.
checks: CARGO_TARGET_DIR=target-lab0413 cargo test --test lab_0413 && CARGO_TARGET_DIR=target-wf cargo test --test wf work_order
PACK.md and PROMPT.md: see 05.01/; agents_hash b0346c125790 prompt_hash 07222089a1e2

## 3 claim
not yet

## 4 return
not yet

## 5 check
not yet

## 6 signoff
not yet

## 7 close
not yet

## 8 notes
entry 11 face 06 (Prima): Read 01 goal and 08 needs. First pass: WORK-ORDER.md in render.rs; start e4ff150; wf pin f8ae3863.
entry 19 issue (Cursor)
entry 25 return refused: the commit does not start from the pack's start commit
entry 26 return refused: A src/cmd.rs outside may touch. Send a new commit without it, or end the job `need` and say why
entry 28 return refused: A src/cmd.rs outside may touch. Send a new commit without it, or end the job `need` and say why
entry 39 face 06 (Prima): Repack 05.02: start f8ae3863 (workflow kit); 05.01 withdrawn for pages-only start.
entry 65 face 06 (Prima): CURSOR-S1-FRAMING-10 parallel 0413 step while 0498 face 05 held (0498 pass 05.10 claim open).
entry 68 face 06 (Prima): CURSOR-S1-FRAMING-10 parallel 0413 step while 0498 face 05 held (0498 pass 05.10 claim open).

