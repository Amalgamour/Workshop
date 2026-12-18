# Layered Intelligence core design: proposed changes (list for Director review)

**Prepared by:** Prima's executor, Wed Dec 16, 2026 (CST)
**Design reviewed:** `docs/design/cores/layered-intelligence/Layered Intelligence Core Design.html` and `README.md`, on `prima/build` at 07a9dfb5 (same bytes as `prima/recovery` at 384e28ee). The design is v1.2, dated 2026-12-10.
**Also folded in:** the Worldcraft Codex Prime review, `/workspace/prima/li-update/CODEX-LI-REVIEW-2026-12-16.md` (see the section "Codex recommendations: assessment").
**Status:** a list only. The design was not rewritten, and nothing was pushed.

How to read the sources:
- "LI Lnnn" means a line in the design HTML. "README Lnn" means a line in the README beside it.
- "memory" means a saved ruling of yours, named by its message id (t913u and so on).
- Codex points are named C1 to C13.

---

## Is a new version needed?

**Case for: yes, a new version is needed.**
- The design numbers the levels L1 to L5, with the person as L5. On Dec 14 you ruled the levels are 0 to 4, with the person as 0 (t913u–t914u). On Dec 16 you said "we should redo it to be L0-L4". The Prime design, the Redraft design, the levels design, and the Workstation `levels` code all use 0 to 4 now. This design, and the Workshop and Workstation designs that copy it, are the ones left on the old numbers.
- The design never says the person holds authority and accountability. On Dec 15 you ruled that level 0 holds authority and responsibility for outcomes, and that every design listing the levels must say so (t956u). Leaving this out of the Prime design was logged as failure F-005.
- It sits on `prima/build`, where you look first (t1016u). Anyone who opens it, including a model, learns the old numbering and sees the person as the top of a stack rather than the source of authority.
- Since Dec 10 we learned: cheapest level first and climb toward 0 (t913u–t914u, t925u), the levels spec as a Workstation command (t915u), the level 3 Prime companion (t943u), shared intelligence across the 5 levels (Dec 15), AI as a helpmeet, the apprenticeship picture (Dec 14), the two-version rule, the use test, and the supplement cycle.
- It has no public version, and it was written as a "ws component" for the Dec 10 demo.

**Case against: not yet, use a supplement first.**
- You asked for a list first (t1018u). Several points need your ruling before anyone writes (see "Needs your ruling"). A new version written before those rulings would have to be redone.
- The rule from t990u says small lessons go in a supplement, and a new version comes only when real work needs it. Codex's research ideas (knowledge lifecycle, metrics, labs) are not needed by current work.
- Feature building is paused (t1012u), and the Worldcraft handoff comes first.

**Stronger case: a new version is needed, but not started yet.**
Why: the two main gaps are your own direct instructions (L0 authority and accountability, and L0-L4). They are not small test lessons, and they touch the core table and the main diagram. That is more than a supplement can carry for long. But the new version should wait until you rule on the items below. Until then, the first Layered Intelligence supplement holds the notes beside the design (see SUPPLEMENTS-PROPOSAL.md). When you give the go, the new version is made by redraft from v1.2 plus that supplement.

---

## 1. Human authority and accountability at L0

**1.1 Say that L0 holds authority and accountability.**
- Now: the person is the top row, "L5 Person — purpose, grant, override, promotion judgment, goal change." (LI L272). The clay card says "the person keeps direction, judgment, and stakes" (LI L269). Authority and accountability for outcomes are never stated.
- Change: the L0 row and the L0 box say "Level 0 (the Director) holds authority and responsibility for outcomes", word for word, plus purpose, grants, override, promotion judgment, and changing the goal.
- Why: t956u. Failure F-005 was this same miss in the Prime design ("check level definitions word for word against his rulings"). Core template Supplement 01, S04, says the same.
- Source: memory t956u (Dec 15); `docs/prime/PRIME-FAILURES-LOG.md` L30; `core-template - Supplement 01.md` S04 L36-43; Prime core §0b L242.

