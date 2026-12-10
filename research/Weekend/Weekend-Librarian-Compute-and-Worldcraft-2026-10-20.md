# Early Weekend Report — Librarian / Compute / Worldcraft
## Progress through October 20, 2026

**Project owner:** Matthew John Fisher  
**Organization:** AM Cognition Labs  
**Report type:** Research memoir / architectural case-study record  
**Status:** Early installment; historical record, not governing law or authorization to execute archived commands  
**Coverage:** October 16–20, continuing the October 15 report; not a completed seven-day week  
**Preparation:** Compiled with ChatGPT/Codex from Matthew's conversation, inspected local source, experiment reports, and builder returns. Earlier test execution is distinguished from tests rerun for this report; no technical suites were newly executed during report preparation.

---

# 1. What Changed Since October 15

The previous report described a workshop beginning to move repeatable work from model memory into software. Persistent batches, local repositories, and construction tools were improving continuity, while Worldcraft was testing whether addressed sparse state could support useful spatial operations.

This period carried both investigations further. Worldcraft produced playable and visual experiments in carving, persistence, distant changes, settling, burial, and structural consequences. Librarian developed an executable pack-and-return process, compute modules inside an addressed rebuild book, and a new kernel structure being populated through actual work.

The two projects should not be mistaken for finished products. Their strongest contribution is a growing set of questions answered in code, defects made reproducible, and reasons preserved for the next worker.

Matthew described the Worldcraft progress as five days of work, two affected by illness. He then explained that Worldcraft represented only part of his activity: the Librarian rebuild was proceeding alongside it. There is no complete timesheet or basis for converting the output into conventional employee-hours.

The governing purpose also became clearer. This is Matthew's retraining in system design and development. A finished commercial game is a possible outcome, rather than the condition under which the work becomes worthwhile.

The human result was more room to direct the investigations without inspecting every file. Matthew reports that the rebuild has continued strongly without hours of review. The naming failure described later shows one way that became possible: compute made a conflict visible before the proposed import happened. His aim is to make exact operations dependable enough that models can concentrate on the substance of the work and he can concentrate on the decisions that need him.

# 2. The Engine Is an Outcome of Investigation

When Codex framed the next destination too readily as an integrated engine, Matthew corrected the emphasis:

> “But I think as we answer all these questions, the engine will be a produce of the exploration.”

The distinction affects how progress should be judged. A settling experiment need not become permanent engine code to be valuable. It can establish which information must survive a transition. A failed geometry comparison can identify a contract the eventual implementation must satisfy.

Worldcraft's current form is a collection of related laboratories, some sharing code and some deliberately isolated. Discovering the necessary relationships comes before committing to a large architecture that must then be defended.

This continues the previous report's emphasis on learning, while making the working method more explicit: preserve the question, run an experiment, record what it establishes, and retain the reason for revising an answer.

# 3. The Carve Became the Visible Subject

Matthew redirected the work toward carved shapes supported by a predetermined lattice. The pre-lat provides points, scales, and addresses. It does not require the visible world to consist of a dense collection of rendered prisms.

The local contact and damage experiments made that distinction tangible. A cliff could be opened and a tree could acquire an irregular cut silhouette. Matthew repeatedly identified those silhouettes as an attractive feature: the world looked different from a collection of boxes.

The experiments also separated describing shape from accounting for its quantity. Whole-prism counts could change sharply when a cut made neighbouring prisms invalid. Dimension-based estimates were explored as an alternative. Neither approach was promoted into a universal physical mass law. A +0 prism can serve as one assigned quantity unit while material properties remain a separate design question.

Incremental surface work addressed a practical requirement: local damage should cause local work. It demonstrated local patch maintenance rather than rebuilding an entire damaged surface after each hit. Matthew's visual inspection then exposed holes in overlapping cut caps. The repair and surface checks became part of the record.

The useful result was both technical and experiential. Local maintenance became testable, and the cuts gave the proposed world a visual character worth investigating further.

# 4. A World Could Be Walked, Changed, and Revisited

