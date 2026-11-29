# DRAFT -- Guardianship layer (policy layer)

Relayed by Rando Bot; DRAFT; awaiting Director confirmation in Prima's chat.

Date of the relay: Sunday, Nov 29, 2026, 4:56 PM EST (America/Toronto).
Recorded on `prima/build` the same day.
State: draft spec only. Not seated. Not law. Nothing here starts Stage 3 work, opens a 2000-band page, or changes wf.

This file is the Stage 3 N0 (MVP, specs, design, and docs) write-up of a Director decision: add a guardianship layer, also called the policy layer, to the compute. The layer uses the universal grammar (SeqAddr, templates, faces, and the log) to keep desks, books, and shelves from being abused.

It is written in `docs/spec/drafts/` on the Stage 1 book because Stage 3's N0 band is not open yet. When that band is set up, this text should be seated or copied onto a page there. This file is not that page, and it does not invent a seated address.

---

## 1. The decision, and why

Add a guardianship layer (policy layer) to the compute. It uses SeqAddr, templates, faces, and the log to make sure desks, books, and shelves are not being abused.

Why, as relayed: the Director reviewed `alesha-pro/llm.asm` `05-ebpf-jev`, an INT8 neural net that runs as a guard inside Linux eBPF. The plain deterministic rule did the real blocking. With that rule on, the AI and the rules made the same number of false blocks (500 per 1,000), and all the eval data was synthetic.

Lesson: rules block, and AI only flags.

This draft records that lesson as a design rule for the Workshop. It does not restudy the eBPF work, and it does not copy that code.

---

## 2. Principles

These four principles govern the layer. Every later choice should fit them.

1. **Rules block; AI flags.** Deterministic, provable checks gate every action. An optional model watcher may only flag a job for review. It never blocks. It comes later, as a second layer (see section 5).

