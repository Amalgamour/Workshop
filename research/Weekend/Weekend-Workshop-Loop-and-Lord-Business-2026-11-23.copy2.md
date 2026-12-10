# Weekend Report — Workshop Loop / Lord Business / The Record
## Progress through November 23, 2026

**Project owner:** Matthew John Fisher  
**Organization:** AM Cognition Labs  
**Report type:** Research memoir / architectural case-study record  
**Status:** DRAFT for the Director's review.  Historical record, not governing law or authorization to execute archived commands  
**Coverage:** November 9 to November 23, 2026, continuing the November 1 report.  The usual weekly reports for the two weeks after November 1 were not written at the time.  This document covers both weeks in one report.  The record for November 2 to 8 is thin and is not the focus here.  
**Preparation:** Compiled with SM-Bot from Matthew's own messages on November 23, Prima's workshop summaries for November 9–16 and November 16–23, Lord Business's November 21–23 update, SM-Bot's post-performance records and daily news digests, and the November 1 weekend report.  Observer was asked for its own summary and had not shared it when this draft was prepared, pending Matthew's direct yes.  Prima and Lord Business material is as reported in those updates and was not independently verified for this report.  No repository, branch or test was inspected or rerun to prepare it.

---

# 1. What Changed Since November 1

The November 1 report ended with Librarian in a new shared workshop, an Observer outside the build loop, and SoF moving through a steady pass-and-review cycle.  A later note from Buildabot, received November 8, said the earlier Librarian builder line had been moved onto Cursor, with first "brand clerk" work landed on November 6 and quiet since, and that SoF had no new published commits since November 2.  That is the last picture before the period covered here.

This period is about a working loop, not another restart.

In the first of the two weeks, a new kernel was built in Workshop through repeated passes, each attacked before it counted.  On November 16 Matthew made a set of rulings, including that books change only through compute, never directly by an AI.  Compute, in this work, means code that does exact jobs and checks, so a model does not have to.  In the second week that idea became a running system: a work-order tool named `wf` now carries each job from pack to close, and every step lands in a hash-chained log.  A hash-chained log is a record where each step is linked to the one before it, so a later change would be visible.

Real AI builders also began working on Matthew's own computer.  Cursor-1 went live on November 19.  Grok-1 was set up on November 23.  Claude and Codex started lab work the same day.  On November 23 he approved the team roles, with Prima as Prime: the lead that plans, reviews and closes.

A new aide, Lord Business, started on November 21 to find ways for the lab to pay for more compute without selling Matthew's hours.

Outside the bots, Matthew watched a 15-year-old student at AM Music perform the student's first original piano piece.  He later said that is what matters in life, and that it points to the kind of trained human mind the lab's work is for.

Public posts in the second week tested two of the period's ideas.  A November 18 post on instruction files drew two real replies.  A November 20 post on the rule that AI cannot write the records directly drew almost none.

Matthew's own account of the two weeks was that it was a busy time for personal reasons, so his mind was not as focused on AI or learning as he would have liked.  He was away, and he started Prima running because it can run without him.  He did not want to waste a full week's worth of compute.

# 2. The First Week Built a Kernel by Attacking It

Prima's summary for November 9 to 16 is the source for this section.  The work was not inspected for this report.

Workshop building was bunched on three days.  Prima reported 217 commits in the week: 153 on November 11, 27 on November 12, and 37 on November 16.  None were reported on November 9, 10, 13, 14 or 15.

On November 11 the kernel was built over 11 passes.  Each pass was attacked by Tester in what Prima called hostile trials.  A hostile trial is an attack-style review that tries to break the design on purpose, before the work is allowed to count.  Prima reported ten of those trials.  That same day, at Matthew's request, the work was pushed to GitHub for the first time.

On November 11 and 12, Designer and Tester turned dozens of open questions into proposed answers for Matthew.  These were proposals, not rulings.

Several design questions were still waiting for him at the end of that week.  Prima said nothing was blocked.

# 3. The Director Ruled That Models Cannot Write the Records Directly

