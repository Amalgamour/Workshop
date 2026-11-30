=== WORKSHOP JOB 90.50.10.1701.05.01 ===
Pack hash: 96665ce4cadde3ac9f9642ba0fce905569232bfbf14c4957f9b5df46cfea04ad (log entry 17, 2026-11-30T16:32:08Z)
You are: the builder. Claim first:
  wf claim 90.50.10.1701 01 --as <your-name>
Repo: ..   Branch: throwaway/model-pong/grok1   Start: 71c5c46e2610242e01746c65dab58365a389d339
Read first: pages/90.50.10.1701/05.01/AGENTS.md (sha256 6c462a40bfab), and in the kit folder (the folder with src/ and AGENTS.md, not the run folder that holds pages/): docs/AXIOMS.md, docs/DESIGN.md
Goal (face 01):
Goal: fit the a823 return path to the throwaway Workshop. Builder: Grok-1. Checker: Prima.
Done when: cargo test --manifest-path space/wf-model/Cargo.toml --test model_return_paths passes.
Done when: the a823-sealed model pack can file its return under space using the model build, while the stock build refuses that same in-space return. The original sealed pack and prompt hashes still hold.
Done when: a new model pack prints the in-space return path. A wrong return path and an out-of-grant change are refused. A stock pack still files its usual return.
Done when: the return includes the builder's own why, the source pin, and full green and expected-red evidence from scratch. Prima reviews the candidate before it files the live return.

Jobs:
  w01: Copy handed-in/wf-a823 into space/wf-model and record its source pin. Implement and test a scoped return path for model packs. Preserve the old pack and prompt bytes. Write your own why before editing and put it in the return.
May touch: space/wf-model/
Must not: anything else (the return check refuses it)
The return file under .workshop/returns/ is always allowed and must be listed in changed.
Checks: cargo test --manifest-path space/wf-model/Cargo.toml --test model_return_paths
Done when (face 01): Done when: cargo test --manifest-path space/wf-model/Cargo.toml --test model_return_paths passes.
Done when: the a823-sealed model pack can file its return under space using the model build, while the stock build refuses that same in-space return. The original sealed pack and prompt hashes still hold.
Done when: a new model pack prints the in-space return path. A wrong return path and an out-of-grant change are refused. A stock pack still files its usual return.
Done when: the return includes the builder's own why, the source pin, and full green and expected-red evidence from scratch. Prima reviews the candidate before it files the live return.
Stop if: a path outside the grant must change, the sealed start or branch differs, a stock pack no longer works, or Prima has not yet accepted the candidate for live filing (then end that job `need` or `blocked`, say why)
Hand back: copy pages/90.50.10.1701/05.01/RETURN-TEMPLATE.md to .workshop/returns/90.50.10.1701.05.01.md,
fill it, commit on your pass branch, created from the start commit; push only where your setup says, then:
  wf return 90.50.10.1701 01 --branch throwaway/model-pong/grok1 --commit <sha> --file .workshop/returns/90.50.10.1701.05.01.md --as <your-name>
Pass numbers may be written 1 or 01. Hashes are sha256 (12-char prefix).
=== END JOB ===
