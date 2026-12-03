# Workshop master directory

Repo: https://github.com/Amalgamour/Workshop

Mapped on **2026-11-29** from remote `origin`.
Base SHA for this map: `prima/build` = `24a8485b7dee15feb5b07c0fe7e5dfbd555a36bc`.

Remote HEAD points at `claude` (`bcaaee8c`).
There is no `main` branch on origin today.

Protected names (Prima never edits these):
`main`, `workshop`, `Observer`, `prima/assignments`, `sof/gm-kit`, `claude`.
Of those, only `claude` exists on origin right now.

> **Partial update, Mon Nov 30, 2026 (Prima, about 5:45 PM EST):** two rows added to section 1 (core design, builder board). The branch tables, folder maps and the "Latest work page" rows below are still the Nov 29 map and are **stale**. A full refresh (section 6) has not been run.
>
> **Partial update, Mon Nov 30, 2026 (Prima, about 6:45 PM EST):** one row added to section 1 and one to section 4 for the current Hemi Wars design (t748u, t749u).
>
> **Partial update, Tue Dec 1, 2026 (Prima, about 2:02 PM EST):** the core design row in section 1 now points at v17, adopted as the design overview (t767u). It is not seated. The rest of this map is still the Nov 29 map and is stale.
>
> **Partial update, Thu Dec 3, 2026 (Prima, 10:34 AM CST / 11:34 AM EST):** one row added to section 1 and one FAQ line for the Hemi Wars trial findings (t770u). The rest of this map is still the Nov 29 map and is stale.

---

## 1. Start here

Most-used files for day-to-day work. All links are on `prima/build` unless noted.

| What | Link |
| --- | --- |
| Core design, current overview (**adopted as the design overview (t767u)**, Dec 1, not seated) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md |
| Builder board (live, Nov 30) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/BUILDER-BOARD.md |
| Current Hemi Wars design (Paddle Rally, Nov 30) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/hemi-wars-design-2026-11-30.html |
| Hemi Wars trial findings (Dec 3, proposal, not seated) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md |
| Latest work page (Sun Nov 29b, Grok-3/4/5 packs) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-29b.md |
| Prior work page (Sun Nov 29, P1-P5) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-29.md |
| Worker roster (active lanes) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORKER-ROSTER.md |
| Week startup page (Nov 26) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-26-WEEK.md |
| Nov 30 lab page | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/WORK-PAGE-2026-11-30.md |
| Stage 1 status | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md |
| Claude lab queue | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/queues/CLAUDE-QUEUE.md |
| Codex lab queue | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/queues/CODEX-QUEUE.md |
| Claude filled prompts | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/queues/CLAUDE-PROMPTS.md |
| Codex filled prompts | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/plan/queues/CODEX-PROMPTS.md |
| Catch log (open problems) | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/quality/CATCH-LOG.md |
| Weekly usage note | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/usage/WEEKLY-2026-11-26.md |
| Spec AGENTS rules | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/AGENTS.md |
| Spec axioms | https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/Axioms.md |
| Kernel map | https://github.com/Amalgamour/Workshop/blob/prima/build/kernel/MAP.md |
| Live wf AGENTS (returns) | https://github.com/Amalgamour/Workshop/blob/returns/AGENTS.md |

---

## 2. Branches

36 heads on origin (`git ls-remote --heads origin` at this refresh).
`Protected` = yes only for the named protected set (and listed even if missing).

### Release / main

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| *(none on origin)* | No `main` or `workshop` head exists today | — | — | yes (named) |

### Prima (`prima/*`)

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `prima/build` | Spec, kernel, app, crates, plan/queues/review | Prima | 2026-11-29 | no |
| `prima/wf-agents-hash` | wf hash / AGENTS template work | Prima, builder-b21 | 2026-11-19 | no |
| `prima/wf-board-dev` | Read-only work-order board | Prima, Grok builders | 2026-11-18 | no |
| `prima/wf-harden-dev` | Escape / harden fixes for wf | Prima | 2026-11-19 | no |
| `prima/wf-merge-rehearsal` | Rehearsal merge of board + harden | Prima | 2026-11-19 | no |
| `prima/wf-q14-draft` | Q14 feed / out-of-rule draft | Prima | 2026-11-19 | no |
| `prima/assignments` | Named protected; **not on origin** | — | — | yes |

### Workflow (packs, returns, workflow, pass)

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `packs` | Published page packs only (`pages/`) | Prima, `t` | 2026-11-29 | no |
| `returns` | Live wf kit + lab folders + reports + logs | Mathias (Matthew), Prima | 2026-11-29 | no |
| `workflow` | Older wf-next kit (pre-returns line) | Prima, Grok builders | 2026-11-18 | no |
| `wf-functional` | Minimum GitHub loop (t400u–t402u) | Prima | 2026-11-19 | no |
| `pass/90.50.10.0416.05.01` | One pass return + log for 0416 | Mathias | 2026-11-23 | no |
| `pass/90.50.10.0419.05.02` | One pass return + log for 0419 | Mathias, Prima | 2026-11-23 | no |
| `pass/90.50.10.0423.05.03` | One pass return + log for 0423 | Mathias, Prima, `t` | 2026-11-25 | no |

