# HAND-STEPS — every step done by hand

**Hard rule (Matthew, t686u):** "It must also state where compute wasn't possible and it did it by hand. So we can see gaps and it not just break."

Every step done by hand, because the compute (wf, scripts, checks) could not do it, gets one row here.
No exceptions. A hand step with no row is a mistake and gets a catch-log row.
The same step is also tagged in the wf log, so the two point at each other (axiom 8).

How to tag it in wf: the lead picks the way and writes it here first.
A suggestion: `wf observe <page> --record "HAND H01: <what>"`, or a `--note "HAND H01: ..."` on the check or signoff the step belongs to.

Why: a hand step shows a gap in the compute. We want to see the gaps, not just the breaks (axioms 3C and 7).

| Id | When (EST) | Page and pass | What was done by hand | Why the compute could not do it | Who did it | wf log tag (entry) | Link |
|---|---|---|---|---|---|---|---|
| H00 | Sun Nov 29, 2026, about 9:00 PM | none (seed) | Prima made this branch and copied the handed-in files by a shell script, not by wf. | wf has no command to seed a new space or copy design files in. | Prima | none: no wf page exists yet (7) | `HANDED-IN.md` |