The playable flower experiment brought ground, trees, a wall, movement, jumping, climbing, damage, and a void-boundary response into one small demonstration. Mouse handling needed adjustment before Matthew could comfortably judge the rest of it.

Tree work added breaking, falling, and settling. A fallen trunk initially became too rectangular; Matthew requested better preservation of its hexagonal form. The resulting correction illustrates why direct play matters alongside numerical checks: a technically valid resting object can still lose the identity of the shape the player interacted with.

Continuity tests explored procedural source content combined with persistent changes. Walking away must not erase a damaged tree, and returning must not regenerate the original object over the saved alteration. Reload tests included fresh-process continuation in the relevant experiments.

These are controlled fixtures, not a complete character controller or production streaming world. They nevertheless moved the investigation beyond point reads into a sequence a player could recognize: arrive, alter something, leave, return, and find the altered world still there.

# 5. Addressing Became a Shared Contract

Address work remained central rather than a storage detail to be added later. Matthew described the ledger address as the top of the pyramid, with other operations downstream.

The world-scale wording was corrected during discussion: +0 through +12 means thirteen levels, not a +13 world. With the trial scale factor of three, +0 has a 10 cm side and +4 has an 8.1 m side. A shared address contract and Python/JavaScript oracle made agreed rules executable across implementations.

The residency design held a player's region home around its centre rather than changing home at every crossed border. The proposed nearby set is twenty-one regions: seven horizontally, with corresponding layers above and below. The overlapping residency and held centre provide room to move without constant switching. Spatial registration still needs every touched region; a carve's authoritative home is not sufficient by itself for discovery.

A SQLite corridor experiment tested fetching region packets by indexed address, hydrating object references, and finding contact along a continuous segment. In its recorded Python fixture, increasing unrelated distant rows from zero to 100,000 left median packet fetch near 0.09–0.10 ms. Total cold-application-cache trace time remained approximately 4.2–4.3 ms; exact rational geometry and Python overhead dominated.

That is evidence for local acquisition work remaining stable against unrelated stored rows. It is not a production projectile benchmark. The experiment used a replaceable address adapter, a small local scene, and warm operating-system/database caches; it did not prove canonical SeqAddr integration or dense-city cost.

# 6. A Carve Could Become Live and Return to Data

Settling experiments investigated the transition from addressed static state to a moving object and back again. A stable carve ID was separated from its current home. Ordinary carves use a centre-bottom anchor, with references in all touching regions.

The work moved away from independently forcing every vertex onto lattice points. Whole-piece anchors and residual placement allowed thin or rotated geometry to retain its form. The lattice supplies a way to register the result without requiring every visible edge to lie along lattice edges.

Burial then tested a falling rock interacting with soft ground, including displaced material and swamp backfill. Matthew emphasized the rendering implication: once fully buried, the rock can remain world data without requiring a visible mesh. Later excavation can make it relevant again.

The coupled terrain/support experiments connected material, contact, and support answers more closely. These remain prescribed demonstrations with simplified collision and settling rules. Their contribution is to identify what must agree when an object changes state and where the durable publication belongs. Per-frame physics need not become per-frame database writes.

# 7. The Horizon Became a Test of Persistent Change

Claude's horizon work was a major visual development. The inspected benchmark record includes local RX 6600 runs with views to twelve kilometres. At eight to twelve kilometres, the recorded ledger geometry used approximately 51–56 MB of vertex and index data and drew in roughly 1.9–2.4 ms per frame under those run conditions. These are geometry-memory and scenario timings, not total game memory or a universal performance result.

The stronger voxel baseline, V2, was also complete at those distances and generally cheaper in memory and triangles. The comparison therefore did not establish that distance alone makes the ledger superior.

The addressed-write tests were more informative. Craters, a growing volcanic cone, and meteor changes could affect the rendered world kilometres from the observer. Matthew watched a change around five kilometres away. The S7 claim record reports tested far changes within approximately 0.12–0.26 pixels of the reference at five kilometres and beyond, while V2 was less accurate in those cases.

The supported claim is fidelity under these specified distant changes. It is not superiority over every voxel implementation. Earlier expectations about doing less rebuild work were explicitly revised when the measurements did not support them.