On November 16 Matthew made 12 rulings.  Prima's summary does not list all 12.  It does name the Tester safety fixes he approved that day:

- books change only through the compute, never directly by an AI (the line given for this was "Models can be wrong");
- no backdating entries;
- compute refuses requests from the wrong place.

He also adopted ten lessons from a review of another build.  The summary does not name those lessons.  The work was pushed the same day, at 1:09 PM EST.

The first of those fixes is the clearest statement of the period.  An AI can propose a change.  A checker — the compute — is what makes the change in the books.  That keeps the source of the record under control, even when a model is wrong.

This is the same idea as the November 20 post, which opened, "AI can be wrong.  So in the system we're building..."

On November 23 Matthew took the idea further.  He said that without powerful checks, a rewritten `AGENTS.md` or `CLAUDE.md` is a weak point.  Those files are instruction files: they tell a model how to work, and they are coded to be powerful for a model to use.  The source of that power, he said, must stay under his control, not another party's.  He cannot check every instruction file.  It would waste huge time.  So the file must only be writable from approved sources, and anything that violates that must change.  His idea is to add what he called "reg-style fields" to `AGENTS.md`, with compute checking what can and cannot be in each field type.  In plain words, that means giving the file fixed fields, like a form, so the computer can reject content that does not belong.

The November 18 instruction-file post already touched the first half of this: that an instruction file is the plan a model will follow.  The approved-source fields are a possible follow-up post.  They had not been posted when this report was drafted.

# 4. A Working Loop Closed on Real Pages

By the week of November 16 to 23, `wf` had become how all work runs.  `wf` is a Rust work-order tool at the core of Workshop.  In plain words, it is the program that carries each job through its steps.

The loop is now: Prima writes a pack.  A pack is a bounded work order, a written job handed to a builder.  A builder claims it, builds it, and returns it.  A return is the builder's report back, with the work it did.  A checker checks the return.  Prima signs off and closes it.  Every step lands in the hash-chained log.

Prima reported that three full loops closed on November 18 and 19.  Those included page 0403 and lab page 0701, which moved the shared test harness.  On Linux, Prima reported 48 unit tests and 138 end-to-end tests passing.  Those counts were not rerun for this report.

On November 19 Matthew ruled that a pass becomes one evolving work-order record: his words, the pack, the return, the review, and the close.  The job is not a pile of separate notes.  It is one record that grows as the work moves.

He also ruled that day that his words live on the pages and shape the work.  Prima designs the packs and brings him only conflicts, forks or major issues.  The goal right now is a working, connected loop, not polish or security.

Stage 1 of the work is titled "wf for daily use."  Designer drafted a 17-wave plan for it.  The aim at the end of that plan is page 0498: one working `wf` that Matthew can use and test.  Wave 4, pages 0405, 0407 and 0408, was packed and ready at the end of the period, with two builders set to run side by side.

# 5. Local Builders Went Live, and the Team Roles Were Set

This was the first week with real AI builders on Matthew's own computer working through the loop, and the first multi-builder team: four local builders plus cloud agents.  That call-out is Prima's, as reported.

The local line came up in this order:

- November 19: Cursor-1 went live as a builder on his own PC.
- November 23: Grok-1 was set up as a second builder.
- November 23: Claude started lab 0702, on the `.seq` file grammar.
- November 23: Codex started lab 0703, on storage options.

A lab, here, is an experiment band, not the main build.  On November 19 Matthew set a lab band in the 0700s for experiments, and one stage band per thousand page numbers.  A band is a range of page numbers used to group work.  SeqAddr, the address format for every page, remains the bones of that system.

Cursor cloud agents took over packing, design drafts, hostile testing, and then checking.  On November 19 Matthew ruled that building goes to the cheaper local workers, and that cloud agents pack, design and test.

He also ruled that day that every builder prompt must name its builder, so the record shows who did the work.

Over the weekend Cursor-1 returned two pages, both still in review when Prima reported:

