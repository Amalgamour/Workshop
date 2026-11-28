# Workshop master directory

Repo: https://github.com/Amalgamour/Workshop

Mapped on **2026-11-28** from remote `origin`.
Base SHA for this map: `prima/build` = `978bc1a36cc627070f76bc364e2edd47f5f4863f`.

Remote HEAD points at `claude` (`bcaaee8c`).
There is no `main` branch on origin today.

Protected names (Prima never edits these):
`main`, `workshop`, `Observer`, `prima/assignments`, `sof/gm-kit`, `claude`.
Of those, only `claude` exists on origin right now.

---

## 1. Start here

Most-used files for day-to-day work. All links are on `prima/build` unless noted.

| What | Link |
| --- | --- |
| Latest work page (week of Nov 30) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-30.md |
| Week startup page (Nov 26) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-26-WEEK.md |
| Claude lab queue | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/queues/CLAUDE-QUEUE.md |
| Codex lab queue | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/queues/CODEX-QUEUE.md |
| Claude filled prompts | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/queues/CLAUDE-PROMPTS.md |
| Codex filled prompts | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/queues/CODEX-PROMPTS.md |
| Catch log (open problems) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/quality/CATCH-LOG.md |
| Weekly usage note | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/usage/WEEKLY-2026-11-26.md |
| Latest Claude batch review | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/review/BATCH1-CLAUDE-CHECK-2026-11-28.md |
| Fire-sale journal | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/journal/FIRE-SALE-2026-11-26.md |
| Spec AGENTS rules | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/AGENTS.md |
| Spec axioms | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/Axioms.md |
| Kernel map | https://github.com/Amalgamour/Workshop/blob/prima/build/kernel/MAP.md |
| Kernel axioms folder | https://github.com/Amalgamour/Workshop/tree/prima/build/kernel/00.00.axioms |
| Live wf AGENTS (returns) | https://github.com/Amalgamour/Workshop/blob/returns/AGENTS.md |

---

## 2. Branches

24 heads on origin. Grouped below.
`Protected` = yes only for the named protected set (and listed even if missing).

### Release / main

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| *(none on origin)* | No `main` or `workshop` head exists today | — | — | yes (named) |

### Prima (`prima/*`)

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `prima/build` | Spec, kernel, app, crates, plan/queues/review | Prima | 2026-11-28 | no |
| `prima/wf-agents-hash` | wf hash / AGENTS template work | Prima, builder-b21 | 2026-11-19 | no |
| `prima/wf-board-dev` | Read-only work-order board | Prima, Grok builders | 2026-11-18 | no |
| `prima/wf-harden-dev` | Escape / harden fixes for wf | Prima | 2026-11-19 | no |
| `prima/wf-merge-rehearsal` | Rehearsal merge of board + harden | Prima | 2026-11-19 | no |
| `prima/wf-q14-draft` | Q14 feed / out-of-rule draft | Prima | 2026-11-19 | no |
| `prima/assignments` | Named protected; **not on origin** | — | — | yes |

### Workflow (packs, returns, workflow)

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `packs` | Published page packs only (`pages/`) | Prima, `t` | 2026-11-25 | no |
| `returns` | Live wf kit + lab folders + reports + logs | Mathias (Matthew), Prima | 2026-11-28 | no |
| `workflow` | Older wf-next kit (pre-returns line) | Prima, Grok builders | 2026-11-18 | no |
| `wf-functional` | Minimum GitHub loop (t400u–t402u) | Prima | 2026-11-19 | no |
| `pass/90.50.10.0416.05.01` | One pass return + log for 0416 | Mathias | 2026-11-23 | no |
| `pass/90.50.10.0419.05.02` | One pass return + log for 0419 | Mathias, Prima | 2026-11-23 | no |
| `pass/90.50.10.0423.05.03` | One pass return + log for 0423 | Mathias, Prima, `t` | 2026-11-25 | no |

