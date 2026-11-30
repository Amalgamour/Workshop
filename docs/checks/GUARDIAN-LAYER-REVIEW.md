# Review: GUARDIAN-LAYER.md (draft)

- **Reviewed file:** `docs/spec/drafts/GUARDIAN-LAYER.md` at `35697a5a` on `prima/build` (Prima, Grok Bot; relayed by Rando Bot)
- **Reviewer:** Claude. This was asked for by Matthew in chat, not by a wf pack. There is no pack hash, and there is no wf claim or return.
- **Date:** 2026-11-30 (America/Toronto)
- **wf read:** `origin/returns` at `f39b4815`, the pin the draft uses. I checked the key lines again at `c6abfb67` (the current tip of `returns`), and they have not moved.
- **Specs read on `prima/build` at `5a20af6a`:** DIRECTOR-RULINGS.md, kernel-design.md §7, WF-SUBLEAD-PYRAMID.md, MASTER-DIRECTORY.md, `kernel/MAP.md`, `docs/spec/AGENTS.md`.
- **State:** this is a review only. It does not edit the draft, propose replacement wording for its rules, or make a ruling. Matthew's answers in this note are his, given in chat. Everything else is the reviewer's view, and it is not proof (axiom 9).

## Verdict

**Sound direction. Needs fixes before it is seated.**

- "Rules block; AI flags" is the right principle.
- Writing the rule list as cards on a SeqAddr page, keeping one log, and doing no fork all follow t661u.
- The "Today in wf?" column is honest, and most of its cites hold.
- The draft knows its limits: Q1 says the decision came through a relay, Q8 says Director-style prose can only be flagged, and Q9 refuses a merge with the instruction-guard design.

The main gap: the draft treats "actor and role on the log" as proof, but today the actor is just a name the caller types. Several rules rest on that. Matthew's answers below fix where the guard sits for the long term. The draft should say so.

## What holds

- **The core principle.** Principle 1 ("rules block; AI flags") and the decision to keep the AI flag layer out of scope (§5).
- **No fork.** The rule list is a SeqAddr page, each rule is a face 02 card, changes climb 05.CC (R22-R24), and allow and deny records go in face 09 (R28). There is no second store and no second id scheme.
- **Honest current-state column.** Most of the cites are right: `tail_is` `cmd.rs:106`, grant person-only `:222`, face write roles `:242-254`, overlap `:344`, pack Prime `:364`, may-touch inside the grant `:375-377`, `parse_return` `:649`, job status `:664`, claim holder `:675`, branch `:680`, scope `:692`, refusal recorded `:703`, `publish_pack` `:808-822`, signoff Prime `:1024`, `close` with no `must_be` `:1069`, character table `chars.rs:13` (allows `0x00A0` and up), `lock_block` `page.rs:280`.
- **Sources found.** kernel-design.md §7 is the bootstrap the kernel cannot redefine. The protected names are at MASTER-DIRECTORY.md:13-14. INSTRUCTION-GUARD-t309u.md exists. R7 and R17 are in the R6-R10 and R12-R18 groups of DIRECTOR-RULINGS.md.
- **Open items stay open.** Q1 holds back the relay, Q7 makes no seated schema out of the template-fields lab, and Q8 blocks only provable cases.

## Findings

Most serious first.

### F1. The actor is a name the caller types, so the role rules can be faked

- **Where it fails:** every role check is `must_be(p, who, role)` (`cmd.rs:61-64`). It compares `who` with the name stored for that role.
- **Where `who` comes from:** `--as` or the `WF_AS` setting (`lib.rs:132`). The caller can set it to any name.
- **Who this affects:** G05 (do not reply as the Director), G12 (no self-check; `cmd.rs:960`), the role parts of G02, and G08. Each of them is only as strong as a typed name.
- **It already happens openly:** Prima filed Claude's 05.03 claim and return under Claude's name (log entries 17 and 18). The reason was sound and recorded. But the log cannot tell a proxy filing from one worker pretending to be another.
- **Matthew's answer (Q1 below):** add a named **proxy** record now, so "Prima acting for Claude" is written as that. "The actor is not proven" stays a named gap until the compute logs callers in (see F2).

### F2. GitHub is a stand-in; the guard belongs in the compute's write path

- **Today:** G03 (no kernel writes) and G04 (no protected branch) are checked by wf. But builders push with plain git, and wf only sees the work at `wf return`, after it has landed. So today these rules catch a breach afterwards. They cannot block one.
- **Matthew's answer (Q2 below):** "we aren't going to use Github forever. It's a stand in for SQL or another database system that will be accessed by the compute, with the models and persons working from outside this space."
- **What follows:** the draft should say all of this.
  - In the target design, the compute is the only writer of canonical records. `docs/spec/AGENTS.md:42` says: "Models do not directly modify canonical records."
  - The guard sits in that write path. Then G03 and G04 are true blocks, and there is no other way in.
  - G03 and G04 should be written as rules on protected lines and addresses in the store, not on git branches.
  - The present gap (direct pushes) is a limit of the stand-in, to be listed with the draft's other not-yet-built items.
  - When the compute logs callers in, the actor comes from that login, not a typed name. That is what closes F1.

### F3. G11 is checked by the piece it guards against

