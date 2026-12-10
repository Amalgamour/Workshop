# WORKSTATION COLLAB WORK ORDER
### Input for the workstation core design (Gemini, Codex, Claude)

- Date: Thursday, Dec 10, 2026 (America/Chicago)
- From: Matthew (the Director), through Prima
- Status: work order, ready for Matthew to review and paste
- Return wanted: one design-input file per model, dumped on git (or handed to Matthew as a .md)

How to read this page: short sentences on purpose. Every learned fact has a tag.

| Tag | Meaning |
|---|---|
| [RULING] | Matthew decided it. Do not override. |
| [AGREED] | Matthew said yes to a proposal. Treat as a ruling. |
| [PRIMA] | Prima's opinion. Matthew has not ruled on it. You may challenge it. |
| [OPEN] | Not decided. This is where your design input is wanted. |
| [DESIGNED, NOT BUILT] | A design page exists. No working code. |
| [BUILT] | Working code exists in wf today. |

---

## 0. Work order summary (for Matthew)

**Goal.** Get three models to read what we learned about the workstation. Then each returns design input for the core design. Nothing is built by them.

**What happens next, in Matthew's order (t851u):**
1. Core design for workstation. Cursor writes it. These three models give input first.
2. Update our files.
3. Rebuild wf into ws.

This page is input to step 1. It is not the core design. It is not an order to rebuild.

**MVP of this work order.** Each model returns one .md file with: its reading of the workstation, a proposed core-design outline, conflicts with recorded decisions, risks, and questions only where no ruling answers them.

**What must be done and how.** Read this whole page. Write the return file in section 3. Hand it back as in section 4.

**Acceptance tests (Matthew can check each one):**
1. The return file exists and has the six headings in section 3.
2. It does not change any item tagged [RULING] or [AGREED]. Where it disagrees, it says so under "Conflicts", and keeps the old ruling standing.
3. It contains no Workshop code. Outlines, tables and plain words only. (Small pseudo-text of a screen is fine.)
4. Every question it asks is one that no ruling on this page answers. It says which rulings it checked.
5. It is handed back by the route in section 4, with branch and path stated, or as a .md Matthew can grab.
6. It did not merge, push to main, or push to prima/build.

**Decisions already made.** All items tagged [RULING] or [AGREED] in Part B (sections 5 to 20). Nobody on this page may override them.

**Who does what.**
- Gemini, Codex, Claude: design input only.
- Claude: design and ideas only. Claude never writes Workshop code (t724u).
- Codex and Gemini: also design input only for this order. No Workshop code unless a later ruling says they may.
- Cursor: does the core design after these returns.
- Prima: gathered the facts. Prima does not decide the design.
- Matthew: reviews this page, pastes the prompt, collects the returns. He is never a gear (t816u). Nothing waits on him running a command. His touchpoints are rulings and the Stage 1 go, hold or redo.

---

## 1. The prompt (paste this into each model)

Matthew: paste the box below to Gemini, Codex and Claude, and attach this whole file. Change MODEL to GEMINI, CODEX or CLAUDE in the two places marked.

```text
You are being asked for DESIGN INPUT on the "workstation" (short name: ws) of the Amalgamour Workshop. Do not write Workshop code. Do not rebuild anything.

Read the attached file WORKSTATION-COLLAB-2026-12-10.md all the way through. It holds everything we learned, with tags:
[RULING] and [AGREED] are decided. Do not override them.
[PRIMA] is an opinion. You may challenge it.
[OPEN] is where I want your thinking.

Your job:
Write one markdown file named WORKSTATION-RETURN-MODEL.md (replace MODEL with GEMINI, CODEX or CLAUDE). It must have these six headings, in this order:
1. Your reading of the workstation (plain words, short sentences, no more than one page)
2. A proposed core-design outline (headings and one or two lines under each; this is a proposal, not a decision)
3. Conflicts with recorded decisions (each one: the decision id or quote, what conflicts, and which side you would keep. Keep the old ruling standing until Matthew rules.)
4. Risks (what could go wrong, and one line on how to catch it)
5. Answers to the open points in section 20 of the file (take each one in turn; say "no view" if you have none)
6. Questions for Matthew (only if no ruling in the file answers it; say which rulings you checked)

Rules:
- Do not override any decision already made. If you think one is wrong, put it under heading 3 and keep the old ruling in force.
- Do not write code. Claude never writes Workshop code. Codex and Gemini: not in this order either.
- Matthew is dyslexic. Use plain words, short sentences, clear headings, tables for lists. No long paragraphs.
- Do not do the rebuild. Do not rename anything. Do not edit existing files in the repo.
- Hand the return back as the file says in its section 4: push it to a NEW branch named collab/workstation-MODEL-2026-12-10 (not main, not prima/build) at the path docs/design/workstation-collab/WORKSTATION-RETURN-MODEL.md in Amalgamour/Workshop, and tell me the branch and path. Do not open a merge request and do not merge. If you cannot push, give me the finished .md in your reply so I can grab it by hand.
- Say clearly at the end of your reply: the branch, the path, or "no push, file is above".
```

---

## 2. What each model is asked to bring

