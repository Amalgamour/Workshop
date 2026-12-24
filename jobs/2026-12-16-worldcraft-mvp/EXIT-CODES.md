# Exit codes (page engine + gate)

One table for both surfaces. Pass 3 (Director go after Pass 2).

| Code | Name | Meaning | Examples |
| --- | --- | --- | --- |
| **0** | Ok | Success | check pass; pack issue; workers list |
| **1** | Error | Unexpected / I/O / internal | cannot read file; git failed unexpectedly |
| **2** | NotFound | Missing entity | pack not found; question not found; no page |
| **3** | Refused | Policy denial (not idempotent) | builder checks own work; lockout first; failed check stands; paused pack |
| **4** | Invalid | Bad args / shape | missing `--as`; bad disposition; bad outcome |
| **5** | CheckFail | Check ran and failed | page `check` fail; gate `checks submit --outcome fail` |
| **6** | AlreadyDone | Idempotent retry / already in that state | already claimed; already issued; already passed check; worker already registered; pack already exists; question already answered |
| **7** | Busy | Another command holds this project | overlapping `projects pause` / `workers message` / `projects status`; run the command again |

**Rule of thumb:** If repeating the command should be a no-op or “you already did that,” use **6**. If the actor is not allowed to do it, use **3**. If another command is using this project, use **7** and run it again.

Gate JSON includes `"exit_code"` and `"code"` (`ok` / `error` / `not_found` / `refused` / `invalid` / `check_fail` / `already_done` / `busy`).
