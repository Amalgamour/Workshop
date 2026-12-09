# Builder transcript — wf `Next:` lines followed (no extra Prima prompts)

| Step | wf said `Next:` | Command actually run | Actor |
| --- | --- | --- | --- |
| Prime draft | `wf pack 90.50.10.0498 3 --as Prima` | after `wf draft … --as Prima` | Prima (proxy) |
| Prime pack | (job box) `wf claim …` **after** issue/publish | `wf issue 90.50.10.0498 3 --as Prima` then `wf publish-pack …` (push with normal git) | Prima |
| Issue handoff | `wf claim 90.50.10.0498 3 --as <name>` | Builder ran `seqaddr validate 90.50.10.0498` **before** this claim (MVP §4.1) | Cursor-Builder-1 |
| Pre-claim lock | `wf try-out 90.50.10.0498 before work` | `wf lockout 90.50.10.0498 05 --reason build --as Cursor-Builder-1` then `wf try-out` (implicit via lock) then `wf claim 90.50.10.0498 3 --as Cursor-Builder-1` | Cursor-Builder-1 |
| After claim | board: `wf return 90.50.10.0498 3` | build docs on `pass/90.50.10.0498.05.03`, push, then `wf return` (first intentional refusal, then fixed return) | Cursor-Builder-1 |

Pack hash referenced throughout: `80e6e01748894b2282eaed8c723f59705e98c026e72fdf7c7012cc8743dbd82c` (log entry **66**).