### Lab and worker

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `bench` | Bench harness + baseline measure | Prima | 2026-11-18 | no |
| `cloud/design` | Design drafts (seats, research loop) | Cursor-C | 2026-11-23 | no |
| `cloud/pack` | Held / scratch packs (Windows wave) | Cursor-C | 2026-11-23 | no |
| `cloud/pack-probe` | Packer push probe + pages snapshot | Cursor-C, Prima | 2026-11-19 | no |
| `cloud/test` | Hostile trial of 0413 / 0414 | Cursor-C, Designer, Prima | 2026-11-19 | no |
| `cursor/build` | Older Cursor-side tree (split from notes) | Mathias | 2026-11-16 | no |

### Research (`research/*`)

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `research/composer-lang-core-2026-11-28` | Draft: C vs C++ vs Rust (Composer) | Cursor-C (on prima/build base) | 2026-11-28 | no |
| `research/grok45-lang-core-2026-11-28` | Draft: same topic (Grok 4.5) | Cursor-C | 2026-11-28 | no |
| `research/grok47-lang-core-2026-11-28` | Draft: same topic (Grok 4.7) | Cursor-C | 2026-11-28 | no |

Research drafts live under `labs/research/2026-11-28-lang-core/` on each branch.

### Reference (`reference/*`)

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `reference/lib-build` | Large snapshot of old lib-build work | Mathias | 2026-11-18 | no |

### Other or unclear

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `claude` | Early notes / kernel notes line; remote HEAD | Mathias | 2026-11-11 | yes |
| `Observer` | Named protected; **not on origin** | — | — | yes |
| `sof/gm-kit` | Named protected; **not on origin** | — | — | yes |
| `workshop` | Named protected; **not on origin** | — | — | yes |
| `main` | Named protected; **not on origin** | — | — | yes |

Author names seen in git: Prima, Mathias (Matthew), Cursor Agent (Cursor-C), Designer, Tester, Grok Bot (Prima builder-b*), and short name `t`.

---

## 3. Folder maps

### `prima/build`

Tree: https://github.com/Amalgamour/Workshop/tree/prima/build

| Path | What it is |
| --- | --- |
| `app/` | Next.js reader UI |
| `books/` | Append-only book logs |
| `crates/` | Rust crates (seqaddr, compute, trials) |
| `docs/` | Plans, specs, reviews, journals |
| `export/` | Exported book copies |
| `kernel/` | Seed kernel book and axiom drafts |
| `scripts/` | Dev and screenshot helpers |
| `.workshop/` | Local workshop state on this branch |

**docs deeper**

| Path | What it is |
| --- | --- |
| `docs/plan/` | Work pages and role plans |
| `docs/plan/queues/` | Claude/Codex queues and filled prompts |
| `docs/quality/` | Catch log only today |
| `docs/review/` | Director words, checks, fire-sale notes |
| `docs/journal/` | Dated decision notes |
| `docs/spec/` | Governing specs and AGENTS |
| `docs/usage/` | Weekly usage write-ups |
| `docs/design/` | Design drafts and stage plans |
| `docs/master/` | Long/short master docs |
| `docs/research/` | Research notes kept on build |
| `docs/lessons/` | Lesson write-ups |
| `docs/trial/` | Trial notes |
| `docs/guide/` | Guides |
| `docs/reference/` | Reference notes |

`reports/`, `labs/`, and `pages/` are **not** on `prima/build`.

### `returns`

Tree: https://github.com/Amalgamour/Workshop/tree/returns

| Path | What it is |
| --- | --- |
| `src/` | wf tool source |
| `tests/` | wf and page tests |
| `templates/` | Pack / prompt / return templates |
| `examples/` | Sample pages |
| `docs/` | wf axioms, design, small journal/spec |
| `labs/` | Claude and Codex lab returns |
| `reports/` | Worker and page reports |
| `.workshop/logs/` | Live page logs (`log.jsonl`) |
| `.workshop/returns/` | Printed return files |

