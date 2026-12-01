# Review of Claude's Workshop Core Design v16 against what we have decided

made: Tue Dec 1, 2026, about 12:56 PM EST (11:56 AM CST), by Prima's reviewer.
ordered by: Matthew, t765u ("Do not let its answers override decisions we have made. If we have conflict bring it to me.")
state: REVIEW ONLY of v16, plus Matthew's eight rulings (t765s3441). v16 stays a proposal, not seated. The design body was not applied.
updated: Tue Dec 1, 2026, about 1:07 PM EST (12:07 PM CST), by Prima: Matthew's answers on widget t765s3441 recorded. See "Matthew's rulings, Dec 1 12:03 PM CST".
input: Claude's file, copied to `/workspace/core-design-latest.html`, text in `/workspace/core-design-latest.txt` (line numbers below are lines in that text file, written "v16:NNN").
compared with: `prima/build` at `3a0a6282` (`/workspace/prima-docalign`), `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md` (v4 + Prima notes), `DOC-ALIGNMENT-2026-11-30.md`, `DECISIONS-INDEX.md`, `docs/spec/DIRECTOR-RULINGS.md` (R1-R37), `docs/spec/seqAddr.md`, `docs/spec/STAGE-PAGE-SPACES.md`, `docs/checks/SIGNIN-PHASE1-RULINGS.md`, v4 text `/workspace/core-design-v4-2026-11-30.txt`.

---

## 1. Version, and what changed since v4

**This is v16, not v6.** Dated 2026-12-01. Status line says "proposal, not seated" (v16:9). Good.

Claude already put v16 on its own branch `origin/claude-build/core-design-v16-2026-12-01` (commit `ad6ea3ee`). That commit replaces the body of our design file and adds the v16 HTML. It is **not** on `prima/build`. Nothing was merged. Its header says it was done "on Matthew's go ('Yes, do both')". Claude's sign-in drafts were also rewritten to match (`claude-build/signin-core-2026-11-30`, `37e2da7d`, drafts only, no code found).

What changed v4 -> v16:

1. **D1-D10 are carried unchanged.** D1-D4, D2 (6:34 PM EST), D5-D7, A1 and D8-D10 match what Prima recorded. Good.
2. **D11-D50 are new.** Claude says Matthew answered them in chat with Claude, in eight batches (v5 to v15 in its change list). **None has a message id or a time** ("times weren't recorded", v16:282). Prima has no copy of those chats. So all of D11-D50 are second-hand until Matthew says yes.
3. **The Open section and Prima's views on N1-N15 are gone.** All N-questions are folded in as D-rulings. Prima's conditions are mostly lost (see section 3).
4. **Drawing changes:** host is now Matthew's PC first, VPS later (D11, D16); the GitHub mirror and the Toronto VPS label are removed (D47); sign-in box shows book 0010 + band NN00; guardian is labeled "concept now, built later" (D30); secret scan moved from the host to "guardian's job, added later" (D49); a backup copy box was added.
5. **New band layout (D12, D17, D18, D21, D22, D26):** NN00 sentinel and band registration, NN01 stage/goals/MVP/budget, NN02-NN97 slots, NN98 closing page, NN99 end sentinel that bridges to a continuation. Registry on page 0010 of every book, shelf and desk.
6. **New work model (D36-D39):** face 01 = goals + MVP, face 04 = why, face 05 = passes 05.01, 05.02...; the lead marks face 01 complete when the MVP is met. Pack states now show their counter tails.
7. **Template section:** a new "Edit" part (what a worker may and may not change, D38). Template book "never finishes" (D37).
8. **Levels (D43, D44, D46, D50):** human levels user / power user / lead / director; model levels worker / checker / sub-lead / lead; "honor system for now".
9. **Move table:** "Prime closes" became "the lead reviews and closes", and "the lead also marks face 01 complete". "Next export can include it" was dropped.
10. **Two open questions: S1 and S2.**
11. **The D-numbers D1-D50 reuse numbers our `DECISIONS-INDEX.md` already uses** (see conflict C1).

---

## 2. CONFLICTS (each place v16 overrides or contradicts something we recorded)

Rule I used: keep our decision unless Claude's is clearly better against the axioms. Where Claude's text is Matthew's own later answer (D11-D50), I did not overrule it, but I list it for him because it changes something he said earlier. "Needs Matthew" = he must rule. "Wording" = Claude can fix it without a ruling.

