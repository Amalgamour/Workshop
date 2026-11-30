# Throwaway Workshop design

Lead and Prime for the model: Codex. Builders: Grok-1 and Grok-2. Matthew assigned Codex dispatch, independent checking of the builders’ work, signoff, and close on the throwaway page (t691u). Prima approved the design and first pack in [review 1](reports/PRIMA-REVIEW-1.md). Authority and page address come from the approved [brief §6](https://github.com/Amalgamour/Workshop/blob/5a20af6/docs/plan/WORKSHOP-MODEL-PONG-BRIEF.md#L178-L223). Seed and reference lineage are in [HANDED-IN.md](../HANDED-IN.md).

## 1. The smallest loop

Use one real lab page (`90.50.10.1701`), one paired [work template](templates/1701-work.md), and one active worker at a time. `wf draft` records the filled job data. `wf pack` fills its stock templates and seals the pack and prompt. `wf claim`, `wf return`, and `wf check` record the next steps. A follow-up uses the next `05.NN` on the same page.

Use the handed-in a823 kit as the base. Its return path is hardcoded at the Git root (`handed-in/wf-a823/src/cmd.rs:387,498–515`). This branch grants `space/`. Pass 05.01 asks Grok-1 for a small model-only copy that keeps the stock pack and return format and allows a return file under the granted space. The model stores the template as one file and uses `wf`'s existing template renderer and parser. A template registry and general form editor would add work without testing this loop.

## 2. Who leads each step

| Step | Lead | Evidence |
| --- | --- | --- |
| Decide grant, scope, and play the game | Matthew | Ruling and play-test result |
| Initialize the page under the recorded grant | Prima, as Matthew’s t641u proxy | `init` entry with the proxy named in the grant reference |
| Frame, assign, and dispatch serially | Codex | Face 01, face 06, pack hash, exact start and branch |
| Render, claim, validate scope and return fields, run checks, append records | `wf` | Page log and printed views |
| Give a why, build, test, and hand back | Assigned Grok builder | Scoped commit and return file |
| Independently test, judge Done-when, sign off, and close | Codex | Check, signoff, and close entries plus a report in `space/reports/` |

## 3. Where it lives and how it travels

Use `space/` as `WF_ROOT`. The code repo is its parent, so a pack uses `repo: ..` and names paths as Git sees them, starting with `space/`. The approved model copy lives in `space/wf-model/`. Formal return files live under `space/.workshop/returns/`.

- `throwaway/model-pong/lead` holds the template, packs, hand-step register, and authoritative `wf` page. Codex pushes it.
- `throwaway/model-pong/grok1` holds the return-path work. Grok-1 pushes it.
- `throwaway/model-pong/grok2` holds the playable game and its tests. Grok-2 pushes it.

Use `--branch` with the exact granted branch on every `wf` call. Keep `wf publish-pack`, `wf intake`, and `wf return --push` out of this flow. Use regular `git fetch` and explicit, path-staged commits and pushes to the granted ref. The builder's code commit starts from the sealed start SHA. The live page checkout stays on the lead branch because committing newly generated views in the code commit would widen its diff.

On Matthew's PC, the assigned worker may run its `wf` handoff in Codex's isolated lead checkout during its turn. First push the code and return file to the worker's branch. Codex fetches that exact ref into the lead checkout and verifies the expected page tip before yielding the terminal. The actor runs its own `wf` command there. Codex verifies and publishes the generated files at each handoff.

Codex checks each builder return in a clean scratch checkout at its exact SHA. Codex records the check through `wf` in the isolated lead checkout and publishes the generated views with its report. Keep `handed-in/` as the seed copy with its original blobs.

## 4. How Grok receives work

Codex writes a short draft, seals it in `wf`, and gives Matthew the prompt, including the released pack, exact branch, and start. Matthew pastes it into the builder's SH session. This relay is a hand step until the model can dispatch to those sessions. Every pack asks the builder to write its own why in its return before making the first change. Each job carries a concrete Done-when and a stop condition. The two builders work in order, with one writer on the lab page at a time.

Use the model-specific handoff to set up the checkout. The a823 `BUILDER-PROMPT.md` setup examples still point at the shared workflow. The sealed job, scope and return template are in `PACK.md`, `PROMPT.md`, `AGENTS.md` and `RETURN-TEMPLATE.md`.

Grok-1 gets the return-path work in 05.01. The stock binary can seal and claim this pack. The pack records `model return root: space` in its draft and says where the scoped return file belongs. Grok-1 builds and pushes the candidate. Codex checks Prima's six conditions before Grok-1 uses it to file the live 05.01 return. Leave the sealed pack bytes as issued.

### Workshop MVP gate before the game

Use 05.01 to prove the Workshop on a real job. Before releasing 05.02, confirm that the model holds a paired work template, the compute sealed a hand-out from it, Grok-1 claimed and filed a real `wf return` under `space/`, and the published page shows the return, independent check, and close. Confirm that someone opening the page on GitHub can trace the template, pack, builder's why, return and verdict. Every step the compute could not do has a linked hand-step entry.

If 05.01 closes without demonstrating one of those points, give the missing proof its own Workshop pass before releasing the game. The game is the first job after the Workshop MVP gate, and it demonstrates that the same workflow can build a playable artifact.

Grok-2 gets the game after the gate passes. The accepted Workshop code is its start. The accepted model binary seals the game pack with the actual in-space return path printed. Only Grok-2 writes `space/game/index.html` and `space/tests/paddle-rally.test.cjs`.

## 5. How Codex checks returns

Codex checks the packed scope and each Done-when against the real return. For each automated test, save a green run and an expected red run with one deliberate break in a scratch copy. The red run must reach the intended assertion. Record the rule that caught it. Codex files the check, signs off, and closes the pass on `90.50.10.1701` only.

## 6. What Matthew opens

The [space index](README.md) leads to the design and template. Open [`05.md`](pages/90.50.10.1701/05.md) for current state, `05.NN/PACK.md` for the sealed job, and [`log.jsonl`](pages/90.50.10.1701/log.jsonl) for actor, action, and order. Codex publishes after the pack, claim, return, check, and close. Commit links point to exact snapshots. Once accepted, use the game file’s GitHub download button and double-click the downloaded HTML. The game runs offline.

## 7. Hand steps and tags

The [hand-step register](HAND-STEPS.md) holds who, what, why the compute could not do it, and the relevant link. Known gaps are turning the recorded grant into the initial `wf` entry, authoring the work fields, handing the prompt to a model, explicit Git publication, deciding test sufficiency, and Matthew's play-test.

The actor supplies the hand-step details to Codex. Codex adds the row on the lead branch and uses a face 06 note to tag it with `HAND Hnn` and the row path. Rows link back to the GitHub log entry. Tag before drafting or after packing so the draft retains its face 06 pin. The lead publishes the generated tag with its row in the same Git transaction when possible. Keep pre-page rows pending until `wf` creates the page, then add their tags and entry links.

## 8. What gets recorded

Keep the template ID, field data, start and branch, pack hash, worker why, code and return SHAs, complete test output or a durable link, the refusal and retry, and Prima's judgment. The log and generated views keep the actual workflow. `HAND-STEPS.md` says what happened off-tool. After the game trial, write `space/LESSONS.md` with one working step, one gap, and evidence for each.

## 9. How to break the model

After the game works, use isolated temporary test repos to try a missing required pack field, a wrong pack hash in a return, a changed path outside the grant, and two claimants on one pack. Before each attempt, record the expected refusal and the prior state. Record what `wf` said, which log entry and state changed, and what should have been refused in `space/BREAK-LOG.md`. Use a separate `wf` pass for that trial after the game pass. Deliberate break results belong in that log.
