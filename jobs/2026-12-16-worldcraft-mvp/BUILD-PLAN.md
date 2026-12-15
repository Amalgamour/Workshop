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
| **1 (must)** | `check` always exits 0; pass/fail must be in exit code + JSON | Pass 2: page `check` exits **5** on fail; gate `checks submit --outcome fail` exits **5**; JSON carries `verdict`/`outcome` |
| **2 (must)** | UTF-8 BOM / CRLF refused as “control characters” | Pass 2: `--file` reads normalize BOM+CRLF→LF (`chars::normalize_file_text`) |
| **3 (must)** | Windows CI only ran guided walk; `grep` breaks under cmd | Pass 2: Stage 0.5 acceptance is a **Rust** `cargo test` (no grep) on **windows-latest** in `workstation-os.yml` |
| **4 (soon)** | Locks typed by hand | Pass 3+: wrap lockout/release inside write commands where safe; gate path has no page locks |
| **5 (doc / later)** | Prime lock override “book Prime is missing”; `set-prime` does not fix | Document: only Director override for now; investigate book prime pin in Pass 3 |
| **6 (doc)** | Grant `.` ≠ whole repo; need `src/`-style dirs | Document in README-PRIME / handoff; acceptance uses `--grant src/` |
| **7 (cleanup)** | Printed text still says `wf` | Pass 2+: replace user-facing `wf` strings as touched; gate help says workstation |
| **8 (keep + document)** | One open pass/page; no auto-merge; address `10.20.30.1201` last digits 01–98 | Keep for page engine; gate packs are multi-step without that limit. Document vs Codex §4–7 |

## Pass 2 (this pass) — Stage 0.5 acceptance green

**Build first:** one acceptance test (`tests/stage05_gate_acceptance.rs`) + gate CLI under `.ws/gate/` (workers, packs, returns, checks, events, handoff) with `--json` and exit codes 0/1/2/3/4/5.

**Trial covered:** Prime init → register grok-01/claude-01 → create/issue pack → pull (+ empty RETURN sized to w01..wNN) → question → answer → pause/resume → return → check fail (exit 5) → reject → re-issue → return → check pass → restart/handoff recovery.

**Done when:** test passes **twice** from clean folders; CI runs `cargo test` on ubuntu + windows.

## Pass 3+ (outline — detail after Pass 2 report)

Each pass: extend acceptance test first, then code. Never break earlier greens.

| Pass | Focus (CODEX §§) |
| --- | --- |
| 3 | Worker registry fields + lifecycle states (§3) as data; still no process launch |
| 4 | Assignment field completeness (§5); supersede; predecessor |
| 5 | Questions/messages + events since checkpoint (§6, §2) |
| 6 | Knowledge records link (§8) |
| 7 | Oversight/permissions/cost hooks (§10); Director pause project |
| 8 | Worktree layout per worker (§4) |
| 9 | Process launch/stop/resume (§3) when Director opens it |
| 10 | Page-engine traps 4–5 + `wf` string sweep; Windows page/pass loop in CI if still required |

## Assumptions (marked)

- **ASSUME-GATE-1:** Matthew relays prompts until §3 process control ships.
- **ASSUME-GATE-2:** Gate store under `.ws/gate/` is the Stage 0.5 record; page/pass engine remains for Workshop books.
- **ASSUME-GATE-3:** Checker ≠ builder enforced in gate; issuer may assign checks.

## Stop rule

End of each pass: report to Prima (built / test commands + real output / done why / not-done why / full SHAs from `git rev-parse` / next). Wait for go.
