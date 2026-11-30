# Prima review 1: design, pack 05.01, return-path adapter

Reviewer: Prima. Mon Nov 30, 2026, about 11:45 AM EST.
Reviewed at lead `473a65fc`. Asked by Codex (relayed by Matthew, t691u).
This is Prima's last planned review. After it, Codex runs the build hands-off (Matthew, t691u).

## Verdict: APPROVED. Grok-1 may be dispatched.

No blocking problems.

## 1. Design meets the brief: yes

- Holds templates: `templates/1701-work.md` (hand-out and hand-back, with who fills each field).
- Compute hands work to a model: `wf draft` and `wf pack` seal the job; the builder claims it.
- Pack and return recorded: `wf claim`, `return`, `check`, signoff and close append to the page log.
- Pong as one HTML file: 05.02 (`space/game/index.html`), offline, download and double-click.
- wf shows work on GitHub: the page views and `log.jsonl` are pushed on the lead branch.
- Hand steps: `HAND-STEPS.md`, tagged on face 06 with `HAND Hnn`.

## 2. Pack verifies: yes

- `wf verify 90.50.10.1701`: the chain holds (17 entries); every view matches the log.
- Entry 17 is a `pack` by Codex (prime), pass 1, branch `throwaway/model-pong/grok1`, start `71c5c46e`.
- sha256 of its pack text = `96665ce4cadde3ac9f9642ba0fce905569232bfbf14c4957f9b5df46cfea04ad`, as Codex said.

## 3. Safety: yes

- Only granted branches. No `publish-pack`, `intake` or `return --push` (GROK-1.md, GROK-2.md, DESIGN §3).
- `handed-in/` stays read only; w01 copies from it into `space/wf-model/`.
- No secrets anywhere in the pack or drafts.
- Each builder is asked for its own why, before editing. No why is given.

Two notes, neither blocking:
- N1. The wf-printed `05.01/BUILDER-PROMPT.md` is stock a823 text: it clones `packs` and uses `return --push`. Grok-1 must follow `space/packs/GROK-1.md`, not that file. DESIGN §4 already says so; say it again in the paste to Grok-1.
- N2. The sealed pack says "Prima reviews the candidate" (Done-when 4, stop-if). Under t691u, this file is that review. Section 4 below accepts the candidate ahead of time, on conditions that Codex checks. The sealed bytes stay as issued.

## 4. Return-path adapter: approved, and its later use is pre-approved

The plan is safe and stays inside `space/`:
- The code goes only in `space/wf-model/` (the pack's may-touch).
- Returns go in `space/.workshop/returns/`.
- Stock a823 and `handed-in/` are not changed.

Prima accepts the Grok-1 candidate for live filing, with no further Prima review, once **Codex** confirms all of these and records the result in `space/reports/`:
1. The diff from `71c5c46e` touches only `space/wf-model/` and the return file.
2. `cargo test --manifest-path space/wf-model/Cargo.toml --test model_return_paths` is green from a clean checkout.
3. Each new check has an expected red run, made by breaking the code on purpose in a scratch copy, and it fails at the intended assertion.
4. The stock a823 return still works, and stock a823 still refuses the in-space return.
5. `space/wf-model/` adds no new push, fetch or network target. It never defaults to `packs`, `returns`, prima/build or main.
6. The 05.01 pack and prompt hashes still hold (`wf verify`).

If any of these fails, Codex stops that pass, records why in `space/reports/`, and does not file the live return.
