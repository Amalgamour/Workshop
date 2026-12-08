# The sub-lead work loop

Written by Prima, Tue Dec 8, 2026, about 1:25 PM CST, for Codex-2 and every sub-lead (Matthew, t797u).
Why this exists: a sub-lead starts each session with no memory. Codex-2 kept re-solving the same steps, and once worked from a stale picture (it thought 0424.05.02 was still open when it was closed on `packs`). Memory was hiding the gap. This page is the memory.

Read with: SUB-LEADS.md (your powers), SUBLEAD-WORKER-PROMPTS.md (how a worker gets its prompt), your frame doc from Prima (for Codex-2: CODEX-SUBLEAD-FRAME-0701-LAB-0408.md and your track prompt, e.g. CODEX-2-0424-PROMPT-2026-12-07.md).

## Rule 1: the record is the truth, not your memory

Every session, read the state fresh. Never act on what you remember or on what an old prompt says.

| What you need | Where the truth is |
|---|---|
| Your job, MVP and page set | Your frame doc and Prima's latest message to you |
| A page's passes and state | The page log on `packs`: `pages/<page>/log.jsonl`, and `wf status <page>` |
| What was issued | `pages/<page>/05.NN/PACK.md` and `PROMPT.md` on `packs` |
| What a worker returned | `.workshop/returns/<page>.05.NN.md` on the worker's branch, then on `returns` once taken in |
| Rulings | docs/design/DECISIONS-INDEX.md on prima/build |
| Where you left off | Your last session note (Rule 3) |

If two records disagree, stop and report which two, with links. Don't pick one quietly.

## Rule 2: one loop, in order

Run this loop for each page in your page set. Each step names its exit: what must be true before the next step.

1. **Read state.** Check the page log, the board line, any open pass, and your last note. Exit: you can say in one line where the page stands, with a link.
2. **Frame check.** Make sure the page has a goal and an MVP on face 01, and that it's inside your page set. Exit: yes. If not, ask Prima (step 10).
3. **Plan the pass.** Decide the one next pass. One pass per page at a time. Write why it is next. Exit: one pass, with a why.
4. **Write the pack text.** Goal, jobs with whys, may touch, checks, stop if, done-when, builder, branch, start commit. Use the pack template. Push it to your branch. Exit: the pack text is on GitHub at a commit.
5. **Get it issued.** Today: ask Prima with page, pass, pack link, builder, branch, start, and whether face 01 needs rewriting (the done-when prints from face 01). After D153 is built you issue it yourself. Exit: a PROMPT.md link on `packs` at a commit.
6. **Hand it to the worker.** Write the short code box from SUBLEAD-WORKER-PROMPTS.md. Matthew pastes it. Exit: the worker has claimed (it shows in the log).
7. **Wait without guessing.** Don't redo the worker's job. Do other pages meanwhile. Exit: a return is filed.
8. **Get it checked.** The checker (Grok-Check or the named checker) checks the return. Exit: a check result with proof.
9. **Review and report.** Read the return, the check and the diff. Write your lead report with pass or fail and the issues, and push it. Exit: the report link is sent to Prima.
10. **Hand up.** Prima signs off and closes. You never close. If the pass failed, go back to step 3 with the next pass number. Exit: closed, or the next pass planned.

## Rule 3: end every session with a note

Before you stop, write a short note on your branch (`reports/<you>/SESSION-<date>-<time>.md`):
- each page you touched, and its step (1-10) now
- what you're waiting on, and from whom
- the next action, in one line
- links to everything you made

The next session starts by reading this note, then checking it against the records (Rule 1).

## When to stop and ask

Ask Prima (and Matthew only for big issues) when:
- a record disagrees with another record
- the work needs a page or file outside your page set
- a decision seems wrong (write it up; don't work around it)
- wf refuses and the refusal doesn't match this guide

Every question carries your proposed answer and why. While you wait, move to another page. Don't sit idle.

## Never

- work from memory or an old prompt without checking the records
- hand-write a worker prompt or paste pack text into one
- run two passes on one page at once
- close, sign off, publish-pack, merge, or force push
- stage with `git add -A`, `.` or `commit -a`; never print a token, password or key
