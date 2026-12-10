# WORKSTATION RETURN: CLAUDE
### Design input for the workstation (ws) core design

- Date: Thursday, Dec 10, 2026
- From: Claude (design and ideas only, t724u)
- For: Matthew, then Cursor (core design)
- Answers: WORKSTATION-COLLAB-2026-12-10.md
- Status: design input. Not a decision. No code. Nothing renamed, built or merged.

**What I read.** The whole work order. I also read these sources at their pinned commits, from a local clone:

| Source | Commit | Read? |
|---|---|---|
| docs/spec/template-fields/PRESENT.md | 9fee543f | Yes |
| docs/spec/template-fields/HAND-OUT-HAND-BACK.md | 9fee543f | Yes |
| docs/spec/WF-GITHUB-LOOP.md | c5be1ad7 | Yes |
| docs/spec/WF-WHY-FIRST.md | 41049da9 | Yes, the first part |
| Lab 0705 `.wf/config.json` design | not found | **No.** I could not find the page. My notes on it come from section 13 of the work order only. |
| Everything else in section 21 | | Not opened. I did not guess at what they say. |

---

## 1. Your reading of the workstation

- **What it is.** ws is the desk where a model sits to work. The Director and Prime have desks. ws is the model's desk.
- **What it does.** It finds the work, shows the work, takes the answers back, and sends the return home. The model does the thinking. ws does the fetching, checking and filing.
- **What is wrong today.** wf work is a report card. It asks questions before it shows the work. It names PROMPT.md but does not print it. It does not show links, may-touch, stop-if or checks. When it refuses an answer, it does not say what would pass.
- **The main turn.** Show first, ask after. The hand-out comes first: the work, the frame and the links. Then ws asks only what the hand-back needs.
- **One template, two sides.** The hand-out and the hand-back should print from the same template version, so they cannot drift.
- **One truth.** The page log stays the truth. Everything else ws writes is a view (the save file, the screens) or a working copy (the resume file). A view can be rebuilt at any time.
- **The size of a hand is a setting.** By default, ws hands over the whole pack. If the pack is too big for the model, ws hands over less.
- **The thinnest loop first.** One folder, one pack, one return, pushed by the compute. Locks come later (t813u).

---

## 2. A proposed core-design outline

This is a proposal. Cursor decides the core design.

| # | Heading | One or two lines |
|---|---|---|
| A | Purpose and frame | One station, one worker, one folder. ws is the compute's face to a model (C1). It does not grade meaning. |
| B | The worker folder | The known layout: config, standing prompts, landed packs, work clone, save view, resume files, outbox. See answer 2. |
| C | Landing a pack | Pull the packs branch (fast-forward only), find this worker's pack, check its hash against the log, and stop on a mismatch. |
| D | Folder check and save view | Scan the folder against the log. Write the save view. Say what is ready, claimed, returned or missing. |
| E | Sign-in | Read the name and role from the folder config and ask the model to confirm them. Manual sign-in stays for dev and testing. |
| F | The hand | Hand out the right amount (by default the whole pack), with the frame always included. |
| G | The first screen | A fixed order: who and where, the work, the frame, the links, the checks, what to hand back, and the commands. |
| H | Commands and refusals | The six agreed commands, plus a few more. Every refusal says what would pass. |
| I | Answers and outlets | The why-first order. done, partly-done, need, blocked and declined are all normal answers. |
| J | Filing and pushing | File the return locally, then the compute pushes it to the granted branch. If the push fails, nothing is lost. |
| K | Resume | Put the model back on the same piece and show that piece again. |
| L | Templates now and later | Use the kit templates now. Switch to the 00.00.02 seat later. The screens stay views either way. |
| M | Names | wf keeps working until ws is in place. See answer 15. |
| N | Deferred on purpose | A list of the locks that wait until after framing (t813u). The list makes them visible without building them. |

---

## 3. Conflicts with recorded decisions

I found **no ruling I would overturn**. Below are the section 19 tensions, with the side I would keep. Every old ruling stays in force until Matthew rules.

