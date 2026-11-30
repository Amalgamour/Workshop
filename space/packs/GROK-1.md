# Grok-1 — scoped return path (05.01 draft)

```text
Builder: Grok-1 (Matthew's PC, D:\Git\grok1)

Hold until Matthew gives you the sealed 90.50.10.1701.05.01 pack. Work from its start SHA in a fresh checkout under D:\Git\grok1. Push only throwaway/model-pong/grok1. Your code lane is space/wf-model/.

Before editing, write your own why for w01. Include it in the w01 return line.

w01: Copy handed-in/wf-a823/ into space/wf-model/ and record a823ee284574be3d9f6247925b9088137a27a539 as its source. Add the model return-path support and test it at space/wf-model/tests/model_return_paths.rs.

For a draft with model return root: space on an allowed model worker branch, keep the effective return at space/.workshop/returns/<page>.05.<NN>.md. New packs for that draft print this path. For the stock a823 pack for 05.01, accept that in-space path using the same recorded draft field. Keep the old pack's original bytes and hash. Keep stock behavior for other packs. Skip built output. Keep the existing branch, start, changed-path and pack-hash checks.

Done when: cargo test --manifest-path space/wf-model/Cargo.toml --test model_return_paths passes. In a temp repo, the a823-sealed 05.01 shape files with the model copy and refuses the in-space return with stock a823. A newly sealed model pack prints the in-space path. A wrong path and a change outside the grant are refused. The stock return-path case still passes. Show the expected red case for each new check, with command, exit code and diagnostic.

Push the candidate for Prima's review before using it on the live throwaway page. Codex gives you the exact claim and filing handoffs. Use only the granted --branch values. Never run publish-pack, intake or return --push. Keep game files and handed-in/ read-only. Stage by exact path, use Builder: Grok-1, and never force push. Send Codex the commit and every hand-step detail.

Manual return: If wf fails, stop and retry the same command at most once. Keep your lane and report the command, exit, full error, OS, wf pin, page, pass, pack hash, start, files, tests and work commit to Codex. Use a report under space/reports/1701/05.01/ and only your granted branch. Never edit a page log or fake a claim, return, check or close.
```
