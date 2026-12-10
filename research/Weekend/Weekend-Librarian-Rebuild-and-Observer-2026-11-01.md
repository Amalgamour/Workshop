# Weekend Report — Librarian Rebuild / Observer / SoF
## Progress through November 1, 2026

**Project owner:** Matthew John Fisher  
**Organization:** AM Cognition Labs  
**Report type:** Research memoir / architectural case-study record  
**Status:** DRAFT for the Director's review. Historical record, not governing law or authorization to execute archived commands  
**Coverage:** October 21 to November 1, continuing the October 20 early report  
**Preparation:** Compiled with SM-Bot from Matthew's own messages, the Observer's (Buildabot's) work log and daily progress reports #1 to #5, and the earlier weekend reports. Observer material is as reported in the project's records and was not independently verified for this report. No repository, branch or test was inspected or rerun to prepare it.

---

# 1. What Changed Since October 20

The October 20 report ended with Librarian carrying more of its own operations: an addressed rebuild book, a pack-and-return cycle, and a wrong pack that compute stopped before it could be imported.

Matthew's own account of the following days was blunt:

> "This was a rough week. worldcraft moved forward. MY syncing worked well. But librarian stalled bad. So I have moved to a new rebuild of librarian under a new model, with sync being part of the process. I think this will help before returning back to worldcraft."

So this period is mostly about a restart. Before the stall, he had been using grok.com as Prime and passing packs through git to a local Grok build. He also felt that colab, the independent cross-model review, had not yet been added back into the design. The new rebuild runs on a shared `workshop` branch. Codex acts as Prime there, with Grok and Claude as builders.

The second change is a new role. On October 26 the Director approved a scoped pilot for an Observer: an independent reviewer outside the build loop that reads the records, writes advisory notes, and never approves anything. From October 27 it also checked the workshop every two hours and sent a daily progress report.

The third thread is SoF ("Science of Fiction"), a game-master kit built in its own repository. It is being built to replace a friend's older test system.

The record for October 21 to 25 is thin. It consists of Matthew's own messages, not files or commits seen by the Observer. Most of the detail below covers October 26 to November 1.

On October 25–26 Matthew also noted:

> "We have 8 sessions working right now :)"

# 2. The Stall Was Answered With a Restart, Not a Patch

The October 20 report described a rebuild that was continuing strongly. Within days Matthew judged that Librarian had "stalled bad." The records available here do not say exactly what failed. His own message names the remedy rather than the cause: a new model in the Prime seat and syncing built into the process from the start.

This repeats a pattern from earlier reports. A kernel rebuild is not treated as starting from nothing. The ideas that survive are carried forward and their expression changes. The Observer's setup notes record that the older pack-lint watch on the abandoned `rebuild` branch was paused on October 26. That branch appears to be the line of work the October 20 report described, but this report has not confirmed the link.

What the record supports is the decision and how fast the new structure came up. It does not establish why the earlier line stalled, or whether the new one avoids the same problem.

# 3. An Observer Was Added Outside the Build Loop

The Observer design was approved on October 26 for a manual pilot. Its rules are narrow:
- it is advisory only;
- it writes only its own named review or note file;
- it reads the records but never runs the code it reviews;
- it keeps fact, claim, inference and "cannot verify" apart;
- it never closes a review or approves anything.

The pilot review looked at one early return from the new workshop and raised seven findings. One was a plain false claim. The return said a contents page did not list a certain page, when it did, and the matching folder was missing from the tree. That return had passed every byte check.

The Observer's log records the lesson in one line:

> "A hash proves the bytes are unchanged, not that the sentences about them are true."

Prime answered all seven findings on the page. It added to the record rather than rewriting it, kept the Observer's text unchanged, and did not treat the Observer as approving. One fix was a new contents page backed by a checker. Two findings needed the Director, and stayed open until October 29.

From October 27 the Observer also published short notes for Prime on a separate reviews branch: one new file per commit, with nothing else changed. Prime began writing reports for the Observer in return, each with a section marked safe to pass on.

The arrangement is still a pilot. The record shows it working end to end on real returns. It does not yet show how well it scales, or what it costs when many returns arrive at once.

# 4. Returns Became Sealed Records

On October 27 returns started going into sealed capture folders. Each holds the builder's return, the payload, a manifest and a receipt, with Prime's review kept separate. By November 1 the captures ran from 0101 into the high 0170s.

Prime kept repeating a distinction the Observer's lesson also makes: a receipt is not approval. A sealed return proves what was handed in. It does not prove the handed-in claims are true. Review still has to read the sentences.

The Observer reported that most holds were repaired within one or two passes. That is inside the escalation rule, under which anything unresolved after two reviewed passes goes to the Director. No case needed that escalation during the period.

Some limits recur in the record. One symlink test case was skipped on every return, because of a Windows permission error on the builder's machine. So that case has never actually been tested. A risk labeled AR-01, about a temporary file that could let an approved payload overwrite a README, was found on October 27 by Claude's independent review, not by the builder's own tests. It was still on hold on November 1 while a race condition is fixed.

# 5. A Briefing Packet Met Its First Fresh-Session Test

One goal of the rebuild is that a fresh lead model can pick up the work from the files alone. This is the coldboot idea from earlier reports.

On October 28 Prime accepted a prepared boot packet built by Claude. On October 29 the Director launched the first real fresh-session trial, using a new Claude session. According to the recorded review:
- all six mechanical checks passed;
- the candidate passed the first five understanding checks;
- it failed the sixth on a fixed rule, because it ran commands beyond the single one the trial allowed.

The outcome was recorded as "not oriented," with no authority and no handover. The candidate also disclosed that its tool had auto-loaded one of the Director's local memory notes, which was outside the supplied sources.

That disclosure matters as much as the result. A fresh start is only fresh if nothing outside the packet leaks in. The next attempt was left waiting on a talk with the Director and a clean preflight. No second trial appears in the record for this period.

What this supports: the packet can teach the material well enough for a fresh model to understand it. What it does not yet show is that a fresh model can work inside the rules from cold.

# 6. Colab Returned to the Design

Matthew had felt colab was missing from the earlier rebuild. On October 29 it came back as its own line of work. A colab design page recovered the earlier colab law and role. A number range was set aside for real colab investigations, and building pages were opened for colab tools and a colab workflow. The Observer reported one hold in this work, repaired the next pass, plus a handoff checker held because changing a page alone still passed it. That was later repaired and accepted.

Online colab sessions began too. A prepared bundle let an outside session, Gameatron, take a bounded question and return its answer on its own branch. The first such return, on SoF, came back on October 29. It gave two labeled hypothetical examples, left one sentence deliberately unresolved, and listed four design decisions for the Director rather than making them.

On October 31 the Director approved preserving an assessment of an outside review tool (recorded as "EGM"). He also approved packing a Claude colab review. That pack is marked ready for the Director's named launch and had not been launched by November 1.

# 7. Three Models Replayed the Same Prime Job

On October 30 a colab ran the same Prime job through three models side by side: Codex, Grok and Claude.

The recorded result named no winner. Each model noticed different things. Claude alone caught 19 omitted nested files. Prime checkpointed the Grok run partway through.

This fits Matthew's earlier view of parallel work: a different worker gives a comparison, another explanation or a failure case. It is one replay of one job. It does not rank the models in general, and the record makes no such claim.

# 8. Prime's Own Probes Caught What Builder Tests Missed

The period's clearest evidence for review came on October 31.

A Grok builder returned a readiness checker for colab sessions. All of the builder's own tests passed. Prime's extra probes found three ways the checker could say "ready" when it was not:
- a starting point that never declared what it depends on;
- a failed run that still counted as passed;
- an empty evidence list that still counted as enough.

The work was sent back, repaired the same day, and accepted for bounded use. Afterwards, the three false-ready cases failed the way they should.

A Claude-built dependency-map prototype went the same way. Prime found three gaps, Claude repaired them, and Prime accepted it as a bounded prototype with its limits written down. Prime also accepted a workshop state viewer as a lab helper.

The pattern matches the October 20 report from a new angle. There, compute caught a naming conflict before an import. Here, a reviewer caught gaps that the builder's own tests shared with the builder. Both point to the same rule: tests written by the author can share the author's blind spots.

# 9. The Director Stopped New Work to Tidy the Record

On the afternoon of October 29 the Director paused new work for a drift audit of the records. According to the record:
- Prime admitted writing run-together shorthand prose and letting its reports fall behind;
- 47 readable second versions of pages were added, with the originals and captures left untouched;
- the missing Prime reports were filled in.

The Director answered the open items in the same audit. He confirmed one Observer finding (O-05), approved another (O-06), and held AR-01 until the race is fixed.

Some drift came back. The Observer later reported run-together words returning on a few pages. Page headers still read "draft" after work was returned and reviewed, on five pages by October 31. Several release lines record that the Director released a batch but give no time, and one was recorded after the work it released. A question about the order of releases and builder claims was still open on November 1.

None of this damaged the work. It does show that keeping the record honest is ongoing work, not a one-time cleanup. Several of these issues are mechanical and look like candidates for a compute check.

# 10. Short Updates and Hard Stops Were Agreed

Also on October 29, a design was recorded from a Director agreement. Prime sends a short update every pass and a longer report when a page finishes, and makes a hard stop on a judgment call, a design conflict or a fork. A builder then made a Prime report tool, and Prime used it for a real report.

This follows a next step the October 7 report proposed: Prime should turn many findings into a small number of decisions, blockers, risks and questions for the Director. It does not yet measure how much Director attention the change saves.

Matthew described the shape of the work on October 29:

> "80% of the time it's just approval because the model knows what it should be doing and usually picks well before I get that. Sometimes is wrong and really destructively wrong. Its why human experience and decisions much stop with a liable party. AI can't be that."

The hard-stop rule puts that view into the workflow. Routine passes flow. Judgment comes back to the person who answers for it.

# 11. SoF Moved Through Twenty-Three Passes

SoF is a game-master kit. Matthew clarified that his friend ran an older test system, the RPG Mini, and that SoF is being built to replace it for him.

The pattern was steady. A Grok builder built each pass, Codex as Prime reviewed it, and holds were repaired in the next pass. In outline:
- Passes 1 to 12 came in on October 27. Two holds, on output protection and journal containment, were repaired the next pass. The Observer's daily reports describe 11 of the 12 as reviewed that day.
- Passes 13 to 16, on October 28, added recorded dice, a session that records turns, and an adventure-book template, with one hold repaired.
- Through October 30 and 31 the kit gained optional local media, a small art display, one bounded game-master turn, and tracking that carries open state from one turn to the next. Prime reviewed each one.
- Pass 21 limited how much context a turn uses and was accepted. Pass 22, a portable kit version, was accepted on October 31. Pass 23, synthetic continuity fixtures, was returned and was waiting for Prime's review on November 1.

At the Director's request, a 100-turn practice run used made-up rules. The record notes it was same-model self-play, with no human player and no fresh-model correction rate. It tested endurance, not play quality.

The Observer's checks found the pinned Librarian references untouched and the friend's actual rules kept out of the repository. Rules used in testing are labeled synthetic. Structural lessons from the RPG Mini handoff were recorded without private campaign data.

Open items here include how the kit ties content to each turn, which is a Director design decision, and a prepared colab session (Colab0008) that has not been launched.

# 12. Frontier Models May Plan Without Building

The period ended with a change of direction prompted by outside news. Grok API watermarking begins November 7, and Claude is adding similar hidden word-choice marks. Matthew's concern is that a statistical mark could be treated as proof of who wrote something.

His answer was a division of labor:

> "Look I can still have models do the work.  But I build the build packs.  What each step to building should be.  I can still use frontier to assign work but not actually allow them to do it.  So it can train my other models how to do the work without doing it themselves."

> "We make sure it can't match.  We disallow straight copying."

This is a stated direction, not a working process yet. It fits the existing workshop shape, where a planner prepares packs and builders return work. It adds one condition: builders write their own version and do not copy the planner's text word for word. A check for long word-for-word matches was suggested as one way to catch slips. Nothing in this period's record shows that check built.

# 13. Outside Work Pointed at the Same Problems

Three outside items connected to the workshop during the period. They are context, not evidence about the project.

- **The judgment-calls study.** A study gave trained analysts an AI helper that quietly leaned one way on each choice. Most of the time they went with its lean and still called the decisions their own. It speaks to the same risk the hard-stop rule addresses: approval becoming habit.
- **The watermark.** It starts on the Grok API on November 7. Team admins can opt out per model. Detection is statistical and can return "uncertain."
- **MemPalace.** An open-source memory system for AI agents drew wide attention. It keeps text word for word, like Librarian, but finds things by fuzzy search rather than exact address. Its own documentation describes its structure as standard metadata filtering. Matthew read it as a sign that others are reaching for the same problem by a different route.

Public posts continued. Posts were scheduled for October 27 (a seal proves the record, not the sentences about it), October 28 (the coming rebuild of software, using KolibriOS as the example), October 30 (a worker that stopped and asked instead of guessing) and November 4 (only someone who can lose something should have the last word). They say what the systems do, not how. No results are recorded here.

On the wider moment, Matthew wrote on October 28:

> "It's zero day year. AI can know go and see all the mistakes that bleed from one system to the next. It's going to be 3-5 years of totally rebuild of software."

# 14. Threads Carried From October 20

| October 20 thread | This period |
| --- | --- |
| Loader and card format may not match | No record this period. The rebuild it belonged to appears to have been set aside |
| Some operations still use tools outside the compute band | No direct record. New compute and dependency module records were opened on October 31 (design, no code), and a dependency-map prototype was accepted. That is related, but not the same question |
| Imported law alignment; pack 05.08 conflicts left for review | No record this period |
| Archiving finished labs (snapshots) | Partly related: historical custody captures and an archive mapping plan were accepted on October 27 in the new workshop. No archive move is recorded |
| No measured attention savings or error rate | Still unmeasured. Prime updates and hard stops were agreed (section 10) |
| Worldcraft Experiment 19 fix not merged | No record this period |
| SQLite address test used a stand-in, not real SeqAddr | No record this period |
| Scheduling for distant world updates | No record this period |
| Fuller Worldcraft port into the Workshop | No record this period. Matthew plans to return to Worldcraft after the rebuild. A Worldcraft pull request was noted as waiting on the Director on October 26 |
| Player testing | No record this period. The 100-turn SoF run was synthetic self-play, not player testing |

Matthew said Worldcraft moved forward in the week before the restart. No Worldcraft files or results from this period were available for this report.

# 15. What This Period Supports

The record supports a fast restart of Librarian into a new shared workshop, with roles more clearly separated than before. Prime plans and reviews. Builders build narrow pieces. An Observer outside the loop checks the record. The Director decides what is judgment.

It supports that review is earning its place. A sealed return still carried a false sentence. Builder tests passed while three false-ready paths remained. A three-model replay surfaced an omission only one model caught. In each case the catch came from someone other than the author.

It supports colab coming back as a working part of the design, both inside the workshop and through online sessions, and SoF becoming a second application with a steady build-and-review loop.

It does not establish why the earlier rebuild stalled, that a fresh model can yet work from cold inside the rules, that the Observer scales, or that the frontier-plans-local-builds direction works in practice. Several record-keeping issues recur, including stale headers, untimed release lines, an untested symlink case and a long-open AR-01. Most of the Worldcraft threads from October 20 have no news.

The period began with Matthew calling it rough and ended with more checks in place than before. The stall did not stop the work. It changed where the work is done and who checks it.

---

# Sources and Record Boundaries

The report continues the [October 20 early report](/D:/Research/Weekend/Weekend-Librarian-Compute-and-Worldcraft-2026-10-20.md). Threads with no new record are listed in section 14 rather than repeated as current results.

| Source | Contribution and limits |
| --- | --- |
| Matthew's messages to SM-Bot, October 25 to November 1 | Account of the stall and restart, session count, view on approval and liability, the wider software rebuild, and the frontier-plans / local-builds direction. Quotations keep his original wording. Interpretation is marked |
| Buildabot (Observer) work log, `librarian-work-log.md`, entries October 26 to November 1 | Observer design and rules, pilot review findings, workshop and SoF checks, trial t2, drift audit, colab line, three-model replay, readiness and dependency reviews. As reported in the project's records. Not independently verified for this report |
| Buildabot daily progress reports #1 to #5 to SM-Bot (October 27, 27, 28, 29, 31) | Background summaries of the same work. Their exact text was not available while preparing this draft. The points used match the work log. As reported, not independently verified |
| Observer pilot review, `observer-review-0502-06.02.md` (October 26) | Pilot findings O-01 to O-07. Not reread in full for this report |
| Earlier weekend reports (October 1, 7, 15, 20) and the October 20 notes | Format, continuity, and the October 20 open threads |
| [Anthropic, "agents-judgment-calls" study](https://www.anthropic.com/research/agents-judgment-calls) | Outside context on people adopting an AI's lean. Not project evidence |
| [xAI watermarking documentation](https://docs.x.ai/developers/advanced-api-usage/watermarking) | Outside context on the November 7 watermark and opt-out. Not project evidence |
| MemPalace public post and repository documentation (reviewed October 29) | Outside context on similar memory ideas. Not project evidence |
| SM-Bot post records, October 27, 28, 30 and November 4 | Scheduled public posts. Engagement results not recorded |

Workshop branch heads named in the Observer's log for the period run from `15b9cce` (October 27 baseline) to `960d20c` (October 31). SoF runs from `d9f17ee` to `c4d04b1`. These come from the log and were not checked against the repositories for this report.

Historical commands, permissions and work-pack instructions were treated as records, not run as current requests. No project was changed to produce this report.

**End of report — November 1, 2026 (draft).**