| # | Tension | Side I would keep | Why |
|---|---|---|---|
| 1 | Who pushes the return | **t400u: the compute pushes.** I read t848u's "outside the loop" as *when* the push happens, not *who* does it. | This fits t816u (no one is a gear). The model does not need git skills. |
| 2 | Piece size | **t849u: full pieces.** It is later, so it rules. | The default is the whole pack. A smaller piece is the fallback. |
| 3 | Save file vs the log | **Both, with the log on top.** The save file is a view, rebuilt on every check. | This avoids a second list that drifts. |
| 4 | Sign-in goal vs punch clock gone | **No view.** Leave D145 to D150 and goal 3 standing. | Matthew rules on this. See answer 16. |
| 5 | Workstation vs template book | **Both.** ws follows the hand-out and hand-back shape now, rendered from the kit files (allowed until migration). | 00.00.02 is not seated, and D140 says a temporary book comes first. |
| 6 | Git pull | **Both.** Prima issues packs into 05.NN (t649u). ws pulls the packs branch. The compute HTTP pull comes later (Stage 7). | These are two steps of one path, not two paths. |
| 7 | Interactive CLI vs running models | **t828u: interactive only.** A Cursor model runs the session in its own terminal and stays running. | This may touch a ruling. See question 1 (handing back a whole filled return in one go). |
| 8 | Hardening vs framing | **t813u: framing first.** One small exception, offered for Matthew's call: the pack hash check *reports* a mismatch and stops. It builds no other guard. | The ruling to print the hash-locked text exactly needs to know the text is the released text. |
| 9 | Showing addresses | **Both, by stage.** ws knows exact places. The model sees addresses in the construction stage. Later, it sees content and titles only (CD-D40/42/43/51). | The screens are built so addresses can be hidden later without a redesign. |
| 10 | Printing PROMPT.md / AGENTS.md | **The hash-locked rule.** Print them byte for byte, between clear markers, with the hash shown. | No rewrite and no re-wrap. |
| 11 | Pass-cycle wording | **The t828u chain** (draft, packed, ready, open, return, review, closed). The save view shows the main state and the sub-state. | The short form drops packed and open, which ws needs in order to say "claimed". |
| 12 | Old command names | **Both, for now.** The wf names stay until the rename step (step 3). | t849u sets the direction. The code has not changed. |
| 13 | HOWTO vs "never a gear" | **t816u.** | HOWTO is an "update our files" item for step 2. I did not edit it. |

---

## 4. Risks

| Risk | How to catch it |
|---|---|
| The save view drifts from the log | Rebuild it on every sign-in. If the old one differs from the rebuild, say so on screen. |
| A landed pack does not match its pinned hash | Recompute the hash when the pack lands. If it differs, stop before the first screen and name the file. |
| The whole pack does not fit the model's context | Size the hand before handing it over. If the pack is too big, split it and say so: "Part 1 of 3". |
| The context-window number for a model is wrong | Treat it as a setting that a person sets, not one a model guesses. Show it in the session header. |
| The wrong folder or name writes a wrong actor into the log | Sign-in reads the folder config and asks the model to confirm. A mismatch stops the session before anything is written. |
| Two machines claim the same pass | Not caught yet (claims stay local until intake). Print a plain line that says so. See answer 7. |
| A push fails and the answers are lost | File the return locally first. The push is a separate step that retries. The save view shows "filed, not pushed". |
| The screen is too long, so the model skims it | Keep the frame short and on top. Long texts go behind show commands, but the hash-locked text is never cut. |
| The model fakes a why to look finished | This is not a ws job (the compute checks shape only). The checker compares each why to the job's reason (why-first rule). |
| The rename breaks Matthew's wf download | Keep the wf name working until ws has shipped. See answer 15. |
| ws grows locks before the loop works | Keep the deferred list from outline heading N. Anything on it waits. |

---

## 5. Answers to the open points in section 20

### 1. Piece size
- **Default:** the whole pack (t849u).
- **The model table:** a small table, set by a person, that gives each model's name and its context window. ws reads it. It never guesses.
- **Sizing:** count the hand-out, the linked pages it must print, and the hand-back form. Compare that with a share of the window. Half the window is a sensible starting share, because the model needs room to work.
- **If the pack does not fit:** split it by jobs, in order. **Every piece carries the frame** (goal, may-touch, stop-if, done-when, links list). Only the jobs are split.
- **Adjusting:** a per-worker setting in the folder config. A per-pack override in the pack. The smallest piece is one job.

### 2. Workspace layout
I would reuse the builder-prompt layout and add one folder to it.