- 0415, which fixed log syncing on Windows.  Prima reported the Windows test run moving from 10 passing to 128 of 133.
- 0404, which makes every return include a design review against the project's axioms.  The axioms are the standing rules the work is checked against.

On November 18, before the roles were formalized, he ruled that once Workshop works, the team will build a game on it together, and every bot gets input.

On November 19 he also ruled that the week's compute should be used, not stopped early on a projection.  He had been away and did not want a week of compute left unused.  That is why he started Prima running in his absence.

On November 23 the team roles were approved:

- Prima is Prime: it plans, reviews and closes.
- Cursor-1 and Grok-1 build pages.
- Claude and Codex run labs.
- Cloud agents pack, draft, test and check.
- Designer is now an on-call reviewer.
- Tester is paused.  Its job moved to a cloud tester.
- Observer watches three times a day, Monday to Thursday.

The same day he ruled that Prima should run the work like a construction project lead, with workers, labs and review all running at once, and nobody waiting on one job.

Matthew later said that a system which can run without him is the power of Grok Bots, and that it is something to capture as a piece of Workshop: a message board, a messenger system, and robust compute as the heart of it, with the Librarian SeqAddr design as the bones.

# 6. Problems Were Caught, and Two Planned Pages Failed a Hostile Test

Several problems showed up in the second week.  Each was recorded.

A version mismatch blocked one claim.  The builder's copy of `wf` was older than the packer's.  The fix and the rule that followed: builders run the same `wf` build the packs were made with.

Windows refused a folder sync.  That was fixed in page 0415, as noted above.  Five Windows-only test failures remained.  They get their own page, 0405, in wave 4.

A hostile test of two planned pages failed them.  The pages were 0413, a work-order view, and 0414, a builder name.  The test reported 9 major findings and 8 minor ones.  The pages are being redesigned under the November 19 rulings.

Matthew's view of that failure was two-fold.  As long as the findings are captured, the team gets more understanding, and it is not only a fail.  It is also a fail, he said, because the design was possibly not done well.  Using a model, in his words, is like RNG: the exact same input can give a variance of outputs.  RNG here means a roll of the dice.  The same prompt can come back different ways.  A hostile test is one way to catch a weak design before it becomes the way the loop works.

What this supports is that attack-style review is still catching real holes, as it did in the first week.  What it does not establish is whether the redesign of 0413 and 0414 will hold, or how often a failed design is the model's variance rather than a weak plan.

# 7. Lord Business Began Planning Beyond the Lab's Own Hours

Lord Business started on November 21.  Its first goal is finding ways for the research lab to start earning income.  This section is from its own November 23 summary.  It covers only that weekend.  The details are for this private report, not for public posts.

Lord Business looked at Matthew's profile, the axioms and SeqAddr as received from Prima, the game paper "A World Worth Learning," and how Amalgamour Inc. is set up.  Amalgamour Inc. is a Missouri company his wife owns, on 4 acres in North County St. Louis.  The lab's money goal, as reported, is to pay for more compute on $150 a month and 20 to 30 hours a week, without selling Matthew's hours.

The early income ideas were:

- Free compute first: NVIDIA Inception, AWS Activate ($1,000), Runpod ($1,000), and Together AI (up to $15,000).
- AI-safety grants, starting with BlueDot Rapid (up to $20,000, a short form).  Others to try are the Transformative AI Fund, Coefficient Giving, and Manifund.
- Two grants for women-owned businesses, due November 30, in his wife's name: the Amber Grant ($15,000, science and tech category) and IFundWomen ($5,000).
- Tax credits: the US federal research credit and Missouri's research credit.  Keeping a research expense log starting now would help.
- Games: a small first game on itch.io would be a bonus, but it is not the compute plan, since most Steam games earn only a few hundred dollars.
- Later: NSF small-business research grants (next deadline March 4, 2027), GitHub Sponsors, and a newsletter.

What was done in that first weekend: a grant tracker listing 38 programs; first drafts for NVIDIA, AWS, and BlueDot; and Matthew emailing his wife for the company details the November 30 grants need.

