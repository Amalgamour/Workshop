# Your reading of the workstation

The Workshop holds the work and its record. The workstation is where a worker sits down and does it. A fresh worker should be able to open its assigned folder, sign in, and get a complete piece of work with the links, grant, checks, and return fields it needs. The screen should give the worker that context before asking it to report anything.

The practice run proved the first skeleton loop. Section 11 explains the gap. The worker had to know the page address. It was pointed to sealed files and then asked questions a job at a time. The guided loop should find the assignment and present the paired hand-out and hand-back in a useful size. Start with the full pack when it fits. Keep the thread of the work when it needs to be split.

I would keep the model session alive across jobs in the fixed set of Cursor sessions. I would also make one pass resumable from the workstation and Git records. A saved model session can keep useful context. A fresh model must still be able to recover the current work, evidence, and questions from the records.

This is design input for Cursor. The attached work order, including its trial transcript and decision references, is the source for this return. Its linked source files were not independently reviewed.

## A proposed core-design outline

| Section | What Cursor should specify |
| --- | --- |
| Entry and identity | How the assigned folder resolves the worker and role. How manual sign-in works for a test session. |
| Workspace and pack intake | The pack and code checkout layout. How a published pass lands and is matched to its seal and start. |
| Find work | How the save view, local pages, and current published records lead to an assignment or a useful explanation. |
| Present the template | How the hand-out and hand-back appear together. How full pieces are sized and which links travel with them. |
| Work and recover | How the worker gives a why, asks for help, saves progress, and resumes the same piece. |
| File and deliver | What the compute fills, what the worker writes, and how the local return becomes a confirmed Git delivery. |
| Model session | How the existing runner stays attached, hands the same session its next job, and reconnects to saved work. |
| First proof and later migration | The smallest guided loop. The order for file updates, template migration, and the eventual rename. |

## Conflicts with recorded decisions

These are readings for the core design. The recorded rulings remain in force.

| Decision or tension | What conflicts | My recommendation |
| --- | --- | --- |
| t848u, t400u, t816u | “The model will push” versus “the compute pushes it.” | Keep the push outside the guided conversation. Have the worker invoke the compute and let the compute deliver the filed return. Matthew remains outside the routine path. |
| t848u and t849u | Piece-by-piece guidance could be read as line-by-line prompting. | Follow the later full-piece ruling. Split at meaningful work boundaries when the context budget requires it. |
| t848u, t849u, section 16 | A folder save could become another list of official work. | Make the scan rebuildable. Keep official pass state in the log. Keep the local resume record separate. |
| t849u, S2-D13, D145–D150 | The punch clock is gone. Stage 2 still has approved sign-in language and related rulings. | Follow t849u for the workstation. Leave the Stage 2 text in place until Matthew rules on what to retain or retire. |
| D2, D140, CD-D34 | The workstation needs templates now. Book 00.00.02 is unseated. | Use the live kit version during framing. Keep a single presentation path so the source can move when the template book is seated. |
| t649u–t651u and section 13 | Git pull into a known location versus packs living in the page's 05.NN space. | Land the published page tree at the same relative path. Treat a future compute pull as another way to obtain the same sealed material. |
| t828u, t839u, t840u | Interactive CLI versus a continuing Cursor session. | Keep the interactive command words and a live runner session. Trial the startup and resume path without adding a non-interactive mode. |
| t813u and listed hardening ideas | Framing first versus distributed claims and broader enforcement. | Use one worker and one assigned pass for the first proof. Report observed claims and uncertainty. Defer cross-host locking. |
| CD-D40, D42, D43, D51 | Construction needs exact paths. Later worker presentation hides addresses. | Keep exact identity inside the compute. Use construction refs for debugging now and labels from the assigned book for the later view. |
| t373u, t378u and section 13 | A helpful screen may tempt the renderer to rewrite sealed files. | Print released text exactly. Put screen guidance and navigation outside that text. |
| t828u and section 19 | Research shorthand omits states that the full pass cycle uses. | Use the approved cycle and its packed and open substates in the core. Show a short label only where it preserves the actual state and next action. |
| t828u and t849u | The old commands remain in use while the direction is workstation, or ws. | Follow the new name in the design. Keep the existing download and command entry points until the new entry is proved. |
| t816u and the practice HOWTO | The practice path depends on Matthew typing PowerShell steps. | Put setup and delivery in the tool path. Leave rulings and the Stage 1 decision with Matthew. |
| D141 and D156 | “Full authority inside the page set” can be read to include close. | Carry the specific close rule into the authority table. A set grant leaves close with the authorized Lead or Prime. |

## Risks

| Risk | How to catch it |
| --- | --- |
| A cache offers old work after a pull fails. | Show the last verified ref and whether the scan is current. Recheck before offering a claim. |
| The worker starts in the wrong checkout. | Show the assigned folder, branch, and start commit. Compare them with Git before the first edit. |
| A missing link causes the model to guess. | Use a real pack with a missing required link. The first screen should surface it with a next action. |
| A context split loses a grant or dependency. | Try a pack that does not fit in one delivery. Confirm each piece carries its applicable scope, Done-when, and required links. |
| Stop or a crash loses the worker's answers. | Restart with a fresh agent. Confirm the same piece, why, answers, and linked evidence are available. |
| Local claim status is mistaken for a global lock. | Test a stale view. Distinguish a visible claim from claim state that has yet to reach the shared record. |
| A push lands just before a disconnect. | Reconcile the remote using the return commit before attempting delivery again. Keep the local return while the outcome is uncertain. |
| A long session carries instructions from the previous pass. | Show the new pass, seal, grant, and active worktree at each assignment. Check which one the runner actually uses. |
| A filled return implies work the worker did not do. | Inspect field ownership. Verify that generated facts and worker judgments are distinguishable in the return. |