- **The problem:** under G11, wf checks that the guard was called. A wf fault that skips the guard can skip that check too. Principle 2 ("a kernel fault cannot take the guard down") does not hold while the guard is something wf calls.
- **What it can do today:** audit. Any later reader can check that every accepted step has an allow entry before it.
- **What it becomes:** a real block, once the guard is part of the compute's only write path (F2).
- **Suggested change:** the draft should describe G11 that way, as an audit today and a block later.

### F4. No rule guards the rule page

- **The problem:** the rule list is a SeqAddr page that changes through wf passes. That is the same process it governs. Principle 3 says "a clever guard needs its own guard", but no rule says who may seat or change the rule page. kernel-design.md §7 asks for a bootstrap the kernel cannot redefine, and the same idea applies here.
- **Matthew's answer (Q2 below):** a person's sign-off is needed in the long term. It is **not enforced while the Workshop is under construction**. It is a later stage, after the Workshop is working and producing projects.
- **What follows:** the draft can name this as a deferred rule (for example G13), with that staging. It should not leave the gap unnamed.

### F5. Q4's default would refuse live packs

- **The problem:** Q4's default makes all pack, return and grant text plain ASCII (`0x20-0x7E`). Pack 0706.05.04 uses "§" throughout. The template-fields design files use "—".
- **What the draft must add:** whichever ruling applies, it must say what happens to text already written (axiom 6: the past is not rewritten).

### F6. Wrong or overstated cites

- **G12** cites `cmd.rs:961` for the self-check refusal. Line 961 is the `dry-run` flag. The refusal is at `:960`. The same refusal is also in `signoff` at `:1008`, which the draft does not mention.
- **G08 / Q5 overstate the `close` gap.** `close` has no `must_be`, but it does need the 05 lockout (`:1070`), the pass in review, and a signoff by whoever was Prime at that entry (`:1074-1075`). The real gap is narrower: whoever holds the 05 lockout can close a pass that is already signed.
- **The wf pin `f39b4815`** is behind the current tip of `returns`. I checked the key lines again at `c6abfb67`, and they have not moved. Any cite in a seated version should name the commit it was read at.

### F7. The §1 evidence is weak support for its lesson

- **The study:** the same number of false blocks with and without the AI (500 per 1,000), on synthetic data only.
- **What it shows:** in that test the AI added nothing on top of the rule. It does not show that rules are the right gate.
- **Why the principle still stands:** rules are deterministic and auditable, and those are the reasons that should be written down.
- **The figure itself:** a 50% false-block rate is unusual, and it reached us through a relay. It should be checked before it is recorded as fact (axiom 4: never invent a reason).

### F8. Gaps in the first list

- **Secrets.** Every pack says "never commit a token, password or key". Part of that can be proven with a pattern scan at return. It is not in the list.
- **Volume.** "Abuse of desks, books and shelves" can include volume: one actor opening passes in a flood. It is not covered. This can be deferred, but it should be named.
- **G04 and Q10 differ.** Q10 adds "any branch the pack did not grant". G04's text names only the protected set. Under F2, both become "any line the pack did not grant".

### F9. Where the rules live

- **The issue:** the rules are meant to govern every stage, and Stage 1 work today. Option A puts them in Stage 3's N0 band, which is not open yet, under a stage map (STAGE-PAGE-SPACES) that is not seated.
- **Matthew's answer (Q3 below):** keep the default. The planning spec stays in Stage 3 N0, as the draft proposes. Whether the rule list itself becomes a book-level page is a question for Matthew, and no address is picked.

## Matthew's answers

Given in chat, 2026-11-29 to 2026-11-30.

| # | Question | Answer |
|---|---|---|
| Q1 | An identity or proxy rule now? | **Default:** add a named proxy record now. "The actor is not proven" stays a named gap until the compute logs callers in. |
| Q2a | G03 and G04 and the git host | GitHub is a stand-in for SQL or another database, which the compute accesses. Models and people work from outside it (F2). |
| Q2b | A person's sign-off on the rule page (G13)? | Yes in the long term. Not enforced while under construction. A later stage, once the Workshop is working and producing projects (F4). |
| Q3 | Where the rules live | **Default:** planning spec in Stage 3 N0. A book-level rule page is raised for Matthew, with no address picked (F9). |
| Q4 | How far this review goes | **Default:** review only. No replacement wording. Prima or a pack decides the edits. |
| Q5 | Branch | **Default:** `claude-build/guardian-layer-review-2026-11-30`, from `prima/build` `5a20af6a`. One new file. GUARDIAN-LAYER.md is not edited. |
| Q6 | File | **Default:** this file, `docs/checks/GUARDIAN-LAYER-REVIEW.md`. |

## Still open (for Prima or Matthew)

1. **Q1 of the draft:** Director confirmation of the relayed decision. This review does not confirm it.
2. **The proxy record:** its shape (a log kind, or fields on existing entries). Who designs it, and on which page?
3. **Placement:** whether the rule list becomes a book-level page, and when (F9).
4. **Q4 of the draft:** the character rule, and what happens to text already written (F5).
5. **The §1 study figures:** whether they are checked before the decision is recorded (F7).

## Axiom check

- **1 Authority:** this review grants nothing and edits nothing. Matthew's answers are quoted as his.
- **4 Why:** each finding has its reason.
- **6 Lineage:** the draft is not rewritten. This is a new file.
- **8 Connection:** each finding points at the line it cites.
- **9 Trial:** this review is another view trying to break the draft. It is not proof either.