### C1. Claude's D-numbers collide with ours (Wording, fix first)
- Claude, v16:232 (D2 why), v16:114 and v16:132: "02 is the schema job (D24)" and "Face 03 is allowed on any page of a desk book (D35)". Those mean OUR `DECISIONS-INDEX.md` D24 (face jobs) and D35 (face 03 allowed). But v16's own D24 is "Where is the template book built?" (v16:255) and v16's own D35 is "Is the work book in the library?" (v16:266).
- Ours: `docs/design/DECISIONS-INDEX.md:55` (D24 face jobs), `:66` (D35 face 03), `:70` (D39 face 06 note counter per session), `:77` (D41 counter tails), `:99` (D58 overflow). Claude's D39 and D41 also mean different things.
- **Prima's answer:** keep ours. Claude's rulings get a prefix, "CD-" (CD-D1 ... CD-D50), in every file we record them in. Also ask Claude to write "DECISIONS-INDEX D24" where it means ours. No axiom problem; this is axiom 2 (one name, one meaning).

### C2. Where models and people see addresses: D40, D42, D43 vs the spec and R31 (Needs Matthew)
- Claude, v16:271-274: D40 "No. The model gets only the content... the SeqAddr is never exposed to them." D42 "By page number and title." D43 "an average user would never see one, and power users can likely inspect them."
- Ours: `DECISIONS-INDEX.md:33` D12 (spec, seqAddr.md:95, decisions.md:51): "Models write the full address and say it back, with where it was found." Also R31 item 8 (`DIRECTOR-RULINGS.md:143`): "we keep addresses hidden from users it's back end only"; R30 (`:122`): links use "page address and title". Also Prima's N12 answer: send content plus the address beside it, pinned to an exact entry.
- This is Matthew's later word, so I would not override it. But it reverses the spec line that models write full addresses, and it widens R31 item 8 (power users may look). Also today's Groks use full addresses in wf, so this can only start with the clerk (D4).
- **Prima's answer:** keep D40-D43 as the target. Add three lines: (a) the clerk keeps the full address and the exact entry (seq + hash) internally and records them; (b) a page number + title is only enough inside one book, so the clerk resolves it using the book the pack belongs to; (c) today's wf and the Groks keep full addresses until the clerk takes over (D4). Then update spec D12 by a dated note, not by rewriting it (axiom 6).

### C3. Who may register: D15 vs sign-in Q4 ruling (Needs Matthew)
- Claude, v16:246: "Matthew registers. Matthew, or Prima as his proxy, revokes... a new registration waits for Matthew's yes."
- Ours: `SIGNIN-PHASE1-RULINGS.md:15` Q4: "For now (testing): Prima may register slots and revoke keys."
- D15 matches Prima's own proposal N5 (new registration waits for Matthew). It narrows Q4's "Prima may register slots".
- **Prima's answer:** D15 stands for the clerk era. Q4 "for now" stays for today's wf/test slots, only on Matthew's cited message (my N5 condition, which v16 does keep). Matthew confirms in one word.

