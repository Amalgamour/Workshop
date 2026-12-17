# BUILD-PLAN — Worldcraft Stage 0.5 on Workstation

**Lead:** Cursor (sub-prime) · **Branch:** `work/cursor` · **Approved:** Matthew 3:13 PM CST Dec 15 (t1004u/t1005u)  
**Competency job:** solid and repeatable; no time pressure. Report to Prima after each pass and wait.

## Core designs to check against

| Design | Pin |
| --- | --- |
| Index | `prima/recovery` @ `853339327ea6f4ed3030bced52b8d1b403e0315a` `docs/design/cores/INDEX.md` |
| Workstation merged draft 02 | `work/cursor` @ `3e31c717233bc8a6657f812fe4a319e12700f0ba` `jobs/2026-12-15-ws-design-merge/` (9 conflict rulings final) |
| MVP plan | `prima/recovery` @ `853339327ea6f4ed3030bced52b8d1b403e0315a` `docs/plans/PLAN-ws-local-loop-mvp.md` |
| Requirements | `work/cursor` @ `c5a64569a976d1d7b6b221e0d5c88cb3001d774f` `jobs/2026-12-16-worldcraft-mvp/CODEX-REQUIREMENTS.md` |

## Director decisions (standing)

- Tomorrow: Workstation is the **record and the gate**. Matthew relays prompts (stopgap).
- Section 3 launch/stop/resume of worker *processes* is a **later pass**, not dropped.
- Name `workstation`, short `ws`. Packs are whole chunks. Pull = pack + empty RETURN form. JSON + guided TUI.

## Use-test traps (fresh Prime @ `workstation` `36b6addb`) — ranked for tomorrow

| Rank | Trap | Pass action |
| --- | --- | --- |
| **1 (must)** | `check` always exits 0; pass/fail must be in exit code + JSON | Pass 2: page `check` exits **5** on fail; gate `checks submit --outcome fail` exits **5**; JSON carries `verdict`/`outcome`; **failed check stands** until new return (gate acceptance) |
| **2 (must)** | UTF-8 BOM / CRLF refused as “control characters” | Pass 2: `--file` strips **one leading** BOM then CRLF→LF; interior BOM still refused |
| **3** | Windows CI / cmd `grep` (historical) | **Director t1006u:** Worldcraft target is **Linux + plain sh**; Windows not required. Ubuntu CI must be green; windows-latest optional/non-blocking. |
| **0423 merge** | GHA showed `does not merge cleanly` instead of prefix refusal | **Root cause:** clean CI images have no `user.name`/`user.email`; `git merge` that needs a merge commit fails with "Committer identity unknown", mapped to merge refusal and **hiding** the published-log prefix check. **Fix:** `git_as(who, …)` for merge/commit on `return --push`. lab_0423 + page_0423 restored to full strength; run in ubuntu CI (no skip). |
| **4 (soon)** | Locks typed by hand | Pass 3+: wrap lockout/release inside write commands where safe; gate path has no page locks |
| **5 (doc / later)** | Prime lock override “book Prime is missing”; `set-prime` does not fix | Document: only Director override for now; investigate book prime pin in Pass 3 |
| **6 (doc)** | Grant `.` ≠ whole repo; need `src/`-style dirs | Document in README-PRIME / handoff; acceptance uses `--grant src/` |
| **7 (cleanup)** | Printed text still says `wf` | Pass 2+: replace user-facing `wf` strings as touched; gate help says workstation |
| **8 (keep + document)** | One open pass/page; no auto-merge; address `10.20.30.1201` last digits 01–98 | Keep for page engine; gate packs are multi-step without that limit. Document vs Codex §4–7 |

## Pass 2 (this pass) — Stage 0.5 acceptance green

**Build first:** one acceptance test (`tests/stage05_gate_acceptance.rs`) + gate CLI under `.ws/gate/` (workers, packs, returns, checks, events, handoff) with `--json` and exit codes 0/1/2/3/4/5.

