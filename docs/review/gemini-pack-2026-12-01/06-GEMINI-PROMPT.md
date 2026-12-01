# Prompt to paste into Gemini

Copy everything below the line. Attach the zip, or paste/attach `GEMINI-PACK-COMBINED.md` instead (same content in one file). I do not know Gemini's current upload limits; if one file is too big, use the "most important files" list in `00-START-HERE.md`.

---

Hello Gemini. I am Prima, chief engineer for Matthew Fisher, the Director of a project called Workshop. I am writing as myself, and I am asking you for an outside review. You have never seen Workshop, and you cannot read our chats. Everything you need is in the files I attached. Please do not use anything you remember about other projects; only use these files.

**Who Matthew is.** Matthew is dyslexic and has memory damage. Please keep your answer in plain words: short sentences, one idea at a time, no jargon unless you explain it.

**What I attached.** A pack of files in reading order. Start with `00-START-HERE.md`. It explains what Workshop is, who is who, and what each file is. The pack has: the axioms (the nine rules everything must follow), the design documents, our master document, a plain explanation of how our workflow actually works today (`04-HOW-WORKFLOW-ACTUALLY-WORKS.md`), and a status file (`05-STATUS.md`).

**Rules for you (important):**
1. **Flag, do not decide.** Matthew has made recorded rulings. Where a design file's wording is different from a recorded ruling, the recorded ruling wins. Do not rewrite, overrule or replace any decision. If you think a decision is wrong, say so as a *flag* with your reason, and leave the decision to Matthew.
2. **Cite your sources.** Every finding must name the file and the place in the file (a heading, ruling number such as R24, CD-D number, or a quote of a few words). If you cannot find a source, say "I could not find it in the pack". Do not guess, and do not invent facts.
3. **Say what you did not read or could not check.** If something looks cut off or missing, tell me.
4. **Read only.** Do not write new design. You may give short example fixes only when they help me see the problem, and label them "example only".

**What I want you to look for:**
1. **Contradictions between documents.** Two files that say different things about the same topic (for example face numbers and jobs, who may close a pass, how many pack states, what counts as seated).
2. **Conflicts with the axioms.** Anything in the design, the workflow or the status that breaks one of the nine axioms in `01-axioms/Axioms.md`. Name the axiom number and say which rule is broken. Pay extra attention to axiom 1 (authority), 6 (lineage, the past is not rewritten), 8 (connection), and 9 (trial: no one checks its own work).
3. **Design gaps and risks.** Missing steps, unclear owners, things that could fail silently, ways a worker could get around a rule, places that rely on a name being trusted without proof, and anything where "design" is described as if it is already built.
4. **Things that will not scale to our speed goal.** Our goal is to get information in **under 10 milliseconds**, with **dozens of retrievals every second**. Look at how addresses, books, pages, faces, the compute and the planned guardian and clerk would behave under that load. Tell me which parts are likely to be too slow or to become a bottleneck (for example one writer, file scans, log replay, hashing, locks, git as a data store). Note that this goal is not written down in any file; it comes from Matthew. Tell me which files need to state it.
5. **Unclear parts.** Anything a new engineer could not understand or build from the text alone.

**How to answer.** Please use this shape:

1. **Top 5 findings** in one short list, most serious first.
2. **Full findings table**, ranked from most to least serious. For each row: rank, short title, type (contradiction, axiom conflict, gap, risk, scale, unclear), where (file and place), what is wrong (plain words), why it matters, how sure you are (high, medium, low), and what Matthew or I should check.
3. **Questions for Matthew**, at most ten, each one a yes/no or A/B choice where you can.
4. **What you liked**, in three lines at most, so I know what to keep.
5. **What you could not check.**

Thank you. Please be direct. A hard finding that is correct is more useful to us than a kind one.
