# WS04 acceptance map

| Acceptance item | Mapping | Status |
| --- | --- | --- |
| Replay all 23 historical item lists offline | `tests/ws04_assignment_review.rs::ws04_replay_23_historical_item_lists` (embedded wording; no private Worldcraft files) | **Built** — PASS |
| One-file spelling fix | `ws04_extra_cases` (short precise; may flag short_list; issue exit 0) | **Built** — PASS |
| Short well-defined task | `ws04_extra_cases` | **Built** — PASS |
| Repeated six-item list | `ws04_extra_cases` → `repeated_item` | **Built** — PASS |
| Long list including generic steps | `ws04_extra_cases` → `generic_workflow` | **Built** — PASS |
| Concrete geometry example | `ws04_extra_cases` + live book `GEOM-01` | **Built** — PASS |
| Short precise may remind and still issue | `ws04_unattended_never_blocked` + job book issue of `L100-DEMO` | **Built** — PASS |
| Fresh inspection leaves events/hashes/assignments unchanged | `ws04_view_is_read_only` + job book `08-view-diff.txt` empty | **Built** — PASS |
| Revised scope triggers fresh review | `ws04_changed_scope_asks_again` | **Built** — PASS |
| Missing host evidence stays unverified | `ws04_host_evidence_stays_unverified`; advisory `host_evidence=unverified` | **Built** — PASS |
| Unattended callers never blocked | `ws04_unattended_never_blocked` | **Built** — PASS |
| CLI actionable wording | `packs review` stderr + JSON items/objective | **Built** |
| TUI actionable wording | `show assignment` shows descriptions + advisory | **Built** (also reports prior `text` vs `description` blank-item bug; description preferred) |
| JSON stable codes separate from assignment state | `codes` / `triggered` under `assignment_review` | **Built** |
| Explicit respond linked to id/revision/hash | `pack.assignment_review` event | **Built** |
| Never rewrite old events / infer approval from viewing | view path appends nothing | **Built** |
| Tests fail without feature | old tip + test only → unknown `packs review` | **Shown** — see `test-results/fail-without-feature.log` |
| Full `cargo test` Linux | `test-results/full-cargo-test.log` | **PASS** (clean env) |
| Full `cargo test` Windows | `workstation-os.yml` | **Not proven here** — Prima must start workflow on branch (dispatch available; agent could not confirm a green Windows job in this turn) |
| Native stages / dependency tracking / conditional completion rules | Follow-up design per card | **Not done** — out of scope |
| Live Worldcraft rollout | Not requested | **Not done** |