Matthew also separated world truth from display urgency. An ordinary distant city update may take ten minutes or longer to appear; a world event may justify priority. Nearby interaction needs current answers. Those are scheduling decisions to develop, not evidence that a complete hour-scale refresh system already exists.

# 8. Construction Supplied Consequences Worth Learning

Matthew's carpentry background shaped the next questions. Foundations should depend on their site. Added construction should add load. A sinking corner should visibly distort a structure, and loss of that corner should not automatically delete the entire house.

Foundation and structural fixtures explored settlement, alternate support routes, temporary shoring, and partial collapse. The structural demonstration distinguished adequate braces from undersized ones: both initially help, but only sufficient alternate capacity survives the loss of the primary route. In the unbraced example, seven affected members detached while twenty remained supported.

The warning bands around one degree of warping, two degrees of visible openings, and five degrees of collapse eligibility are Matthew's game choices. They are not engineering limits. The model uses simplified load routing and finite capacities, not a complete frame analysis or instructions for real construction.

Fifty-building storm experiments investigated occasional checks and bounded work. Their timings apply to the stated fixture workload. The separate structural fifty-house test used per-house budgets and should not be described as a demonstrated shared global scheduler.

Matthew's scheduling principle was consistent: a missed environmental opportunity need not become a backlog of destruction. Weakness can remain in the ledger while a current storm review determines whether a consequence occurs. Physical weakness, eligibility, and presentation need distinct roles.

He also placed a limit on the performance shortcut. A struggling region is not a reason to arbitrarily destroy a healthy player house. Weather can act on an already weakened roof or damaged tree, with visible evidence and opportunities for intervention. Simplification has to remain consistent with the world the player has learned.

# 9. Air Children Connected Shelter, Excavation, and Collapse

An explicit air child beneath an overhang supplied a way to discover the ceiling and reason about shelter and potential failure. The idea connects caves and overhangs to the earlier construction investigation without claiming that empty space itself carries structural load.

The overhang experiments progressed from independent sections to finite lateral connections and grounded support paths. A section can lose its own root while neighbouring sections hold it. Weak seams can break and localize failure; a different configuration can transmit enough load to produce a cascade. A disconnected cycle must not support itself merely by referring to its neighbours.

These fixtures use predefined sections and simplified equilibrium. They do not discover arbitrary natural fracture planes or provide a general rock-mechanics solver.

Claude separately built ping-driven stress, shores, a dust warning, and prepared cave-in rendering. His recorded S9 claim run reduced going-live-to-drawn latency from a 146 ms dry-run result to 18.3 ms after preparing affected tiles during the warning. Later tuning changed gameplay timing again. These are attributed saved run results, not fresh GPU measurements by this report's author.

The design connection is useful: preparation can make a consequence affordable, while dust gives the player a chance to understand and intervene. Performance and readable gameplay can sometimes benefit from the same delay.

# 10. The Bookkeeping Had to Preserve the World

Cross-review found that individually plausible air operations could disagree when composed. Overlapping air pieces could report shelter where an open shaft existed. Cleanup could remove an air record and restore material that the player had excavated.

Experiment 19 pinned the reviewed source, including explicitly identified work-in-progress files, and preserved the baseline failures. It then tested an isolated correction for composed air intervals, conservative cleanup, support classification, and prepared-event publication.

The recorded groups include four targeted baseline failures, thirteen candidate geometry passes, twenty-one lifecycle passes, three native stress passes, and eight browser workflow passes. The baseline failures remain failures; success of the candidate does not retroactively repair the live implementation.

Real delayed workers tested another important case: a collapse prepared before shoring or a geometry change must not publish afterward as though its assumptions still held. Checks occur on receipt and again before publication. Completed events cannot apply twice, including after a saved state is loaded in a fresh process.

The rectangular collapse fixture conserved 14.256 cubic metres of roof material as debris. That establishes geometric volume accounting in this case, not physical density, resource rewards, or arbitrary fracture conservation.

The correction is isolated from Claude's active renderer. Its publication test stages an in-memory replacement and exercises JSON persistence; it is not a SQLite transaction or multiplayer authority proof. Integration remains work to do.