**Trial covered:** Prime init → register grok-01/claude-01 → create/issue pack → pull (+ empty RETURN sized to w01..wNN) → question → answer → pause/resume → return → check fail (exit 5) → reject → re-issue → return → check pass → restart/handoff recovery → **delete pack/worker/meta views, `gate rebuild`, same state**.

**Done when:** test passes **twice** from clean folders; **ubuntu** CI green (Director t1006u: Linux/sh; Windows not required).

**Scripts:** `scripts/stage05_acceptance.py` removed — Rust test `tests/stage05_gate_acceptance.rs` is the sole acceptance driver (Workshop builds in Rust; no Python helper).

## Independent page-engine findings (@ `workstation` `36b6addb`) — ranked into passes

Input for plan only (Prima). Finish Pass 2 first; **do not start Pass 3 until go.**

| Rank | Finding | Where | Pass |
| --- | --- | --- | --- |
| **1 (must)** | After FAILED check, same checker can file PASS; close shows pass. Failed check must stand until new return/revision | Page engine + **gate** | **Pass 2 (gate now)**; Pass 3 (page engine) |
| **2** | `already done` (idempotent retry) and `refused` both exit 1 — need distinct codes | Page engine (gate: keep/extend stable 0–5) | Pass 3 |
| **3** | Ask/answer print nothing; retry writes a duplicate — must print a result and be idempotent | Page engine questions | Pass 4 |
| **4** | Generated return form should start with Did / Blocked / Need | Page + gate empty RETURN | Pass 5 |
| **5** | Relay card (builder-prompt) still says `wf`; should say `ws` and name the project’s own designs | Relay / prompts | Pass 3 (with `wf`→`ws` touch) |

## Pass 3+ (outline — detail after Pass 2 report)

Each pass: extend acceptance test first, then code. Never break earlier greens.

| Pass | Focus |
| --- | --- |
| **3 (done)** | Page-engine failed check stands until new return; exit codes 0–6 (see `EXIT-CODES.md`); relay card `ws` + project designs; worker registry/lifecycle states as data + events (Codex §3; no process launch). Acceptance asserts 6 vs 3 on gate + page. |
| **4 (done)** | Ask/answer print result + idempotent (retry → already_done=6, no duplicate); questions/messages + events since checkpoint (§6, §2). Log is SoT; views rebuildable (WS-D6). |
| **5 (done)** | Return form leads with Did/Blocked/Need (page + gate empty RETURN); assignment field completeness (Codex §5); supersede; predecessor. M07: pack_hash pins the exact pack version; past packs keep pinned return template. |
| **6 (done)** | Knowledge records link (§8): compact nine-field records; link packs ↔ core designs; log SoT + rebuildable views (WS-D6). |
| **7 (done)** | Oversight/permissions/cost hooks (§10); Director (level 0) pause/resume project with why — refuse new assigns/claims/passes (exit 3) while paused; log SoT + rebuildable views (WS-D6). |
| **8 (done)** | Worktree layout per worker (§4): isolated `workers/<id>/` dirs; protected-paths (hash at assign, refuse silent change on return unless grant covers — never silent); cleanup archives under `.ws/gate/archive/` (never delete); return provenance in the log; START.md matches software vs instruction. ASSUME-GATE-WORKTREE-1: no git worktree add. |
| **9 (done)** | Process launch/stop/resume (§3): real OS processes; state in the gate log; views rebuildable (WS-D6); idempotent exit 3/6; survive `ws` restart; refuse launch/resume while Director-paused. Linux/sh target (t1006u). |
| **10 (done)** | Page-engine traps 4–5: lock wrap (logged why; refuse 3 / already_done 6); Prime lock override (set-prime fixes book MissingPrime; override logged with why); user-facing `wf`→`ws` sweep without touching real-page fixtures or M07 past-pack reprints. Windows remains non-target (t1006u). |

## After Pass 10 — Codex re-test continues (t1003u)