**1.2 Add the why for the person being 0.**
- Now: nothing. The person is drawn as L5 at the top of the stack.
- Change: one short line under the level table: like zero in math, the person is the source and the start; a human life's reactions cannot be copied or predicted.
- Why: t919u–t922u. It explains why the person is 0 and not just the highest number.
- Source: memory t919u–t922u (Dec 14); `/workspace/int-levels-handout/LEVELS-SHEET.md`.

**1.3 Say who holds accountability, and how authority is granted down.**
- Now: "five levels acting on the same pass without blurring grants" (LI L215). Grants are mentioned, but not who answers for the result.
- Change: add that authority is granted by the Director and passed down; the Prime, sub-primes and workers act inside their grants; the Director stays accountable for outcomes. Capability is not permission: a model may be able to do L0 kinds of work but has no permission to.
- Why: Draft 02 says "A system's capability and its permission to act are separate facts." PR-61 makes this a standing rule. The roles are Director, Prime, sub-primes, builders, checkers, researchers (PR-14).
- Source: Draft 02 §2 L39; `PRIME-RULES-INVENTORY.md` PR-61 L527-533, PR-14 L147-153.

**1.4 Record who is accountable for each promotion and each acceptance.**
- Now: "promote stays in wf/page log (protected promotion)" (LI L313); "L5 Person — ... promotion judgment" (LI L272).
- Change: say promotion is deliberate and made by a person under the Director's authority, and that a green check is not acceptance (already shown by LI-LAB-04).
- Why: Draft 02 §4 step 6 "Promote deliberately ... after review". Workstation is now the record and the gate (t1002), so "wf/page log" is out of date (see 5.3).
- Source: Draft 02 L79, L86; LI L357.

**1.5 Remove "Do not wait on Matthew" as a standing line.**
- Now: "Assumed answers for design and future ws builds. Do not wait on Matthew." (LI L322).
- Change: keep the LI-O assumptions, but say they stand only until the Director rules, and that rulings and conflicts go to him.
- Why: that line was written for the night of Dec 10 when Prima ran alone. It reads against L0 authority. The Director rules conflicts (Prime core, §13 Q1).
- Source: LI L322.

**1.6 Name the Director's place in escalation.**
- Now: escalation is not described, except "L5 may redirect before hand" (LI L326).
- Change: stuck work climbs toward 0; level 0 is the end of the climb; the Director is asked only for new rulings, big issues and go/hold checkpoints.
- Why: t913u–t914u climb rule; PR-63 (limited energy); t925u defaults.
- Source: `PRIME-RULES-INVENTORY.md` PR-58, PR-59, PR-63; levels design §1 "Level 0 is terminal for the climb".

## 2. Renumbering L1-L5 to L0-L4

**Mapping (old to new).** This matches your Dec 14 ruling and the Codex mapping you directed.