### C4. Where the user list lives: page 0010 registry vs R17, R19, R25, R30, R34 and D19 itself (Needs Matthew)
- Claude, v16:244 (D13) and v16:253 (D22): every book, shelf and desk has "a registry on page 0010"; D19 (v16:250): "Not on the kernel desk... locked work that is ready is stored."
- Ours: face 00 is already "the registry" (R19 `:74`, R25 `:99`, R36 `:188`: face 00 is the registry root, stamp locked, some fields open). R30 (`:122`) and R32/R34 (`:168`): registered pages freeze faces 00-04; only compute additions on 05, 06, 08, 09 continue. seqAddr §6 (`seqAddr.md:226`): 0010-0019 are "contents, dictionary, concordance and other required pages" and "0000-0019 are static" (R17 `:52`).
- Three problems: (1) a list that changes with every register/revoke can't be an editable frozen face; (2) the word "registry" is already face 00's; (3) D22 says "every desk" (including kernel desk 00) but D19 says not the kernel desk.
- **Prima's answer:** keep page 0010 as the place (Matthew's choice), but write down how: the list is entries on a counted face of 0010 (a counter, so "revoke = entry", old entries never rewritten, axiom 6), face 00 is untouched, and the kernel desk has none (D19 wins over D22's "every desk"; kernel books point to a local registry). Put 0010 in seqAddr §6 as a dated note. Call it "the user list" so it is not mixed up with face 00's registry.

### C5. Band layout D12 vs seqAddr band head (Keep D12, add a note)
- Claude, v16:243 (D12): NN00 sentinel + registration, NN01 stage/goals/MVP/spec, NN02-NN97 slots, NN98 closing page.
- Ours: seqAddr §6.1 (`seqAddr.md:246`): the band head NN00 "holds the band's definition and contents". §10 rule 4 (t413u/t420): job pages sit on NN01-NN98.
- But Matthew's own Q2 words (`STAGE-PAGE-SPACES.md:15`): "NN00 should be the reg of the work, NN01 should be the master authority, lead, frame of the work". So D12 agrees with Matthew; it only conflicts with the older seqAddr wording.
- **Prima's answer:** keep D12. Add a dated seqAddr note. Do **not** retrofit band 0400 (0401 is burned, `STAGE-PAGE-SPACES.md:200`, "not a silent retrofit" `:206`); D12 is for new bands. Ask Claude to use a real band type in its example (1200 has an undefined type digit under seqAddr §6.1; 1400 = dev).

### C6. Continuation D21/D26 vs "next free hundred" (Wording)
- Claude, v16:252 (D21) and v16:257 (D26): "1299 bridges to 1300", "the next hundred band"; D26: "next ideal open hundred band".
- Ours: `DECISIONS-INDEX.md:99` D58 and seqAddr §7.1 (`seqAddr.md:263`): a band continues "to the next free hundred". The second digit is the band type (§6.1), and sets match across bands by N and NN, so 0499 -> 0500 would land on the build band.
- **Prima's answer:** D58 stands. "Ideal" must be defined: the next free hundred whose band type still fits the work (a dev band stays a dev band). Needs one sentence from Matthew only if he wants something else.

### C7. Secret scan moved to "later": D49, D30, D33 vs Prima's N12 condition (Needs Matthew)
- Claude, v16:87 (drawing) and v16:280 (D49): "Secret scan: guardian's job, added later (D49)". v4 had "Secret scan: key-shaped text is refused" as a host built-in. D30/D33: the guardian is only a concept now; the "basic checker we're already using" runs the checks.
- Ours: Prima's N12 condition (pulled content is still secret-scanned, plus the Q5 rule); Prima security rule: never print, copy or commit a token/password/key; sign-in Q9 (pattern list) was still open (`SIGNIN-PHASE1-RULINGS.md:20`).
- Why it matters: the clerk's log is append-only with a hash chain. A key that gets into one entry can never be removed (R37 item 1, axiom 6). So the scan has to come before the first write, not after.
- I did not verify whether today's "basic checker" scans for secrets (UNKNOWN).
- **Prima's answer:** keep "the guardian's job" as the home, but build a small pattern check ahead of the first clerk write (the Q9 list), read-only and separate from the writer (axiom 9). Not a full guardian, just this one check.

### C8. Keys vs honor system: drawing and D44 disagree (Needs Matthew)
- Claude, v16:80 (drawing): "Key store: hashed, shown once, revoke = entry"; v16:30 "slot · key id"; v16:39 "checks key". But D44 (v16:275): "basically an honor system for now, and security comes later". Claude's own sign-in rev 2 drops keys (`DESIGN.md` table: "keys, with the secret hashed" -> "an honor system").
- Ours: N1 condition: key hashes never in any export; `SIGNIN-PHASE1-RULINGS.md` Q4/Q5.
- Under an honor system any model can type any name. S1 only refuses an unregistered name. That is not enough for "only Prime closes passes and runs publish-pack".
- **Prima's answer:** relabel the key store "later" in the drawing. Say in D44 that close and publish-pack stay in wf, Prime-only, until keys exist (D4). Keep my N1 condition for when keys come: hashes in the key store only, never in 0010, never in any export.

### C9. GitHub mirror dropped: D47 vs sign-in Q6 ruling A (Needs Matthew, Claude's text is his later word)
- Claude, v16:278 (D47): "No. There is no mirror on GitHub."
- Ours: `SIGNIN-PHASE1-RULINGS.md:17` Q6 A: "A lead pulls a redacted export and commits it." Also R26 (`DIRECTOR-RULINGS.md:103`): whole books are an export later.
- It is his later answer, so I would not overrule it. The cost: the whole record then lives on one PC, so S2 (backup) becomes a real safety item.
- **Prima's answer:** accept D47; mark Q6 "superseded by CD-D47" with a dated note; keep the export (R26) as a later option; keep the N1 condition for any future export.

### C10. "Seated when finished" vs "never finishes": D37 and D41 vs t744u (Wording)
- Claude, v16:110 and D37/D41 (v16:268, 272): "It never finishes... When it is first seated isn't a concern yet."
- Ours: t744u (5:47 PM EST): "when we have a kernel level template book finished". Prima's N9: finished = a template for every hand-in plus a template for templates, one test pack Draft to Closed, checked by someone else.
- These can both be true: the first seat waits for a first complete set; after that it keeps improving. D41 says seat timing is not a concern now.
- **Prima's answer:** keep t744u's words as the seat condition, with N9 as the test, and let D37 describe what happens after. Timing waits (D41). Claude fixes the wording.

### C11. Who closes: "the lead" vs "only Prime closes and publishes" (Wording)
- Claude, v16:227 and D50 (v16:281): "The lead reviews and closes the pack"; "Sub-lead checks and runs a group of workers under a lead."
- Ours (standing rule): only Prime closes passes and runs publish-pack. v4's row said "Prime closes".
- **Prima's answer:** the drawing already says "Prime / lead", so say "Prime (the lead) closes" in the move table and D50, and "a sub-lead can never close". Also say it in the apply plan: close and publish-pack stay wf-only (see C8).

### C12. "Lead marks face 01 complete" vs frozen faces (Needs Matthew, small)
- Claude, v16:270 D39 and v16:227: when the MVP is met, "the lead also marks face 01 complete".
- Ours: R30/R32/R34: once finished, faces 00-04 freeze; only 05, 06, 08, 09 additions continue. wf lets Prime replace face 01 today (lockout on 01).
- **Prima's answer:** "complete" is a recorded state (an entry on the pass counter, or an open field in face 00's stamp per R36), not an edit of a frozen face 01. Keep the idea, change the how.