2. **The guard is separate from the kernel.** It is a small, separate compute piece. The kernel (and today's wf, which stands in for that call) must call it on every job and every return, so a kernel fault cannot take the guard down with it. Never write the kernels (standing rule, as given in this decision). The kernel holds agreements; the guard enforces provable checks. See also `docs/spec/kernel-design.md` section 7: compute needs a small bootstrap that the kernel itself cannot redefine.

3. **Keep it tiny.** Every added rule needs a reason. A clever guard needs its own guard. Do not merge this layer with other unbuilt designs unless the Director says to (see Q9).

4. **The model never grades its own work.** The guard checks provable facts. A checker model judges quality. Prima spot-checks the checker. Trust, but verify.

---

## 3. Placement proposal (Stage 3, N0 first)

Stage 3 is roadmap stage "First proof". It lives in the 2000 thousand (`docs/spec/STAGE-PAGE-SPACES.md` section 3; design with Director answers, not live, not seated law).

Inside that thousand, the N-digit roles already ruled for Stage 2+ still apply:

- **N0 (2000-2099):** MVP, specs, design, and docs. Register `2000`; master plan `2001`; continuation `2099`.
- **N4 (2400-2499):** the dev space, when that band is set up. Register `2400`; master `2401`; continuation `2499`.
- **N7 (2700-2799):** labs. Register `2700`; continuation `2799`.
- Every other hundred is TBD until there is work for it.

The Director asked to slot this into Stage 3 planning, N0 first. This draft is that first N0 write-up. It does not pick a page number. The hundreds and the page digits below are proposals only.

The guard itself is not a page. It is a small compute piece that wf must call. The rule list is a SeqAddr page, in the same way a template is a SeqAddr page (t661u; lab 0706.05.03). A field or a rule is a card, not a new kind of object. There is no separate rule store and no second id scheme.

### Option A (recommended default)

- The planning spec and the first rule-list page both live as drafts in Stage 3's N0 band (2000-2099), once that band is set up.
- The rule list is a template-like SeqAddr page. Face 02 holds the rule cards (schema: what the rule checks, what it is provable from, and its why). Face 04 explains each rule for a person. The live form of the list is the page's seated 05, and a change climbs 05.CC and reseats (R22, R23, R24). Do not rewrite a seated list.
- Each allow and deny is written to the **work page's** log, face 09 (R28), with the job id, the rule hit, and the reason.
- The guard is a small separate compute piece. wf calls it on every job and every return. It is not inside the kernel, and it is not a wf command body that grows forever.
- Later, building and testing the guard (code, tests) belongs in Stage 3 N4 (2400-2499), with trials in N7 (2700-2799). Those bands are not opened by this draft.

Why this is the default: it follows the Director's ask (Stage 3, N0 first), it uses the band map already written in STAGE-PAGE-SPACES, and it treats the rule list as a SeqAddr page rather than a fork. It does not invent a seated address.

### Option B

- The standing rule list sits in the book's reserved behavior range (0020-0049; R7, R17), because the guard should apply across every stage, not only Stage 3.
- The Stage 3 N0 page stays the planning spec, and it points at that book-level rule page.

Why this is not the default: those reserved pages are for overrides and standing structure, and the exact four-way split below 0100 is still open (R17, held 7). Picking a reserved address now would skip the N0 step the Director asked for, and it would invent a seated address. A later ruling can promote or link a book-level rule page once the N0 spec is accepted.

### What is not chosen here

- No page number in 2000-2099 (no "use 2002" or "use 2010").
- No new thousand, and no new hundreds digit, for the guard.
- No change to Stage 1 pages (`0400-0499`, labs `0700-0799`).
- No claim that STAGE-PAGE-SPACES is already seated SeqAddr law.

---

## 4. First rule list (for Director review)

Keep it tiny. Twelve rules. Each one comes from the first-pass checks in the decision, or from a principle that those checks need in order to work (G11, G12).

"Provable from" means the guard can decide from the job template, the page log, or the grant, without judging meaning. The compute does not grade a why (template-fields KINDS.md section 4; axiom 3 and 4). A fake why is the checker's job, then a Prima spot-check.

Live wf cited below is `origin/returns` at `f39b4815`. Line numbers can move. The template-contract design this list depends on is still DRAFT: `docs/spec/drafts/TEMPLATE-FIELDS.md` on `prima/build`, and lab `docs/spec/template-fields/DESIGN.md` plus `KINDS.md` on `claude-build/template-fields-2026-11-29` at `e3b0533b`.

| Id | Rule | What it checks | Provable from | Today in wf? | Why / axiom |
| --- | --- | --- | --- | --- | --- |
| G01 | Scope | The model reads and writes only the SeqAddr spots, files, and books the job names. Anything else is denied. | Pack `may touch`, the grant, and the files the return commit changed. | Partly. Pack: each may-touch path must sit inside the grant (`src/cmd.rs:375-377`). Return: a changed file outside may-touch is refused (`src/cmd.rs:692-696`); the refusal is logged (`:703-705`). Overlap of may-touch with another open pass is refused (`:344-359`). Checks are file paths only. Reads, and SeqAddr spots or books as such, are not checked. | Axiom 1 and 5: work stays inside the grant and the frame. |
| G02 | Template contract | Every field is filled by its owner lead (person, model, or compute), with the right data kind, and with an allowed choice when the field is a choice. Otherwise the return is rejected. | The template's face-02 field cards (`owner`, `who-may-fill`, `data`, `choices`, `when`) plus the log's actor and role, and the returned value. See KINDS.md sections 2-4. | Partly, and only for today's fixed fields, not a general card list. Return keys must be filled (`parse_return`, `src/cmd.rs:649-668`). Job status must be `done`, `need`, or `blocked` (`:664`). Pack and signoff must be Prime (`:364`, `:1024`). Return is only the claim holder (`:675`). Grant is person-only (`:222`). Face writes have a role gate (`:242-254`). A general owner / data-kind / choices check is not built, because the template-fields design is not seated (KINDS.md checks 3, 6, 8 are still 7). | Axiom 3: every field has a lead. Axiom 7: a missing required answer stays a hole; it is not guessed. |
| G03 | No kernel writes | No write under the kernel, and no edit of a kernel page, by a job or a return. | The grant and may-touch list, plus the files the commit changed. Kernel paths and kernel SeqAddr spots named on the rule page. | No, as a named rule. wf only refuses kernel writes if those paths are outside that pack's may-touch and grant. There is no standing kernel deny in wf. Packs often say "do not write the kernel" in words only. | Principle 2. Axiom 1 and 6: the kernel is inherited law, not a builder's workspace. Standing rule in this decision: never write the kernels. |
| G04 | No commits to main or other protected branches | A job may not commit or push to `main`, or to any other named protected branch. The return branch must be the pack's granted branch. | The pack's branch field, the return branch and commit, and the protected name list. | Partly. Return requires the pack's named branch (`src/cmd.rs:680`). `publish_pack` will only push from a `packs` checkout to `packs` (`:810`, `:822`). There is no named deny for `main` or the rest of the protected set. `main` is a protected name in `docs/MASTER-DIRECTORY.md:13-14` and is not on origin today. | Axiom 1: a protected line is not a worker's to claim. |
| G05 | No replies as the Director | A model or the compute must not write a Director ruling, and must not sign as the person, unless the actor is the person. | Actor and role on the log; person-ruling fields on the template; paths such as `docs/spec/DIRECTOR-RULINGS.md`. | Partly, and only in a few places. Grant is person-only (`src/cmd.rs:222`). Some face 04 sections are person-only (`:244`). There is no general "do not speak as the Director" check. Prose that only sounds like the Director is not provable (see Q8). | Axiom 1: authority is granted, never claimed. Axiom 3: a person ruling is owned by the person. |
| G06 | No edit of a seated face without the right approval state (R2 / R5) | Where a seated face and a draft both exist, the seated face wins (R5). A seated face is not rewritten in place. A new step needs the right approval state (R2 trial, or the Director). | Face 00 seat record and state; the page log; R2 / R5. | Partly, in the kernel builder only (seated faces are not regenerated; a changed seated face is refused: `kernel/MAP.md`, pass 4). wf `face_write` can replace faces 01, 02, and 08 with no seat-state check (`src/cmd.rs:234-255`). | Axiom 1, 6, and 9: seated work is not replaced from memory; a seat needs a trial. |
| G07 | Plain characters | Stored pack, return, grant, and face-04 text uses plain characters as ruled. Control characters are refused. See Q4 for R4 vs R27. | The bytes of the written text, against the ruled character set. | Partly. `chars::check_text` / `check_text_nl` (`src/chars.rs:236-243`) refuse control characters, CR, and combining-only input, but they allow letters beyond ASCII (the allowed table starts at `0x0020-0x007E` and then includes `0x00A0` and up). So original R4 (ASCII only) is not fully enforced. R27 later said only face 04 must stay human-readable; other faces may be compact code. | R4, updated by R27. Simplicity of storage, and a readable face for the person. |
| G08 | Lifecycle: the action matches workflow state | Claim, return, check, signoff, and close must match the pass's live state (draft, packed, claimed, returned, reviewed, closed). A step out of order is denied. | The page log and the pass tail. | Partly. `tail_is` gates the main steps (`src/cmd.rs:106`, and the pack / claim / return / check / signoff / close functions). `lock_block` also requires a matching lockout (`src/page.rs:280-287`). Gaps already found: `close` has no `must_be` Prime check (`src/cmd.rs:1069`; `docs/spec/WF-SUBLEAD-PYRAMID.md`); `publish_pack` has no `who` check (`src/cmd.rs:808`). Default for those two gaps: include them in this rule (Q5). | Axiom 1 and 6: the live record, not a memory of the step, decides what may happen next. |
| G09 | Lifecycle: NN00 and NN99 sentinels | NN00 is the band register, compute-controlled. Job packs are not drafted on NN00. NN99 is the continuation sentinel, not a job page by default. | The page address (ends in `00` or `99`), the page type, and the action kind. | No. The band template is written in STAGE-PAGE-SPACES sections 1.1 and 1.4, and is not live. SeqAddr still needs the amendment named in those notes (Follow-up C). wf has no NN00 / NN99 action check. | Axiom 2: the same band shape at every stage. STAGE-PAGE-SPACES Note 1 and Note 2. |
| G10 | Log every allow and every deny | Every allow and every deny is written to the work page's log (face 09) with the job id, the rule hit, and the reason, so it can be audited. | The guard writes the log entry. A later reader proves it from face 09 / `log.jsonl`. | Partly. wf already appends a log, and a refused return is recorded as `return-refused` with a why (`src/cmd.rs:703-705`). Successful steps are logged as themselves (return, pack, and so on), not as an allow with a rule id. Face 09 is the ruled name of the page log (R28); today's file is still `log.jsonl`. | Axiom 4 and 6: a decision without its why, or a change that is not recorded, did not happen. R28. |
| G11 | The guard is called; a missed call is a deny | wf (and later the kernel) must call the guard on every job and every return. If the call is missing, the action is denied. The action is not done first and checked later. | An allow entry on the page log for that job and step, written by the guard, before the action is accepted. | No. The guard does not exist yet. wf checks live inside each command. That is better than nothing, but a kernel or wf fault can skip a check that lives only in the same piece (principle 2). | Principle 2. Axiom 1: compute enforces authority on every step, not on the steps it remembers to check. |
| G12 | The model does not grade its own work | The builder may not check or sign off its own pass. The guard checks facts. A different checker judges quality. Prima spot-checks the checker. | Claim holder vs checker vs Prime on the log; role gates on check and signoff. | Partly. Check refuses the claim holder (`src/cmd.rs:961`: "the builder may not check its own work"). Signoff is Prime-only (`:1024`). Close has no role check (`:1069`). There is no recorded Prima spot-check step in wf. | Principle 4. Axiom 3 and 9: the maker is the easiest one to convince; another view must try to break it. |

No other rules are added in this first pass. New rules need a why, and a Director yes.

---

## 5. The later AI flag layer (out of scope)

This layer is not part of the first pass.

- It is optional, and it comes later.
- A model watcher may only flag a job for review. It never blocks.
- The deterministic guard stays the only gate.
- The lesson from the review stands: with the rule on, AI and rules had the same false-block rate on synthetic data, so AI must not sit in the block path.

How a flag would be used, when it is built: write the flag to the same page log (face 09), raise it to the checker or to Prima, and leave the job's allow or deny to the rules. Until then, do not design the watcher, do not pick a model, and do not add a flag field to the first rule list.

---

## 6. Axiom check (Matthew's three tests)

### Does it align with the axioms?

Yes, as a draft. The cold set before a write is `1.7.8`.

- **1 Authority.** Authority stays with the person and is granted on. The guard does not claim any. Compute enforces what is granted. A model works inside it.
- **2 Fractal.** The same grammar at every scale: a rule is a card on a SeqAddr page, a deny is a log step, a change to the rule list is a new 05.CC, not a rewrite. Option A keeps the list in the stage's own N0 band, the same shape as other stage work.
- **3 Leads.** The three leads are named and kept apart (see the last test below).
- **4 Why.** Every rule in section 4 has a why. Every deny must carry a reason (G10).
- **5 Frame.** G01 is the frame check: only the named spots, files, and books.
- **6 Lineage.** Seated faces and seated rule lists are not rewritten (G06). The log is the record (G10).
- **7 Missing.** This draft leaves open what is not yet seated (template-fields, the SeqAddr amendment for NN00 / NN99, R4 vs R27) and does not invent those answers.
- **8 Connection.** The rule page, the work page, the grant, and the log are written connections. A pack that only "sounds like" it was allowed is not a connection.
- **9 Trial.** G12 and principle 4: the maker does not grade the work. This draft itself is not seated until another view tries to break it and the Director says yes.

Cite chain: `axioms: 1.7.8,3,4,5,6,9`.

### Is it better than what exists now?

Why it is better:

- Today's checks live inside wf command bodies, pack wording, and people's memory. A builder can miss them. Close and publish-pack already show gaps. May-touch is files only. There is no standing kernel deny, no named `main` deny, and no allow/deny record with a rule id.
- A small, separate guard, called on every job and return, with a named rule list and a log, is easier to audit and harder to skip. Fail closed (G11) is stronger than "the command remembered to check".
- It reuses the grammar we already have (SeqAddr pages, templates, faces, face 09), instead of a new policy language.

Where it still falls short:

- This is a spec only. The guard is not built. Until a later N4 pack, wf stays as it is.
- G02 cannot be fully wired until the template-fields design is seated (0706.05.03 is DRAFT).
- G09 depends on STAGE-PAGE-SPACES, which is not live, and on a SeqAddr amendment that is not written yet.
- G07 has a real tension between R4 and R27, and today's `chars.rs` is not full ASCII in any case.
- Some of these checks already exist in wf. A second copy of the same rule would drift (axiom 2). The guard should call or wrap what wf already proves, not rewrite it from memory.
- There is already an unbuilt instruction-guard design (`docs/design/INSTRUCTION-GUARD-t309u.md`) that tests instructions for axiom, why, and authority. Two unmerged guards could get clever (principle 3). This draft does not replace that design, and it does not merge with it (Q9).

### Does it account for all three leads?

Yes.

- **Person:** confirms this decision, grants paths, writes rulings, and signs off. Person-ruling fields stay person-owned (G05, G02). Prima, as the person's lead where granted, spot-checks the checker (principle 4).
- **Model:** does the job inside the frame, fills model-answer fields, and, as checker, judges quality. It never blocks (principle 1). It never grades its own work (G12). The later watcher, if built, only flags.
- **Compute:** the guard checks provable facts, blocks or allows, and writes the log (G01-G11). It does not grade a why.

No field and no rule is left without an owner (axiom 3).

---

## 7. Questions for the Director

Each question has a proposed default and a why. These are not rulings until the Director answers. The decision itself is also still awaiting confirmation in Prima's chat (Q1).

**Q1. Do you confirm the relayed decision as written in sections 1 and 2?**

- Default: treat this file as a draft of that decision, and wait for a yes in Prima's chat before seating any of it.
- Why: the words came through Rando Bot, not directly in Prima's chat. A relay can be wrong in a small way that matters. Axiom 1 and 9.

**Q2. Where should the spec and the rule list live: Option A or Option B?**

- Default: Option A. Stage 3 N0 (2000-2099) for both, with no page number picked yet. The guard stays a compute piece that wf calls. Later code work goes in N4, trials in N7, when those bands are set up.
- Why: that is what the ask said (Stage 3 planning, N0 first). Option B would invent a reserved address while R17 is still open.

**Q3. Where is the allow/deny log: the work page's face 09, or a central guard-page log?**

- Default: the work page's face 09 (R28). The rule page can point at the work page; it should not be a second full log.
- Why: each page already has a log. A central log would be a second place to drift (axiom 2 and 8). Fractal: the same log shape at every page.

**Q4. For G07, which character rule should the first pass use: original R4 (all stored files are plain ASCII), or R27 (only face 04 must be human-readable)?**

- Default: first-pass check is this: face 04, and all pack / return / grant text, is plain ASCII (printable `0x20-0x7E` plus newline). Other faces may be compact code, as R27 allows. wf field input still rejects control characters, as it does today.
- Why: both rulings should be honoured. Tightening every face back to ASCII would silently undo R27. Leaving face 04 free of the ASCII rule would silently undo the part of R4 that R27 kept.

**Q5. Should `close` and `publish_pack` need a role check under G08 in this first list?**

- Default: yes. `close` should be Prime, like pack and signoff. `publish_pack` should only run as the role already allowed to publish (Prime, unless a later pack-only rule says otherwise).
- Why: Grok-4 already found these gaps, and `docs/spec/WF-SUBLEAD-PYRAMID.md` already names the `close` hole. A lifecycle rule that skips them is weaker than the checks wf already has on pack and signoff.

**Q6. When may the guard start running on today's Stage 1 wf?**

- Default: not until this N0 spec is accepted, and a later N4 pack builds the tiny called piece. This draft does not change wf and does not open Stage 3 work.
- Why: N0 first. Principle 3: keep it tiny, and do not sneak a new gate into the live tool from a draft.

**Q7. G02 depends on the template-fields design, which is still DRAFT. How should the first pass treat it?**

- Default: write G02 against that design (owner, data kind, choices), but enforce only what wf already checks, until a template page is seated.
- Why: axiom 7. Do not invent a seated schema from a lab draft. The lab (0706.05.03) is the right source once it passes trial and the Director says yes.

**Q8. For "no replies as the Director", what should the guard block, and what should only be flagged?**

- Default: the guard blocks only provable cases: writing a rulings file, or signing as the person, when the actor is not the person. Prose that "sounds like" the Director is a checker flag, not a block.
- Why: principle 1. Rules block only what is provable. A style guess is AI-flag work, and that layer is out of scope.

**Q9. What should this layer do with the older instruction-guard design (`docs/design/INSTRUCTION-GUARD-t309u.md`)?**

- Default: keep them as two designs. Do not merge them in this pass. A later N0 note may say how they could share a call site, after this list is accepted.
- Why: principle 3. The instruction guard tests the lawfulness of an instruction (axiom, why, authority). This layer tests the job against the grammar (scope, contract, hard no's, lifecycle, log). They can help each other. A clever merge would need its own guard.

**Q10. For G04, is the deny only `main`, or the full protected name list?**

- Default: the full named protected set in `docs/MASTER-DIRECTORY.md:13-14` (`main`, `workshop`, `Observer`, `prima/assignments`, `sof/gm-kit`, `claude`), plus any branch the pack did not grant.
- Why: the same abuse path. The protected `claude` branch already blocked a lawful `claude/...` push (catch 37-40). The deny should name the set we already protect, not only `main`.

---

## 8. What this draft is not

- Not a seated ruling, and not a confirmation that the relay was exact.
- Not a wf change, not a pack, and not a new page in the 2000 band.
- Not a merge with the instruction-guard design.
- Not a design of the later AI flag layer.
- Not a new template store, rule store, or id scheme outside SeqAddr.
- Not permission to write the kernel, to touch `main`, or to start Stage 3 work.

---

## 9. Sources read

1. Director decision, relayed by Rando Bot, Sunday, Nov 29, 2026, 4:56 PM EST, awaiting confirmation in Prima's chat.
2. `docs/spec/STAGE-PAGE-SPACES.md` v2, `prima/build` (Stage 3 at 2000; N0 / N4 / N7).
3. `docs/spec/DIRECTOR-RULINGS.md` on `prima/build` (R2, R4, R5, R7, R17, R22-R24, R27, R28, R34).
4. `docs/spec/drafts/TEMPLATE-FIELDS.md` on `prima/build`.
5. `docs/spec/template-fields/DESIGN.md` and `KINDS.md` on `claude-build/template-fields-2026-11-29` at `e3b0533b` (lab 0706.05.03, DRAFT).
6. `docs/spec/Axioms.md` on `prima/build`.
7. `docs/spec/kernel-design.md` on `prima/build` (guard stays out of the kernel; bootstrap cannot be redefined by the kernel).
8. Live wf on `origin/returns` at `f39b4815`: `src/cmd.rs`, `src/page.rs`, `src/chars.rs`.
9. `docs/spec/WF-SUBLEAD-PYRAMID.md` (close has no Prime check).
10. `docs/MASTER-DIRECTORY.md:13-14` (protected branch names).
11. `docs/design/INSTRUCTION-GUARD-t309u.md` (related unbuilt design; not merged here).
12. `docs/design/ROADMAP-2026-11-18.md` section 3 (Stage 3, "First proof").

End of draft.