| Model | Strength to lean on (Prima's opinion [PRIMA]) | Please watch |
|---|---|---|
| Gemini | Wide reading, comparing designs, long context | Do not invent new rulings. Mark ideas as ideas. |
| Codex | Seeing how a CLI, files and git would really behave | Design only. No code. It is already linked to Grok-1 and Grok-2 builders, so keep to design here. |
| Claude | Design and ideas. Plain structure. | Claude never writes Workshop code. Claude's design never overrides a ruling (Dec 1 rule). |

[RULING] (Dec 1, 2026): when reviewing a model's Workshop design document, its answers do not override decisions already made. If there is a conflict, it goes to Matthew before anything is applied.

---

## 3. What each model returns

File name, one per model:

| Model | File |
|---|---|
| Gemini | WORKSTATION-RETURN-GEMINI.md |
| Codex | WORKSTATION-RETURN-CODEX.md |
| Claude | WORKSTATION-RETURN-CLAUDE.md |

Six headings, in this order:
1. Your reading of the workstation
2. A proposed core-design outline
3. Conflicts with recorded decisions
4. Risks
5. Answers to the open points (section 20 of this file)
6. Questions for Matthew (only if no ruling covers them)

---

## 4. How to hand the return back

1. **If you can push to git:** push the file to a new branch.
   - Repo: Amalgamour/Workshop
   - Branch: collab/workstation-gemini-2026-12-10, collab/workstation-codex-2026-12-10, or collab/workstation-claude-2026-12-10
   - Path: docs/design/workstation-collab/WORKSTATION-RETURN-<MODEL>.md
   - Not main. Not prima/build. Do not merge. Do not open a pull request unless Matthew asks.
   - Tell Matthew the branch and the path in your reply.
2. **If you cannot push:** give the finished .md in your reply. Matthew will grab it by hand.
3. Either way, say which one you did in the last line of your reply.

[PRIMA] The branch names are Prima's suggestion. Matthew may choose different ones. The two hard limits are: not main, not prima/build.

---

# PART B. WHAT WE LEARNED

Section numbers below match Matthew's list for the brief.

## 5. Purpose and what happens next

- [RULING] (t851u): "We need to next do the core design for workstation. Then update our files and we'll rebuild wf into ws next. Give me a .md with all the details of what we have learned. I'm going to hand it to gemini, codex and claude. Then we'll get cursor to do the core design and we'll get this done before we start the rebuild."
- [RULING] (t852u): "Basically write a colab for this for the other models and request a return to be dumped on git or I'll grab manually."
- Order: 1 core design, 2 update files, 3 rebuild wf into ws.
- [RULING] (t849u): the next milestone is the guided CLI.
- [RULING] (t813u): do not overwork. Aim for one complete working loop (the framing) first. Leave hardening (guards, refusal tests, the Prime-only close proof 0423.05.08) for later. His picture: "adding locks to the doors before the framing is completed."

## 6. The name

- [RULING] (t849u): wf "is not workflow anymore it should be workstation." It is "the piece that has been missing from the design." Short form: ws. "It's where the model sits to do it's work. It's a station in the workshop. Just as director and prime have our desks."
- Matthew asked: "Is work station the right name?" [PRIMA] said yes. Reason: workflow names the process. Workstation names the place the model sits. The Workshop stays the whole place.
- t850u: Matthew wrote one word: "workflow". [PRIMA] Prima read this as him naming what wf stood for, not as a reversal. He did not say more.
- The kit README today says "Workshop workflow kit (v0)".
- [PRIMA] This page writes it as one word, workstation. Short form: ws. He wrote both "workstation" and "work station".
- **Nothing is renamed yet.** The branch named wf is still Matthew's download of the current wf. [PRIMA] A rename should keep that download working until the new name is in place.
- Old command names (wf build, wf work) were kept in t828u. The rename to ws is newer. It is the new direction. The old names have not changed in code or files.

## 7. What we learned from the demo

Matthew ran the practice session on wf (t845u, t846u, t847u).

- t845u: wf is not ready. It is not a CLI. It is a command to be used. He has to type "why" more than he should. He asked whether that is so a model can use it.
- t846u: about 22 questions for two small jobs. Too many for him. Most were the model builder's report.
- The pack-typo question accepts only none or wNN | blocking=yes/no | note: ... . Plain answers were refused. wf did not say what would pass.
- t847u [RULING], in substance: this is our format for handing a model any work. It signs in and reads the shell screen. The compute should walk the model through it, with commands for what to ask when unsure. The loop did the work, so it counts as a **first skeleton loop success**. But it is not as it should be.
- t847u: when a model is running, it should be launched and stay running while it works. "Cursor can do this and that is where we aim."
- t847u: the model should get its work by signing in with its assigned name and folder. The tool should find the work and give it. Today it is "basically just a report card". It does not say "here is the work, here is what this page links you need to be aware of". It is "not a proper template a model can follow or learn from".

### Real output of the practice run (fresh kit, from wf on branch wf, tip c5be1ad7)
```text
Sign in.
Name? > Role? > Which page? > Page 10.10.10.9091 "practice". Next ready pack: 05.01.
Take it? (yes / no) > claimed 05.01. Read pages/10.10.10.9091/05.01/PROMPT.md and pages/10.10.10.9091/05.01/AGENTS.md
You have 05.01. I made your branch. I hold the page until you finish.
GOAL
Goal: practice wf work.
Done when: checks pass.
JOB 1 of 2 w01
Write docs/practice.md line one
Why does this job exist? > ...
```

## 8. Matthew's vision (t848u), quoted in full

> "We need to get wf working with our template design. So it can have a workspace, with the prompts we give, it can pull the packs from git, it land in an exact location our wf will know. It checks for active pages in it's folder, writes a save file of what is or isn't there. When a model signs in. the wf be a cli style interface a model can read. The compute reads the pack and hands it piece by piece until completed. Then outside the loop the model will push the completed pack back to git.
> What wouldn't work right now is our server design where a model signs in. Then we'll bring these into a cli that they can run any log into anywhere the compute can read, build and push the packs back. This is the beginning of what the actually workshop can do."

Plain reading [PRIMA]:
1. A workspace folder with the prompts we give.
2. Packs are pulled from git into an exact place wf knows.
3. wf checks the folder for active pages and writes a save file.
4. The model signs in. wf is a CLI the model can read.
5. The compute reads the pack and hands it over.
6. After the loop, the completed pack goes back to git.
7. The server sign-in design is not the next door. Later, a CLI that can run and sign in anywhere.

## 9. What Matthew agreed and corrected (t849u, t850u)

Matthew's words (t849u):

> "I agree with your loop. That is what is in my mind. So we need to make the next milestone our guided CLI. So WF needs to be renamed. Its not workflow anymore it should be workstation. This is what we are building. It's the piece that has been missing from the design. I agree about your sign-in But I can manually sign in is important too as a dev ability for testing and such. Yes it's a CLI a model can read. The useful commands is exactly what we need. I think this will greatly improve the ability of a model to work. Yes punch clock is gone now. We are workstation or ws for short. It's where the model sits to do it's work. IT's a station in the workshop. JUst as director and prime have out desks. We have our guided CLI that teachs the model exactly what it needs to do as its ws. Is work station the right name? Your risks. So we hand full pieces of work. It shouldn't need to run the interface very much. We don't have to give it line by line, we can have the compute pack it based on the model's context we'll make sure we know the context window for a model so when a whole pack can likely be handed to it. It can even hand it's fully filled in return. Line by line might be too small in any case the ability to adjust the amount of information we hand to a model is goin tot be important. Yes we have to be careful a save is the first search not the only one. If a model was told it's work outside and the ws can't find the work we should have the ability to engage a deeper search or in time an elevation to the internal search we are going to build for the compute. Other risks are just trail and error to find and fix they'll be solved in the process. Your framing order is correct."

What this fixes:

| Item | Tag | Note |
|---|---|---|
| Loop as Prima described it | [AGREED] | "I agree with your loop. That is what is in my mind." |
| Next milestone = guided CLI | [RULING] | |
| Name = workstation, short ws | [RULING] | |
| Sign-in from assigned name and folder | [AGREED] | |
| Manual sign-in stays, for dev and testing | [RULING] | "I can manually sign in is important too" |
| Punch clock is gone | [RULING] | See section 14 for what Stage 2 still says. |
| CLI a model can read, with the useful commands | [AGREED] | Commands in section 18. |
| Hand full pieces of work, not line by line | [RULING] | Later and newer than "piece by piece". See section 15. |
| Amount handed is adjustable | [RULING] | "the ability to adjust the amount of information we hand to a model is going to be important" |
| A save is the first search, not the only one | [RULING] | See section 16. |
| Other risks: find and fix by trial and error | [RULING] | Do not over-plan them. |
| Framing order | [AGREED] | "Your framing order is correct." |

## 10. The loop and the framing order

The loop as Prima described it, and Matthew agreed:
1. The workspace is the model's assigned folder. It holds the prompts we give. wf knows the folder.
2. wf pulls the pack from git into an exact place inside the folder.
3. wf checks which pages in the folder are active and writes a save file.
4. The model signs in. wf is a CLI the model can read.
5. The compute reads the pack and hands it over.
6. After the loop, the completed return is pushed back to git.

**Framing order [AGREED]:**
1. Give the worker folder a known layout, with the standing prompts in it.
2. Pull one issued pack from git into the landing place, pinned by hash.
3. Check active pages and write the save file.
4. Sign in from the assigned name, and offer the ready pack.
5. Walk that pack, printing the work, the links, and the help commands.
6. File the return locally.
7. After the loop, push the return with the tool itself, to the granted branch only.

Note on step 5: Prima first wrote "walk one job at a time". Matthew's later ruling (t849u) says hand full pieces, sized to the model's context window. Step 5 is read with that ruling. See section 15.

Other Prima opinions on the loop [PRIMA]:
- The model should be shown the work first, and asked only what that work needs, afterwards.
- Standing prompts are how this worker works. The pack is the job. Do not paste standing prompts again for every job.
- "Active" could mean: a page in this folder with a pack issued for this worker, or claimed by this worker, and not yet returned. This is Prima's reading. Not a ruling.
- One ready pack in the folder is the simple case to build first. Several packs can wait.
- The folder can say who this workspace is for, so sign-in confirms a name rather than asking a model to invent one.

## 11. What current wf does and does not do

Source: wf on branch wf, tip c5be1ad7. Files: docs/plan/wf-work/HOWTO.md, docs/plan/wf-work/REPORT.md, src/work.rs, src/build.rs, src/work_item.rs, src/cmd.rs. [BUILT] unless said.

### What wf work does today
- Sign-in: three typed prompts: Name, Role, Which page. Free text, checked only for characters. Not checked against any roster. Not written to the log. (wf build requires the Prime name to match the page's prime. The Role line is not checked.)
- Offers the next ready pack. "Ready" means issued, not claimed.
- Take it: claims the pack, locks the page, makes the work branch locally from the pack's start commit.
- Shows the goal: the word GOAL, the first 8 lines of face 01, then "THIS PACK" and the overview.
- Walks jobs one at a time: JOB n of N, title, reason, how, file, done when, check.
- Per job asks: "Why does this job exist?", then the work (typed words, or ready for code), then status (done / partly-done / declined / need / blocked), "What did you do?", "Any issues?".
- The last job is the note. Then pack-level questions, runs the pack's checks, shows the return (first 40 lines), asks "File it?".
- The return file goes to .workshop/returns/<page>.05.NN.md, committed on branch pass/<page>.05.NN.
- Stop and resume: typing stop saves answers to .workshop/work-sessions/<page>.05.<NN>.json and releases the page lock.
- Tests per REPORT.md: 378 passed; wf work has 23 tests; wf build has 4.

### What it does not do
1. It names PROMPT.md and AGENTS.md. It does not print them. The prompt text is printed once, to the Prime, when wf pack runs.
2. It does not show stop-if, may-touch, checks, pins, the axioms frame, the "Connections" (linked pages), or the pack hash.
3. It does not show linked pages. They exist in the pack, but the session never walks the model through them. On the practice page, face 08 (the map of links) is empty.
4. The worker must know the page address. wf does not look through the folder and say what work is waiting.
5. No workspace creation. The practice kit script makes folders. wf does not set up a worker folder, config or prompts.
6. No pull of packs from git inside wf work. No landing-place contract beyond WF_ROOT/pages/...
7. No scan of active pages in a folder. No state file of what is there.
8. Sign-in is typed, unverified, not stored. No lookup of an assigned name.
9. No help, ask or "what to ask when unsure" commands. Only stop. The status words need and blocked are the only outlet.
10. Refusals print one line and do not say what would pass.
11. wf work does not push the return. Git inside wf work is local only (checkout, commit by path, worktree snapshots).
12. Interactive prompts only (see section 17, t828u).
13. Not driven by the template book. wf renders from kit files templates/vN/*.txt (v1 to v5 in render.rs).
14. HOWTO has Matthew running PowerShell commands. That conflicts with the ruling that he is never a gear (t816u), if it stays the real path.

### Save file vs resume file [BUILT / DESIGNED]
| File | What it is | Status |
|---|---|---|
| .workshop/work-sessions/<page>.05.<NN>.json | Resume file. Stores answers for one page and one pass, so stop and resume works. | [BUILT] |
| Save file of active pages in the folder | What Matthew described in t848u. Lists what is and is not in the folder. | [OPEN] Does not exist. |
Views that exist: wf status <page> and wf board [--all]. Both are read-only views over the log.

## 12. Template design it must work with

Source: branch claude-build/template-fields-2026-11-29, tip 9fee543f, folder docs/spec/template-fields/ (DESIGN, HAND-OUT-HAND-BACK, PRESENT, KINDS and more).

Matthew's words [RULING]:
- t657u: "We use fields. They are controlled by different leads: compute, person, or model. When the compute opens a template, it shows the fields that are required, what choices a lead has, and who fills each one. Instruction fields and answers to model questions are both fields. This is how we make templates, and we can then do it for anything."
- t660u: "We also need what kind of face a template can be, and what kind of pages it can be used with. The id address needs to include its SeqAddr and title."
- t661u: "It needs to work as a child and functional part of the seqaddr design working with the concept as a whole, not a breakaway fork."
- t662u: "Our templates should be very strong in time. It's the main work the compute will do. When a model has a task or work its to be doing. Templates of how work should be able to be handed so it know what it needs to hand back so it can do the work correctly."

The design in short [DESIGNED, NOT BUILT]:
- A template is a SeqAddr page. A field is a card on face 02.
- A template is a pair: **hand-out** (how to act, what to pull, the grant, done-when) and **hand-back** (exactly which fields to return, and their checks). The model sees both before it starts.
- Each field has an owner lead: compute, person or model. The compute does not grade meaning.
- PRESENT.md is how the compute shows a template. Order: a lead asks; the compute opens the page; it checks the frame (page type, role); it lists hand-out cards first, then hand-back cards still to fill (required first, with choices and checks), then what is already filled, then cards for other leads by label. Each card links to its face 04 twin. This is the closest prior design to "the compute walks the model through". It was never built. A show-template command would only run these steps.
- How the compute runs a template (research, five steps): pick the template; pull what it says to pull; hand out act, pull and fill; take back the filled fields; check and record.

Template book rulings [RULING]:
- t743u (Nov 30): "No we need a 2nd template book. It can't be the work book, Workbook is the record of building the workshop project. Templates is it's own thing. That will be the what the compute uses to access and send to the models."
- D2: "Yes, the template book is 00.00.02."
- t746u (N14): "Yes I agree 02 is better for where the guardian works." Guardian checks sit on face 02 beside each field. Face 03 holds act and pull. Face 04 holds the why. Face 08 is the map.
- D10 (t750u): "yes that is good." The clerk sends the whole face 02 table, with each field's check, plus faces 01 and 03. The guardian still runs every check.
- D140: a temporary template book now, vetted before all desks use it.
- CD-D34: a pack is checked against the template version it was made with.
- CD-D38: a template holds how to do the work, what to fill, what may be edited, where to find kernel references. "Instructions, not screens."
- t649u to t651u: every pack lives in its page's 05.NN space and is issued by wf from its template. Never written by hand.

Status [BUILT / not]:
- The template book 00.00.02 is **not seated**. No page exists in it.
- Stage 1 goal G6 (first two templates, pack and return) is **Not started**.
- The live templates are the kit files in wf's templates/ folder (agents, close, pack, prompt, return; v1, v3, v4, v5). Rendering from kit files is allowed until migration.
- The demo mostly runs the hand-back (why, status, did, issues). It does not run the hand-out. [PRIMA] That is why it feels like a report card.
- [PRIMA] The pack and the return should print from the same template, so hand-out and hand-back cannot drift. wf should fill compute-owned fields (pack hash, changed files) itself.
- [PRIMA] Do not invent a second template store beside SeqAddr.
- Research (PR #41, still OPEN, not merged) proposes template shapes T1 to T5 (work pack and return; check note; band open; sign-in session; template for templates). Page numbers for them are proposals only (Q30 open).

## 13. Git pull and push already built

Source: docs/spec/WF-GITHUB-LOOP.md (at c5be1ad7), src/cmd.rs, templates/v3/builder.txt.

| Piece | What it does | In wf work? |
|---|---|---|
| wf publish-pack <page> | Prime commits pages/<page> and pushes to the packs branch. Never forced. | No |
| wf return ... --push | Fetches returns, merges the builder commit, copies the page log, pushes to the returns branch. Retries 3 times. Never forced. | No |
| wf intake | Prima fetches returns and appends new log entries. | No |
| wf builder-prompt | Prints the builder prompt. | No |
| Builder prompt layout | git clone -b packs <remote> wf-run; git clone -b <branch> <remote> wf-run/work; git pull --ff-only origin packs; claim; git switch -c work/<pass> <start>; work; return with --push. | No |

So pull and push are [BUILT] for the command-line path, by hand. They are **not wired into wf work**. Packs live on the packs branch at pages/<page>/05.NN/. Returns have a returns branch.

Rulings behind it:
- t400u [RULING]: "You push work onto github. Then you hand me the prompt for the cursor to do... Then once they commit it they push it for you to review... you can make a returns branch and a packs branch... Then the builders run the compute to create the return, the compute pushes it."
- t401u: one shared returns branch and one packs branch.
- t402u: manual steps first, automation next, polish and security last. "We can't secure until it's finished."
- Nov 23: wf itself pushes worker reports to GitHub.
- Claims are only local until intake. Two machines could claim the same pass before either return lands. [OPEN] The folder check should say "already claimed elsewhere" once intake can see it.
- Hash-locked files: PROMPT.md and AGENTS.md are hash-locked (t373u, t378u). A released AGENTS.md is replaced only by a new hashed one. [RULING] If the session prints them, it prints the released text **exactly**.
- If a landed pack does not match its pinned hash, [PRIMA] wf should stop and say so. It should not walk a changed pack.

### Worker folders and names
- t626u: "My pc has grok1/ grok2/ grok3/ grokcheck/." Roster is in docs/plan/WORKER-ROSTER.md (branch cursor/stage2-cores-2026-12-09, tip 06a75717). Cursor cloud has no local folder, one branch per job.
- One worker per page at a time (t533u). Worker pages: title is the worker's name (t530u, lab 0705).
- Wrong folders are a known catch. A prompt once sent Claude to D:\Git\claude, which was not its repo. Some builders had more than one folder listed. WF_AS had to be set by hand in every terminal. A typo there writes a wrong actor into a chained log that cannot be edited.
- Lab 0705 [DESIGNED, NOT BUILT]: a .wf/config.json in the run folder (worker, where, wf_rev, report.repo, report.branch, report.path, report.push) and a wf setup command. This is close to "sign in with assigned name and folder".
- Nov 23 (t492u, t493u): a claim under an unknown builder name is not refused. It is treated as a temp worker and given a name.

## 14. Sign-in, manual sign-in, and the punch clock

- [RULING] Sign-in works before it is secured (D139: "Sign-in is used now but not secured. Make it work first: complete a successful design, then secure it."). Secured sign-in (keys) is later. D143: local sign-in unsecured now; the cloud waits for the thin per-builder key.
- [RULING] (t849u) Manual sign-in stays, for dev and testing.
- [AGREED] Sign-in can come from the assigned name and folder. The role can come from the assignment.
- [PRIMA] If one ready pack is found, offer it. If several, list them and let the model pick.
- [RULING] (t849u) The punch clock is gone.
- [RULING] A server where a model signs in is not the next door (t848u). Later: a CLI that can run and sign in anywhere the compute can read, build and push. [PRIMA] A model that cannot reach a server on Matthew's PC cannot start. Cursor runs away from his PC.
- Today, sign-in is a prompt only. Nothing is appended to the log (signin-framing note, b1911e5b).

**Stage 2 flag, for Matthew to rule on (not settled here).** Stage 2 has four approved goals (t832u, S2-D13 "Yes, use those four goals."):
1. Start the Workshop Manager, so you can see the work without running commands.
2. Show the board in the Workshop Manager: who holds each page, what step it's on, and what's next.
3. Add sign-in, so the Workshop Manager knows who is working.
4. Start connecting wf into the Workshop Manager, so the board and sign-in read what wf records.

Matthew did **not** say Stage 2 sign-in is cancelled. He said the punch clock is gone and that workstation is where the model sits. Stage 2 files still list sign-in as goal 3. They still hold punch-clock rulings: D145 (a local sign-in and punch-clock server on his PC), D146 (on-clock states), D147 to D150 (punch clock page 90.50.10.0427, Codex-2 owns the design), WO-PUNCH-CLOCK-01. [OPEN] Which of these the punch-clock ruling retires, and what goal 3 now means, is for Matthew. Do not edit them. This is a "update our files" item for step 2.

## 15. How much to hand a model

- Earlier language [PRIMA, t848u read]: "piece by piece". Prima first read that as one job at a time.
- **Later ruling [RULING] (t849u), and it wins:** "So we hand full pieces of work. It shouldn't need to run the interface very much. We don't have to give it line by line, we can have the compute pack it based on the model's context we'll make sure we know the context window for a model so when a whole pack can likely be handed to it. It can even hand it's fully filled in return. Line by line might be too small in any case the ability to adjust the amount of information we hand to a model is going to be important."
- Record both. The later one rules.
- What this means [PRIMA reading, not a ruling]:
  - The amount handed is a setting. It can be one job, a few jobs, or the whole pack.
  - The compute should know each model's context window. When the whole pack fits, hand the whole pack.
  - The compute can hand a return form already filled in (compute-owned fields).
  - Cursor sessions keep memory. A long-running model can be handed more.
- [OPEN] How the compute learns a model's context window. How it sizes a piece. What the default is. What happens when a pack does not fit.
- What stays true: the why-first rule (section 17) and the pass cycle still apply, whatever the size.

## 16. Save file and deeper search

- [RULING] (t848u) wf checks active pages in its folder and writes a save file of what is or isn't there.
- [RULING] (t849u) "Yes we have to be careful a save is the first search not the only one. If a model was told it's work outside and the ws can't find the work we should have the ability to engage a deeper search or in time an elevation to the internal search we are going to build for the compute."
- [PRIMA] The save file should be a view that wf rebuilds after checking the folder. The page log stays the truth. If someone edits the save file, the next check rebuilds it. Otherwise we get a second record that can drift. This matches the standing rule that views are printed from the log, and that nothing keeps a second list.
- [PRIMA] The save file could say: which pages are here; which packs are ready, claimed, returned or missing; which commit was pulled; which wf, folder and branch ran. It should say when a linked page is missing before the first job starts.
- [PRIMA] It is separate from the resume file in section 11.
- [OPEN] The levels of the deeper search. The first level is the save file. Later: the compute's internal search. What is in between is open.
- [OPEN] The format and name of the save file.

## 17. Rulings that still constrain the design

| Ruling | What it says | Tag |
|---|---|---|
| t816u (Dec 9) | Matthew should have access to the Workshop commands but is never a gear. No work waits on him running a command. His touchpoints: new rulings and the Stage 1 go/hold/redo. | [RULING] |
| t813u (Dec 9) | Do not overwork. One complete working loop first. Defer enforcement and hardening. | [RULING] |
| t828u | Same words for models and people. No non-interactive mode for now. Names wf build and wf work were kept then. Note is the last numbered job. | [RULING] |
| t849u | The rename to ws is the new direction. Old names not yet changed. | [RULING] |
| Why-first (t637u, t638u) | Before each task, the model answers why it thinks we asked. Then status, what it did, issues. At the end it reviews its whys. If the task looks bad or incomplete, it writes a report. "we need an outlet before we force the model to preform a task that it knows will likely fail. We can override it if needed." The compute checks shape only, never meaning. | [RULING] (design only, trial in wf v5 return template) |
| Pass cycle | draft, ready, return, review, closed (t823u). t828u: "Ready should be the state where it's ready for building. The return is after it's been completed." Packed and open are sub-states. | [RULING] |
| Worker notes (t823u) | "The notes are part of the return... The 06 isn't for workers it's for leads." Face 06 is for leads. | [RULING] |
| Close (D141) | Lead or Prime closes. A sub-lead never closes. D156 (t798u): a sub-lead has full authority inside its page set. | [RULING] |
| t649u to t651u | Packs and returns are made by the tool, never by hand. | [RULING] |
| t653u | Give each builder a short code-box prompt pointing to its issued pack. No .txt prompt files. | [RULING] |
| t706u (Nov 30) | Before new work goes to a model, a work-order page holds goals, MVP, what must be done and how, acceptance tests and decisions, with the prompt inside. Matthew reviews it and uses the prompt. (This page follows it.) | [RULING] |
| t724u | Claude never writes Workshop code. Claude is for ideas and design. | [RULING] |
| Dec 3 | Grok builders do well on code, rules, logic and tests. Not art or sound. | [RULING] |
| Cursor (t840u, t839u, Dec 10) | Keep a fixed handful of Cursor sessions. Give the same session the next job so it keeps its memory. Do not start new sessions for small things. A running model should stay running while it works. Cursor is where we aim. | [RULING] |
| Dec 1 | A model's design does not override recorded decisions. Conflicts go to Matthew first. | [RULING] |
| CD-D40, D42, D43, D51 | A model gets only content. It cites pages by number and title. Addresses are hidden. A worker sees only its assigned book. Today wf work shows full addresses (construction stage). | [RULING] (later stage) |
| C1 (wf Core Design v5) | wf is the compute. It holds every template and runs two sessions. | [AGREED] "Yes that is correct." |
| P1, P2, P3 (Pack Design v5) | Every pack ends with a note. Check on every item. Keep both reason and why. | [AGREED] |
| Old pack shape | t823u-2: both pack shapes work for now. "Soon the old will be discontinued." | [RULING] |

## 18. Commands

Prima proposed; Matthew said "the useful commands is exactly what we need" [AGREED].

| Command | What it does |
|---|---|
| help | What can I do here. |
| show pack | The hand-out. |
| show links | The pages this work connects to, one line on why each matters. |
| show job | The current piece again. |
| answers | What this question will accept. |
| stop | Already built. Saves and can resume. |

- [AGREED] When an answer is refused, print the form it accepts. Example: say that only none or wNN | blocking=yes/no | note: ... will pass.
- [RULING] (t828u) The same words work for a person and a model. A help command lets a person skip a long print without giving the model a different language.
- [PRIMA] A declined or blocked job is a normal answer, with a why, not a dead end.
- [PRIMA] Resume should put the model back on the same piece and show that piece again, not only the saved answer.
- [OPEN] Whether "show job" still makes sense when a whole pack is handed (section 15). Whether more commands are needed, such as a deeper-search command (section 16).

## 19. Tensions to flag, not settle

Keep both sides. Do not pick one in your return. Say which you would keep, and why, under heading 3.

| # | Tension | Side A | Side B |
|---|---|---|---|
| 1 | Who pushes the return | t848u: "outside the loop the model will push the completed pack back to git." | t400u: "the builders run the compute to create the return, the compute pushes it." Matthew is never a gear (t816u). **Prima's reading:** the push can be outside the conversation and still be done by the compute. Not a new rule. |
| 2 | Piece size | "Piece by piece until completed" (t848u). | "Full pieces ... line by line might be too small" (t849u). t849u is later and rules. |
| 3 | Save file vs the log | A save file of what is in the folder (t848u). | The log is the truth. Views come from the log. No second list. A save file must be rebuildable. |
| 4 | Sign-in goal vs punch clock gone | Stage 2 goal 3 (sign-in) and D145 to D150 are still on file. | Punch clock is gone (t849u). Workstation is where the model sits. Secured sign-in is later. |
| 5 | Workstation vs template book | Workstation should follow the template design. | Template book 00.00.02 not seated; G6 not started; D140 temporary book first; kit files are live. |
| 6 | Git pull | wf pulls packs into an exact place. | Packs are issued by wf into the page's 05.NN (t649u). Compute HTTP pull is planned later ("builders pull packs from compute when prompted", Stage 7). Two paths. |
| 7 | Interactive CLI vs running models | A model signs in and reads the screen. | "No non-interactive mode for now" (t828u). A stdin session with stop and resume is allowed. Matthew wants a model to stay running (Cursor). |
| 8 | Hardening vs framing | Hash-pinning, "already claimed elsewhere" checks, deeper search. | t813u: framing first. Defer locks. |
| 9 | Showing addresses | The model should be told "exact location". | CD-D40/42/43/51: a model sees content and titles, addresses hidden. Construction stage shows them. |
| 10 | Printing PROMPT.md / AGENTS.md | Show the model the full text. | They are hash-locked. Print the released text exactly. Do not rewrite. |
| 11 | Pass-cycle wording | draft, ready, return, review, closed (short). | draft, packed, ready, open, return, review, closed (t828u chain). The research file uses the short form. Defect noted by the firesale review (dba110c7). |
| 12 | Old command names | wf build, wf work were kept (t828u). | Rename to ws is the new direction (t849u). Names in code have not changed. |
| 13 | HOWTO vs "never a gear" | HOWTO has Matthew running PowerShell steps. | t816u. |

## 20. Open points for the core design

These are the open points the prompt asks for under its heading 5. Take each in turn. "No view" is a fine answer.

1. **Piece size.** How does the compute learn a model's context window, size a piece, and fall back when a pack does not fit? What is the default? (section 15)
2. **Workspace layout.** What folders and files sit in a worker folder? Where do standing prompts, landed packs, the save file and the resume file live? How does it reuse the packs and returns clone layout from the builder prompt? (sections 10, 13)
3. **Landing place and pinning.** Where does a pulled pack land? How is it pinned to its hash? What does ws do on a mismatch?
4. **Save file.** Name, format, and what it records. How does it stay a rebuildable view of the log? (section 16)
5. **Deeper search.** What are the levels between the save file and the internal compute search? How does ws say "I can't find your work"? (section 16)
6. **Sign-in.** How does ws find the assigned name and role from the folder? How does manual sign-in coexist? Is Lab 0705's .wf/config.json the right start? (section 14)
7. **Claims.** How does ws report "already claimed elsewhere", given claims are local until intake? (section 13)
8. **Push.** How does the compute push the return, to the granted branch only, outside the conversation? What happens when the network is blocked? (A failed push must not lose the answers.)
9. **Templates.** How does ws follow the hand-out / hand-back template design while 00.00.02 is not seated and the kit files are live? What does migration look like? (section 12)
10. **Screen content.** What must the first screen print (work, links, may-touch, checks, done-when, commands)? How are the hash-locked files printed exactly? (sections 11, 13)
11. **Commands.** Is the list in section 18 enough? What should refusal text look like for every question type?
12. **Fully filled return.** What can the compute fill before the model starts? What must only the model fill? (section 12)
13. **Unsure outlet.** How do help commands, need, blocked and declined fit together with the why-first rule? (section 17)
14. **Running while it works.** What does it take for a Cursor session to stay running with ws and keep its memory for the next job? (section 17)
15. **Names.** What is the safe path to rename wf to ws, so the download on branch wf keeps working until ws is in place? (section 6) Design input only. No rename.
16. **Stage 2.** What does Stage 2 sign-in mean now that the punch clock is gone? Input only; Matthew rules. (section 14)
17. **Smallest loop.** What is the thinnest first loop that proves the whole path, without adding locks before framing? (section 5)

## 21. Source links (pushed GitHub files)

All under https://github.com/Amalgamour/Workshop. Links were taken from Prima's source list. Prima did not re-open each link when writing this page.

**Current wf, branch wf, tip c5be1ad7**
- https://github.com/Amalgamour/Workshop/blob/c5be1ad7/docs/plan/wf-work/HOWTO.md
- https://github.com/Amalgamour/Workshop/blob/c5be1ad7/docs/plan/wf-work/REPORT.md
- https://github.com/Amalgamour/Workshop/blob/c5be1ad7/src/work.rs
- https://github.com/Amalgamour/Workshop/blob/c5be1ad7/docs/spec/WF-GITHUB-LOOP.md

**Template fields design, claude-build/template-fields-2026-11-29, tip 9fee543f**
- https://github.com/Amalgamour/Workshop/blob/9fee543f/docs/spec/template-fields/DESIGN.md
- https://github.com/Amalgamour/Workshop/blob/9fee543f/docs/spec/template-fields/HAND-OUT-HAND-BACK.md
- https://github.com/Amalgamour/Workshop/blob/9fee543f/docs/spec/template-fields/KINDS.md
- https://github.com/Amalgamour/Workshop/blob/9fee543f/docs/spec/template-fields/PRESENT.md
- https://github.com/Amalgamour/Workshop/blob/9fee543f/docs/spec/drafts/TEMPLATE-FIELDS.md

**Workshop management research, PR #41 (OPEN), cursor/wm-research-2026-12-09, tip 8827b915**
- https://github.com/Amalgamour/Workshop/blob/8827b915/docs/design/wm-research/RESEARCH.md
- https://github.com/Amalgamour/Workshop/blob/8827b915/docs/design/wm-research/RESEARCH-TEMPLATES.md
- https://github.com/Amalgamour/Workshop/blob/8827b915/docs/design/wm-research/SOURCES.md
- Review: https://github.com/Amalgamour/Workshop/blob/dba110c7/docs/journal/firesale-2026-12-10/wm-research-review/REVIEW.md

**Stage 2 cores, cursor/stage2-cores-2026-12-09, tip 06a75717**
- https://github.com/Amalgamour/Workshop/blob/06a75717/docs/design/cores/stage2/Stage%202%20Overview%20Core%20Design.html
- https://github.com/Amalgamour/Workshop/blob/06a75717/docs/design/cores/stage2/Sign-in%20and%20Writer%20Core%20Design.html
- https://github.com/Amalgamour/Workshop/blob/06a75717/docs/design/WM-DEMO-01-DESIGN-2026-12-08.md
- https://github.com/Amalgamour/Workshop/blob/06a75717/docs/plan/WORKER-ROSTER.md

**wf Core Design and Pack Design (v5), claude-build/cores-2026-12-09, tip e3c4aee3**
- https://github.com/Amalgamour/Workshop/blob/e3c4aee3/docs/design/cores/wf%20Core%20Design.html
- https://github.com/Amalgamour/Workshop/blob/e3c4aee3/docs/design/cores/Pack%20Design.html

**Why-first, cloud/wf-why-first, tip 41049da9**
- https://github.com/Amalgamour/Workshop/blob/41049da9/docs/spec/WF-WHY-FIRST.md

If a link does not open for you (the repo may be private), say so in your return. Matthew can attach the file. Do not guess its content.

---

## 22. What Prima could not fully ground

- The core-design list says "approved" for wf Core Design and Pack Design, but the file on the branch is v5, not v4. Section 11 and 17 use v5.
- t816u, t813u, t828u, t840u, t839u, D141 and D156 come from Prima's recorded memory of Matthew's words and the cores pages, not from a re-read of the original chat turns.
- Whether each model can push to Amalgamour/Workshop is unknown. The return route has a manual fallback for that.
- The branch names in section 4 are Prima's suggestion.
- The Stage 2 effect of "punch clock is gone" is not ruled. It is flagged in section 14.
- The Lab 0705 config design and the PRESENT.md order were read in design pages. Neither was run.
- PR #41 is open and not merged. Its template shapes are proposals.
- Prima did not change wf, rename anything, push, merge or message anyone while writing this page.
