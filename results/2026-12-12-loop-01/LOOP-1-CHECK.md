# LOOP-1 check (Checker)

**Verdict: PASS**

## SHAs used

| Ref | SHA |
|-----|-----|
| `origin/workstation` (checker + pack) | `3a7c43e807a08f4b46afb7a040c6d67564618218` |
| `origin/cursor/work-1` (Builder A return) | `57b5e6ed7952bf335592f24759450813d1f5df80` |

## Checker commands

From repo root, materialize inputs from the SHAs above then run `check.py` from workstation:

```bash
WORKSTATION_SHA=3a7c43e807a08f4b46afb7a040c6d67564618218
WORK1_SHA=57b5e6ed7952bf335592f24759450813d1f5df80

git show "$WORKSTATION_SHA":demo/workstation/templates/loop-01/pack.tg.json > /tmp/pack.tg.json
git show "$WORK1_SHA":demo/workstation/loop-worker/.ws/outbox/return.tg.json > /tmp/outbox-return.tg.json
git show "$WORK1_SHA":demo/workstation/loop-face05/90.50.10.1701/05.01/return.tg.json > /tmp/face05-return.tg.json

python3 <(git show "$WORKSTATION_SHA":docs/design/template-grammar/check.py) \
  --pack /tmp/pack.tg.json --return /tmp/outbox-return.tg.json

python3 <(git show "$WORKSTATION_SHA":docs/design/template-grammar/check.py) \
  --pack /tmp/pack.tg.json --return /tmp/face05-return.tg.json
```

### `check.py` stdout

```
OK
OK
```

(First command: worker outbox return; second: face 05 return.)

Equivalent when `workstation` branch is checked out:

```bash
python3 docs/design/template-grammar/check.py \
  --pack demo/workstation/templates/loop-01/pack.tg.json \
  --return /tmp/outbox-return.tg.json

python3 docs/design/template-grammar/check.py \
  --pack demo/workstation/templates/loop-01/pack.tg.json \
  --return /tmp/face05-return.tg.json
```

## D162–D169 framing (manual)

| Ruling | Check |
|--------|--------|
| **D163** — skip `requests` on success | `w01`, `w02`, `w03` each have a non-empty `response` and no `requests` field. |
| **D162 / worker why** — `(why)` only inside `requests[]` | No item-level `why`; no top-level `worker_why` / `why_summary`. |
| **D169** — results on face 05 via tails, not a new faced page | Commit adds only `demo/workstation/loop-face05/90.50.10.1701/05.01/return.tg.json` (no new face 01 page). Outbox and face 05 returns are byte-identical JSON. |
| **D169** — face 01 only by `kind: face` request | No face 01 artifacts in the return commit; no `face` requests (not needed for this successful loop). |

No `insights[]` entries (D165 N/A). No `gap` requests (D164 N/A).

## Builder artifacts reviewed (work-1 @ `57b5e6ed`)

- `demo/workstation/loop-worker/.ws/outbox/return.tg.json`
- `demo/workstation/loop-face05/90.50.10.1701/05.01/return.tg.json`
- `demo/workstation/loop-runs/LOOP-1-NOTE.md` (builder note; not re-validated by `check.py`)

## Issues

None. No fixes required for loop-1 grammar returns.