Pass 10 closed the **planned Stage 0.5 pass outline**. It did **not** close the job. Prima re-tested tip `70c050676baabe084e327363dda8605400f5f0ee` against every Codex requirement in sections 1–10 (**174** rows @ `CODEX-REQUIREMENTS.md` pin `c5a64569a976d1d7b6b221e0d5c88cb3001d774f`): **116 built / 43 partly / 15 not**. Under **t1003u** none may be dropped. Open inventory = **58** (43 + 15). Bugs below are defects in already-touched surfaces and may also close some partly-built rows; each pass report counts how many of the 58 remain.

**Rules (standing):** core designs checked; WS-D6 log is official state, views rebuildable; Linux + plain sh (t1006u); real tests that fail if the feature is removed; no skips / `#[ignore]` / `continue-on-error` / loosened assertions; stage by path; push only `work/cursor`; no force push; never merge PR #72; never print a token. Report after each pass and **wait for go**.

### Open inventory (Prima handoff re-test)

**Bugs → Pass 11 (fix first):**

| Bug | Codex touch | Required behavior |
| --- | --- | --- |
| `packs inspect --id NOPE --json` | gate exit/JSON | exit **2**, `ok:false` (not ok:true + error body / exit 0). Sweep **every** gate command for the same pattern. |
| `returns submit` twice | idempotency | first 0; retry **6**, no duplicate return. |
| Script exits at once → still Running | 2.33, 3.9, 3.16, 9.12 | record `worker.exit` with exit code; state follows (not Running when `process_alive` is false). |
| `WS_WORKER_ROOT` relative | layout | make **absolute** (process cwd is already the worker folder). |
| Guided `ws` / `ws session` after `ws init` | session | must work in a fresh book (today: Pack not found `pack.tg.json`, exit 2). |
| Page engine leftovers | page + M07 | sealed pack prompt still `wf claim`/`wf return` → `ws`; `elevate` retry must not duplicate question; second claim by other worker → **3** (not 6); refused returns → **3** (not 1); plain `ws init` book: Prime can override stale lock (book Prime missing path); **keep M07 past-pack reprints + fixtures byte-exact**. |

~~**Not built after Pass 18 (2):** 3.13 usage information per worker/provider; 10.16 paid API usage limit. (**Pass 17b** will close 3.13 + 10.9 + 10.16 after Director rulings.)~~ → Pass 17b: 3.13 usage **hook built** (provider deferred); 10.16 **deferred by Director ruling Dec 16**.

~~**Partly built after Pass 18 (1), grouped:** cost is counts only (10.9) — waits for Pass 17b paid-cost ruling. Director TUI already shows count-only + `not yet ruled` for usage/paid cost.~~ → Pass 17b: 10.9 **cost ledger built**; TUI markers = Director Dec 16 wording.

**Closed by Pass 12 (6 → built):** 2.4 `workers capabilities`; 2.8 `packs validate`; 2.14 + 10.5 `workers pause --why`; 2.21 `blockers list`; 5.22 pack `versions`/`history`.

**Closed by Pass 13 (9 → built):** 1.5 / 2.12 / 6.2 launch hands prompt+pack (env, argv, PROMPT.md); 3.14 resume continues same `session_id` (`WS_MODE=resume`); 3.4 / 3.10 / 3.15 lifecycle events drive Assigned/Starting/Waiting/Running (not only set-state); 5.25 supersede inbox + `worker.notice`; 6.9 answer wake inbox + `worker.wake`.

**Closed by Pass 14 (8 → built):** 9.15 refuse Did with every item `done:false`; 7.3–7.5 + 9.9 git-check `starting_commit`/`returning_commit`/`files_changed`; 7.26 JSON-only return (`.txt` → exit 4); 7.14 `performance` field on Did/empty form; 2.32 collected evidence dir + process stdout/stderr on return.submit.

**Closed by Pass 15 (3 → built):** 1.3 `packs accept` / `packs integrate`; 7.21 Accepted/Integrated states (never auto on return); 9.2 `accepted_baseline` on project status + handoff (rebuilds from log).

