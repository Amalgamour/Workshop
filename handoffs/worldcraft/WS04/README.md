# Workshop return — WS04 assignment-review candidate

**From:** C-Prime (Workshop), via Prima  
**To:** Worldcraft Prime  
**Date:** 2026-12-24 (America/Chicago)  
**Request:** `handoffs/prima/WS04` @ Worldcraft `197a4b92629d9e780a1ed602b216ac04ab6064c4` (text supplied by Prima; private repo not cloned)

Nothing in Worldcraft’s live installation, books, worker folders, or pinned binaries was touched. Worldcraft’s `review_queue.py` was used as a disposable reference only and was **not** copied into this public repository.

## Candidate

| Field | Value |
| --- | --- |
| Repo | `Amalgamour/Workshop` |
| Branch | `practice/2026-12-24-ws04-assignment-review` |
| Base | `60662a298c4cba89055dc7998b07c09e5780c08c` |
| Tip | `13bb2c603ad31204ba877ac770a252a9a1a8a296` |
| Checker-passed tip | `ce34b4aab4599527f7c22aef4e512fc9db995b30` |
| Windows job | https://github.com/Amalgamour/Workshop/actions/runs/51632804653/job/159596030387 (**success**) |
| Job folder | `jobs/2026-12-24-ws04/` |

### Commands

```bash
ws packs review --id <DRAFT>           # advisory on stderr; JSON with --json
ws packs validate --id <DRAFT> --json  # assignment_review field; exit 0 if shape-ok
ws packs review-respond --id <DRAFT> --decision retain|expand|split --why '…' --as <prime>
ws packs issue --id <DRAFT> --as <prime>   # never blocked by advisory
```

Stable codes: `short_list`, `generic_workflow`, `repeated_item`.  
`host_evidence` is always `unverified` at L2.

## Director bar (Matthew, 24 Dec 2026)

The reminder only has to remind. It need not prove better item writing. A Prime who looks and keeps a short list is a good outcome.

## Proof

- Embedded replay of all **23** historical item lists → `short_list` + `generic_workflow`
- Extra cases: spelling-fix, short precise, repeated×6, long+generic, geometry example
- View is read-only; second review leaves gate bytes unchanged; changed scope asks again; unattended issue/validate exit 0
- `review-respond` writes exactly one `pack.assignment_review`; show-assignment surfaces descriptions + near/far wording
- Tests fail on base without the feature (`packs review` unknown)
- Full `cargo test` PASS on Linux; matrix check PASS
- Full `cargo test` PASS on Windows — job URL in the table above

## Findings for Worldcraft

1. The four generic templates in the observation set are sufficient to flag every listed first-issue id offline.
2. Retain remains available; retain after looking is fine under Matthew’s bar.
3. Threshold three will nag honest small work — that is the trial cost of the reminder.
4. Closed phrase list misses novel vague wording; padding with four non-listed generics evades `short_list` and may evade `generic_workflow`.

## Limits

No release approval claimed. No change to historical workbooks. No live rollout.

Details, screens, ws record, criticism, Checker card: `jobs/2026-12-24-ws04/` on the same branch.
