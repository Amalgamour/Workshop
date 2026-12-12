# Rollout checklist (cursor-wf-rewrite)

Trial on **throwaway page addresses only** until Matthew accepts a pin move. Do not `issue` on live Stage 1 pages until then.

## Before pin move

1. Build the rewrite binary with `CARGO_TARGET_DIR=target-builder` (never overwrite the pinned `workflow` copy).
2. On a throwaway page, run the full loop: lock (issue session when landed), draft, pack, issue, publish-pack, builder-prompt, claim, return, check, signoff, close.
3. Prove the old pin at `1034432b` **refuses** pages whose log contains new kinds (`issue`, `page-set`, …).
4. Prove the new binary reads logs that contain only kinds the old pin knows.

## Pin gate

- Live workflow pin today: `1034432b` (D151). **Matthew yes required** before moving `workflow`.
- Rollback: keep or point `workflow` back to `1034432b` **only if** trial pages never received new log kinds.
- If a log already holds `issue` or `page-set`, the old binary at `1034432b` **cannot load** that page (T20).

## Merge order with neighbours

1. Codex-2 D152 board relabel (`claimed by` / `lock held by`) first when touching board Ready text.
2. `0447-05.04` status next (issue / claim) — status.rs only until D152 merges.
3. `0447-05.10` board Ready next after D152.

## Never

- Force-push packs.
- Move the workflow pin without trial + Matthew approval.