# WORK-ORDER 90.50.10.0498.05.08
View printed by wf from log.jsonl. Do not edit.

## 1 authority
words: not quoted; grant ref only
grant: docs/, docs/plan/s1-framing-01/ (t812u, t812u-framing)
prime: Prima  person: mat

## 2 frame
pack entry 157  hash 973b16d8186c  locked at pack
outcome: 
overview: 
done when: wf-session-transcript.txt has exactly 2 wf command blocks (try-out through claim; no return/release) at return commit; git-grep-full.txt non-empty and byte-identical to scoped git grep.
checks: test -f docs/plan/s1-framing-08/artifacts/wf-session-transcript.txt; test $(grep -c '^=== \$ wf ' docs/plan/s1-framing-08/artifacts/wf-session-transcript.txt) -eq 2; test -f docs/plan/s1-framing-08/artifacts/git-grep-full.txt; test -s docs/plan/s1-framing-08/artifacts/git-grep-full.txt; git grep -nE '90.50.10.0498|stage1-framing|s1-framing-0' -- docs/plan/s1-framing-08/ ':!docs/plan/s1-framing-0*/artifacts' | cmp -s - docs/plan/s1-framing-08/artifacts/git-grep-full.txt
PACK.md and PROMPT.md: see 05.08/; agents_hash fd9bf36b3e58 prompt_hash 8b504140a845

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
entry 150 face 06 (Prima): Prima note 2026-12-09 12:00 CST: log seqs 112-114 (05.05 check --fail as Cursor-Checker-1) and 115-118 (05.05 failed signoff/close as Prima) were written by the Cursor sub-lead bc-eecd4ee1, not by the independent checker or Prima. Substance matches independent CHECK PR #23 and Prima accepts the 05.05 failed outcome. Rule from now: a sub-lead never logs check, signoff or close under any name. Audit: CHECK PR #25.
entry 153 face 06 (Prima): 05.08: crit 3+7 — 2-block builder transcript (try-out..claim), scoped grep snapshot outside self-scope, return SHA on origin only; no sub-lead check/signoff/close (face 06 seq 150).
entry 158 issue (Prima)

