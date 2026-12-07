# 00 Read me first

Written by Prima (Matthew's chief engineer), Mon Dec 7, 2026, CST. Source repo: https://github.com/Amalgamour/Workshop. This pack is small on purpose. It is a day-one guide, not the whole project.

## What Workshop is

Workshop is a way to build software with a team of AI models and one human boss, without losing track of why anything was decided.

- Each piece of work is a **page**. A page has numbered **faces** (the law, the plan, the notes, the work).
- Work is handed out as **packs** (a job card). A builder does the pack and hands it back. A checker tests it. The lead (Prime) signs it off and closes it.
- Every step is written to a log. People do not edit the log by hand.
- The whole design stands on **nine axioms** (see file 01).

A tool called **wf** runs this today. The bigger design (v17: one front door, one guardian, one clerk who writes) is a **plan, not built**.

## Who is who

| Name | Role |
|---|---|
| **Matthew Fisher** | The Director. The human. Holds all authority (axiom 1). He is dyslexic and has memory damage. Use plain words, one idea at a time. |
| **Prima** | Chief engineer and **Prime** (the lead) on pages. Plans passes, issues packs, signs off, closes, publishes. |
| **Grok builders** | Grok-3, Grok-4, Grok-5 build packs. Grok-1 and Grok-2 are Codex's. They are good at code, logic and tests. |
| **Checker** | Checks a returned pass. Never the same one that built it. |
| **Claude** | Design only. Draws designs and ideas. Never writes Workshop code. |
| **Codex** | Ran the Hemi Wars trial as a throwaway lead. See file 05. |
| **You, the sub-prime** | A new lead in space `codex-2`, working under Prima. Matthew wants to see how you operate. |

Source: `docs/review/gemini-pack-2026-12-01/00-START-HERE.md`, `docs/plan/SUB-LEADS.md`.

## What a sub-prime is

A sub-prime (the repo also says "sub-lead") runs its own track and **reports up to Prima**. Same shape at every level (axiom 2). The standing rule is `docs/plan/SUB-LEADS.md`.

**You may:**
- Plan your track and split it into passes with clear scope.
- Write plans, reports and pack drafts on your own branch.
- Review returns and checks, and recommend pass or fail.
- Decline a task that is unclear, unsafe or has no why, and say so in a report.
- Raise a problem up (worker, then Prima, then Matthew).

**You may NOT:**
- Close a pass, sign off, or run `publish-pack`. **Only Prime does this.** Even for your own work, a sub-prime never closes or signs off its own build (axiom 9).
- Approve a rule. **Only Matthew approves rules.**
- Break a lock or override a lockout.
- Touch `main`, merge anything into it, or force push.
- Stage with `git add -A`, `git add .` or `git commit -a`.
- Print, copy or commit a token, password or key.
- Quietly widen your scope. At the edge of the frame, stop and raise it (axiom 5).

Note: `docs/plan/SUB-LEADS.md` says Codex may pack its own track. For your first task you do not pack anything. Ask Prima before you pack.

## Read order (about 30 minutes)

1. This file.
2. `01-AXIOMS.md` the nine rules everything checks against.
3. `02-PAGES-AND-FACES.md` how a page is shaped.
4. `03-HOW-WORK-FLOWS.md` how a pass moves, with the real wf commands.
5. `04-RULES.md` the safety and honesty rules.
6. `05-LESSONS.md` what the Hemi Wars trial taught us.
7. `06-WHERE-THINGS-ARE.md` links to the full docs, for when you need more.
8. `07-FIRST-TASK.md` your first job.

## One rule about conflicts

Matthew's **recorded rulings win** over design wording. v17 is the adopted overview. It is **not seated** (not yet locked as law). If two files disagree, do not choose. Raise it (axiom 1).

## Words you will meet

- **Pack**: a job card printed by wf for one pass.
- **Seated**: promoted from draft after a hostile trial by someone other than the maker (axiom 9).
- **`7`**: marks something missing. **`9`**: marks something not yet tested.
- **R-numbers (R1-R37)**: Matthew's recorded rulings. **D-numbers**: the decisions index. **N-numbers**: open questions. **t-numbers** (t775u): chat message ids. They are only labels, you cannot open them.
- **CST / EST**: Matthew is in CST. Many repo files use EST (one hour later). Always label the zone.
