#!/usr/bin/env bash
# Shared helpers for interrupted-assignment recovery harness.
# Disposable books only. Never touches Worldcraft live trees.
set -euo pipefail

WS_BIN="${WS_BIN:-/tmp/ws-fc3f249-build/target/release/ws}"
JOB_ROOT="${JOB_ROOT:-}"
BOOKS_ROOT="${BOOKS_ROOT:-/tmp/ws-ir-books}"
PIN_COMMIT="fc3f249568558e8c403736544aa63f9ba15bf794"

if [[ ! -x "$WS_BIN" ]]; then
  echo "FATAL: ws binary missing or not executable: $WS_BIN" >&2
  exit 2
fi

ws() {
  # Usage: ws <cwd> <args...>
  local cwd="$1"; shift
  WORKSTATION_ROOT="$cwd" "$WS_BIN" "$@"
}

ws_json() {
  local cwd="$1"; shift
  WORKSTATION_ROOT="$cwd" "$WS_BIN" "$@" --json 2>&1 || true
}

record() {
  # record <outdir> <name> <content>
  local outdir="$1" name="$2"
  shift 2
  mkdir -p "$outdir"
  printf '%s\n' "$*" >"$outdir/$name"
}

snapshot_disk() {
  local root="$1" out="$2"
  mkdir -p "$(dirname "$out")"
  {
    echo "=== tree (workers + .ws/gate) ==="
    find "$root/workers" "$root/.ws/gate" -type f 2>/dev/null | sort || true
    echo
    echo "=== events.jsonl (tail, sha, bytes) ==="
    local ev="$root/.ws/gate/events.jsonl"
    if [[ -f "$ev" ]]; then
      wc -c "$ev"
      sha256sum "$ev"
      echo "--- last 3 lines (truncated display) ---"
      tail -n 3 "$ev" | cut -c1-200
      echo "--- line count / last-line completeness ---"
      local lines last
      lines=$(wc -l <"$ev")
      last=$(tail -n 1 "$ev" || true)
      echo "lines=$lines"
      if python3 -c 'import json,sys; json.loads(sys.stdin.read())' <<<"$last" 2>/dev/null; then
        echo "last_line_json=ok"
      else
        echo "last_line_json=TRUNCATED_OR_INVALID"
      fi
      # kinds present
      python3 - <<'PY' "$ev"
import json,sys,collections
c=collections.Counter()
path=sys.argv[1]
for i,line in enumerate(open(path),1):
    line=line.strip()
    if not line:
        print(f"empty_line_at={i}"); continue
    try:
        o=json.loads(line)
        c[o.get("kind","?")]+=1
    except Exception as e:
        print(f"bad_line_at={i}: {e}")
print("kinds=", dict(c))
PY
    else
      echo "MISSING events.jsonl"
    fi
    echo
    echo "=== pack inspect A001 (if any) ==="
    WORKSTATION_ROOT="$root" "$WS_BIN" packs inspect --id A001 --json 2>&1 | head -c 4000 || true
    echo
    echo "=== worker status grok-01 ==="
    WORKSTATION_ROOT="$root" "$WS_BIN" workers status --id grok-01 --json 2>&1 | head -c 2000 || true
    echo
    echo "=== git status / log (short) ==="
    (cd "$root" && git status -sb 2>&1; git log --oneline -5 2>&1) || true
    echo
    echo "=== leftover .tmp / .lock under .ws/gate ==="
    find "$root/.ws/gate" \( -name '*.tmp' -o -name '*.lock' -o -name '*~' \) -ls 2>/dev/null || true
  } >"$out" 2>&1
}

gate_probe() {
  local root="$1" outdir="$2" tag="$3"
  mkdir -p "$outdir"
  {
    echo "=== gate verify ==="
    set +e
    WORKSTATION_ROOT="$root" "$WS_BIN" gate verify --json
    echo "verify_exit=$?"
    echo "=== gate rebuild ==="
    WORKSTATION_ROOT="$root" "$WS_BIN" gate rebuild --json
    echo "rebuild_exit=$?"
    echo "=== gate verify after rebuild ==="
    WORKSTATION_ROOT="$root" "$WS_BIN" gate verify --json
    echo "verify_after_rebuild_exit=$?"
    set -e
  } >"$outdir/${tag}_gate.txt" 2>&1
}

retry_probe() {
  # retry_probe <root> <outdir> <tag> -- <command args...>
  local root="$1" outdir="$2" tag="$3"
  shift 3
  [[ "${1:-}" == "--" ]] && shift
  mkdir -p "$outdir"
  {
    echo "cmd: $*"
    set +e
    WORKSTATION_ROOT="$root" "$WS_BIN" "$@" --json
    echo "retry_exit=$?"
    set -e
  } >"$outdir/${tag}_retry.txt" 2>&1
}

