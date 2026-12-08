# The sub-lead work loop

Written by Prima, Tue Dec 8, 2026, about 1:25 PM CST, for Codex-2 and every sub-lead (Matthew, t797u).
Why this exists: a sub-lead starts each session with no memory. Codex-2 kept re-solving the same steps, and once worked from a stale picture (it thought 0424.05.02 was still open when it was closed on `packs`). Memory was hiding the gap. This page is the memory.

Read with: SUB-LEADS.md (your powers), SUBLEAD-WORKER-PROMPTS.md (how a worker gets its prompt), your frame doc from Prima (for Codex-2: CODEX-SUBLEAD-FRAME-0701-LAB-0408.md and your track prompt, e.g. CODEX-2-0424-PROMPT-2026-12-07.md). Authority: D156.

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

## Rule 2: you already hold the authority (D156)

When Prima assigns you a page set, you hold everything you need to finish it. You do not come back to Prima step by step. That routing is what was breaking the work and wasting usage (Matthew, t798u).

Inside your page set you may: draft, pack, issue (publish-pack for your pages only), hand workers their prompts, get the work checked, and judge it against the goals and MVP.
Until D153 is built into wf, run the Prime-only wf steps for your pages as proxy for Prime, and write "proxy for Prime under D156 (under construction)" in the reason or note.
Outside your page set you have no extra power.

## Rule 3: one loop per page, in order

Each step names its exit: what must be true before the next step.

1. **Read state.** Check the page log, any open pass, and your last note. Exit: you can say in one line where the page stands, with a link.
2. **Frame check.** Make sure the page is in your set and face 01 has its goal, MVP and the done-when for this pass. Fix face 01 yourself if needed (the pack prints its done-when from face 01). Exit: yes.
3. **Plan the pass.** Decide the one next pass, and write why it is next. Exit: one pass, with a why.
4. **Write and issue the pack.** Draft it, pack it, publish it (D156 proxy). Don't list the return file in may touch. Exit: a PROMPT.md link on `packs` at a commit.
5. **Hand it to the worker.** Write the short code box (SUBLEAD-WORKER-PROMPTS.md). Matthew pastes it. Exit: the worker has claimed (it shows in the log).
6. **Work other pages while you wait.** Don't redo the worker's job. Exit: a return is filed.
7. **Get it checked.** The checker must not be the builder. Exit: a check result with proof.
8. **Judge against the goals and MVP.** Read the return, the check and the diff. Does this pass meet its done-when? Does the page now meet its goal and MVP? If not, go back to step 3 with the next pass number. Exit: the page goal and MVP are met, with proof.
9. **Next page.** Repeat for every page in the set.
10. **Hand up once.** When the whole set is done (or truly blocked), send Prima one report: each page, its goal and MVP, proof links, the checker's results, and anything open. Prima signs off and closes. Exit: the report is sent.

## Rule 4: end every session with a note

Before you stop, write a short note on your branch (`reports/<you>/SESSION-<date>-<time>.md`):
- each page you touched, and its step (1-10) now
- what you're waiting on, and from whom
- the next action, in one line
- links to everything you made

The next session starts by reading this note, then checking it against the records (Rule 1).

## When to stop and ask

Only stop early when you truly can't go on:
- the work needs a page or file outside your page set
- a decision seems wrong (write it up; don't work around it)
- two records disagree and you can't tell which one is right
Everything else you settle yourself.

Every question carries your proposed answer and why. While you wait, move to another page. Don't sit idle.

## Never

- work from memory or an old prompt without checking the records
- hand-write a worker prompt or paste pack text into one
- run two passes on one page at once
- close or sign off your own pages, publish-pack outside your page set, merge, or force push
- stage with `git add -A`, `.` or `commit -a`; never print a token, password or key
