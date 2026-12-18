# Gate record (Director t1007u)

**Ruling:** Multiple logs are fine. Gate keeps its own record, separate from the page/pass log. The gate’s official state is **one append-only log**. Pack/worker/meta folders are rebuildable views, not a second source of truth.

## Where the gate log lives

| Path | Role |
| --- | --- |
| `.ws/gate/events.jsonl` | **Official** append-only gate log (SoT) |
| `.ws/gate/packs/*.json` | Rebuildable pack views |
| `.ws/gate/workers/*.json` | Rebuildable worker views |
| `.ws/gate/meta.json` | Rebuildable counters (`next_event`, `next_qid`, project name) |
| `workers/<id>/assignment/<pack>/` | Builder working copies (PACK/RETURN files from `packs pull`); not control-plane SoT |
| `pages/<addr>/log.jsonl` | Workshop page/pass log (separate record; WS-D6 spirit: not a competing Worldcraft work list) |

## Event format

One JSON object per line:

```json
{"n":1,"unix":1734300000,"kind":"worker.register","actor":"codex-prime","body":{...}}
```

- `n` — monotonic from 1  
- `unix` — event time (also used when rebuilding stamps)  
- `kind` — e.g. `worker.register`, `pack.create`, `pack.issue`, `pack.pull`, `pack.question`, `pack.answer`, `pack.pause`, `pack.resume`, `pack.reject`, `return.submit`, `check.assign`, `check.submit`  
- `body` — full delta needed to rebuild that step (capabilities, items, return body, etc.)

## How views rebuild

```sh
ws gate rebuild --json
```

1. Deletes `.ws/gate/packs/`, `.ws/gate/workers/`, and `.ws/gate/meta.json`  
2. Replays `events.jsonl` in order into memory  
3. Writes pack/worker/meta views again  

`ws gate verify --json` checks event sequence **and** that in-memory views match a fresh replay of the log.

## Relation to the page/pass log

- Gate and page/pass are **two records**. Gate does not write page log entries; the page engine does not read `.ws/gate/`.  
- Official *Workshop* pass state stays in `pages/.../log.jsonl`.  
- Official *Worldcraft Stage 0.5* control state stays in `.ws/gate/events.jsonl`.  
- Do not mirror page claims into the gate or show gate packs on `board` as a second work list.

**Platform (t1006u):** Linux + plain `sh`. Windows not required.
