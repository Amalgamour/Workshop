# Live board — log event fold (10 Dec 2026)

**Trial only.** Not seated. Not merged. No pull request. Does not change `scratch/wm-live-board/`.

## Context

**Goal 4** (approved by Matthew on 2026-12-09): start connecting **wf** into the Workshop Manager so the board and sign-in read what wf records.

This note inventories how the live-board fold (`board-core.mjs`) applies wf `log.jsonl` event kinds, and what the WM view (`board.js`) shows. **Pass cycle (stored tail):** draft → pack → open → return → review → closed (`displayTail` maps stored `pack` without issue to **packed**, with issue to **ready**; displayed cycle is draft → packed → ready → open → return → review → closed). **Claimed by** and **lock held by** are separate fields. The claims table lists every **live** pass (not `closed` / `withdrawn`) that still has a `claim` in the log—including **return** and **review**, not only tail `open`.

**Read path:** `load-board.mjs` resolves `pages/<addr>/log.jsonl` (via `pages-root.mjs`), reads each file, and calls `loadPageFromLogText` → `parseLogJsonl` → `foldPage` → `bookRowFromPage` in `board-core.mjs`. It does not interpret event kinds itself.

**Fixture / sample logs on this branch:** when repo `pages/` is absent, the spike falls back to `scratch/wm-board-spike/fixture/pages/` (16 page logs). `scratch/wm-live-board/fixture/wf-board-reference.txt` is `wf board` text, not raw JSONL.

## Sign-in (not secured)

The live board **sign-in** is a **local display name** only (`board.js`: `localStorage` key `wm-live-board-viewer-name`). It is **not** wf login, not verified, not written to any log. **No log event type feeds the sign-in name.** Secured sign-in is later work; **Stage 2** is the Workshop Manager. **Lock the door** is a later unnamed stage.

## Event kinds the fold handles (`board-core.mjs` → `applyEvent`)

Board columns (main table): **step**, **claimed by** (+ optional **lock** subline), **next**. Claims adjunct table: **step** and **holder** (per-pass claimed by). **Lock held by** is only on the main row (`lockHeldBy`).

| Kind | Lines | Board fields affected |
|------|-------|------------------------|
| `init` | 95–99 | **Nothing** in step / claimed by / lock / next. Seeds page metadata; **title** appears under the address (`bookRowFromPage` / `board.js`). Feeds **entries** count and **last** time only indirectly as events accrue. |
| `prime` | 101–102 | **next** (and halt resume text) via updated `page.prime`; not step, claimed by, or lock. |
| `draft` | 104–113 | **step**, **claimed by**, **next** when this pass becomes the current live pass (highest nn not closed/withdrawn). Resets pass claim. |
| `pack` | 115–120 | **step** (`packed` until issue), **next**. |
| `issue` | 122–126 | **step** (`ready` when tail still `pack`), **next**. |
| `claim` | 128–133 | **step** (`open`), **claimed by**, **next**; claims table **holder** + **step**. |
| `unclaim` | 135–140 | **step**, **claimed by**, **next**; claims table (drops holder). |
| `withdraw` | 142–146 | **step**, **claimed by**, **next** if this pass was current; may change which pass is “current.” |
| `return` | 148–153 | **step** (`return`), **next**; claim can remain → claims table unchanged if holder still set. |
| `check` | 155–160 | **step** (`review`), **next**. |
| `signoff` | 162–166 | **next** only (tail stays `review` until `close`). |
| `close` | 168–173 | **step**, **claimed by**, **next**, claims table (pass no longer live). |
| `elevate` | 175–183 | **Nothing** on the board row or claims table. |
| `answer` | 185–189 | **Nothing** on the board row or claims table. |
| `halt` | 191–192 | **next** (`halted. … wf resume …`); not step, claimed by, or lock. |
| `resume` | 194–195 | **next** (clears halt); not step, claimed by, or lock. |
| `lockout` | 197–199 | **lock held by** (`hold.worker`). |
| `release` | 201–202 | **lock held by** (cleared). |

`bookRowFromPage` (222–281) derives the main row’s **step**, **claimed by**, **lock held by**, and **next** from folded state after all events; `board.js` (46–72, 24–43) renders them.

Kinds that hit `default` in `applyEvent` (204–205) are **not** handled: they do not change folded state and show **nothing** new on the board.

## Event kinds in fixture logs but not handled

From all `scratch/wm-board-spike/fixture/pages/*/log.jsonl` on this branch:

| Kind | Approx. count | Handled? |
|------|----------------|----------|
| `face` | 85 | No — ignored (`default`) |
| `grant` | 4 | No — ignored (`default`) |

All other kinds present in those fixtures (`init`, `draft`, `pack`, `claim`, `return`, `check`, `signoff`, `close`, `elevate`, `answer`, `withdraw`, `lockout`, `release`) are handled as above.

Kinds implemented in the fold but **not** appearing in the fixture JSONL on this branch: `prime`, `issue`, `unclaim`, `halt`, `resume`. They would affect the same fields as in the table if present in a run log.

## Parent ref

- Branch parent: `firesale/wm-live-board-2026-12-10` @ `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3`