### C13. D39 leaves out the seated 05 (Gap, not a clash)
- Claude, v16:270: "A pack is built at 05.01... 05.01, 05.02 and so on."
- Ours: R22-R24 (`DIRECTOR-RULINGS.md:86-98`): face 05 is seated as the best version of the page's pack; climb 05.01-06, then seat; if the scope grows, 05.07 is built from the seat; the old seat stays in the line (axiom 6).
- **Prima's answer:** keep D39 and add one sentence for R22-R24 (the seat, and 05.07 built from it). Nothing in D39 contradicts it.

### C14. Local only vs the first interconnection (Needs Matthew, short)
- Claude, v16:248 D16: "Only builders on Matthew's PC. Nothing is opened to the internet. Cloud builders keep using wf on GitHub (D4)."
- Ours: sign-in Phase 1 was built so cloud builders can punch in (`SIGNIN-PHASE1-RULINGS.md:44` "when a cloud builder punches in"); the Groks run in the cloud. Matthew moved sign-in forward as the first interconnection.
- Safe, but it means the Groks can't punch in to the clerk until the VPS (or a tunnel). Nothing is bought yet (Q1 prep stays).
- **Prima's answer:** accept D11/D16 (budget, safety). Say plainly that punch in/out for the cloud Groks waits for the VPS, and the local build proves the clerk first. Keep WHC prep (`WHC-VPS-SETUP-PREP.md`) as the later step.

### C15. No model gets director vs Prima's proxy (Wording)
- Claude, v16:281 D50: "No model gets the director level."
- Ours: D3 (v16:233) lets Prima file `--as matthew`, marked "typed by Prima as proxy", citing Matthew's message id (as for P3 and the 0424 override). R21: no override pages while building.
- **Prima's answer:** no clash if D50 says: proxy entries carry Prima's own lead level, the "typed as proxy" mark and the message id, and a proxy never makes a new registration (C3).

### C16. Title letters: D25 vs title rule (Wording, minor)
- Claude, v16:256 D25: "Titles may use capitals elsewhere, but when a title is part of an address, it is lowercase."
- Ours: `DECISIONS-INDEX.md:45` D19: title characters are lowercase letters, digits and hyphens.
- **Prima's answer:** keep D19. If Matthew means a display name, call it a "display name", not a title.

### C17. Face 09 (pre-existing, Prima's own text, found in this review)
- Not Claude's conflict. Prima's N2 answer said "not 09" because spec D25 says "09 is unassigned" (`DECISIONS-INDEX.md:56`). But R28 (`DIRECTOR-RULINGS.md:113`) later made face 09 the page's log, and R30 lists 09 among the compute-written faces. v16 (D9) puts runs on the pass counter 05.NN, which still fits D45 (workflow state lives on counters).
- **Prima's answer:** correct our own N2 note: 09 is the page log (R28), separate from the runs on 05.NN. No change to D8/D9.

---

## 3. New questions Claude raised, and what Prima proposes

Claude says only two are open (v16:296-297).

| Q | Claude's proposal | Prima's proposed answer | Why |
|---|---|---|---|
| **S1.** Should the clerk refuse a name that isn't registered or is revoked, even under the honor system (D44)? | Yes. Refuse at punch-in and at assign if the name isn't on the book's 0010 and the band's NN00, or is revoked above. Other conflicts only warn. | **Yes, agree.** Add: every refusal is recorded as an entry (a pattern of refusals must show, as v16:144 already says), and for now this is a name check, not security (see C8). | D17 and D31 mean nothing unless the clerk acts on them. It reads Matthew's own record. It adds no new rule. |
| **S2.** Where does the hourly backup copy go on Matthew's PC? | A folder on a second drive, if WHITE01 has one; otherwise a folder Matthew names outside the clerk's own folder. | **Yes, agree.** Add two things: test one restore before trusting it (restore writes a restore entry, as v4 already says); and because D47 removes the GitHub copy, this backup is the only copy, so say so. | A copy in the same folder dies with the folder. Matthew is the only one who knows WHITE01's drives. |

