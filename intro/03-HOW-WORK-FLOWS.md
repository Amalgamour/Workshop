# 03 How work flows

Source: `docs/review/gemini-pack-2026-12-01/04-HOW-WORKFLOW-ACTUALLY-WORKS.md` §3-§5, wf help text and README at pin `3a88c649`. Prima wrote that file on Dec 1 from the wf source. Nothing here was re-run today.

## Two systems, not joined yet

1. **wf** runs today. It is a small Rust tool. Its source is on the **`workflow`** branch, whose tip is the pin `3a88c649`. (Fixed Dec 7, 2026: until then `workflow` stopped at an older Nov 18 commit and the pin was only on builder branches. Matthew granted one fast-forward push. If you see an older tip, tell Prima.) Everyone runs a *copy* built from that one commit, so builders cannot change the tool that judges them. Use your own `CARGO_TARGET_DIR` when you build or test.
2. **The Workshop stack** on `prima/build` (Rust core, compute, page reader, kernel books, Next.js reader). The v17 plan to join them is **not built**. Until then, wf is the authority for claim and return.

## One pass, in order

wf enforces this order. A log that breaks the order is unreadable and wf refuses.

| Step | Command | Who |
|---|---|---|
| 1. Read faces 04, 06 and the last closed 05. Write a note on 06. | `wf face-write <page> 06 ...` | Prime |
| 2. Write the plan. wf pins what Prime read. | `wf draft <page> --file pack.txt` | Prime |
| 3. wf checks the plan and prints the pack files (`PACK.md`, `PROMPT.md`, `AGENTS.md`, `BUILDER-PROMPT.md`, `RETURN-TEMPLATE.md`). | `wf pack <page> <NN>` | Prime (or a pack-delegate) |
| 4. Publish the pack to the `packs` branch. | `wf publish-pack <page> [<NN>]` | **Prime only** |
| 5. Claim the job. First claim wins. | `wf claim <page> <NN>` | Builder |
| 6. Work on your own branch, touch only the "may touch" files, fill the return file, commit it under `.workshop/returns/`. | git | Builder |
| 7. Hand in. `--push` merges the commit into the shared `returns` branch. | `wf return <page> <NN> --branch B --commit SHA --file PATH [--push]` | Claim holder |
| 8. Prima pulls new log entries from `returns`. | `wf intake` | Prime |
| 9. Check in a throwaway copy at the returned commit. The builder may not check its own work. | `wf check <page> <NN>` | Checker |
| 10. Sign off. | `wf signoff <page> <NN> --outcome passed\|failed\|blocked\|needs-authority` | **Prime only** |
| 11. Close. wf writes the close record. | `wf close <page> <NN>` | **Prime only** |

- Every writing command needs `--as <name>` (or `WF_AS`).
- Read-only helpers anyone may run: `wf status`, `wf board`, `wf observe`, `wf verify`.
- Full command list: `04-workflow-sources/wf-tool-at-pin-3a88c649/wf-help-text.txt` in the Gemini pack.

## Stuck? Go up

- Builder stuck: `wf elevate <page> <NN> --to prime --item "..."`.
- Prime stuck: `wf elevate <page> <NN> --to person --item "..."`. Matthew answers with `wf answer`.
- Nobody guesses. Work does not move past the edge of the frame (axiom 5).

## Why-first tasks and the decline outlet

Template v5 gives each job in a pack four lines: `why:`, `status:`, `did:`, `issues:`.

- Allowed statuses: `done`, `partly-done`, `declined`, `need`, `blocked`.
- A builder **may decline** a bad or incomplete task. It says why in `did` and `issues`. It does **not** mark it done.
- A return with a missing why is refused. wf checks the *shape* of a why, not whether it is true. The checker judges a fake why.
- A declined or partly-done job is *carried* even on a passed outcome.
- A Prime override of a decline is **not built** (the log kind does not exist yet).

## Branches

| Branch | Holds |
|---|---|
| `prima/build` | Prima's docs, plans and the Workshop stack |
| `workflow` | wf source (pin `3a88c649`) |
| `packs` | issued packs and their logs |
| `returns` | the one shared branch for builder returns |
| `grok3/<task>-<date>` etc. | each builder's own branch |
| `claude-build/...` | Claude's design drawings |
| `intro` | this pack |
| `codex-2/...` | your work (see file 07) |

There is **no `main`** on origin today (as of the master directory map). Never create or touch one.

## Locks

`wf lockout` lets one worker hold a lock on face 01, 04 or 05. A lock left held blocks the page. Only Prime or the person may override. Never use `lockout` or `release --override` as a sub-prime.

## What is NOT true yet (unverified or not built)

- **"Only Prime closes and publishes" is a ruling, not enforced by code at the pin.** `close` checks that Prime signed off but not who runs it. A fix pack (0423.05.08) was issued and unclaimed at the last board. **Follow the ruling anyway.**
- **wf's test count is unverified.** Results were flaky on Dec 1.
- **The `--as <name>` identity is trusted, not proven.** The sign-in design (per-builder key) is not built.
- **The last builder board is from Nov 30.** Do not treat it as current.
- Whether a sub-prime has a wf role at the pin: the sub-lead pyramid in `docs/spec/WF-SUBLEAD-PYRAMID.md` is a **design proposal**. wf has no parent/child page link. Ask Prima before you create pages.