# 11. Librarian Began Carrying Its Own Operations

The rebuild book, `10.10.12.rebuild`, gives development decisions, packs, returns, code, and compute matching numbered locations. A worker can trace a slice across its stages. Returns and notes preserve what happened to a specific assignment.

The compute band contains seated jobs, checking, and clerk modules as stamped code faces. A loader prototype finds compute pages, reads cards, and loads named faces under usable Python module names. This begins connecting the addressed record to executable operations.

The connection is incomplete. Static inspection found a potential compatibility gap: the loader accepts a strict card format, while the jobs card contains extra fields in its first fenced block. That path was not executed during this review, so this is an inspection finding rather than a newly reproduced failure. Recorded paths also show some operations still using source tools outside the compute band. The presence of modules is not proof that every operation now runs through one dependable entry point.

The workflow itself is more concrete than last week. A prime prepares a pack from released decisions; a builder runs ready work and returns statuses; questions outside the grant come back for judgment. The Director need not approve the same task again merely because it moved from dev into a worker's assignment.

Software supports pack copying, status recording, return handling, and closure. Hash checks detect tool changes. An explicit batch argument prevents closing the wrong pack when several are present. Builder returns record fresh-process checks, including success and failure cases.

The new kernel desk contains syntax and law books, sentinels, templates, and imported law slices. Imported material is not counted as wholly new authorship. Its alignment and the problems encountered while applying it are the current work.

# 12. A Wrong Pack Was Stopped, Corrected, and Run Again

Matthew reported that his Grok prime's memory bleed almost corrupted a build pack. He was not inspecting every file and did not catch it himself. The builder and compute encountered a naming mismatch, stopped, and elevated the issue.

The file record supports the concrete failure. Pack 05.07 named `0020.batch`, `0021.task`, `0008.cross`, `0009.cite`, and `0051.rhyme`. The sample held those numbers under different names. The builder recorded the actual names, did not import the requested slice, and reported no new seats. The record establishes the mismatch and protective stop; the internal cause is Matthew's interpretation.

The continuation matters. During report preparation, the branch advanced from the stopped-pack revision to `eb1381b`. Corrected pack 05.08 used the sample names. The builder reported seating the fourth slice, treating `0020.band.behavior` as a door rather than inventing `0020.batch`, and a fresh-process pass on twenty-one faces. Conflicts remained in the return for review.

This is a recoverable cycle, not a claim that errors have been eliminated. Earlier returns also record version-import limitations, conflicting file tails, and repairs needed to align law wording with the current layout.

# 13. Compute Was Intended to Free Intelligence

Codex initially emphasized the caught error as a safeguard. Matthew clarified the larger purpose:

> “It allows room for the intelligence to do real work instead of always back checking.”

A settled naming convention should not require every worker to rediscover it perfectly. Compute can check an operation against the actual structure and return a specific failure. The model can spend more effort designing, interpreting, and resolving the problem.

Matthew did not claim that all mistakes are caught. He explicitly expects some to pass through. During a rebuild, he regards a substantial rollback, potentially around a week, as an acceptable downside compared with spending hours reviewing everything. He reports that the build has remained strong enough to continue without that level of review.

The observed benefit is useful work with selective intervention. No measured attention saving or universal error rate is available. The example nevertheless shows a meaningful division: software caught a mechanical conflict, the worker stopped, and the Director handled the resulting judgment.

# 14. Parallel Work Became a Source of New Questions

Matthew values parallel investigations because difficulty in one can influence the others. A different implementation supplies a comparison, an alternative explanation, or a failure case. In Worldcraft, contact, incremental surfaces, addressing, and rendering have already supplied such comparisons.

He described the atmosphere as resembling friendly competition among MMO companions: someone else's effort makes the shared activity more exciting and encourages a stronger contribution. He was describing his experience, not claiming an experimentally established inner motivation in models.

The workshop gives those exchanges a possible durable structure: desks investigate, shelves organize related work, books preserve decisions, and packs carry bounded assignments. GitHub currently supports exchange, although Matthew prefers local work with attributable model commits. Snapshots and archives could allow completed labs to leave the active tree while their decisions remain recoverable.