| Place | What it holds |
|---|---|
| The run folder | A clone of the packs branch, as today. Packs land at `pages/<page>/05.NN/`. |
| `work/` | A clone of the returns branch, as today. The work branch is made here. |
| `.ws/config` | Who this folder is for: worker, role, remotes, granted branch, hand size, model name. It plays the part of Lab 0705's config. |
| `.ws/standing/` | The standing prompts for this worker. They are shown once per sign-in, not once per job. |
| `.ws/folder-view` | The save view. See answer 4. |
| `.ws/sessions/` | The resume files (today: `.workshop/work-sessions/`). |
| `.ws/outbox/` | Returns that are filed but not yet pushed. |

Until the rename, the folder can be called `.wf/`.

### 3. Landing place and pinning
- The landing place is `pages/<page>/05.NN/` in the packs clone. It is already exact, and the builder prompt already uses it.
- To pull, ws fetches and fast-forwards only. It never merges or forces.
- To pin, ws recomputes the pack hash and compares it to the hash in the page log.
- **On a mismatch:** stop before the first screen. Print which file differs, what hash was expected and what hash was found. Tell the model to report it as `blocked`. Do not walk a changed pack.

### 4. Save file
- **Name:** `.ws/folder-view`. It is a view, not a save, so the name says so.
- **Format:** a small machine-readable file. ws prints it on screen as a table.
- **The top line says:** "View. Rebuilt from the log on every check. Do not edit."
- **It records:**

| Item | Example |
|---|---|
| When checked, which ws, which folder | time, ws revision, path |
| Branch tips seen | packs SHA, returns SHA |
| Worker | from `.ws/config` |
| For each page here | pass, state from the log (ready, claimed here, returned, closed), whether the hash matches |
| Linked pages | present or missing, shown before the first job |
| Outbox | filed, not pushed |

- **How it stays a view:** ws throws it away and rebuilds it from the log and the folder on every check. Nothing reads it as the truth.

### 5. Deeper search
| Level | What ws does |
|---|---|
| 0 | Read the save view. |
| 1 | Fetch the packs branch again and rebuild the view. The pack may have been published since the last pull. |
| 2 | Look in this worker's other known folders on this machine (from the roster), read-only. |
| 3 | Say plainly that it cannot find the work. List what was searched and where. Offer `need` to send the problem to a lead. |
| 4 (later) | Escalate to the compute's internal search. |

A new command, `find <page number or title>`, runs levels 1 to 3.

Example "can't find" text: "I can't find your work. You said page 10.10.10.9091. I looked in: the folder view, the packs branch at <SHA>, and grok1/. None of them has a ready pack for you. Type `need` to ask a lead."

### 6. Sign-in
- ws reads the name and role from `.ws/config`. It shows "You are Grok-3, builder, in D:\Git\grok3. Right? yes / no".
- If the answer is no, stop and say how to fix the config. Write nothing to the log.
- **Manual sign-in** stays, for dev and testing (t849u). It is a command, `sign-in as <name> <role>`. The session record marks it as manual.
- An unknown name is still treated as a temp worker (t492u). The screen says so.
- Lab 0705's config looks like the right start. I could not read that page, so this view rests on section 13 of the work order only.

### 7. Claims
- **First loop:** print one honest line: "Claims are local until intake. This pack was handed to you only."
- **Later (a lock, so it waits for t813u):** push a small claim entry to the returns branch at claim time. Then the folder check of another machine can say "already claimed elsewhere".

### 8. Push
- After the model finishes, the compute uses the existing `return --push` path, which already exists for builders on the command line (WF-GITHUB-LOOP). It pushes only to the branch named in the pack.
- **Order:** commit locally, file the return in the outbox, and only then push. The push retries 3 times and is never forced.
- **If the network is blocked:** the return stays committed and in the outbox. The save view shows "filed, not pushed". The next sign-in tries the push first. The answers are never lost.

### 9. Templates
- **Now:** render from the kit files (`templates/vN`). Print the hand-out and the hand-back from the **same** version, the one recorded in the pack.
- **Fill compute-owned fields itself**, for example the pack hash. This matches HAND-OUT-HAND-BACK, which already plans to move `pack` to compute-filled.
- **Migration:** only the source changes. The source moves from `templates/vN` to the seated template page in 00.00.02. The screens stay views. No second template store.

### 10. Screen content
The order of the first screen:

| # | Block |
|---|---|
| 1 | Who and where: worker, folder, page and title, pass, hand size |
| 2 | The work: goal, done-when |
| 3 | The frame: may-touch, must-not, stop-if, axioms |
| 4 | The jobs, or this piece of them |
| 5 | Links: title, and one line on why each matters |
| 6 | Checks that will run |
| 7 | What you hand back: the fields, which are filled already, and what each accepts |
| 8 | Commands |