### Cloud and cleanup

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `cloud/stage1-repack-kit-2026-11-29` | P5 Stage 1 repack and ops kit | Cursor-C | 2026-11-29 | no |
| `cloud/stage2-spec-kit-2026-11-29` | P4 Stage 2+ spec kit | Cursor-C | 2026-11-29 | no |
| `cloud/check-p5-2026-11-29` | Independent check of P5 | Cursor-C | 2026-11-29 | no |
| `cloud/check-p4-2026-11-29` | Independent check of P4 | Cursor-C | 2026-11-29 | no |
| `cloud/stage-page-spaces` | Stage page-spaces cloud work | Cursor-C | 2026-11-29 | no |
| `cloud/wf-why-first` | Why-first / withdraw-why cloud work | Cursor-C | 2026-11-29 | no |
| `cleanup/cloud-salvage-2026-11-28` | Salvage of older cloud branches | Cursor-C / Prima | 2026-11-28 | no |

### Codex lab (`codex/*`)

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `codex/0701-lab-0408/grok-1` | 0701 lab trial of 0408 (Grok-1); has `tests/lab_0408.rs` | Codex / Grok-1 | 2026-11-28 | no |
| `codex/0701-lab-0408/grok-2` | Second builder lane for that lab | Codex / Grok-2 | 2026-11-28 | no |
| `codex/0701-lab-0408/lead` | Codex lead lane for that lab | Codex | 2026-11-29 | no |

### Plan / review / spec / docs

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `plan/codex-sublead-2026-11-28` | Codex sub-lead plan draft | Cursor-C | 2026-11-28 | no |
| `plan/stage1-status-2026-11-28` | Stage 1 status draft lane | Cursor-C | 2026-11-28 | no |
| `review/codex-batch1-2026-11-28` | Codex batch-1 review | Cursor-C | 2026-11-28 | no |
| `spec/wf-sublead-pyramid-2026-11-28` | Sub-lead pyramid spec draft | Cursor-C | 2026-11-28 | no |
| `spec/wf-sublead-pyramid-2026-11-28-b` | Second pass of that spec | Cursor-C | 2026-11-28 | no |
| `docs/master-directory-2026-11-28` | Prior master-directory map lane | Cursor-C | 2026-11-28 | no |

### Research (`research/*`)

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `research/composer-lang-core-2026-11-28` | Draft: C vs C++ vs Rust (Composer) | Cursor-C | 2026-11-28 | no |
| `research/grok45-lang-core-2026-11-28` | Draft: same topic (Grok 4.5) | Cursor-C | 2026-11-28 | no |
| `research/grok47-lang-core-2026-11-28` | Draft: same topic (Grok 4.7) | Cursor-C | 2026-11-28 | no |

### Bench, reference, other

| Branch | Holds | Who writes | Last commit | Protected |
| --- | --- | --- | --- | --- |
| `bench` | Bench harness + baseline measure | Prima | 2026-11-18 | no |
| `cursor/build` | Older Cursor-side tree | Mathias | 2026-11-16 | no |
| `reference/lib-build` | Large snapshot of old lib-build work | Mathias | 2026-11-18 | no |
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
| `docs/plan/repack-2026-11-29/` | Stage 1 repack and ops kit (this pack) |
| `docs/quality/` | Catch log |
| `docs/review/` | Director words, checks, fire-sale notes |
| `docs/journal/` | Dated decision notes |
| `docs/spec/` | Governing specs and AGENTS |
| `docs/usage/` | Weekly usage write-ups |
| `docs/design/` | Design drafts and stage plans |
| `docs/benchmarks/` | Cheap-researcher and lang-core scores |
| `docs/master/` | Long/short master docs |
| `docs/research/` | Research notes kept on build |
| `docs/lessons/` | Lesson write-ups |
| `docs/trial/` | Trial notes |
| `docs/guide/` | Guides |
| `docs/reference/` | Reference notes |

`reports/`, `labs/`, and `pages/` are **not** on `prima/build`.

### New docs on `prima/build` since `978bc1a`

From `git diff --stat 978bc1a origin/prima/build` (map time):

