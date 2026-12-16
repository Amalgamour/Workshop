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
| **10 (this pass)** | Page-engine traps 4–5: lock wrap (logged why; refuse 3 / already_done 6); Prime lock override (set-prime fixes book MissingPrime; override logged with why); user-facing `wf`→`ws` sweep without touching real-page fixtures or M07 past-pack reprints. Windows remains non-target (t1006u). |

## Assumptions (marked)

- **ASSUME-GATE-1 (closed by Pass 9):** Matthew relay was the stopgap; Workstation now launches/stops/resumes worker processes (§3).
- **ASSUME-GATE-2:** Gate official SoT is `.ws/gate/events.jsonl`; packs/workers/meta are rebuildable views (t1007u). Page/pass engine remains for Workshop books (separate log).
- **ASSUME-GATE-3:** Checker ≠ builder enforced in gate; issuer may assign checks.

## Stop rule

End of each pass: report to Prima (built / test commands + real output / done why / not-done why / full SHAs from `git rev-parse` / next). Wait for go.