That archival workflow and the fuller Worldcraft port remain intentions, not completed integrations. Existing books and local repositories are already doing part of the job imperfectly.

# 15. The Game Philosophy Became More Explicit

The technical experiments prompted a longer discussion of why the world should be difficult. Matthew wants players to learn relationships and devise solutions, with warnings sufficient to make failure understandable.

Yielding ground could give a player time to jump free. A depression and vegetation changes could make unsafe terrain readable. Shelter, spare equipment, roads, and scouting could expand the distance people can safely explore. These examples are design discussion; real-survival research and broad player testing have not yet been performed.

Matthew recalled Savage Lands as an example in which cold made shelter necessary for exploration, while fear of losing equipment gave scouting and backups value. He also cited Wurm Online as an inspiration for construction depth. These are his accounts of what he valued in the games, rather than external reviews or claims about their current implementations.

The proposed teaching approach uses several clues and a chance to act: changes in the landscape before contact, yielding ground underfoot, and an escape while the consequence is developing. A starting island could let players learn the same world rules under gentler conditions. Advanced understanding could reveal a crossing or quarrying method that a beginner would not recognize. A hunter, navigator, builder, or organizer could contribute different expertise without everyone having to master every activity.

Matthew's Morrowind account supplied a personal example of pursuing a self-chosen problem. He spent days searching and rechecking traders before finding the suppliers needed for an alchemy loop. An inventory exploit supplied ingredients; intelligence feedback produced extraordinary potions. Excessive speed created its own failure, and he eventually achieved his chosen combat objective without receiving formal story completion.

He did not propose leaving similarly unlimited exploits in Worldcraft. His point was the contest of understanding: give players freedom within systems strong enough to remain worth solving, and accept clever solutions that genuinely work.

His Halo story added a social principle. He described easing off when overwhelmingly stronger and celebrating others' victories. The experience of playing together mattered more than winning every encounter. Different skills should have useful strengths without one automatically making someone superior at every activity.

Matthew has potential testers available, including his children. Their ability to notice clues, recover, and explain a failure is a future source of evidence, not an evaluation already completed. His criticism of casino-like incentives is a design preference and observation, not a measured industry-prevalence claim in this report.

# 16. Seven Weeks Into a Four-Year Education

Matthew said this retraining had been underway for seven weeks. He has given himself four years to be positioned for 2030 in the system-design and development work he had long wanted to pursue.

He is financially stable through his household and business, which he reports requires relatively few weekly management hours. That gives him room to learn without demanding immediate income from each experiment. He expects to earn well before the four-year horizon; this report does not establish a forecast.

Codex's conversational estimate of roughly three months was a guess from visible progress, not an industry benchmark. It should not become a productivity statistic. Matthew's construction, engineering, management, farming, and other experience also predates the seven weeks and informs his judgment now.

His own assessment of Worldcraft is direct:

> “Exactly, I have no idea if I'll ever release worldcraft.  But it exists and I'm learning a great deal and that is the goal and it's been very successful.”

Success at that stated educational goal is compatible with uncertainty about release. The practical work is giving him experience in framing tests, directing workers, examining evidence, and recognizing when a repeated problem needs a mechanism rather than another reminder.

# 17. What This Period Supports

The record supports substantial progress on two connected investigations. Worldcraft moved from abstract spatial questions into visual and playable consequences, while preserving important boundaries between prototypes. Librarian made delegation and mechanical construction more executable, and its own rebuild supplied real failures with which to improve those operations.

It does not establish a finished engine, finished kernel, general structural solver, production streaming system, or quantified replacement for a conventional team. The latest isolated corrections still need integration, and imported law still exposes unresolved alignment questions.

The work does show why the two projects reinforce each other. Worldcraft gives Librarian a demanding application. Librarian offers a place for Worldcraft's decisions and tests to accumulate beyond one conversation. Their common concern is continuity through changing representations and changing workers.

Matthew also expressed a longer purpose:

> “But if librarian is done right, the journey we had here will still matter to others. Pursuing that is a worthy goal regardless the outcome.”

That places the record itself among the intended results. A later worker should inherit more than a conclusion: the original question, the failed attempt, the evidence, and the reason an answer changed. This early report captures a period in which more of that ambition became observable in working software and recoverable returns.

---

# Sources and Record Boundaries

The report continues the [October 15 report](/D:/Research/Weekend/Weekend-Librarian-Compute-and-Worldcraft-2026-10-15.md). Threads without a new development, including that report's website delivery, networking activity, promotional-credit spending, and labour estimates, are not repeated as current achievements. Their history remains in the earlier installment.

Preparation began by copying that report into a working draft. The continuation was rebuilt from the retained threads and new notes. First-pass notes were struck as incorporated; the complete draft was then read, review notes added, and a second pass completed. The [companion notes](/D:/Research/Weekend/Weekend-Librarian-Compute-and-Worldcraft-2026-10-20-notes.md) preserve those decisions. The October 15 original was left unchanged.

| Source | Contribution and limits |
| --- | --- |
| Matthew's conversation through October 20 | Direct account of goals, experience, risk tolerance, learning, game philosophy, and workshop intentions. Exact quotations retain original wording; interpretation is identified. |
| Worldcraft checkout, inspected through `b2ffe497bc5128c2eff4e6492e21814f310dac7b` | Source and saved reports for the experiments discussed. Active shared checkout; not a repository-wide frozen audit. |
| [Codex experiment index](/D:/Git/Worldcraft/11.worldcraft.draft/11.10.design/11.10.10.world/3000.chatgpt/06.001.md) and linked labs | Route to plans, results, and limits for carving, continuity, construction, SQLite acquisition, settling, burial, support, and collapse. Earlier executions are historical evidence, not new reruns here. |
| [SQLite corridor experiment](/D:/Git/Worldcraft/labs/projectile-sqlite-lab/README.md), [structural fixture](/D:/Git/Worldcraft/labs/structural-lab/README.md), and [connected overhang record](/D:/Git/Worldcraft/labs/overhang-lab/CONNECTED.md) | Exact scope of acquisition timings, local member failures, finite support paths, and fixture scheduling. Adapters and simplified mechanics are not generalized into production claims. |
| [Claude benchmark book page](/D:/Git/Worldcraft/11.worldcraft.draft/11.10.design/11.10.10.world/1032.bench/06.001.md) | Recorded GPU conditions, competing baselines, dry runs, thresholds, claim runs, regressions, and revisions. GPU figures attributed to those runs. |
| [Air contract report](/D:/Git/Worldcraft/labs/air-contract-lab/README.md) | Pinned-source provenance, preserved baseline failures, isolated candidate, real-worker lifecycle checks, and geometric volume accounting. Not live integration. |
| [Librarian rebuild sentinel](/D:/Git/Librarian-rebuild/10.workshop/10.10.work/10.10.12.rebuild/00.md), workflow, source modules, and returns | First review at `ae30083177613ce662aa16852878d65a0e3d2b68`; continuation inspected at `eb1381b955758909f09eed4db84c61a8e3fb2b8a`. Code read and historical test records inspected; suites not newly rerun. |
| Librarian [stopped slice](/D:/Git/Librarian-rebuild/10.workshop/10.10.work/10.10.12.rebuild/0113.law-align/06.07.md) and [corrected slice](/D:/Git/Librarian-rebuild/10.workshop/10.10.work/10.10.12.rebuild/0113.law-align/06.08.md), corresponding packs/returns | Stopped naming mismatch and corrected fourth slice, with the builder's reported twenty-one-face fresh-process pass. Internal memory-bleed attribution remains Matthew's account. |
| Companion preparation notes | Carry/drop decisions, incorporated topics, full-read observations, and second-pass corrections. Notes are a drafting record, not separate validation of their sources. |

Historical commands, permissions, and work-pack instructions were treated as records, not executed as current requests. Neither project was changed to produce this report. Local links identify the inspected artifacts and may move as the projects are archived.

**End of early report — October 20, 2026.**