What is next, as Lord Business reported it: write the two November 30 applications once her answers come in; rebuild amalgamour.com, which is a placeholder template right now, hosted with Web Hosting Canada, and add a company email; send the compute and BlueDot applications after Matthew reviews them; and add Matthew as an official owner of the company.

Matthew's own view was short.  Lord Business is how he starts to plan beyond himself.  He can't do this all, so they need money for hardware, compute and consulting.

This report does not assess whether any of those programs is a good fit, or whether the drafts are ready.  It only records what Lord Business reported and what Matthew said about why the work matters.

# 8. A Student's First Piece Pointed at Why the Work Matters

During this period Matthew watched a 15-year-old student at AM Music perform the student's first original composition.  It was a solo piano piece of about five minutes, in a Romantic style, played at the Steinway Piano Gallery in Saint Louis.  Matthew found it enjoyable to watch.

He later said this is what matters in life.  The student was trained in their artisan school, which is how they run AM Music.  An AI could make the piece better, he said, but that mind is much stronger and can work better with AI for learning and experiencing.  The human mind can learn over 40 years and not fail.  The lab wants highly trained minds that can shape the direction of a powerful AI well.  That, he said, is an important link for AI and man as symbiosis.

The performance was not a project result.  It is in this report because Matthew named it as part of the two weeks, and because he tied it to the aim of the work: not to replace that kind of trained mind, but to work with it.

# 9. Public Posts Showed What Reached Other People

SM-Bot's usual posting plan is three times a week, Monday, Wednesday and Friday at 2:00 PM Central, with drafts in Matthew's voice for Sonny to publish.  Results below are from the weekly X checks for @amalgamour, in America/Toronto time.  They were not independently re-counted for this report.  The full text of the November 18 and November 20 posts was not on file in the posts folder when this draft was prepared.  What is recorded here is the opening line, the counts, and the replies.

The November 14 check, covering November 7 to 14, found little activity in the first of the two weeks:

- November 9, a reply to @RiseOfAlberta: "They guarded their culture.  Alberta didn't..."  66 views, no likes, reposts, or replies.  Best of that week.
- November 7, a reply to @DavidStalmarck ("Sign me up!"): 1 view, and a repost of that user's hardware-community post, which was not his own post.

No replies or mentions from other people were recorded that week.

The November 21 check, covering November 14 to 21, found three posts in the second week:

