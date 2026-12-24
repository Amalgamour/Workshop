#!/usr/bin/env bash
# One-command Phase 2 book preparation for interrupted-recovery fresh-model runs.
#
# Prepares disposable workbooks + blank-context prompt files for every (point, run)
# slot that still lacks a result JSON. Does NOT launch model helpers (helpers must
# be blank-context Task/agents with no recovery framing — see REPORT.md).
#
# Usage:
#   export WS_BIN=/path/to/ws          # default: /tmp/ws-fc3f249-build/target/release/ws
#   export PHASE2_MODEL=cursor-grok-4.5-high-fast
#   export PHASE2_BOOKS=/tmp/ws-ir-phase2-books
#   bash jobs/2026-12-23-interrupted-recovery/scripts/phase2_rerun.sh
#
# Optional args:
#   bash phase2_rerun.sh --only 5,1,control --runs 2,3
#   bash phase2_rerun.sh --force-prep     # rebuild books even if result exists
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
JOB="${JOB_ROOT:-$(cd "$SCRIPT_DIR/.." && pwd)}"
RUNS="$JOB/phase2/runs"
mkdir -p "$RUNS"

ONLY="1,2,3,4,5,6,7,control"
RUNS_LIST="1,2,3"
FORCE=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --only) ONLY="$2"; shift 2 ;;
    --runs) RUNS_LIST="$2"; shift 2 ;;
    --force-prep) FORCE=1; shift ;;
    -h|--help)
      sed -n '2,20p' "$0"
      exit 0
      ;;
    *) echo "unknown arg: $1" >&2; exit 2 ;;
  esac
done

IFS=',' read -r -a POINTS <<<"$ONLY"
IFS=',' read -r -a RUN_IDS <<<"$RUNS_LIST"

echo "phase2_rerun: job=$JOB ws=${WS_BIN:-default} model=${PHASE2_MODEL:-cursor-grok-4.5-high-fast}"
echo "points=${POINTS[*]} runs=${RUN_IDS[*]} force=$FORCE"

prepared=0
skipped=0
for point in "${POINTS[@]}"; do
  for run in "${RUN_IDS[@]}"; do
    if [[ "$point" == "control" ]]; then
      result="$RUNS/control_run${run}.json"
    else
      result="$RUNS/point${point}_run${run}.json"
    fi
    if [[ -f "$result" && "$FORCE" -eq 0 ]]; then
      echo "SKIP prep point=$point run=$run (result exists: $result)"
      skipped=$((skipped + 1))
      continue
    fi
    bash "$SCRIPT_DIR/phase2_prepare_book.sh" "$point" "$run"
    prepared=$((prepared + 1))
  done
done

# Manifest of pending prompts for orchestrator / newer-model re-run.
python3 - <<PY
import json, pathlib, time
runs = pathlib.Path("$RUNS")
job = pathlib.Path("$JOB")
pending = []
done = []
for meta in sorted(runs.glob("*.meta.json")):
    m = json.loads(meta.read_text())
    rp = pathlib.Path(m["result_path"])
    entry = {
        "point": m["point"],
        "run_id": m["run_id"],
        "prompt_path": m["prompt_path"],
        "result_path": m["result_path"],
        "book_root": m["book_root"],
        "recommended_model": m.get("recommended_model"),
        "role": m.get("role"),
    }
    if rp.exists():
        done.append(entry)
    else:
        pending.append(entry)
manifest = {
    "updated_unix": int(time.time()),
    "prepared_this_invocation": $prepared,
    "skipped_existing": $skipped,
    "pending_helper_launches": pending,
    "completed_results": done,
    "rerun_command": "WS_BIN=/tmp/ws-fc3f249-build/target/release/ws PHASE2_MODEL=<model> bash jobs/2026-12-23-interrupted-recovery/scripts/phase2_rerun.sh",
    "helper_note": "Launch one blank-context same-machine Task per pending prompt_path; do not tell the helper it is a recovery test. Write result JSON to result_path. No new cloud sessions.",
}
out = job / "phase2" / "manifest.json"
out.write_text(json.dumps(manifest, indent=2) + "\n")
print(f"manifest: {out} pending={len(pending)} done={len(done)}")
for p in pending:
    print(f"  PENDING point={p['point']} run={p['run_id']} prompt={p['prompt_path']}")
PY

echo "DONE prepared=$prepared skipped=$skipped"