**labs/** (https://github.com/Amalgamour/Workshop/tree/returns/labs):
`draft-page`, `review-draft-page`, `stage1-route`, `review-stage1-route`, `ui-scaffold`, `ui-evidence`, `mvp-plan`, `0422-plan`, `0426-plan`, `0702`–`0705`.

**reports/** (https://github.com/Amalgamour/Workshop/tree/returns/reports):
per-page folders (`90.50.10.*`), plus `lab/`, `lead/`, `mvp/`.

### `packs`

Tree: https://github.com/Amalgamour/Workshop/tree/packs

| Path | What it is |
| --- | --- |
| `pages/` | Published packs only |
| `pages/<page>/` | Face files `00`–`08`, `log.jsonl` |
| `pages/<page>/05.xx/` | One pass: AGENTS, PACK, PROMPT, return template |

### `workflow`

Tree: https://github.com/Amalgamour/Workshop/tree/workflow

| Path | What it is |
| --- | --- |
| `src/` | Older wf source line |
| `tests/` | Older tests |
| `templates/` | v1 templates |
| `docs/` | AXIOMS + DESIGN |
| `examples/` | Sample pages |
| `.workshop/returns/` | Early 90.10 / 90.30 returns |

No `labs/` or `reports/` on `workflow`.

---

## 4. Where do I find…

| Question | Answer |
| --- | --- |
| Where do Claude and Codex lab returns land? | Branch `returns`, under `labs/` (and reviews under `labs/review-*`). |
| Where do wf page logs live? | Branch `returns`, path `.workshop/logs/<page>/log.jsonl`. Packs also keep a copy at `pages/<page>/log.jsonl` on `packs`. |
| Where do worker reports go? | Branch `returns`, under `reports/` (page folders, `lab/`, `lead/`, `mvp/`). |
| Where do research drafts go? | Branches `research/*`, under `labs/research/…`. |
| Where is the current week’s work page? | `prima/build` → `docs/plan/WORK-PAGE-2026-11-30.md`. |
| Where are lab queues and prompts? | `prima/build` → `docs/plan/queues/`. |
| Where is the catch log? | `prima/build` → `docs/quality/CATCH-LOG.md`. |
| Where are kernel / axiom docs? | `prima/build` → `kernel/` and `docs/spec/Axioms.md`. |
| Where is the live wf tool code? | Branch `returns` (`src/`, `tests/`). Older line: `workflow`. |
| Where are published packs? | Branch `packs` → `pages/`. |
| Where do weekly metrics live? | In a Google Sheet outside GitHub (no link here). A short usage note is also in `docs/usage/` on `prima/build`. |

---

## 5. Odd things found

For Prima to decide. Not fixed here.

1. **Protected branches missing on origin:** `main`, `workshop`, `Observer`, `prima/assignments`, `sof/gm-kit` are named protected, but `git ls-remote` shows none of them. Only `claude` from that set exists.
2. **Remote HEAD is `claude`**, an old 2026-11-11 notes branch, not `prima/build` or `returns`.
3. **`pass/*` branches look leftover.** `pass/90.50.10.0419.05.02` is behind `returns`. The 0416 and 0423 pass tips are not ancestors of current `returns` (diverged).
4. **`workflow` vs `returns`:** two live-looking wf trees. `returns` is current; `workflow` stopped 2026-11-18.
5. **`cloud/pack-probe`:** push-test / probe branch; overlaps packs shape.
6. **`cloud/design`, `cloud/pack`, `cloud/test`:** cloud scratch; may be stale after 2026-11-23.
7. **`cursor/build`:** older Cursor split (2026-11-16); layout differs from `prima/build`.
8. **`reference/lib-build`:** huge tree (~36k files). Commit says a token file was removed; treat as archive only.
9. **Author name `t`:** short git author on some pack/close commits; unclear who.
10. **Open PR ref:** `refs/pull/1/*` exists on origin (same tip family as `cloud/test`); not a branch map entry.

Safety note: no secrets printed. `docs/design/agents-pieces/11-secrets.md` exists on `prima/build` (name only; contents not copied).

---

## 6. Keeping this current

Update this file when:

- a remote branch is added or removed
- a top-level folder is added on `prima/build`, `returns`, `packs`, or `workflow`

How to refresh:

1. `git fetch origin`
2. `git ls-remote --heads origin`
3. `git ls-tree -r --name-only origin/<branch>`
4. `git log -1 --format=%cd origin/<branch>`

Generation date: **2026-11-28**.
Mapped from `prima/build` SHA: **`978bc1a36cc627070f76bc364e2edd47f5f4863f`**.
