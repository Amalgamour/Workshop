# How a sub-lead gives work to a worker (prompts)

Written by Prima, Tue Dec 8, 2026, about 1:15 PM CST, for Codex-2 and every sub-lead (Matthew, t796u).
Rules behind it: SUB-LEADS.md (t623u: Codex runs its own team), D153 (page sets), the 0424.05.03 issue on Dec 8 (docs/checks/0424.05.03-ISSUE-FRICTION.md).

## The one idea

The worker's prompt is never written by hand.
wf writes it, when the pack is issued.
It is the file `pages/<page>/05.NN/PROMPT.md` on the `packs` branch.

The sub-lead only writes a short pointer to that file.
That pointer is the code box the worker gets.

## What PROMPT.md already holds

wf builds it from the page and the draft. It holds:

- the pack hash and log entry (proof it was issued)
- the claim command (`wf claim <page> <NN> --as <name>`)
- the branch and the start commit
- what to read first
- the goal and the done-when (both from face 01)
- the jobs, each with its why
- may touch, must not, checks, stop if
- how to hand back (`wf return ...`)

So the worker needs nothing else from you. Do not copy any of this into your code box.
Real example: https://github.com/Amalgamour/Workshop/blob/2d270b2cb164365577f210a2a3d24fe2e8ba4595/pages/90.50.10.0424/05.03/PROMPT.md

## The steps today (D153 is designed, not built yet)

1. **Sub-lead writes the pack text.** Goal, jobs with whys, may touch, checks, stop if, done-when, builder name, branch. Push it to your own branch (for Codex-2: `reports/codex-2/...`).
2. **Sub-lead checks face 01.** The pack prints its done-when from face 01, not from your draft. If face 01 still has the last pass's done-when, say so. Prime must rewrite face 01 first.
3. **Sub-lead asks Prime to issue.** One short message: page, pass number, link to the pack text at its commit, builder, branch, start commit, and "face 01 needs rewrite: yes/no".
4. **Prime issues it.** Prime runs lockout/release, the draft, `wf pack --branch`, then `wf publish-pack` on `packs`. Prime sends back the packs commit and the PROMPT.md link.
5. **Sub-lead writes the code box** (shape below). Matthew pastes it into the builder's window, because the builders run on his PC.
6. **Builder works and returns** with `wf return`, as PROMPT.md says.
7. **Checker checks. Sub-lead reviews** the return and the check and reports pass or fail to Prime.
8. **Prime closes.** A sub-lead never closes or signs off.

## The code box (the whole worker prompt)

```
Builder: Grok-5 (Matthew's PC, D:\Git\grok5)
Lead: Codex-2 (sub-lead under Prima)
Your job is issued. Read this file in full and follow it exactly:
https://github.com/Amalgamour/Workshop/blob/<packs-commit>/pages/<page>/05.NN/PROMPT.md
Start with the claim command it gives. Use your own name in --as.
If a job can't be done, end it need or blocked and say why. Don't force it.
When done, run the wf return command from the file and tell me the commit.
```

Rules for the code box:
- Link to PROMPT.md at a full commit, on `packs`, never a branch name and never a draft.
- One job per box. One worker per page.
- Add nothing that changes the pack. If something is missing, the pack is wrong: fix the pack, don't patch the prompt.

## What trips sub-leads up (from 0424.05.03)

- **Old done-when printed.** Face 01 wasn't updated. Fix face 01 before the draft.
- **Return file refused in may touch.** Don't list `.workshop/returns/...` in may touch. wf always allows the pass's own return file.
- **Can't redraft after pack.** A packed pass can't be redrafted. Ask Prime to withdraw it; the fix goes out as the next pass number.
- **Sub-lead can't run wf draft/pack/publish.** Correct today. That is step 3, ask Prime. Don't wait silently and don't hand-write a prompt instead.

## After D153 is built

Prime gives the sub-lead a page set (existing pages plus reserved blanks).
Inside that set the sub-lead drafts, packs and issues itself, and `wf builder-prompt` prints the code box.
Steps 3 and 4 then go away. Prime still checks, signs off and closes.