- `docs/MASTER-DIRECTORY.md` (this file)
- `docs/benchmarks/2026-11-28-cheap-researcher-RECORD.md`
- `docs/benchmarks/2026-11-28-cheap-researcher-SCORES.md`
- `docs/benchmarks/2026-11-28-lang-core-REFINED.md`
- `docs/plan/CODEX-SUBLEAD-FRAME-0701-LAB-0408.md`
- `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md`
- `docs/plan/STAGE-PAGE-SPACES-FRAME.md`
- `docs/plan/STAGE1-STATUS-AND-SUBLEAD-2026-11-28.md`
- `docs/plan/SUB-LEADS.md` (edited)
- `docs/plan/WF-SUBLEAD-BUILD-FRAME.md`
- `docs/plan/WORK-PAGE-2026-11-29.md`
- `docs/plan/WORKER-ROSTER.md`
- `docs/plan/queues/CODEX-QUEUE.md` (edited)
- `docs/quality/CATCH-LOG.md` (edited)
- `docs/review/BATCH1-CODEX-CHECK-2026-11-28.md`
- `docs/spec/STAGE-PAGE-SPACES-NOTES.md`
- `docs/spec/STAGE-PAGE-SPACES-RETURN.md`
- `docs/spec/STAGE-PAGE-SPACES.md`
- `docs/spec/WF-SUBLEAD-PYRAMID.md`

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
| Where is the current day's work page? | `prima/build` → `docs/plan/WORK-PAGE-2026-11-29b.md`. Prior packs: `docs/plan/WORK-PAGE-2026-11-29.md`. |
| Where is the builder roster? | `prima/build` → `docs/plan/WORKER-ROSTER.md`. |
| Where is the Nov 30 lab page? | `prima/build` → `docs/plan/WORK-PAGE-2026-11-30.md`. |
| Where is the current Hemi Wars game design? | `prima/build` → `docs/plan/hemi-wars-design-2026-11-30.html`. Short note: `docs/plan/hemi-wars-design-2026-11-30.md`. The Pong model brief is `docs/plan/WORKSHOP-MODEL-PONG-BRIEF.md`. The Dec 3 live-trial record (not seated) is `docs/plan/HEMI-WARS-TRIAL-FINDINGS-2026-12-03.md`. |
| Where are lab queues and prompts? | `prima/build` → `docs/plan/queues/`. |
| Where is the catch log? | `prima/build` → `docs/quality/CATCH-LOG.md`. |
| Where are kernel / axiom docs? | `prima/build` → `kernel/` and `docs/spec/Axioms.md`. |
| Where is the live wf tool code? | Branch `returns` (`src/`, `tests/`). Older line: `workflow`. Accepted 0423.05.03 helpers: `pass/90.50.10.0423.05.03`. P1 withdraw-with-why candidate (not yet promoted): `cloud/wf-withdraw-why-2026-11-29` at `b382c7c5`. |
| Where are published packs? | Branch `packs` → `pages/`. |
| Where is the 0701 lab_0408 tree? | Branches `codex/0701-lab-0408/*`. |
| Where do weekly metrics live? | In a Google Sheet outside GitHub (no link here). A short usage note is also in `docs/usage/` on `prima/build`. |

---

## 5. Odd things found

For Prima to decide. Not fixed here.

1. **Protected branches missing on origin:** `main`, `workshop`, `Observer`, `prima/assignments`, `sof/gm-kit` are named protected, but `git ls-remote` shows none of them. Only `claude` from that set exists.
2. **Remote HEAD is `claude`**, an old 2026-11-11 notes branch, not `prima/build` or `returns`.
3. **`pass/*` branches look leftover.** `pass/90.50.10.0419.05.02` is behind `returns`. The 0416 and 0423 pass tips are not ancestors of current `returns` (diverged).
4. **`workflow` vs `returns`:** two live-looking wf trees. `returns` is current; `workflow` stopped 2026-11-18.
5. **`cursor/build`:** older Cursor split (2026-11-16); layout differs from `prima/build`.
6. **`reference/lib-build`:** huge tree (~36k files). Commit says a token file was removed; treat as archive only.
7. **Author name `t`:** short git author on some pack/close commits; unclear who.
8. **Open PR ref:** `refs/pull/1/*` exists on origin (same tip family as older cloud/test); not a branch map entry.
9. **NEW 2026-11-29: older cloud scratch heads are gone.** Prior map had `cloud/design`, `cloud/pack`, `cloud/pack-probe`, `cloud/test`. They are not in today's `git ls-remote --heads origin`. `cleanup/cloud-salvage-2026-11-28` likely took them.
10. **NEW 2026-11-29: many short-lived plan/spec/codex heads.** `plan/*`, `spec/*`, `review/*`, `docs/master-directory-*`, `codex/0701-lab-0408/*`, `cloud/stage-page-spaces`, `cloud/wf-why-first` are candidate or lab lanes, not live kit.
11. **NEW 2026-11-29: 0426 still missing from Stage 1 PAGES.csv** while logs and a held pack exist (status doc L34, L63).
12. **NEW after P5 check:** pack and check lanes `cloud/stage1-repack-kit-2026-11-29`, `cloud/stage2-spec-kit-2026-11-29`, `cloud/check-p5-2026-11-29`, `cloud/check-p4-2026-11-29` are on origin. `packs` and `returns` moved again on Nov 29.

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

Generation date: **2026-11-29** (refreshed after P5 check).
Mapped from `prima/build` SHA: **`24a8485b7dee15feb5b07c0fe7e5dfbd555a36bc`**.
Head count at this refresh: **36**.
