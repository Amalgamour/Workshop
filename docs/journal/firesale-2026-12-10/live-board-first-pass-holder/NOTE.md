# Live board — pages by first pass holder (trial)

Trial only · not seated · not merged.

- **Branch:** `firesale/live-board-first-pass-holder-2026-12-10`
- **Parent:** `firesale/live-board-entry-count-2026-12-10` @ `36766fe48f3f3f7eb43f4a1a79d543d31793ff46`

## What changed

- Added `firstPassInRow`, `firstPassHolderLabelFromRow`, and `pagesByFirstPassHolderFromRows` in `board-core.mjs` and `pagesByFirstPassHolder` on the board payload (groups readable rows by the holder on the first pass in each row's `passes` list — lowest `nn`, or first item when `nn` is absent).
- Tally panel: new read-only **Pages by first pass holder** list (after **Pages by log entry count**), still above the book table. Not latest pass holder, step, claimed by, or lock held by.
- UI: `index.html`, `board.js`, `styles.css`; snapshot via `gen-board-data.mjs`.
- Checks: `check-first-pass-holder.mjs` wired in `run-checks.mjs`.

## First pass holder groups (16-page fixture)

Grouping rule: holder on the first pass (lowest `nn`). Empty, missing, or dash holder → `none`. Unreadable logs excluded.

| Holder | Pages |
| --- | --- |
| Claude | 90.50.10.0702, 90.50.10.0705 (2) |
| Codex | 90.50.10.0703, 90.50.10.0704 (2) |
| Cursor-1 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0404, 90.50.10.0415, 90.50.10.0701 (5) |
| Grok-1 | 90.50.10.0407, 90.50.10.0416 (2) |
| Grok-2 | 90.50.10.0408, 90.50.10.0423 (2) |
| Grok-3 | 90.50.10.0419 (1) |
| none | 90.50.10.0424, 90.50.10.0426 (2) |

Unreadable pages on fixture: **0**.

Sanity: `90.50.10.0701` first pass holder is **Cursor-1** (latest is Grok-1). `90.50.10.0424` first pass holder is **none** (dash on pass 1; latest is Grok-5).

## Check counts (`node scratch/wm-live-board/run-checks.mjs`)

| Step | Result |
| --- | --- |
| `gen-board-data.mjs` | 16 pages (fixture fallback) |
| `check-board.mjs` | 16 ok, 0 fail |
| `check-signin-log-names.mjs` | 9 ok, 0 fail |
| `check-last-event.mjs` | 24 ok, 0 fail |
| `check-step-tally.mjs` | 9 ok, 0 fail |
| `check-next-acts.mjs` | 10 ok, 0 fail |
| `check-claims-next.mjs` | 8 ok, 0 fail |
| `check-claimed-by.mjs` | 10 ok, 0 fail |
| `check-lock-held-by.mjs` | 9 ok, 0 fail |
| `check-last-event-kind.mjs` | 13 ok, 0 fail |
| `check-last-event-actor.mjs` | 13 ok, 0 fail |
| `check-prime.mjs` | 10 ok, 0 fail |
| `check-pass-count.mjs` | 12 ok, 0 fail |
| `check-latest-pass-holder.mjs` | 16 ok, 0 fail |
| `check-closed-count.mjs` | 13 ok, 0 fail |
| `check-last-log-date.mjs` | 12 ok, 0 fail |
| `check-entry-count.mjs` | 19 ok, 0 fail |
| `check-first-pass-holder.mjs` | 17 ok, 0 fail |
| **run-checks** | **18 passed, 0 failed** |