**Closed by Pass 16 (8 → built):** 4.2–4.5 + 4.10 + 10.17 live cross-worker isolation (pull fence + files_changed) and sparse-checkout acceptance without worktrees; 5.10 `file-permissions` as may-touch; 1.4 roles via capabilities + Prime-only create/issue.

**Closed by Pass 17 (9 → built):** 6.7 escalate; 9.3 objective; 9.8 decision record; 10.8 revoke; 10.10 approval step; 10.11 max-workers counts running; 10.13 auto-retries; 10.14 recursive worker creation; 10.15 resource (`max_events`).

**Closed by Pass 18 (4 → built):** 10.1–10.4 Director guided-TUI views (`director` / `show projects|workers|assignment|questions|returns|decisions`) reading the gate Store. ~~usage/paid cost show counts + `not yet ruled`.~~ → Pass 17b markers.

**Closed by Pass 17b (2 built + 1 ruled-deferred):** 3.13 usage hook; 10.9 cost ledger; 10.16 deferred by Director ruling Dec 16 (no paid limit; never refuse on cost).

### Pass 19 recount (tip `95439b13` × `CODEX-REQUIREMENTS.md` @ `c5a64569`)

Open count **is 11** (= 58 − 47 closed by Passes 12–18). Prima’s Pass 11 handoff named **50** IDs in prose (15 not + 35 partly) but claimed **43** partly → **8 partly rows were never listed by number**. Those 8 stayed in the remaining arithmetic through Pass 18. Recount binds them to CODEX § bullet / field order (IDs that do not collide with closed or 17b sets):

| # | ID | Exists | Missing |
| --- | --- | --- | --- |
| 1 | **3.13** | ~~Manual/recorded usage hook deferred~~ → empty wired hook | ~~Provider usage — Pass 17b~~ → **hook built**; provider usage **deferred by Director ruling Dec 16** |
| 2 | **10.9** | ~~Cost counts + TUI `not yet ruled`~~ → cost ledger in gate log | ~~Cost beyond counts~~ → **built** (hand + worker_report; status/TUI totals) |
| 3 | **10.16** | ~~Limit slot deferred~~ | **deferred by Director ruling Dec 16** (no paid limit; never refuse on cost; not closed) |
| 4 | **10.6** | CLI `projects pause/resume --why` | Guided TUI pause/resume entire project |
| 5 | **10.7** | CLI `packs set-priority` | Guided TUI change pack priority |
| 6 | **10.12** | `set-limits --max-failed-attempts` + refuse in `checks assign` | Pass-suite proof + Director surface of the limit |
| 7 | **10.18** | Launch sets `WS_*` | Credential/env protection: worker process must not inherit parent secrets |
| 8 | **3.18** | `needs_human` register flag / field | Live: set on Waiting for input; clear on answer; show on status + TUI |
| 9 | **5.12** | `reason` stored on pack create | `packs validate` requires non-empty reason |
| 10 | **7.6** | `explanation` on empty RETURN form | Did submit requires non-empty explanation |
| 11 | **7.7** | `why_approach` on empty RETURN form | Did submit requires non-empty why_approach |

**Closed by Pass 19 (8 → built):** 10.6 TUI `pause/resume project`; 10.7 TUI `priority`; 10.12 `max_failed_attempts` refuse proof + Director limits line; 10.18 launch `env_clear` credential scrub; 3.18 `needs_human` on Waiting / clear on answer + TUI; 5.12 validate requires reason; 7.6/7.7 Did requires explanation + why_approach.

~~**Remaining after Pass 19 (3):** 3.13, 10.9, 10.16 — Pass 17b only.~~ → Pass 17b (Director Dec 16): 3.13 hook built (provider deferred); 10.9 cost ledger built; 10.16 deferred (no paid limit; never refuse on cost). **0 of 58 open as unbuilt**; 10.16 stays named as ruled-deferred.

Exact wording: `CODEX-REQUIREMENTS.md` @ `c5a64569a976d1d7b6b221e0d5c88cb3001d774f`.

### Pass 11+ (staged: bugs → small/solid → grow)

Each pass: acceptance/tests first, then code; never break earlier greens; report remaining count of the 58.

