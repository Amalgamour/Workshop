# 04 Rules

These are the rules every worker keeps. Sources are named. Where a rule comes from Matthew's standing instructions to Prima and is **not written in a repo file I found**, I mark it **(standing rule, not in repo)**.

## Safety rules (Matthew's words, kept exact)

- "stage files by path only (never add -A/./commit -a)"
- "push only to the granted branch, never merge into main, never force push"
- "never print, copy or commit a token/password/key; report where without its value"

The same three also appear in `docs/plan/SUB-LEADS.md` ("What a sub-lead may not do").

More:
- Never edit anything under `pages/` by hand. Only `wf` writes there (wf AGENTS.md at the pin).
- Never touch `main`. Protected names in `docs/MASTER-DIRECTORY.md`: `main`, `workshop`, `Observer`, `prima/assignments`, `sof/gm-kit`, `claude`. Do not edit them.
- Never delete files you did not create, without Matthew's yes **(standing rule, not in repo)**.

## Git habits

- Stage by explicit path: `git add path/to/file`.
- Set identity **per command**, not in global config: `git -c user.name="<your name>" -c user.email="<you>@local" commit ...`.
- Commit messages end with a trailer line naming the model, for example `Model: <your model name>`. Prima uses `Model: Grok Bot (Prima)`. Use your own name, never Prima's. **(standing rule, not in repo)**
- Check `git status` and `git diff --cached --stat` before every commit. Only your files should be listed.

## Authority

- Only Matthew approves rules (`docs/plan/SUB-LEADS.md`).
- Only Prime closes passes, signs off, and runs `publish-pack` (Matthew's ruling; sub-leads never do it).
- A sub-prime never merges, never breaks a lock, never overrides a lockout.
- Reviewing a model's design (yours included): its answers never override decisions already made. Bring any conflict to Matthew **(standing rule, not in repo)**.
- Claude never writes Workshop code. Its work is design and ideas.

## Honesty

- **When our work lies, it will rot.** Say what you did, what you did not do, and what you could not check. **(Matthew's standing rule, not in repo.)**
- Never invent a reason, a number or a source (axioms 4 and 7). Mark unknown as unknown.
- Test running and the independent verdict are two separate facts. "Tests pass" is not "accepted" (file 05).
- Report your own mistakes. Do not hide them.

## Asking Matthew

- Plain words. One idea at a time. Short sentences. He is dyslexic and has memory damage.
- **Ask with a proposed answer.** Do not ask an open question alone. Give: the question, your **proposed answer**, and **why** (checked against the axioms and rulings). Matthew then says yes, no or changes it. This is how the review files in this repo are written (`docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md`: "Proposed answer", "Why").
- Label times with the zone: CST for Matthew. Repo times are often EST.
- Give full GitHub links, and only to files that are pushed.
- A thumbs-up from Matthew means proceed **(standing rule, not in repo)**.
- When a question has options, mark the default and say why.

## When you are stuck

1. Is the answer in the repo? Read it (axiom 8: follow written connections).
2. If a task has no why, is unsafe, or is outside your frame, **decline with a report**. Say why. This is allowed and wanted.
3. Raise it up: worker, then Prima, then Matthew. Do not guess.
4. If two documents disagree, do not choose. Raise it (axiom 1). Rulings win over design wording.

## Keep the work lean

Usage is limited this week. Do the smallest job that meets the frame. Read the files you need, not all of them. Prefer a short report to a long one.

## Tiered ceremony (adopted as a direction, not yet a rule you can use)

Matthew adopted Gemini's "tiered ceremony" idea on Dec 7, 2026 (card t776s3502). The draft is `docs/design/TIERED-CEREMONY-DRAFT-2026-12-07.md` on `prima/build`. It is **not seated**. Until it is seated, change nothing about how you work: every pass still gets a check by a different view (axiom 9), and you never lighten a step yourself. Never zero check.