Items Claude handed to Prima ("For Prima", v16:299-301): wf auto-release (D29). Prima's answer: yes, keep. Pack it only when a builder can start it that day (catch 69), and until then prompts keep telling workers to run `wf release` after `wf return`.

Things Prima's earlier conditions that v16 dropped and should be put back (not new questions, additions):
- **N1 (key hashes never in export):** not stated anywhere in v16 (see C8).
- **N5 (proxy grant only on Matthew's cited message):** kept in D15. Good.
- **N6 (guardian has no write handle, proven by types and a failing test):** dropped when the guardian became a concept (D30). Put back as the build rule for when the guardian is built.
- **N12 (pulled content is still scanned + Q5 rule):** dropped (see C7, C2).
- **N3 (failed check re-opens the claim):** only a trace is left, "re-open" in D9 and "back to Working" in the move table. Keep N3 as written.

---

## 4. Items that agree or are safe to apply (after Matthew's yes)

Count: **19 safe items.**

1. Status line "proposal, not seated" (v16:9).
2. One front door, one writer (the clerk); everything goes through the guardian then the writer.
3. D1: guardian is a module inside the clerk, own tests, no write handle (as the target; built later per D30).
4. D2: template book is 00.00.02, "templates", on the kernel desk (confirmed 6:34 PM EST).
5. D3: proxy grants, typed by Prima, citing Matthew's message.
6. D4: wf on GitHub stays the authority until the clerk takes over claim and return.
7. D5/D6: two separate books; the work book is the build record; the template book is separate.
8. Template parts act / pull / fill / check, plus the new "Edit" part (D38). Matches N10.
9. D7 and N14: checks on face 02 beside each field; 01 stays the meaning card.
10. D8: each note and each session its own 06.NN; sessions continue after the notes; marked note or session; wf prime notes stay.
11. D9: every run is an entry on 05.NN; no counter per run.
12. D10: the clerk sends the whole face 02 table plus 01 and 03; the guardian runs every check.
13. A1: the writer drops the claim and lock when it records a return.
14. D28: a return is always required, even on failure.
15. D32 and D36: returns and pack states use the settled counter tails (matches `DECISIONS-INDEX.md:77` D41).
16. D34 (check against the version the pack was made against = N7), D35 (work book in the library = N8), D14 (one name, case ignored), D18 (NN99 is the end sentinel; matches seqAddr `PP99` is a pointer, not a work page).
17. D23 (budgets planned, switched on later) and D20 (budget on NN01).
18. D29 and D48 (wf changes are Prima's lane, not Claude's).
19. S1 and S2 (as Prima answers them above).

Not touched and fine: the work-order view with its "example data" label; D31 (a desk revoke blocks the children); D45 ("templates" in the stamp title, not the address; matches N15); D46 human levels.

---

## 5. Apply plan (only after Matthew rules)

Nothing is applied now. Order I would use after he answers C2-C4, C7-C9, C12 and C14:

1. **Ask Claude for v17** with the wording fixes: CD- prefix on D-numbers (C1), real band-type example (C5), "ideal" defined (C6), t744u + N9 kept (C10), "Prime (the lead) closes" (C11), "complete" as a state (C12), R22-R24 line (C13), proxy sentence in D50 (C15), "display name" (C16), key store marked later (C8), and Prima's dropped conditions put back (section 3). No ruling is needed for these.
2. **`docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md`:** replace the body with v17 only after Matthew's yes; keep "Prima notes" word for word; mark the header "proposal, not seated"; record D11-D50 as "reported by Claude from chats with Matthew; times not recorded", each one marked confirmed by Matthew only after he says so. Put the v16 HTML beside the v4 HTML (verbatim).
3. **`docs/plan/DOC-ALIGNMENT-2026-11-30.md`:** add a v16 section; close N1-N13, N15 with the D-number and Prima's note; keep the unanswered ones open.
4. **`docs/design/DECISIONS-INDEX.md`:** add the CD- rulings as a separate table (not mixed with D1-D59); note the spec D12 "models write the full address" is changed by CD-D40 (dated note, old text stays).
5. **`docs/checks/SIGNIN-PHASE1-RULINGS.md`:** Q1 (host: local first, VPS later), Q4 (C3), Q6 (superseded by CD-D47), Q7 (resolved by D1), Q9 (CD-D49 + C7).
6. **`docs/spec/seqAddr.md`:** dated notes only: page 0010 user list (C4); band layout NN00-NN99 for new bands, not retrofitting 0400 (C5); continuation wording (C6). No rewrite of old lines.
7. **`docs/design/OPEN.md` and `QUESTIONS-FOR-DIRECTOR.md`:** update the pointer lines that still say "N1-N13, N15 open".
8. **`docs/plan/DOC-ALIGNMENT` / `README.md` / `docs/MASTER-DIRECTORY.md`:** one line each saying v16/v17 is the current proposal.
9. **CATCH-LOG:** one row if the review finds anything Prima recorded wrong (C17, face 09).
10. Close and publish-pack stay Prime-only and in wf throughout. No push to any branch except the granted one, no merge to main, no force push.

Do not merge `claude-build/core-design-v16-2026-12-01` as it is. It replaces our design body before Matthew has ruled on C2-C14.

---

## 6. Matthew's rulings, Dec 1 12:03 PM CST

Matthew answered the eight conflicts on widget t765s3441, Tue Dec 1, 2026, at 12:03 PM CST (1:03 PM EST). These are rulings on the v16 review. They do not seat the design. Status stays: proposal, not seated.

Where he typed his own words, they are quoted. For C7, C8 and C9 he accepted Prima's proposed answers on the widget; those have no separate quote.

| # | Conflict | Ruling | His words, or how it was given |
|---|---|---|---|
| 1 | C2 addresses | A worker sees only the book it is assigned to. What a lead may see, and whether that stays a compute or guardian layer that is never exposed, will be decided later. The clerk still keeps full addresses inside. Today's wf still uses full addresses until the clerk takes over (D4). | "It depends on the authority a model has. A worker should never have access to anything more then the book they are assigned to. Leads possible can, or it might turn into a compute guardian layer we never expose. We'll decide that later." |
| 2 | C3 registration | During construction the lead (Prima) may register. Later, an automated compute process will procure more workers if needed. This updates sign-in Q4's "for now" line and narrows Claude's D15 (Matthew registers, new registration waits for his yes) for the construction period. | "for now you can we'll want a compute automated process for procuring more workers if needed in the future, but during constrction lead has authority to do it." |
| 3 | C4 page 0010 registry | Drop Claude's page 0010 registry (D13, D17's book-0010 half, and D22). Face 00 stays the registry, as already ruled (R19, R25, R36). The user list is not a new page at 0010. | "ignore it has 50 questions I might of wrote the wrong thing." |
| 4 | C7 secret scan | Build one read-only secret check before the clerk's first write. The full scan stays the guardian's job later (D49). The Q9 pattern list is still needed. | Accepted Prima's proposed answer on the widget. |
| 5 | C8 keys and close | Label the key store "later" in the drawing. Close and publish-pack stay Prime-only, and stay in wf, until keys exist. Key hashes never go in an export (Prima's N1). | Accepted Prima's proposed answer on the widget. |
| 6 | C9 GitHub mirror | Keep the GitHub mirror. Claude's D47 is overruled. Sign-in Q6 stands: a lead pulls a redacted export and commits it. The host holds no GitHub write key. N1 still applies to that export. | Accepted Prima's proposed answer on the widget. |
| 7 | C12 "mark face 01 complete" vs frozen faces | Some fields lock, some can be edited, and every change is tracked, like Google Docs version history. "Complete" is an edit of an editable field, or a recorded state, with a tracked history, not a silent overwrite and not an edit of a locked field. | "If it can't be updated that will break the page design. some fields lock some can be edited and we track the changes. Think Google docs for tracting a pages changes." |
| 8 | C14 local only vs cloud sign-in | Cloud Groks must be able to sign in. The first server test runs on Matthew's PC when that computer is on. Claude's D16 ("nothing is opened to the internet") is narrowed: cloud punch-in is required; the test host is still his PC. A VPS is still later (D11). Nothing is bought yet. | "We can setup it so when my computer is on we test the server there first. So make it so cloud can sign in." |

### How C12 fits R30, R32 and R34 (Prima's proposed reading)

This is Prima's proposed reading of how the new ruling sits with the earlier ones. It is not a rewrite of R30, R32 or R34. Old text stays. Axiom 6: add the new step after the old one.

- **R36 already splits face 00** into locked fields (address, title, page type, and any others named later) that are set once and never change, and open fields that may change.
- **R29 already uses the Google Docs way** for face 04: a log of small changes plus snapshots now and then. The current view is the latest. Old versions are never rewritten.
- **R32 already narrowed R30:** what stays fixed forever is the address-title pairing and the page's existence, not the wording of a general page's faces. Old versions stay in the log.
- **The fit:** "freeze" means the locked fields. They never change. Editable fields may change, and every change is tracked the Google Docs way (R29), on any face that has editable fields, not only face 04. Lineage is kept (axiom 6): the past is not rewritten; the new step is added after it.
- **R34** (system pages freeze faces 00-04 once linked) keeps its locked fields frozen. If a system page has open or editable fields, those still track changes the same way.
- **"Mark face 01 complete"** (Claude's D39) is an edit of an editable field, or a recorded state (for example an entry on the pass counter, or an open field in the stamp). It is never a silent overwrite of a locked field.

### What stays open after these rulings

- S1 and S2, as Prima's proposals, still wait for Matthew.
- Lead access to addresses, and whether that becomes a compute or guardian layer that is never exposed (C2, later).
- The wording fixes C1, C5, C6, C10, C11, C13, C15, C16, and the C17 note (ours), go into the v17 ask to Claude. They need no new ruling.
- Prima's dropped conditions N1, N3, N6 and N12 are to be put back in v17. N1 is now also a ruling (C8).
- v16 itself stays a proposal, not seated, until v17 is filed and Matthew says to apply it.

### Apply plan, updated

Do not merge `claude-build/core-design-v16-2026-12-01` as it is. Ask Claude for v17 with the eight rulings, the wording fixes, S1 and S2 still pending, and the dropped conditions put back. Hand v17 back to Matthew as a file. Do not replace the design body on Claude's branch. After Matthew accepts v17, follow section 5, using these rulings in place of the old "needs Matthew" rows.

---

## 7. Prompt from Prima to Claude for v17

Design only, no code (t724u). Status stays: proposal, not seated. For Matthew to paste to Claude.

```
From: Prima
To: Claude
Re: Workshop Core Design v17

Please draw v17 from v16. Design only, no code (t724u). Status stays: proposal, not seated.

Do not replace our design body on your branch. Hand v17 back to Matthew as a file.

Matthew ruled on the eight v16-review conflicts on Dec 1, 2026, at 12:03 PM CST (1:03 PM EST), widget t765s3441. Fold these in. Keep our decision. Do not let older v16 answers override them.

1. Addresses (was C2 / D40-D43). His words: "It depends on the authority a model has. A worker should never have access to anything more then the book they are assigned to. Leads possible can, or it might turn into a compute guardian layer we never expose. We'll decide that later."
   Ruling: a worker sees only the book it is assigned to. What a lead may see, and whether that stays a compute or guardian layer we never expose, is decided later. The clerk still keeps full addresses inside, and pins pulled content to an exact entry (seq and hash). Today's wf still uses full addresses until the clerk takes over (D4).

2. Registration (was C3 / D15). His words: "for now you can we'll want a compute automated process for procuring more workers if needed in the future, but during constrction lead has authority to do it."
   Ruling: during construction the lead (Prima) may register. Later, an automated compute process will procure more workers if needed. This updates sign-in Q4 for the construction period.

3. Page 0010 registry (was C4 / D13, D17, D22). His words: "ignore it has 50 questions I might of wrote the wrong thing."
   Ruling: drop the page 0010 registry. Face 00 stays the registry (R19, R25, R36). Rewrite D13, D17's book-0010 half, and D22. D12's NN00 as the band entry can stay; that is the band's work register, not a second user registry. D19 (revoke on the local desk, not the kernel desk) can stay as a placement rule, pointed at face 00, not at 0010.

4. Secret scan (was C7 / D49). He accepted Prima's answer.
   Ruling: build one read-only secret check before the clerk's first write. The full scan stays the guardian's job later (D49). The Q9 pattern list is still needed.

5. Keys, close, and exports (was C8 / D44). He accepted Prima's answer.
   Ruling: label the key store "later" in the drawing. Close and publish-pack stay Prime-only, and stay in wf, until keys exist. Key hashes never go in an export.

6. GitHub mirror (was C9 / D47). He accepted Prima's answer.
   Ruling: keep the GitHub mirror. D47 is overruled. Sign-in Q6 stands: a lead pulls a redacted export and commits it. The host holds no GitHub write key. Key hashes never go in that export.

7. Updating a page (was C12 / D39). His words: "If it can't be updated that will break the page design. some fields lock some can be edited and we track the changes. Think Google docs for tracting a pages changes."
   Ruling: some fields lock, some can be edited, and every change is tracked, like Google Docs version history. "Mark face 01 complete" is an edit of an editable field, or a recorded state, with a tracked history. It is not a silent overwrite, and it is not an edit of a locked field.

   Prima's proposed reading of how this sits with R30, R32 and R34 (not a rewrite of those rulings; mark it as Prima's reading):
   - "Freeze" means the locked fields. R36 already splits face 00 into locked fields (address, title, page type, and any others named later) that never change, and open fields that may change.
   - Editable fields may change. Every change is tracked the Google Docs way already used for face 04 (R29): a log of changes plus snapshots, the current view is the latest, and old versions are never rewritten (axiom 6).
   - R32 already narrowed R30: what stays fixed is the address-title pairing and the page's existence, not the wording of a general page's faces. That still holds, now with per-field locks and a change history.
   - R34: system pages still freeze their locked fields once linked. If they have open or editable fields, those track changes the same way.

8. Cloud sign-in (was C14 / D16). His words: "We can setup it so when my computer is on we test the server there first. So make it so cloud can sign in."
   Ruling: cloud Groks must be able to sign in. The first server test runs on Matthew's PC when that computer is on. Narrow D16: cloud punch-in is required; the test host is still his PC. A VPS is still later (D11). Nothing is bought yet.

Wording fixes, no new ruling needed. Please make them in v17:

- C1. Our DECISIONS-INDEX already uses D1-D129. Prefix your core-design rulings CD- (CD-D1 to CD-D50) in the file, and when you cite our index (face jobs, face 03, tails) write "DECISIONS-INDEX D24" and so on, not "D24".
- C5. Keep the D12 band layout (it matches Matthew's Q2 words). Add that this is for new bands; do not retrofit band 0400 (0401 is burned). Use a real band-type example, such as 1400 (dev), not 1200.
- C6. "Next ideal open hundred" means the next free hundred of the same band type (a dev band stays a dev band). Our index D58 and seqAddr §7.1 stand.
- C10. Keep t744u's words as the first-seat condition, with Prima's N9 as the test of "finished". CD-D37 describes what happens after the first seat: the book keeps improving. Timing of the first seat can wait (CD-D41).
- C11. Write "Prime (the lead) closes". A sub-lead never closes. Close and publish-pack stay Prime-only and in wf for now (see ruling 5).
- C13. Keep CD-D39 and add one sentence for R22-R24: face 05 is seated as the best version of the pack; we climb 05.CC; if the scope grows, the next counters are built from that seat; the old seat stays in the line (axiom 6).
- C15. No model gets the director level (CD-D50). Add: a proxy entry (CD-D3) carries Prima's own lead level, the "typed by Prima as proxy" mark, and Matthew's message id. A proxy never makes a new director act beyond what that message grants.
- C16. Title characters stay lowercase (our index D19). If a capitalised form is shown, call it a display name, not a title. Addresses stay lowercase (CD-D25).
- C17. This one is ours, not a v16 clash. Prima's old N2 note said "not 09" because the spec once left 09 unassigned. R28 later made face 09 the page's log. Please note: 09 is the page log (R28), separate from the runs, which stay entries on 05.NN (CD-D9). Do not put runs on 09.

S1 and S2 stay open. They are Prima's proposals, pending Matthew, not decisions:
- S1. Yes: the clerk refuses a name that is not registered, or is revoked, at punch-in and at assign, even under the honor system. Every refusal is recorded as an entry. This is a name check, not security against an attacker.
- S2. Yes: the hourly backup goes to a folder on a second drive if WHITE01 has one, otherwise a folder Matthew names outside the clerk's own folder. Test one restore before trusting it (a restore writes a restore entry). Because the GitHub mirror is a redacted export (Q6), this backup is the full copy.

Put back these Prima conditions, which dropped out of v16:
- N1. Key hashes never appear in any export, in page 0010, or in the registry view. They live only in the key store, when that store exists. (Now also a ruling; see 5 and 6.)
- N3. When a check fails, the writer re-opens the claim for the same worker in the same step, unless Prime reassigns. A pack is never left in Working with nobody holding it.
- N6. When the guardian is built, "no write handle" is proved by types: the guardian gets a read-only store type, and only the writer can build a write handle. A test fails the build if the guardian uses the write type, and a checker reviews that boundary.
- N12. When a template says "pull page X", the clerk sends the content as of an exact entry (seq and hash). The clerk keeps the address inside (see ruling 1). Pulled content is still secret-scanned (see ruling 4). Sign-in Q5 still holds: a builder may see its own paths, machine names and git emails, not other builders'; Matthew and Prima see them all.

For every CD-D11 through CD-D50, mark the source as a message id and an EST time, or mark it "unconfirmed" if you do not have that source. D1-D10 already have the times Prima recorded.

The design stays a proposal, not seated. Nothing in v17 is built. wf on GitHub stays the authority until the clerk takes over claim and return (CD-D4).
```