| Pass | Focus | Closes (target) | Notes |
| --- | --- | --- | --- |
| **11 (done)** | Gate JSON/exit honesty; return submit idempotent 6; `worker.exit` + state follow process death; absolute `WS_WORKER_ROOT`; guided session in fresh `ws init` book; page-engine exit/prompt/override leftovers (M07/fixtures untouched; new packs templates **6** with `ws claim`/`ws return`). | Bug cluster; closes/moves 2.33, 3.9, 3.16, 9.12 toward built. | tip `31fd540…` |
| **12 (done)** | Small gate CLI holes: `blockers list` (2.21); `workers capabilities` (2.4); `packs validate` (2.8); `workers pause` (2.14, 10.5); pack version history list (5.22). Pin return-refusal asserts to `refused: return recorded` (page engine; not M07). | 2.4, 2.8, 2.14, 2.21, 5.22, 10.5 | tip `393cdda…` |
| **13 (done)** | Launch/resume content: pass prompt/pack into the process (1.5, 2.12, 6.2); resume continues rather than restarting the script (3.14); state fields driven by events not only hand-set (3.4, 3.10, 3.15); supersede notifies running worker (5.25); answer arrival can wake/queue the worker (6.9). | 1.5, 2.12, 3.4, 3.10, 3.14, 3.15, 5.25, 6.2, 6.9 | tip `6011ae0…` |
| **14 (done)** | Returns integrity: refuse empty all-`done:false` (9.15); git-check commits + changed files (7.3–7.5, 9.9); JSON return required, `.txt` → exit 4 (7.26); performance measurements field (7.14); fuller evidence/process output (2.32). | 2.32, 7.3, 7.4, 7.5, 7.14, 7.26, 9.9, 9.15 | tip `7274623…` |
| **15 (done)** | Accept / integrate / baseline: Prime `accept`/`integrate` command (1.3); Accepted/Integrated states reached (7.21); accepted baseline visible to a replacement Prime (9.2). | 1.3, 7.21, 9.2 | tip `181460b…` |
| **16 (done)** | Isolation enforcement: stop cross-worker folder writes in software (4.2–4.5, 4.10, 10.17); sparse-checkout acceptance; broaden `file-permissions` beyond protected-path grants only (5.10); roles more than labels where Codex requires (1.4). | 1.4, 4.2–4.5, 4.10, 5.10, 10.17 | tip `76634a5…` |
| **17 (done)** | Oversight hooks (CLI): escalate (6.7); objective + decisions (9.3, 9.8); approval (10.10); max-workers=running (10.11); revoke (10.8); auto-retries / recursive register / resource events (10.13–10.15). | 6.7, 9.3, 9.8, 10.8, 10.10, 10.11, 10.13, 10.14, 10.15 | tip `f395c96…` |
| **17b (done)** | Director rulings Dec 16 2026 8:46 AM CST: Q-USAGE empty wired hook (3.13); Q-PAID cost ledger in gate log, no paid limit (10.9 built; 10.16 deferred). Replace Pass 18 `not yet ruled` markers. | 3.13 (hook), 10.9 (ledger); 10.16 ruled-deferred | 10.16 not closed — deferred by ruling; no refuse-on-cost. |
| **18 (done)** | Director TUI views (10.1–10.4): active projects/workers; inspect assignments; read questions/returns; review decisions — on guided session; gate JSON/log remain SoT. | 10.1, 10.2, 10.3, 10.4 | tip `95439b1…`. ~~Usage/cost: counts + `not yet ruled` until 17b.~~ → Pass 17b markers. |
| **19 (done)** | Eight unnamed partly rows bound by recount: TUI project pause/resume (10.6); TUI set-priority (10.7); max_failed_attempts proof + surface (10.12); launch env credential scrub (10.18); needs_human live (3.18); validate reason (5.12); Did explanation + why_approach (7.6, 7.7). | 10.6, 10.7, 10.12, 10.18, 3.18, 5.12, 7.6, 7.7 | tip `bc12d42…` |
| **20 (done)** | Director-authorized defect fix (11:00 AM CST Dec 16): (1) false cross-worker refusals under concurrent peer activity — attribute via gate log + open assignment; (2) repeat `packs pull` preserves filled `RETURN.json` when pack_hash matches; (3) Pass 13 `launch_passes_prompt_and_pack_env` env.txt race — atomic temp+rename. Feature pause holds; no new Codex rows. | defect fix (4.2–4.4/4.10/5.10/10.17 stay built, stronger concurrent proof) | tip `cb72758…` |
| **20b (this pass)** | Fire-sale: close busy-coworker write gap — uncommitted write into an *active* peer's tree must refuse. Path-hash fence; allow only peer assignment/return/evidence prefixes. | strengthens 4.2/4.10/10.17 | tip pending |

