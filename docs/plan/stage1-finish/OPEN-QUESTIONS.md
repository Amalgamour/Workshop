# Open questions and unproven items

Planner could **not** prove these from repo state on 2026-12-09. Decisions are **not** overridden; conflicts are listed.

---

## Rulings from Prima (planner run 2, 2026-12-09)

| Id | Question | Ruling |
| --- | --- | --- |
| **Q1** | Stage 1 done scope | **G1–G7 + 0498 MVP §4** per **D131** (already adopted). Stage-plan “every page passed” is **not** the gate for this finish push. |
| **Q2** | Keep **0409** retire on route? | **Yes** (default A). Schedule in **LATER** (**S1-SET-10**). |
| **Q3** | **0430–0439** reservation in band 04xx | **Keep** per **D154**; no wf init until trial needs it. |
| **Q4** | Set-prime for **0426** / M1 | **Deferred** until **0426** is scheduled (**S1-SET-07**). |
| **F2** | Sub-lead writing face **06** notes | **Allowed** inside granted page set (**D156**). wf tool enforcement **LATER** (tool gap row in PLAN.md). |

**Director steer recorded:** **t813u** — one complete loop (framing) before enforcement/hardening sets (**S1-SET-01**, guards, locks).

---

## Doc conflicts (newer vs older)

| Topic | Older source | Newer source | Note |
| --- | --- | --- | --- |
| Stage 1 “done” | STAGE-PLAN §7: every page closed passed | STAGE-1-GOALS D131: G1–G7 + 0498 §4 | **D131 wins** for planning; tension logged in STAGE1-MAP |
| Tiered ceremony | STAGE-1-GOALS Dec 7 proposed “no in Stage 1” | D159 Dec 8: lighter checks allowed | **D159 wins** (Matthew card t807u lineage) |
| Sub-lead pack/close | SUB-LEADS.md: Prima packs; no close | D153, D156: sub-lead draft/pack/issue in set; Prime close only | **D156/D153 win**; SUB-LEADS not edited (per task) |
| wf pin location | BUILDER-BOARD Nov 30: `3a88c649` | D161: `f8ae3863` on `workflow` | **D161 wins**; BUILDER-BOARD stale |
| 0424 goal line | Nov pack: holder/step/next | Face 01 on `packs`: D152 relabel only | **Newer face 01** after D152; both needed for G3 |
| Pyramid sub-lead close children | WF-SUBLEAD-PYRAMID Q4 (draft) | D153 tension note in DECISIONS-INDEX | **Unresolved** — Prima refuse child close until ruled |
| Returns vs packs logs | STAGE1-STATUS pins `returns` for logs | `returns` tip has **no** `pages/`; logs on `packs` | **Use `packs` logs** for this run |

---

## Missing MVPs / blocked packs

| Page | Issue |
| --- | --- |
| **0498** | Not initialized; no face 01 Done-when in wf |
| **0425** | Draft text only; face 01 MVP not in wf |
| **0405, 0406, 0409, 0410, 0411–0414, 0417, 0420–0421** | Not on `packs` — MVP from stage plan only |
| **0418** | Packed 05.01; start may predate pin **f8ae3863** — withdraw/repack likely |

---

## Stale boards and status

| Doc | Stale vs |
| --- | --- |
| `docs/plan/BUILDER-BOARD.md` (Nov 30) | Issued/closed state; pin; 0424.05.02 closed |
| `docs/plan/repack-2026-11-29/STAGE1-BOARD-2026-11-29.md` | P3 closed; 0423.05.07+; wf rewrite |
| `STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md` | Returns pin; 0423–0427 progress |
| `docs/plan/SUB-LEADS.md` wf pin `a823…` | D161 pin `f8ae3863` |

---

## Not re-run / not found this run

- Full `cargo test` twice on wf **f8ae3863** (G1b).
- Grok-5 branch `grok5/0424-book-board-2026-11-30` intake status (superseded by 05.02 close?).
- Whether **0423.05.08** pack start hash matches **f8ae3863**.
- Gemini review file (goals doc: not on box Dec 7).
- **`labs/stage1-route/PAGES.csv`** on current tip (referenced Nov 28; not re-located on `prima/build`).

---

## In-flight (planner did not inspect branches)

- `codex-2/0424-01`, `codex-2/0427-01`
- `grok3/0427-local-clock-2026-12-08`, `grok5/0424-board-labels-2026-12-08`

Model: Cursor (planner)