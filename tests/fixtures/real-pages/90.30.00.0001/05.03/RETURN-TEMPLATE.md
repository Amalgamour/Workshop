# Return 90.30.00.0001.05.03
pack: 8da72d7b598aa7be304a0af68e5ac97bdde830619952fa55cf2ca61a205bda0b
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - past views render exactly as they were packed: the template change from 05.02 (templates/agents.txt, templates/prompt.txt, AGENTS.md lines about the kit folder and clean+touch) applies only to packs made by the new binary; past packs re-render from the template text they were packed with (e.g. a template version recorded in the new pack entry, missing meaning v1 = the 8eb1fdb text kept verbatim in the binary). Test: copies of the three real pages (wf-run/pages 90.10, 90.20, 90.30, read-only; copy into a temp dir) give "ok: log chain holds" and every view matches with the new binary, and `verify --fix` changes no file on them. Old pinned wf verifying new-format pages is not required; say in the return what it does
w02: <done | need | blocked> - one shared text check for every field that status, observe, close records or job boxes print, from any command (--as names, init-page --title, --person, --prime, set-prime name, notes, --why, --item, --record, --text, grant refs): refuse C0 controls, DEL, C1 (U+0080-U+009F), U+2028, U+2029, bidi controls (U+202A-U+202E, U+2066-U+2069), zero-width (U+200B-U+200D, U+2060, U+FEFF); multi-line face text from --file keeps newlines but refuses the rest; a binary test plants each class through --as, --title and a note and shows the refusal
w03: <done | need | blocked> - AGENTS.md overlap line (now :34) names its authority: Director t262u ("sometimes multiple models can sit at this", docs/review/DIRECTOR-WORDS-t262u.md in the build repo); fix any test or text that cites t285u for it; the builder box in templates/agents.txt gains the clean+touch line AGENTS.md already has
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>
