#!/usr/bin/env bash
# Shared helpers for phase3 kill-window harness.
# Disposable books only. Never touches Worldcraft live trees.
set -euo pipefail

WS_BIN="${WS_BIN:-/tmp/ws-fc3f249-build/target/release/ws}"
PIN_COMMIT="${PIN_COMMIT:-fc3f249568558e8c403736544aa63f9ba15bf794}"

if [[ ! -x "$WS_BIN" ]]; then
  echo "FATAL: ws binary missing or not executable: $WS_BIN" >&2
  echo "Build: git checkout $PIN_COMMIT && cargo build --release --bin ws" >&2
  exit 2
fi

setup_book() {
  local root="$1"
  local pack="${2:-A001}"
  rm -rf "$root"
  mkdir -p "$root"
  cd "$root"
  git init -q
  git config user.email "ir-test@example.invalid"
  git config user.name "ir-test"
  git commit --allow-empty -q -m "start"
  echo 'fn seed() {}' > seed.rs
  git add seed.rs
  git commit -q -m "seed"
  WORKSTATION_ROOT="$root" "$WS_BIN" init \
    --project-name "ir-recovery" \
    --person codex-prime \
    --prime codex-prime \
    --as codex-prime --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" workers register \
    --id grok-01 --model m --provider cli --capabilities builder \
    --as codex-prime --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" workers register \
    --id checker-01 --model m --provider cli --capabilities checker \
    --as codex-prime --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" packs create \
    --id "$pack" --builder grok-01 --checker checker-01 \
    --objective "interrupt kill-window probe" \
    --reason "phase3 disposable" \
    --items "w01:implement tiny change" \
    --non-git \
    --as codex-prime --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" packs issue \
    --id "$pack" --as codex-prime --json >/dev/null
}

pull_pack() {
  local root="$1" pack="${2:-A001}"
  WORKSTATION_ROOT="$root" "$WS_BIN" packs pull --id "$pack" --as grok-01 --json
}

write_blocked_return() {
  local root="$1" pack="${2:-A001}" pad_mb="${3:-0}"
  python3 - <<PY
import json, pathlib, glob
root = pathlib.Path("$root")
pack = "$pack"
pad_mb = int("$pad_mb")
g = glob.glob(str(root / f"workers/grok-01/assignment/{pack}/r*-*" / "RETURN.json"))
if not g:
    g = glob.glob(str(root / f"workers/grok-01/assignment/{pack}/RETURN.json"))
p = pathlib.Path(g[0])
body = json.loads(p.read_text())
body["disposition"] = "Blocked"
body["explanation"] = ("blocked mid-flight for interrupt test. " + ("X" * (pad_mb * 1024 * 1024)))
body["why_approach"] = "n/a"
body["items"]["w01"]["done"] = False
body["performance"] = {"measurements": [], "notes": ""}
out = p.parent / "RETURN-blocked.json"
out.write_text(json.dumps(body))
print(out, "bytes", out.stat().st_size)
PY
}