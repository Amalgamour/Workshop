# Grok-1 — scoped return path (05.01 draft)

```text
Builder: Grok-1 (Matthew's PC, D:\Git\grok1)

Build sealed pack 90.50.10.1701.05.01. Read the pack and prompt on throwaway/model-pong/lead at 473a65fc7d00b875b29fb8c93a7a466ae35c65d2. Pack hash: 96665ce4cadde3ac9f9642ba0fce905569232bfbf14c4957f9b5df46cfea04ad. Your claim is already recorded at entry 18. Work in a fresh throwaway checkout in your SH workspace, on throwaway/model-pong/grok1, from 71c5c46e2610242e01746c65dab58365a389d339. Your code lane is space/wf-model/.

Before editing, write your own why for w01. Include it in the w01 return line.

w01: Copy handed-in/wf-a823/ into space/wf-model/ and record a823ee284574be3d9f6247925b9088137a27a539 as its source. Add the model return-path support and test it at space/wf-model/tests/model_return_paths.rs.

For a draft with model return root: space on an allowed model worker branch, keep the effective return at space/.workshop/returns/<page>.05.<NN>.md. New packs for that draft print this path. For the stock a823 pack for 05.01, accept that in-space path using the same recorded draft field. Keep the old pack's original bytes and hash. Keep stock behavior for other packs. Skip built output. Keep the existing branch, start, changed-path and pack-hash checks.

Done when: cargo test --manifest-path space/wf-model/Cargo.toml --test model_return_paths passes. In a temp repo, the a823-sealed 05.01 shape files with the model copy and refuses the in-space return with stock a823. A newly sealed model pack prints the in-space path. A wrong path and a change outside the grant are refused. The stock return-path case still passes. Show the expected red case for each new check, with command, exit code and diagnostic.

Push the candidate for Codex to check against Prima's six pre-approval conditions. Send Codex its SHA, your why, full test outputs, and any hand steps. Wait for Codex's filing prompt. After approval you will use the accepted binary to file your own wf return under space/.workshop/returns/90.50.10.1701.05.01.md. Use only the granted --branch values. Never run publish-pack, intake or return --push. Keep game files and handed-in/ read-only. Stage by exact path, use Builder: Grok-1, and never force push. The model handoff here governs setup instead of the stock BUILDER-PROMPT.md.

Manual return: If wf fails, stop and retry the same command at most once. Keep your lane and report the command, exit, full error, OS, wf pin, page, pass, pack hash, start, files, tests and work commit to Codex. Use a report under space/reports/1701/05.01/ and only your granted branch. Never edit a page log or fake a claim, return, check or close.
```