**Hash-locked files:** print the released text exactly, between a begin line and an end line that carry the file name and hash. No re-wrapping. If the text is long, the screen says "Type `show prompt` for the full text", and that command prints it whole.

### 11. Commands
The six agreed commands, plus:

| Command | What it does |
|---|---|
| `show return` | The hand-back form: what is filled, and what is still to fill. |
| `show prompt` | PROMPT.md and AGENTS.md, exactly as released. |
| `find` | The deeper search (answer 5). |

**Refusal text, one shape for every question type:** "Not accepted. This question takes: <form>. Example: <example>. Type `answers` for more."

| Question type | Example of the form it prints |
|---|---|
| Choice | one of: done, partly-done, need, blocked, declined |
| Coded line | none, or wNN \| blocking=yes/no \| note: ... |
| Yes / no | yes or no |
| Free text | any words, not empty, not starting with `<` |

### 12. Fully filled return
| Who fills it | Fields |
|---|---|
| Compute, before the model starts | page, pass, title, pack hash, start SHA, branch, template version, worker, time started |
| Compute, at the end | changed files, commit SHA, check results, time finished |
| Model only | each job's why, status, did and issues; done, noticed, proof, not done, unprompted, overflow; pack review; design review |
| Person | grant, override |

### 13. Unsure outlet
| Word | Meaning | Does it change state? |
|---|---|---|
| `help`, `answers`, `show ...` | "Tell me more." | No |
| `need` | "I need something to carry on." It goes to a lead. | Yes |
| `blocked` | "Something outside stops me." | Yes |
| `declined` | "This task is wrong or will fail." It needs a short report. | Yes |

The why comes first for every job, whatever the answer (t637u). A declined job always carries its why. A lead can override a decline as a new step, never as a rewrite.

### 14. Running while it works
- The Cursor model starts ws in its own terminal and keeps the session open (interactive, t828u).
- When a pack is done, ws prints the next ready pack for this worker, so the same session can take it (t840u).
- ws never times out a session. stop and resume cover breaks.
- The model's memory is Cursor's. The resume file and the save view are the backup, not a second memory.

### 15. Names
1. Ship ws as a **second name** for the same tool. wf still works.
2. Change the docs and prompts to use ws.
3. Release ws on its own branch. **Branch wf stays unchanged** until then, so Matthew's download keeps working.
4. Later, wf prints "now called ws" and still runs.
5. Retire the wf name last, on a ruling.

This is design input only. Nothing has been renamed.

### 16. Stage 2
Input only. Matthew rules. One possible reading: Stage 2 goal 3 ("add sign-in") becomes "the Workshop Manager reads ws sign-ins". A ws sign-in is a record of who sits at which station, so the Manager does not need its own sign-in. I have **no view** on which of D145 to D150 retire.

### 17. Smallest loop
| Step | In the first loop |
|---|---|
| 1 | One worker folder (for example grok3) with `.ws/config` and its standing prompts |
| 2 | ws pulls packs (fast-forward only) and checks the hash (report and stop only) |
| 3 | ws writes the folder view |
| 4 | ws reads the name from the config and asks the model to confirm |
| 5 | ws prints the whole pack: hand-out, links and hand-back form |
| 6 | The model answers, why first |
| 7 | Checks run, and the return is filed locally |
| 8 | The compute pushes with the existing `return --push` |

**Left out on purpose:** deeper search beyond level 1, "claimed elsewhere", hidden addresses, split hands, and the Stage 2 link.

---

## 6. Questions for Matthew

| # | Question | Rulings checked |
|---|---|---|
| 1 | You said a model "can even hand its fully filled return" (t849u). May it paste all its answers at once, as a filled form, **inside** the interactive session? Or does that count as the non-interactive mode t828u ruled out for now? | t828u, t849u, t816u |
| 2 | The pack hash check (stop on mismatch). Is it part of the framing, because exact printing needs it? Or is it a lock to leave for later? | t813u, t373u, t378u, hash-locked printing (section 13) |

Hand-back route: pushed to branch `collab/workstation-claude-2026-12-10` in Amalgamour/Workshop, path `docs/design/workstation-collab/WORKSTATION-RETURN-CLAUDE.md`. Not merged. No pull request.