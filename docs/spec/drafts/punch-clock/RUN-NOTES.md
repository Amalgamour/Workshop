# Punch clock run notes, 90.50.10.0427.05.01

The service is `workshop-signin` from `cargo build --locked -p workshop-signin`.
It listens on loopback only. A non-loopback `--listen` exits 2 and does not open a socket.

## Commands

```
workshop-signin start --db clock.sqlite --wf-run <run-folder> --listen 127.0.0.1:7427
workshop-signin status --listen 127.0.0.1:7427
workshop-signin export --listen 127.0.0.1:7427 --page 90.50.10.0427 --pass 01
workshop-signin stop --listen 127.0.0.1:7427
```

Sign-in, register, start, and stop are JSON posts to the same listener:

```
POST /v1/sign-in     {"request_id":"...","slot":"..."}
POST /v1/sign-out    {"request_id":"...","slot":"..."}
POST /v1/register    {"request_id":"...","slot":"...","page":"90.50.10.0427","pass":"01","pack_hash":"...","branch":"...","start":"..."}
POST /v1/start       {"request_id":"...","slot":"...","page":"90.50.10.0427","pass":"01"}
POST /v1/stop        {"request_id":"...","slot":"...","page":"90.50.10.0427","pass":"01"}
```

The same request id and the same fields return the original event. A different payload for that id is refused. A working slot must stop before sign-out.

## Windows checks

Host is Windows. `cargo test --locked -p workshop-signin` exited 0: 3 unit tests and 4 drills. `cargo build --locked -p workshop-signin` exited 0. No failure names.

Linux was not run. `wsl.exe` has no installed distribution, so there was no Linux cargo to run.

## Walkthrough

Times below are UTC. 19:47 UTC on 8 Dec 2026 is 1:47 PM CST.

One process showed three slots at once: Grok-3 on clock, working; Grok-4 on clock, standby; Grok-5 off clock. The pass stayed open. Return evidence was log entry 18. Checker accepted and close were none, so done was no. The export was JSON Lines with one work row, return entry 18, and no machine path.

## Push drill

A throwaway run folder copied the 0427 page log. wf recorded one return, then the push was rejected because the push URL was not a git repository. wf printed that the return was recorded locally, the push failed 3 times, and nothing was forced. The recovery push of that same branch exited 0. The log still had one return: seq 18, actor Grok-3, commit `aca79b04d7ac90ffcf5efc0e3a8cbc9744c3df2d`, branch `grok3/0427-local-clock-2026-12-08`, file `.workshop/returns/90.50.10.0427.05.01.md`. wf then wrote the lock release at seq 20, actor Grok-3, face 05, lockout 17. The live run folder stayed at 16 log lines during this drill.

The packed test `rejected_push_recovers_one_return_and_keeps_the_release` repeats the reject, the recovery, one return line, and the release record.

## Choices

SQLite uses `rusqlite` with the bundled library, as the design proposed. HTTP uses the workspace Axum, Tokio, serde, and serde_json. Clock events are insert-only. The slot row is the current projection and changes in the same transaction. Done is yes only when the wf close outcome is `passed`.