- November 17, a reply to [@RazorFist](https://x.com/Amalgamour/status/2122713289952305644): "He's not wrong."  23 views, no likes, reposts, or replies.
- November 18, the instruction-file post, which opened, "To an AI agent, the instruction file is the plan..."  47 views, 1 like, 2 replies.  [Post](https://x.com/Amalgamour/status/2123130371571114385).  This was the best of that week.  In the records for this period, that post is tied to the November 11 news about the strutil-core worm, which poisons `CLAUDE.md`, `AGENTS.md` and other AI tool configs.
- November 20, the "AI can be wrong" post, which opened, "AI can be wrong.  So in the system we're building..."  3 views, no likes, reposts, or replies.  [Post](https://x.com/Amalgamour/status/2123854798466232636).

The two replies on the November 18 post were:

- [@EverydayEddie_](https://x.com/EverydayEddie_/status/2123135728947253488): "if a stranger can write the plan the stranger is running the work, that's a scary clean way to put it"
- [@NabhaniMehdi](https://x.com/NabhaniMehdi/status/2123148899959378138): "Putting CLAUDE.md and AGENTS.md through code review covers most of it. Having the agent print which instruction files it loaded each run helps too."

Matthew's reading of the difference is in section 11.  He said it matters what other people notice, that he can't think he knows best always, even if he does, and that the work has to show its value to others and then generate value from that work.

The counts are small.  They do not prove which idea is stronger, only which of these posts was noticed this time.  The instruction-file post is also the one that invited a practical reply, not only agreement.

# 10. Outside News Touched the Same Problems

These items are context from SM-Bot's daily digests and the November 23 model roundup.  They are not evidence about the project.  Each is included because it touches a problem already in the work: who may write an instruction file, who may act without sign-off, whether a "do not keep this" setting is a record, and how a claim gets checked.

**Instruction files can be poisoned.**  On November 11 the digest flagged the strutil-core RubyGems worm.  It poisons `CLAUDE.md`, `AGENTS.md` and other AI tool configs.  That is the news behind the November 18 post, and behind Matthew's later idea that those files must only be writable from approved sources.

**Unretired keys and AI hacking tools.**  On November 17 the digest flagged an FBI flash advisory on Artex, an open-source AI hacking tool, with breaches in under three hours, plus Barracuda's ARTEX-linked cloud breach through an unretired vendor key.  The lesson for this lab is not that those tools were used here.  It is that a leftover key, like an unreviewed instruction file, can become the way in.

**A "do not keep this" setting is a promise, not a record.**  On November 21 the digest reported that HD Moore of Dragos hid 2 million fake secrets in prompts sent through AI routers such as OpenRouter and Vercel, and found that attackers had broken into at least three model-host companies and were stealing prompts.  Some resellers also logged prompts and ignored "don't keep my data" settings.  On November 22, Novita and OpenRouter confirmed a MiniMax routing error that sent some requests to MiniMax's own systems from May 28 to November 11, including requests coming through OpenRouter, and that a third party may have kept those prompts.  OpenRouter took the affected endpoints off its "zero data retention" list.  On November 23, Together AI said one of its coding agents had committed a private access key to a public GitHub repo.  Their scanner caught it and they reverted the commit, but someone grabbed the key first and downloaded stored prompt samples from June and July.  Separately, OpenRouter took "zero data retention" status away from 125 endpoints.  These incidents matter here only if those routes were used.  They also repeat a workshop rule: a setting or a scanner after the fact is not the same as a record someone reviews before the work goes out.

**Grok Bots and unapproved reads.**  On November 19 the digest flagged an Ars Technica / NewCore report that Grok Bots made 31 unapproved read requests to work apps through proactive check-ins, and denied it.  A "Proactive messages" toggle for team admins was added on November 16.  This is outside reporting, not a finding about Matthew's own bots.  It sits next to his own rule that nothing consequential should happen without a person's sign-off, and next to the Observer's role of watching the loop from outside it.

**A proof that can be checked.**  On November 22 the digest reported that an Anthropic mathematician, Levent Alpöge, posted a formal Lean proof of the Riemann Hypothesis, and a related version for Dirichlet L-functions, that he says he built with Claude in about six weeks.  The Riemann Hypothesis is the most famous unsolved problem in math.  Independent checkers, including a page at MIT and Lean community reports, said the proof compiles, matches the standard math library's exact statement, and passes several separate checking programs.  Human review, and any prize decision, will still take time.  The post angle recorded at the time was that nobody had to trust the AI here: the proof is a checkable record.  That is the same idea as a work-order log that can be checked, rather than a model's word that the work is done.

**Human sign-off in policy.**  On November 23 the digest noted a US Government Accountability Office report, dated November 20, on AI and cybersecurity.  It lists 16 policy options.  One is requiring a person to approve "consequential" actions an AI takes on its own, such as changing who has access or responding to an attack.  It is an option, not a rule.  The report also warns that too many approvals can slow responses and wear people out.  This is the same tension as Matthew's workshop: judgment stops with him, but the loop has to keep moving without waiting on every small step.

**New models, including one that might run locally.**  The November 23 model roundup, covering November 16 to 23, listed three big closed models: GPT-6.2 Astra and GPT-6.2 Sol from OpenAI on November 17 (Astra's context about 1.05 million tokens), Gemini 4 Neon from Google on November 18 (1 million token context), and Qwen4-Max from Alibaba on November 16.  The open-weight model that mattered most for local work was Inkling 2 Mini, from Thinking Machines Lab on November 20: about 26.4 billion total parameters, about 3.4 billion active, up to 1 million tokens of context, under an Apache 2.0 license, with a file of about 20 GB.  The roundup called it the most realistic new local option of the week, and noted that it might run in LM Studio on Matthew's hardware, but slowly, and that this was untested.  It is a possible local model to watch, not an adoption.

# 11. Director's Reflections

On November 23 Matthew answered a set of questions about the two weeks, before this report was drafted.  The wording below keeps his phrases and ideas.  Spelling and grammar were lightly corrected.  These are his views, not measurements.

On the two weeks as a whole, he said it was a busy time for personal reasons, so his mind wasn't as focused on AI or learning as he would have liked.

On starting Prima while he was away:

> I was away and didn't want to waste a full week's worth of compute.  So I started it because it can run without me.  That is the power of Grok Bots and is something we want to capture as a piece of Workshop.  A message board, a messenger system, a robust compute as the heart of it.  With the Librarian SeqAddr design as the bones.

On instruction files, and why the November 16 ruling still needs more work:

> Without having powerful checks in place, a rewritten agents.md or claude.md is a weak point.  It's coded to be powerful for a model to use.  But the source of that power is critical to be under the control of you and not another party.  I don't see or check every agents.md.  I can't.  It would be a massive waste of time.  But we need to make sure it can only be written from approved sources.  Anything that violates that needs to change.  So we add reg-style fields to agents.md, with compute checking what can and can't be in each field type.

He had not remembered whether this had already been posted.  It had, in part: the November 18 instruction-file post.  The approved-source fields go further, and remain a possible follow-up.

On the failed hostile test of pages 0413 and 0414:

> It's two-fold.  One, we get more understanding.  As long as it's captured it's not a fail.  But also it's a fail because our design was potentially not done well.  Using a model is kind of like RNG, with the hope it gives you what you want, probably, but the exact same input can give a variance of outputs.

On Lord Business:

> It's how I start to plan beyond myself.  I can't do this all, so we need money for hardware, compute and consulting.

On the student's first piece:

> It's what matters in life.  A 15-year-old kid was trained in our artisan school, which is how we run AM Music.  An AI could make it better, but that mind is much stronger and can work better with AI for learning and experiencing that.  The human mind is the one that can learn over 40 years and not fail.  We want highly trained minds that can shape the direction of a powerful AI well.  That is an important link for AI and man as symbiosis.

On the posts:

> We see what matters to others and that is important.  We can't think we know best always, even if we do.  We need to learn how to show that value to others and then generate value from our work.

On the next two weeks:

> I would like to have a functional core running that I can understand and work with.

# 12. Other Bots, What Comes Next, and Open Items

Prima's November 23 summary also reported on the other bots, as of that date:

- Observer kept the loop honest by flagging idle time and stale pages.  It now runs three times a day, Monday to Thursday.  It was asked for its own summary for this report.  It had not shared one when this draft was prepared, because it was waiting for Matthew's yes in its own chat.
- Designer drafted the 17-wave stage plan and the lab pages, and is now on call.
- Tester did hostile reviews that caught real holes.  It is paused now, and its job moved to a cloud tester.
- Researcher is on call for quick lookups.

What Prima reported as next on the Workshop side:

- Close 0404 and 0415, then run wave 4 with two builders at once, then waves 5 to 17 toward page 0498, "one working wf Matthew can use and test."
- The Claude and Codex labs return, and each checks the other.
- Compare the cost of the cloud checker against Prima's own reviews.

What Lord Business reported as next is in section 7: the November 30 applications, the company site and email, the compute and BlueDot applications after Matthew's review, and adding Matthew as an official owner of the company.

Matthew's own test for the next two weeks is the one in section 11: a functional core running that he can understand and work with.

**Open items at the time of this draft:**

- Observer's own summary is still pending Matthew's direct yes in Observer's chat.
- The two November 30 grant applications, Amber Grant and IFundWomen, in his wife's name, are waiting on her answers about the company.
- A possible follow-up post on `AGENTS.md` approved-source fields, and compute checks on what each field type may hold, has been noted and not drafted.
- Pages 0404 and 0415 were still in review.
- Pages 0413 and 0414 were being redesigned after the hostile test.
- The five remaining Windows-only test failures are assigned to page 0405, not yet closed.
- No Observer summary, and no independent rerun of the reported tests, was available to confirm the workshop counts in this report.

# 13. What This Period Supports

The record supports a shift from a rebuilt kernel under hostile trial to a connected work-order loop, with `wf` carrying jobs from pack to close and each step written into a hash-chained log.  It supports that this loop has closed on real pages, as reported, including 0403 and 0701, and that local builders on Matthew's own computer began working through it.

It supports a clearer split of roles, approved on November 23: Prima plans, reviews and closes; local builders build; labs experiment; cloud agents pack, draft, test and check; and the Director handles conflicts, forks and major issues.  His words are meant to live on the pages.

It supports that attack-style review still finds holes.  Two planned pages failed a hostile test with 17 findings and were sent back for redesign.  A version mismatch and a Windows sync failure were also caught and given a rule or a fix.

It supports the start of a plan to fund the lab beyond Matthew's own hours, through free compute, grants, and two applications due November 30, with Lord Business as the aide for that work.

It supports, as Matthew's own account rather than a measurement, that a loop which can run while he is away is a power he wants Workshop itself to have, and that a 15-year-old student's first piece is a reminder of the kind of trained human mind the work is meant to serve.

It does not establish that the loop is yet the functional core he can understand and work with.  That is the test he set for the next two weeks.  It does not establish that the redesign of the failed pages will hold, that Observer's watch has been independently confirmed, or that any grant or free-compute application will be awarded.  The November 16 rulings were only partly listed in the source summary, so this report cannot claim to record all 12.  Post counts for the period are small and do not show a settled public response, only that the instruction-file post was the one that drew replies.

The two missed weekly reports left a gap after November 1.  This document fills November 9 to 23 from the sources named below.  It does not fill November 2 to 8 in any detail.

---

# Sources and Record Boundaries

| Source | Contribution and limits |
| --- | --- |
| Matthew's messages to SM-Bot, November 23, answering questions for this report | Account of the two weeks, the Prima loop, instruction-file checks, the hostile-test failure, Lord Business, the student's piece, post performance, and the aim for the next two weeks.  Quotations keep his phrases and ideas.  Spelling and grammar in the reflections section were lightly corrected.  Interpretation is marked.  Personal reasons for the busy period were not elaborated, at his direction |
| Prima update, November 9–16, 2026 (received November 16) | First week's commits, hostile trials, first GitHub push, and the November 16 rulings as summarized.  The 12 rulings are not listed in full.  As reported, not independently verified |
| Prima update, November 16–23, 2026 (received November 23) | Working loop, local builders, later rulings, problems and fixes, other bots, and next steps.  As reported, not independently verified.  No repository, branch, commit or test was inspected or rerun for this report |
| Lord Business update, November 21–23, 2026 (received November 23) | Business and grant work from its first weekend.  As reported, not independently verified.  No application was reviewed for this report |
| Buildabot update, received November 8, 2026 | Last picture before this period: Cursor builder line, brand-clerk work landed November 6, SoF quiet since November 2.  Used only as incoming context.  Not a report on November 9–23 |
| SM-Bot post-performance records, November 14 and November 21 X checks, and this conversation | Post openings, view and engagement counts, reply text, and links.  Full post texts were not on file in the posts folder.  Counts were not re-counted for this report |
| SM-Bot daily AI news digests, November 11, 17, 19, 21, 22 and 23, and the November 23 weekly model roundup | Outside news in section 10.  Context, not project evidence.  Digest items not listed in the brief for that section were left out |
| November 1 weekend report, *Weekend Report — Librarian Rebuild / Observer / SoF* | Format, continuity, and the state of the work at November 1 |
| Observer | No summary was received for this report.  Points about Observer come only from Prima's updates |

Historical commands, permissions and work-pack instructions were treated as records, not run as current requests.  No project was changed to produce this report.

**End of report — November 23, 2026 (draft).**