## Answers to the open points (section 20 of this file)

| # | Proposed answer |
| --- | --- |
| 1. Piece size | Start with one configured context budget per runner profile. Reserve space for tool results, answers, and existing session context. Default to the full pack if it fits. Split at work-card or dependency boundaries otherwise. Carry the pack identity and essential instructions across pieces. If even one coherent piece will not fit, show what needs to be reduced or change to a suitable runner. |
| 2. Workspace layout | Reuse a run root with the packs checkout and its code checkout under `work/`. Keep standing prompts and assigned worker configuration at a known location in the run root. Keep the scan and pass-specific resume data separate under `.workshop/`. Preserve the existing builder checkout layout where practical. |
| 3. Landing and pinning | Read the published page at the issued Git ref. Land the pass under `pages/<page>/05.NN/` and resolve any shared AGENTS reference as printed. Use the existing seal verification for the pack and views. On a mismatch, show expected and observed identity, keep the local data for diagnosis, and withhold that pack from the ready list. |
| 4. Save file | A proposed name is `.workshop/workspace-scan.json`. Record schema version, scan time, source refs and page entry, and the found, missing, and stale items. Write the complete scan atomically. A fresh scan can recreate it. Unfiled model answers belong in the pass resume file and need their own recovery. |
| 5. Deeper search | Check the save view, then scan the local published pages, then refresh the configured pack remote and scan again. Later, add the authorized internal search. Say where each search looked. Distinguish no matching work in a current scan from a missing ref or an unreachable remote. |
| 6. Sign-in | Start with the small Lab 0705 idea. Load the assigned name and location from local config and derive role from the assignment. Print what was resolved. Keep manual sign-in as an explicit dev path in a test workspace. Authentication and cloud access follow D139 and D143. |
| 7. Claims | Show a claim when the current shared record contains one and show local session state separately. State when remote claim visibility is incomplete. The first loop uses one assigned worker. Defer cross-host arbitration until there is a shared record that can enforce it. |
| 8. Push | File the local return first. After the loop, use the compute to deliver it through the recorded route and verify the remote result. Preserve the answers, return file, and commit when offline. On retry, reconcile an uncertain prior delivery. If the branch moved or delivery needs authority, report the exact ref and state. |
| 9. Templates | Use the live kit files for the first loop. Keep field ownership, presentation order, and template version explicit so the renderer can later take its source from the temporary template book. Verify older packs with the version that sealed them, per CD-D34. |
| 10. First screen | Show worker and assignment, pack state, goal, grant, Done-when, checks, stop conditions, and required links with one line on each link's purpose. Give the available commands. Display the paired hand-back before work starts. When showing PROMPT or AGENTS, keep the released text intact and print navigation separately. |
| 11. Commands | Use the agreed set first. Keep `show job` useful as the worker's current reference even when it receives the full pack. Every refusal should give the reason, the accepted form or choices, and one valid next action. A conflict about scope should point to the lead who can resolve it. Add deeper search or routed questions when the first run proves where the command gap is. |
| 12. Fully filled return | The compute can fill page and pass, pack hash, start and return refs, changed paths, and captured tool output as those facts become known. The worker fills the why, status, what it did, issues, pack assessment, and any judgment about completeness. Keep the last numbered note and include worker notes in the return. |
| 13. Unsure outlet | Help and answers cover navigation and field format. Use need for a decision or input that another actor can supply, blocked when progress cannot continue, and declined when the worker concludes a job should not proceed under its current terms. The worker gives a short why for that status and what would change it. |
| 14. Running session | Keep the fixed Cursor session, with the workstation providing the current work and recording progress. Trial attaching, stopping, and reconnecting the same session. On the next job, confirm the new workspace and pass before editing. Resume must also work for a fresh model with the saved records. |
| 15. Names | There is no rename in this return. During the later rebuild, prove the ws entry point and the old download side by side. Publish the change in the setup notes, then retire old entry points only when that policy is ruled and the new path is proved. |
| 16. Stage 2 | Keep the manager goal of seeing who is working as a candidate for a read view over workstation and page events. Local workspace entry can be proved now. Matthew still needs to rule on Stage 2 goal 3 and the punch-clock items that it replaces. |
| 17. Smallest loop | Use one local worker and one real issued two-card pack in a scratch book. The worker starts with its folder and name. Land the pack, discover it, read one required link, present the whole piece, and make a return. Stop once after the first card and resume. Deliver through the compute to Git and let a fresh checker trace the exact diff and the two whys. Record any outside prompt or manual transfer as a gap in the loop. |

## Questions for Matthew (only if no ruling covers them)

1. Should Stage 2 goal 3 become “show which worker is active using workstation and page events,” or should it wait for a later secured sign-in? Please also name which of D145–D150 and the punch-clock work order should be retired. Checked t849u, t848u, D139, D143, S2-D13, and D145–D150 as recorded in section 14.