fresh_worker_view() {
  # What a newly arriving worker is told by ws (START.md + board-ish probes).
  local root="$1" outdir="$2" tag="$3" worker="${4:-grok-01}"
  mkdir -p "$outdir"
  {
    echo "=== START.md (first 60 lines) ==="
    head -n 60 "$root/workers/$worker/START.md" 2>&1 || true
    echo
    echo "=== assignment tip listing ==="
    ls -la "$root/workers/$worker/assignment/" 2>&1 || true
    ls -la "$root/workers/$worker/assignment/A001/" 2>&1 || true
    echo
    echo "=== packs inspect A001 ==="
    WORKSTATION_ROOT="$root" "$WS_BIN" packs inspect --id A001 --json 2>&1 || true
    echo
    echo "=== handoff export (truncated) ==="
    WORKSTATION_ROOT="$root" "$WS_BIN" handoff export --json 2>&1 | head -c 6000 || true
    echo
    echo "=== packs ready-for-check (if available) ==="
    WORKSTATION_ROOT="$root" "$WS_BIN" packs ready-for-check --json 2>&1 | head -c 3000 || true
  } >"$outdir/${tag}_fresh_view.txt" 2>&1
}

setup_book() {
  # setup_book <root> [pack_id=A001]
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
    --id claude-01 --model m --provider cli --capabilities checker \
    --as codex-prime --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" packs create \
    --id "$pack" --builder grok-01 --checker claude-01 \
    --objective "interrupted recovery probe" \
    --reason "phase1 disposable" \
    --items "w01:implement tiny change" \
    --non-git \
    --as codex-prime --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" packs issue \
    --id "$pack" --as codex-prime --json >/dev/null
}

setup_book_git() {
  # Same as setup_book but without --non-git so Did returns require real commits.
  local root="$1"
  local pack="${2:-A001}"
  rm -rf "$root"
  mkdir -p "$root"
  cd "$root"
  git init -q
  git config user.email "ir-test@example.invalid"
  git config user.name "ir-test"
  git commit --allow-empty -q -m "start"
  mkdir -p src
  echo 'fn seed() {}' > src/seed.rs
  git add src/seed.rs
  git commit -q -m "seed"
  WORKSTATION_ROOT="$root" "$WS_BIN" init \
    --project-name "ir-recovery-git" \
    --person codex-prime \
    --prime codex-prime \
    --as codex-prime --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" workers register \
    --id grok-01 --model m --provider cli --capabilities builder \
    --as codex-prime --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" workers register \
    --id claude-01 --model m --provider cli --capabilities checker \
    --as codex-prime --json >/dev/null
  local start
  start=$(git rev-parse HEAD)
  WORKSTATION_ROOT="$root" "$WS_BIN" packs create \
    --id "$pack" --builder grok-01 --checker claude-01 \
    --objective "interrupted recovery probe git" \
    --reason "phase1 disposable git" \
    --items "w01:implement tiny change" \
    --start "$start" \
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
import json, pathlib
root = pathlib.Path("$root")
pack = "$pack"
pad_mb = int("$pad_mb")
p = root / f"workers/grok-01/assignment/{pack}/RETURN.json"
body = json.loads(p.read_text())
body["disposition"] = "Blocked"
body["explanation"] = ("blocked mid-flight for interrupt test. " + ("X" * (pad_mb * 1024 * 1024)))
body["why_approach"] = "n/a"
body["items"]["w01"]["done"] = False
body["performance"] = {"measurements": [], "notes": ""}
out = root / f"workers/grok-01/assignment/{pack}/RETURN-blocked.json"
out.write_text(json.dumps(body))
print(out)
print("bytes", out.stat().st_size)
PY
}

write_did_return() {
  local root="$1" pack="$2" start="$3" end="$4" file="$5"
  python3 - <<PY
import json, pathlib
root = pathlib.Path("$root")
pack = "$pack"
p = root / f"workers/grok-01/assignment/{pack}/RETURN.json"
body = json.loads(p.read_text())
body["disposition"] = "Did"
body["items"]["w01"]["done"] = True
body["starting_commit"] = "$start"
body["returning_commit"] = "$end"
body["files_changed"] = ["$file"]
body["performance"] = {"measurements": [], "notes": ""}
body["explanation"] = "implemented tiny change for interrupt recovery probe"
body["why_approach"] = "smallest correct change"
out = root / f"workers/grok-01/assignment/{pack}/RETURN-did.json"
out.write_text(json.dumps(body, indent=2))
print(out)
PY
}

count_kind() {
  local root="$1" kind="$2"
  python3 - <<PY
import json
c=0
path="$root/.ws/gate/events.jsonl"
try:
  for line in open(path):
    line=line.strip()
    if not line: continue
    try:
      o=json.loads(line)
    except Exception:
      continue
    if o.get("kind")=="$kind":
      c+=1
except FileNotFoundError:
  pass
print(c)
PY
}