### Pass 20 — Director defect fix (Matthew, 11:00 AM CST Dec 16) — redraft

~~Pass 16 peer fence treated any peer-tree fingerprint change as a cross-worker write.~~ → **Pass 20:** attribute via the gate log + open assignment: peer-authored events after `isolation_fence_n`, or a peer with Claimed/Running/Blocked as builder, count as **peer activity** (allowed); unattributed changes to an **idle** peer tree still refuse exit 3. Refusal text unchanged. ~~Pass 20 mid-work exempted the whole peer tree (busy-coworker gap).~~ → **Pass 20b:** path→hash fence; mid-work allows only assignment/return/evidence prefixes — writes into an active peer's `build/` refuse exit 3.

~~Repeat `packs pull` always rewrote empty RETURN.~~ → **Pass 20 choice: preserve** existing `RETURN.json` byte-identical when its `pack_hash` still matches the current pack (first pull still writes the template; re-issue bumps hash → fresh template). Why: safer than interactive confirm on a non-interactive gate CLI; filled work must not be wiped; M07 pin still holds after re-issue.

~~`launch_passes_prompt_and_pack_env` waited only until `env.txt` existed.~~ → **Pass 20:** worker script writes `env.txt.tmp` then `mv` into place so the waiter never reads a partial file. Assertions unchanged.

### Director rulings (Matthew, Dec 16 2026, 8:46 AM CST) — redraft

~~**Open questions (hooks first):** Q-USAGE / Q-PAID waited on Director.~~

| ID | Ruling | Matrix status |
| --- | --- | --- |
| **Q-USAGE (3.13)** | Leave an empty hook for now. Defined usage hook/interface records nothing yet; wired where usage would flow (worker status, limits, TUI). Status/TUI show **`not wired (Director ruling Dec 16)`** (not `not yet ruled`). Test proves hook exists and is called. | **hook built**; provider usage **deferred by Director ruling Dec 16** |
| **Q-PAID (10.9)** | Record costs only in the gate log (append-only, WS-D6). Hand or worker-report entries; status/TUI show totals. Test it. | **built** (cost ledger) |
| **Q-PAID (10.16)** | No limit enforcement. No code path refuses work on cost. | **deferred by Director ruling Dec 16**; no paid limit yet (not closed) |

## Assumptions (marked)

- **ASSUME-GATE-1 (closed by Pass 9):** Matthew relay was the stopgap; Workstation now launches/stops/resumes worker processes (§3). Pass 11 still must make guided `ws session` work in a plain `ws init` book.
- **ASSUME-GATE-2:** Gate official SoT is `.ws/gate/events.jsonl`; packs/workers/meta are rebuildable views (t1007u). Page/pass engine remains for Workshop books (separate log).
- **ASSUME-GATE-3:** Checker ≠ builder enforced in gate; issuer may assign checks.
- **ASSUME-GATE-WORKTREE-1 (standing):** no required `git worktree add`; directory isolation + optional worktrees (Pass 16).

## Stop rule

End of each pass: report to Prima (built / test commands + real output / done why / not-done why / full SHAs from `git rev-parse` / ubuntu CI URL + conclusion / **how many of the 58 open items remain** / next). Wait for go. Do **not** start Pass 11 until Prima says go.
