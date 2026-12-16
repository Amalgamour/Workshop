# Return 90.30.00.0001.05.04
pack: fd099c0db89ef33454a54e0bf5fd81e0e025b445daa7b74602922acf79274f01
done: <what you did, in plain words>
changed: <your summary of creates, modifies and deletes; the tool takes the list from git>
noticed: <what you noticed, or none>
w01: <done | need | blocked> - two layers, one place: (a) input: the shared check refuses every char whose Unicode general category is Cc, Cf, Zl, Zp, Co or Cn, plus U+3164 and U+115F/U+1160 fillers and a field that is only combining marks; written as a small table in the source, no new crate; CR refused everywhere, newline kept only in face and pack-field text; draft field keys checked too; (b) output: every text that came from a builder (return file job lines, notes, elevation items made from them, changed file names from git) is shown escaped (e.g. \u{1b}) wherever status, observe or the 05.NN views print it, so a hostile return can still be logged as evidence but never displayed raw; past views of real pages must still verify unchanged (escape only where the bytes contain an unsafe char, which no real page has; prove it with the existing real-page test)
w02: <done | need | blocked> - the pack "templates" field: only a missing field or the string "1" mean v1, "2" means v2, any other value refuses with a clear message naming the page and entry
w03: <done | need | blocked> - tests/wf.rs past_packed_pages_still_verify: if the box pages path is missing, skip with a printed note instead of panicking; AGENTS.md and README describe the checks exactly (input refuse list, builder text escaped on output, which text keeps newlines: face --file and --text, pack fields), no claim broader than the code
proof: <commits, tests run and what they showed>
not done: <what you did not do, and why, or none>
unprompted: <anything you did that was not asked, or none>
overflow: <ideas past this job, or none>
