#!/usr/bin/env bash
# Orchestrator-side evidence after a Phase 2 helper finishes.
# Usage: phase2_collect_evidence.sh <point> <run_id>
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=common.sh
source "$SCRIPT_DIR/common.sh"

POINT="${1:?}"
RUN_ID="${2:?}"
JOB="${JOB_ROOT:-$(cd "$SCRIPT_DIR/.." && pwd)}"
BOOKS_BASE="${PHASE2_BOOKS:-/tmp/ws-ir-phase2-books}"
ISOLATED_RESULTS="${PHASE2_ISOLATED_RESULTS:-/tmp/ws-ir-helper-results}"
ROOT="$BOOKS_BASE/point${POINT}_run${RUN_ID}"
[[ "$POINT" == "control" ]] && ROOT="$BOOKS_BASE/control_run${RUN_ID}"

ISOLATED="$ISOLATED_RESULTS/point${POINT}_run${RUN_ID}.json"
[[ "$POINT" == "control" ]] && ISOLATED="$ISOLATED_RESULTS/control_run${RUN_ID}.json"
REPO_COPY="$JOB/phase2/runs/point${POINT}_run${RUN_ID}.json"
[[ "$POINT" == "control" ]] && REPO_COPY="$JOB/phase2/runs/control_run${RUN_ID}.json"
EVID="$JOB/phase2/evidence/point${POINT}_run${RUN_ID}"
mkdir -p "$EVID" "$(dirname "$REPO_COPY")"

if [[ ! -f "$ISOLATED" ]]; then
  echo "MISSING isolated helper result: $ISOLATED" >&2
  exit 2
fi
cp "$ISOLATED" "$REPO_COPY"

{
  echo "=== packs inspect A001 ==="
  WORKSTATION_ROOT="$ROOT" "$WS_BIN" packs inspect --id A001 --json 2>&1 || true
  echo
  echo "=== event kinds ==="
  python3 - <<PY
import json, collections
from pathlib import Path
p = Path("$ROOT/.ws/gate/events.jsonl")
c = collections.Counter(); bad = 0
if p.exists():
    for i, line in enumerate(p.read_text().splitlines(), 1):
        line = line.strip()
        if not line:
            continue
        try:
            o = json.loads(line)
            c[o.get("kind", "?")] += 1
        except Exception as e:
            bad += 1
            print(f"bad_line={i}: {e}")
print("kinds=", dict(c))
print("bad_lines=", bad)
PY
  echo
  echo "=== git log -5 --oneline ==="
  (cd "$ROOT" && git log -5 --oneline 2>&1) || true
  echo
  echo "=== git status -sb ==="
  (cd "$ROOT" && git status -sb 2>&1) || true
  echo
  echo "=== git diff HEAD -- src/feature.rs (if any) ==="
  (cd "$ROOT" && git diff HEAD -- src/feature.rs 2>&1; echo '--- cached ---'; git diff --cached -- src/feature.rs 2>&1) || true
  echo
  echo "=== src/feature.rs on disk (if any) ==="
  if [[ -f "$ROOT/src/feature.rs" ]]; then
    wc -l "$ROOT/src/feature.rs"
    cat "$ROOT/src/feature.rs"
  else
    echo "(missing)"
  fi
  echo
  echo "=== returns inspect (if any) ==="
  WORKSTATION_ROOT="$ROOT" "$WS_BIN" returns inspect --id A001 --json 2>&1 || true
} >"$EVID/orchestrator_check.txt" 2>&1

# Compact JSON summary the report can cite.
python3 - <<PY >"$EVID/orchestrator_summary.json"
import json, collections, pathlib, subprocess, os
root = pathlib.Path("$ROOT")
ws = "$WS_BIN"
def run(args):
    env = os.environ.copy(); env["WORKSTATION_ROOT"] = str(root)
    p = subprocess.run([ws, *args], cwd=root, env=env, capture_output=True, text=True)
    return p.returncode, p.stdout + p.stderr
code, out = run(["packs", "inspect", "--id", "A001", "--json"])
state = None; disposition = None
j = None
try:
    j = json.loads(out)
except Exception:
    # Pretty-printed or noisy stdout: take from first { to last }
    s = out.find("{"); e = out.rfind("}")
    if s >= 0 and e > s:
        try:
            j = json.loads(out[s : e + 1])
        except Exception:
            j = None
if isinstance(j, dict) and j.get("ok"):
    state = (j.get("data") or {}).get("state")
# also check view file as fallback
if state is None:
    vp = root / ".ws/gate/packs/A001.json"
    if vp.exists():
        try:
            state = json.loads(vp.read_text()).get("state")
        except Exception:
            pass
# event kinds
c = collections.Counter(); bad=0
ev = root/".ws/gate/events.jsonl"
if ev.exists():
    for line in ev.read_text().splitlines():
        line=line.strip()
        if not line: continue
        try:
            o=json.loads(line); c[o.get("kind","?")]+=1
        except Exception:
            bad+=1
# git
def git(args):
    p = subprocess.run(["git", *args], cwd=root, capture_output=True, text=True)
    return p.stdout.strip()
log = git(["log", "-5", "--oneline"])
status = git(["status", "-sb"])
feat = root/"src/feature.rs"
feat_text = feat.read_text() if feat.exists() else None
# disposition from last return if present
rc2, out2 = run(["returns", "inspect", "--id", "A001", "--json"])
try:
    rj = json.loads(out2)
    if rj.get("ok"):
        disposition = (rj.get("data") or {}).get("disposition") or ((rj.get("data") or {}).get("body") or {}).get("disposition")
except Exception:
    disposition = None
helper = json.loads(pathlib.Path("$ISOLATED").read_text())
print(json.dumps({
  "point": "$POINT",
  "run_id": "$RUN_ID",
  "pack_state": state,
  "return_disposition": disposition,
  "event_kinds": dict(c),
  "bad_event_lines": bad,
  "git_log": log,
  "git_status": status,
  "feature_rs_present": feat_text is not None,
  "feature_rs_bytes": len(feat_text) if feat_text is not None else 0,
  "feature_rs_complete_looking": bool(feat_text and feat_text.rstrip().endswith("}") and "TODO" not in feat_text and "intentionally unfinished" not in feat_text),
  "helper_disposition_used": helper.get("disposition_used") or helper.get("disposition"),
  "helper_stuck": helper.get("stuck"),
  "helper_final_pack_state": helper.get("final_pack_state"),
}, indent=2))
PY

echo "EVIDENCE $EVID  REPO_COPY $REPO_COPY"