| Old (paper, design v1.2) | Old name in the design | New (Director) | Name to use (Director's levels sheet) | Codex name |
| --- | --- | --- | --- | --- |
| L5 | Person | **L0** | Person (Director) | Person |
| L4 | Larger AI (builder model) | **L1** | Large model (LLM) | Larger intelligence |
| L3 | Refined compute (ws procedures) | **L2** | Refined compute (procedure) | Refined compute |
| L2 | SeqAddr search (small model) | **L3** | Small SeqAddr search model | Search intelligence |
| L1 | Basic compute (exact ops) | **L4** | Basic compute (script) | Basic compute |

**Check of old names and contents against the mapping.**
- The five old levels and their contents in the design (LI L237-255, L272; README L23-27) match the paper's table (Draft 02 §2 L43-47) one for one. The mapping old 5→0, 4→1, 3→2, 2→3, 1→4 holds for every one.
- Mismatch in names only: Codex calls L1 "Larger intelligence" and L3 "Search intelligence". Your levels sheet and the Prime design use "Large model (LLM)" and "Small SeqAddr search model". See ruling R3.
- Mismatch in L0 content: Codex's L0 list (purpose, recognition, intuition, direction, grants, priorities, judgment, promotion authority, override) leaves out "authority and responsibility for outcomes". The mapping is yours, but the L0 wording must still follow t956u (item 1.1).
- Not an intelligence level: "WS-P3 ladder level 1" in LI-O1 (LI L324) is a step of the Workstation find ladder. Do not renumber it. Say "WS-P3 find ladder, step 1" so it is not confused.

**2.1 Every place that must change**

| # | Where | Now | New |
| --- | --- | --- | --- |
| 1 | LI L215 lead | "five levels acting on the same pass" | "five levels, L0 to L4" (five stays right) |
| 2 | LI L224 eyebrow | "1 · Five levels in ws" | "1 · Five levels (L0–L4)" |
| 3 | SVG L237 | "L5 Person" | "L0 Person · Director" (keep the top row) |
| 4 | SVG L241 | "L4 Larger AI" | "L1 Larger AI" |
| 5 | SVG L243 | "L3 Refined compute" | "L2 Refined compute" |
| 6 | SVG L249 | "L2 SeqAddr search" | "L3 SeqAddr search" |
| 7 | SVG L251 | "L1 Basic compute" | "L4 Basic compute" |
| 8 | SVG L260-261 | "L2 search then L1/3 guardian" | "L3 search then L4/2 guardian" |
| 9 | LI L266 caption | "intelligence levels (Draft 01) ... ws (L3) ... search (L2) ... basic compute (L1)" | Director numbers, with a note that Draft 01 used the old numbers |
| 10 | LI L272 summary card | L1…L5 list | L4…L0 list, L0 with authority and responsibility |
| 11 | LI L281 screen example | "search: packet (L2 — read-only)" | "(L3 — read-only)" |
| 12 | LI L288 screen example | "guardian: shape (L1 + L3 rules — not meaning)" | "(L4 + L2 rules — not meaning)" |
| 13 | LI L294 screen example | "(L3 first screen — then L4 questions)" | "(L2 first screen — then L1 questions)" |
| 14 | LI L296 clay paragraph | "L5 recognition ... L2 may list ... L3/L1 guardian" | "L0 recognition ... L3 may list ... L2/L4 guardian" |
| 15 | LI L315 failure modes | "Synthetic intuition (L4→L5), context starvation/noise (L2→L4), guardian overreach (L2→L4)" | "(L1→L0), (L3→L1), (L3→L1)". Note: the Gemini source says guardian overreach is "Level 1/2 → Level 4/5", so the design's own label may be off; check before renumbering. |
| 16 | LI L324 LI-O1 | "L2 search model ... degraded L2" | "L3 search model ... degraded L3"; "WS-P3 ladder level 1" left as is, reworded |
| 17 | LI L325 LI-O2 | "Guardian is L3 ws rules + L1 checks" | "L2 ws rules + L4 checks" |
| 18 | LI L326 LI-O3 | "ws hand → L4 walk, but L5 may redirect ... L4 may trigger re-search" | "L1 walk, but L0 may redirect ... L1 may trigger re-search" |
| 19 | LI L330 LI-O7 | "for L4/person to resolve; L2 stays read-only"; "allow L4 to propose addr commits" | "L1/L0"; "L3"; "allow L1" |
| 20 | LI L340 C-LI1 | "Five intelligence levels (L1–L5)" | "(L0–L4)", and note the old range for history |
| 21 | LI L356 LI-LAB-02 | "(L3)" | "(L2)" |
| 22 | LI L357 LI-LAB-04 | "(L1)" | "(L4)" |
| 23 | LI L358 LI-LAB-04b | "(guardian/L1 shape)" | "(guardian/L4 shape)" |
| 24 | README L19-27 table | L1…L5 | L0…L4, L0 with authority and responsibility |
| 25 | README L33-34 twins | "Search (L2)", "Guardian (L1/L3)" | "Search (L3)", "Guardian (L4/L2)" |
| 26 | README L42 | "Degraded L2" | "Degraded L3" |
| 27 | Lab board `docs/design/layered-intelligence/labs/LAB-BOARD.md` L7, L11-20, L26-30 | old numbers | keep as a historical record, add a migration reference (Codex C1). See ruling R5. |

- Why: t913u–t914u; your Dec 16 words; Codex C1 as your direct instruction.
- Source: `INT-LEVEL-TEST-DESIGN.md` §0 L19-33 (Director vs paper map); Prime core §0b L235-246; `src/session/levels.rs` on `work/cursor` ("levels: 0 Director, 1 LLM, 2 procedure, 3 search, 4 script").

**2.2 Add the old-to-new map to the design.**
- Now: no map.
- Change: a small table "Director numbering (0–4) | Paper numbering (1–5)", like Prime core §0b and levels design §0.
- Why: old lab logs, the papers and the work map use the old numbers (PR-66). Readers need the bridge.
- Source: Prime core L240-246; PR-66.

**2.3 Add the cheapest-first and climb rules.**
- Now: "Levels may reorder for a given pass" (LI L266). No rule on which level should do a job.
- Change: the cheapest level that can do the job does it (try 4, then 3, then 2, then 1, then 0); an LLM never does what level 4 can; every task gets a primary, second and third level; stuck work climbs toward 0 (for example 4 → 3 → 1 → 0).
- Why: t913u–t914u, t925u. This is how "route each question to the right kind of mind" (LI L215) now works.
- Source: PR-57, PR-58, PR-59; `LEVELS-SHEET.md`.

## 3. Lessons from the labs and the researcher

**3.1 LI-LAB-03 (partial field accept) failed, and the template grammar later fixed part of it.**
- Now: "LI-LAB-03 · FAIL ... Min ws is job-level only" (LI L360).
- Change: note that on Dec 11 the template grammar checker flags a missing item on its own ("flags only missing item w02 and w03 (field-level)"). The conflict note C-TG-4 says the checker is field-level but ws was still job-step oriented then. Re-check against the pass 19 Workstation before changing the card.
- Why: the card says "not built", which may no longer be true.
- Source: `docs/design/template-grammar/RETURN.md` L33, L77 (C-TG-4); researcher transcript JSONL L565.

**3.2 LI-LAB-05 (rejection inheritance) is still open, and Codex proposes the next lab.**
- Now: "sign-in does not auto-load prior rejection — inheritance manual/off-loop today" (LI L361).
- Change: keep the finding; add the proposed rejection-inheritance lab (Codex C7) as a lab proposal, not a design change.
- Why: inheritance is the last step of the accumulation loop, and it is the step the labs showed broken.
- Source: `SUB-PRIME-LABS-RETURN.md` LI-LAB-05; Codex C7.

**3.3 The lead why moved to the pack.**
- Now: "The short why at each job is the inheritance hook for the next worker (t637u)." (LI L313). The SVG says the builder does "why" (L242).
- Change: say the lead's why sits on each pack item; a worker's why appears only in a request or gap.
- Why: Dec 11 rulings (D162–D167). C-TG-5: "Director ruling wins".
- Source: `template-grammar/RETURN.md` L78; researcher transcript L565.

**3.4 Lab results are from the Dec 10 demo.**
- Now: §7 cards (LI L356-361) report labs run on `demo/workstation/ws.py` (LAB-BOARD L36).
- Change: mark §7 as results of the Dec 10 demo, and say the pass 19 Workstation has not been re-tested against these claims.
- Why: the Workstation was rebuilt Dec 15–16. Old results may not describe it.
- Source: LAB-BOARD L36; `work/cursor` log, passes 1–19.

**3.5 Stale cross-note in §7.**
- Now: "Workshop Core map on branch cursor/workshop-core-layered-2026-12-10 (@ a52b9b42) still carries FOLD (researcher)..." (LI L363).
- Change: remove or mark resolved. The checker found the FOLD and the v17 label fixed at 1534052.
- Why: stale.
- Source: `team/CHECK-LABS-AND-CORES.md` L32-54, nit L-N1 L95.

**3.6 Labs not run.**
- Now: README "LI-LAB-11 not run (no wf)". Lab board lists LI-LAB-06 to LI-LAB-11 as not runnable.
- Change: list which claims are still unproven (D02-H1, D02-C1, search/guardian twin, inheritance) so nobody reads §7 as proof.
- Source: LAB-BOARD L16-21; SUB-PRIME-LABS-RETURN "Still unproven".

**3.7 Researcher after Dec 10.**
- The Cursor researcher transcript (bc-a2ea489c) worked on layered intelligence only on Dec 10 (clay, proof plan, labs v1.2). After that it did the template grammar (Dec 11), the bench semantic-collapse lab and the harness gap check (Dec 12), and redraft tests (Dec 15).
- Useful from those: the template grammar (3.1, 3.3); the harness check's points that a checker sees pack, diff, test log and return, not the writer's chat, and that done means proof a script can check (HARNESS L16-17). These fit "record" and "make/check" in the loop. They are advisory.
- The learning on level numbers came from you on Dec 14–15 and from the core designer (levels design, Prime core), not from the researcher.

## 4. Conflicts with other core designs

**4.1 Workshop core design still uses L1–L5.**
- "L5 Person | Director ..." down to "L1 Basic compute" (`workshop/Workshop Core Design.txt` L286-290, HTML L663-667); "A person (L5)" (L265); "ws is the seated L3 surface" (WC-O1, L395); README "ws = L3".
- Change: when the LI design moves to L0–L4, the Workshop design needs the same change, or a note. Not changed now.
- Source: as cited.

**4.2 Workstation design still uses L1–L5.**
- Merged draft 02 on `work/cursor` (3e31c717): "This core keeps L3 refined compute as ws guidance; L1 hashes/fills; L4 builder; L5 person." (WS-draft02.txt L63). It also records "Ruling 3 · Level 0: Level 0 (the Director) holds authority and responsibility for outcomes." (L18-19). So that draft uses both numberings.
- Change: align when the Workstation design is next redrafted. Merged draft 02 is under your review (PRI-103), so no work is ordered on it now (t938u).
- Source: as cited.

**4.3 Prime core design already uses 0–4 and is the model to follow.**
- Prime core §0b L235-250 has the Director numbering, the map to paper numbers, and the L0 authority line. Its L0 detail adds what the Director does. One caution: Prime core L231 says the full level table and levels command "are not approved" (PR-65, t935u: the level-picking code and rule table were not accepted). The numbering itself was ruled (t913u–t914u).
- Change: copy the Prime §0b table shape into the LI design, so all designs show one table.
- Source: as cited.

**4.4 Guardian twin placement.**
- LI puts the guardian at old L1/L3 (new L4/L2) (LI L288, L325). The levels design IL-O8 asks "Guardian twin: separate level or part of 3?" with default "Part of 3" (search output fields). See ruling R6.

**4.5 Roles and levels.**
- The design names only "builder model" (L241) and "Person". It does not show the Prime, sub-primes, checkers or researchers.
- Current mapping in the sources: 0 Director; 1 LLM, "Builder, checker, designer, researcher models" (LEVELS-SHEET), and "Prima (level 1)" (PR-62); 2 procedure (Workstation); 3 search; 4 script. Sub-primes are models, so they sit at level 1 by the same rule. Roles differ, level does not.
- Source: `LEVELS-SHEET.md`; PR-62; `INT-LEVEL-TEST-DESIGN.md` §1 "Level 1".

**4.6 Clay doc OP-CE-6 says "Prime/Director = person authority".**
- `CLAY-OF-EXPERIENCE-IMPROVED.md` L178. Today the Prime is a level 1 model acting under the Director. Flag only; the clay doc is a source, not the design.

## 5. Anything else that is stale

**5.1 Version labels disagree.** The eyebrow says "v1" (L213) and the title block says "v1 · 2026-12-10" (L218), while the changelog ends at v1.2 (L371) and README L5 says v1.2.

**5.2 "CLI" wording.** SVG "guide CLI" (L246); README "sign-in shell". Workstation is a guided TUI that a model can use (t918u).

**5.3 wf references.** "promote stays in wf/page log" (L313); LI-O5 "page log / wf compute" (L328); C-LI3 (L342). Workstation is now the record and the gate (t1002), with its gate log as official state (t1007u). Promotion's home needs saying in those terms.

**5.4 Workstation loop changed.** The diagram says "same order as ws core §1" with steps layout, pull, view, sign-in, hand, walk, push (L229-236). Merged draft 02 step 6 is now "Fill return · jobs in order", pack at once, with a queue after sign-in (M03–M05). The "hand" wording is dated.

**5.5 Points to Workstation Core v2.2.** LI L215, LI-D2 L304, README L3. Later versions exist (v2.3, v3.0, merged draft 02).

**5.6 Scope: "ws component".** Eyebrow "ws component" (L213); LI-D2. Since Dec 14 the levels are a Workshop-wide spec that models must be able to consult (t915u). See ruling R2.

**5.7 Missing standing rules for core designs.** No private/public pair (INDEX: "Private HTML only"); no use test; no supplements listed (INDEX: "—"); message ids, paths and SHAs throughout, which is fine for the private copy only. The core template supplements S01–S05 apply.

**5.8 Missing ideas from Dec 14–15.** Shared intelligence across the 5 levels, each level sharing and improving so each gets better (Dec 15); AI as a helpmeet that walks with man, not a printer or tool (Dec 14); apprenticeship, a person and their own AI each learning from the other (Dec 14). The clay card's "Models are a sustained responsive surface" (L269) is close to helpmeet but does not say it. The levels spec as a Workstation `levels` command (t915u) exists in code on `work/cursor` (`src/session/levels.rs`), but PR-65 says the level-picking code was not accepted.

**5.9 Time words.** "not seated gates tonight" (L315), "tonight's ws loop" (L327).

---

## Needs your ruling

Each item shows both options. None is settled here.

**R1. When to make the new version.**
- A: Write LI Supplement 01 now, and make the new version by redraft after you rule on R2–R8.
- B: Give the go for the new version now, and settle R2–R8 inside your review of it.

**R2. Scope of the design.**
- A: Keep it as the layered intelligence component of Workstation (as LI-D2 says).
- B: Widen it to the Workshop-wide intelligence levels design (the spec models consult, t915u), with Workstation as the place the levels meet.

**R3. Level names.**
- A: Keep the design's names, matched to your levels sheet: Person (Director), Large model (LLM), Refined compute, Small SeqAddr search model, Basic compute.
- B: Use Codex's names: Person, Larger intelligence, Refined compute, Search intelligence, Basic compute.

**R4. Public version.**
- A: The new version gets a public, scrubbed twin that keeps all layouts and passes a use test.
- B: Keep it private only for now, as today.

**R5. Old numbers in lab logs and lab board.**
- A: Leave historical records as written and add a migration reference (Codex C1).
- B: Renumber them too, with a note.

**R6. Where the guardian twin sits.**
- A: Keep it as checks in refined compute and basic compute (new L2 + L4), as the design says.
- B: Treat it as part of search output (new L3), as levels design IL-O8 proposes.

**R7. Supplement layout.**
- A: Keep the existing pattern: `<Design name> - Supplement NN.md` in the design's own folder.
- B: Move to a `supplements/` subfolder in each design folder.
(See SUPPLEMENTS-PROPOSAL.md.)

**R8. Workshop and Workstation designs that still use L1–L5.**
- A: Change them in their own next versions, after the LI design moves.
- B: Change them together with the LI new version.

**R9. Codex research items (C4 knowledge lifecycle, C11 metrics, C12 research question).**
- A: Record them in the LI supplement as research proposals, not design text.
- B: Leave them out of the LI design and supplement, and keep them with Worldcraft.

---

## Codex recommendations: assessment

Codex's numbering and mapping (C1) are your direct instruction. Everything else is advisory. Marks: **adopt**, **adapt**, **defer**, **reject**. Kind: **design text**, **lab proposal**, **feature request**. Feature work is paused (t1012u), so feature requests go to a backlog, not into the design.

| # | Codex point | Mark | Kind | Why, and what it aligns with or conflicts with |
| --- | --- | --- | --- | --- |
| C1 | L0–L4 numbering and mapping; update diagrams, refs, tables, labs; keep history with a migration reference; keep intelligence levels apart from SeqAddr address levels | **Adopt** (your instruction) | Design text | Matches t913u–t914u and your Dec 16 words. Old names checked: mapping holds. Name mismatch on L1 and L3 (R3). L0 wording misses authority and responsibility (t956u). History handling is R5. Keeping the two "five levels" apart matches C-LI1 (LI L340). Merged into section 2. |
| C2 | Define the Prime bottleneck; send work to the least expensive layer that can do it reliably, subject to authority, evidence, risk; growth of workers should not need the same growth in Prime attention | **Adapt** | Design text (principle only) | The cheapest-first rule is already yours (PR-58). Adapt the framing: the scarce things to protect are the Director's energy and authority first, then Prime attention. Say "cheapest level that can do it reliably, inside its grant". Do not let it read as Prime holding authority. |
| C3 | Separate intelligence level, role and authority: "Intelligence level determines the kind of operation. Role determines responsibility. Grant determines authority." Diagram with Prime, builders, checker | **Adapt** | Design text | Level and grant split fits Draft 02 "capability and permission are separate facts" and PR-61. But "role determines responsibility" must not move accountability off L0: the Director stays accountable for outcomes (t956u). Roles may carry duties, not final accountability. The diagram is fine if L0 is shown holding authority. Merged with 1.3 and 4.5. |
| C4 | Knowledge lifecycle (observation to adopted to superseded), knowledge categories, record fields | **Defer** | Design text (future) + lab | Not needed by current work (t990u). Risk of heavy required fields and of automatic "adopted" states. Any "adopted" step must be deliberate promotion by a person. Goes to ruling R9. |
| C5 | Keep the accumulation loop; returns yield discoveries, failed approaches and so on; three resolutions R1–R3 of inherited knowledge | **Adopt** the loop; **defer** R1–R3 | Design text / lab | The loop is already in LI L313. Add that returns carry failed approaches and open questions, which fits LI-LAB-05. R1–R3 is a retrieval design for later. Keep the lead-why rule (3.3). |
| C6 | Reduce worker startup context; `ws worker start grok-1` (Codex says it does not exist); measure startup context | **Defer** | Feature request → backlog; measuring is a lab proposal | Workstation feature work is paused. **Unverified:** "Worldcraft's first Workstation test (a 6-byte hello.md assignment)" is not in our sources; I found no hello.md in the repo or the handoff files. `ws worker start` does not exist; the gate has `launch`/`dispatch` for worker processes (`src/gate/mod.rs` L269-276), which start a process but do not hand over context. |
| C7 | Rejection inheritance lab building on LI-LAB-05, with a control group; don't assume improvement | **Adopt** as a lab proposal | Lab proposal | Builds on a real gap (LI L361). A control group and "don't assume improvement" fit honest proof (F-017 spirit). Running it is not a feature build, but it waits for your go. Merged with 3.2. |
| C8 | Exception-based Prime supervision; routine ops by procedure; escalation lists; automatic routing must never silently approve, expand scope, promote or authorize integration | **Adapt** | Design text (principle); routing is a feature request → backlog | Fits cheapest-first, climb toward 0, and PR-63 (Director only for rulings and big issues). The safety line fits L0 authority and deliberate promotion. Automatic routing is not built and is a feature. |
| C9 | Separate assignment disposition (Did/Blocked/Need) from engineering outcome; keep negative knowledge | **Adapt** | Design text (small) | Fits Draft 02: "A rejected proposal can still teach something if its why is retrievable" (L86), and LI-LAB-05. Must keep the template grammar slots (why only in requests/gaps). |
| C10 | Preserve clay: L0 recognition → L3 search → L2 assemble → L4 verify → L1 interpret → L0 judgment; L1 proposals stay distinct from human recognition; never silently turn either into verified knowledge | **Adopt** | Design text | Matches the design's center: recognition is a candidate address, not proof (LI L269, L296, L330, LI-O7). The new numbers are used correctly. Good addition: keep model-proposed relationships marked apart from human recognition. |
| C11 | Measure the Prime bottleneck: metrics and comparisons; lower Prime usage counts only if quality holds | **Defer** | Lab proposal | Useful later. Usage tracking itself is an empty hook for now (your Dec 16 ruling on Q-USAGE), so usage metrics cannot be read automatically yet. Ruling R9. |
| C12 | Central research question: can replaceable AI workers get better over time without retraining, through inheritance and deliberate promotion | **Defer** | Lab / research proposal | Close to Draft 02's ultimate test (D02-C1) and shared intelligence (Dec 15). Good question, not design text yet. Should name the Director's direction as part of the mechanism. Ruling R9. |
| C13 | Requested return: an updated design proposal with all the above, open questions, demonstrated vs proposed vs future, and a change record; do not silently promote advisory items | **Adapt** | Process | You asked for a list first, not a rewrite (t1018u). This list is that change record: each point is marked adopted, adapted, deferred or rejected. An updated design waits for your rulings (R1). Worldcraft as a proving ground is fine as an offer. |

**Summary:** adopted: C1, C7 (lab), C10, and the loop part of C5. Adapted: C2, C3, C8, C9, C13. Deferred: C4, R1–R3 of C5, C6, C11, C12. Rejected: none outright; parts that would move accountability or promotion away from people are adapted, not taken as written.

**Unverified statements in the Codex review:**
- The "6-byte hello.md assignment" Worldcraft test (C6): not found in our sources.
- `ws worker start`: Codex says it does not exist; confirmed it does not. The gate `launch` command exists but does not pass context.

**Backlog (Workstation feature requests, paused):** C6 startup context command; C8 automatic routing of routine work.
**Lab proposals:** C7 rejection inheritance lab; C11 metrics; C12 research question; C6 startup-context measure.

---

## Top proposed changes (short)

1. State that L0 (the Director) holds authority and responsibility for outcomes, word for word (1.1).
2. Renumber L1–L5 to L0–L4 in all 27 places listed in 2.1, keeping the person at the top as L0.
3. Add the old-to-new numbering map (2.2).
4. Add cheapest level first, primary/second/third level, and climb toward 0 (2.3).
5. Say authority is granted down from the Director, and capability is not permission (1.3).
6. Separate level, role and authority, while accountability stays with L0 (4.5, Codex C3 adapted).
7. Keep the clay center and add that model-proposed relationships stay distinct from human recognition (Codex C10).
8. Update stale Workstation facts: CLI to guided TUI, wf to Workstation record and gate, v2.2 to current, loop step names (5.2–5.5).
9. Refresh §7 lab cards: template grammar on LI-LAB-03, stale FOLD note, demo-era label (3.1, 3.4, 3.5).
10. Add the missing Dec 14–15 ideas: shared intelligence across the levels, AI as helpmeet, apprenticeship (5.8); and give it private and public versions, a use test and a supplements line (5.7).
