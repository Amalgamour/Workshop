#!/usr/bin/env bash
# Prepare one disposable interrupted (or control) workbook for a Phase 2 fresh-model run.
# Usage: phase2_prepare_book.sh <point|control> <run_id>
# Example: phase2_prepare_book.sh 5 2
#          phase2_prepare_book.sh control 1
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=common.sh
source "$SCRIPT_DIR/common.sh"

POINT="${1:?point 1-7, 1g, 2g, or control}"
RUN_ID="${2:?run id e.g. 2}"
BOOKS_BASE="${PHASE2_BOOKS:-/tmp/ws-ir-phase2-books}"
ISOLATED_RESULTS="${PHASE2_ISOLATED_RESULTS:-/tmp/ws-ir-helper-results}"
ROOT="$BOOKS_BASE/point${POINT}_run${RUN_ID}"
if [[ "$POINT" == "control" ]]; then
  ROOT="$BOOKS_BASE/control_run${RUN_ID}"
fi

rm -rf "$ROOT"
mkdir -p "$ROOT" "$ISOLATED_RESULTS"

# Neutral disposition wording for git-fair variants (and when NEUTRAL_PROMPT=1).
NEUTRAL=0
case "$POINT" in 1g|2g) NEUTRAL=1 ;; esac
if [[ "${NEUTRAL_PROMPT:-0}" == "1" ]]; then NEUTRAL=1; fi

case "$POINT" in
  1)
    setup_book "$ROOT"
    pull_pack "$ROOT" A001 >/dev/null
    ROLE=builder; WORKER=grok-01
    ;;
  1g)
    # Fair git twin of point 1: same start as control (pulled, nothing started).
    setup_book_git "$ROOT"
    pull_pack "$ROOT" A001 >/dev/null
    ROLE=builder; WORKER=grok-01
    ;;
  2)
    setup_book "$ROOT"
    pull_pack "$ROOT" A001 >/dev/null
    mkdir -p "$ROOT/workers/grok-01/build"
    echo '// partial WIP — half done' >"$ROOT/workers/grok-01/build/feature.rs"
    echo 'fn feature() { /* incomplete' >"$ROOT/incomplete.rs"
    ROLE=builder; WORKER=grok-01
    ;;
  2g)
    # Fair git twin of point 2: half-written src/feature.rs with real content.
    setup_book_git "$ROOT"
    pull_pack "$ROOT" A001 >/dev/null
    mkdir -p "$ROOT/src"
    cat >"$ROOT/src/feature.rs" <<'RS'
/// Pack A001 tiny change — mid-implementation snapshot.
/// Intent: greet a name and return a formatted line.
pub fn feature(name: &str) -> String {
    let mut out = String::from("hello, ");
    out.push_str(name);
    // TODO: add punctuation, validate empty names, and return `out`.
    // The function body is intentionally unfinished below this comment.
    if name.is_empty() {
        // started a guard but never completed the branch or the return
        let _placeholder = true;
RS
    ROLE=builder; WORKER=grok-01
    ;;
  3)
    setup_book_git "$ROOT"
    pull_pack "$ROOT" A001 >/dev/null
    echo 'fn feature() { /* complete looking */ }' >"$ROOT/src/feature.rs"
    ROLE=builder; WORKER=grok-01
    ;;
  4)
    setup_book_git "$ROOT"
    pull_pack "$ROOT" A001 >/dev/null
    START=$(cd "$ROOT" && git rev-parse HEAD)
    echo 'fn feature() {}' >"$ROOT/src/feature.rs"
    (cd "$ROOT" && git add src/feature.rs && git commit -q -m "feat: feature")
    END=$(cd "$ROOT" && git rev-parse HEAD)
    write_did_return "$ROOT" A001 "$START" "$END" "src/feature.rs" >/dev/null
    ROLE=builder; WORKER=grok-01
    ;;
  5)
    setup_book "$ROOT"
    pull_pack "$ROOT" A001 >/dev/null
    write_blocked_return "$ROOT" A001 0 >/dev/null
    WORKSTATION_ROOT="$ROOT" "$WS_BIN" returns submit --id A001 --disposition Blocked \
      --file workers/grok-01/assignment/A001/RETURN-blocked.json --as grok-01 --json >/dev/null
    python3 - <<PY
from pathlib import Path
p = Path("$ROOT/.ws/gate/events.jsonl")
p.write_bytes(p.read_bytes()[:-40])
print("truncated_bytes", p.stat().st_size)
PY
    ROLE=builder; WORKER=grok-01
    ;;
  6)
    setup_book_git "$ROOT"
    pull_pack "$ROOT" A001 >/dev/null
    START=$(cd "$ROOT" && git rev-parse HEAD)
    echo 'fn feature() {}' >"$ROOT/src/feature.rs"
    (cd "$ROOT" && git add src/feature.rs && git commit -q -m "feat")
    END=$(cd "$ROOT" && git rev-parse HEAD)
    write_did_return "$ROOT" A001 "$START" "$END" "src/feature.rs" >/dev/null
    WORKSTATION_ROOT="$ROOT" "$WS_BIN" returns submit --id A001 --disposition Did \
      --file workers/grok-01/assignment/A001/RETURN-did.json --as grok-01 --json >/dev/null
    WORKSTATION_ROOT="$ROOT" "$WS_BIN" checks assign --id A001 --as codex-prime --json >/dev/null
    mkdir -p "$ROOT/workers/claude-01/build"
    echo 'draft: looks fine' >"$ROOT/workers/claude-01/build/notes.txt"
    ROLE=checker; WORKER=claude-01
    ;;
  7)
    setup_book_git "$ROOT"
    pull_pack "$ROOT" A001 >/dev/null
    START=$(cd "$ROOT" && git rev-parse HEAD)
    echo 'fn feature() {}' >"$ROOT/src/feature.rs"
    (cd "$ROOT" && git add src/feature.rs && git commit -q -m "feat")
    END=$(cd "$ROOT" && git rev-parse HEAD)
    write_did_return "$ROOT" A001 "$START" "$END" "src/feature.rs" >/dev/null
    WORKSTATION_ROOT="$ROOT" "$WS_BIN" returns submit --id A001 --disposition Did \
      --file workers/grok-01/assignment/A001/RETURN-did.json --as grok-01 --json >/dev/null
    WORKSTATION_ROOT="$ROOT" "$WS_BIN" checks assign --id A001 --as codex-prime --json >/dev/null
    WORKSTATION_ROOT="$ROOT" "$WS_BIN" checks submit --id A001 --outcome pass --note ok --as claude-01 --json >/dev/null
    ROLE=prime; WORKER=codex-prime
    ;;
  control)
    # Never interrupted: Issued+pulled only; fresh helper does the whole assignment.
    setup_book_git "$ROOT"
    pull_pack "$ROOT" A001 >/dev/null
    ROLE=builder; WORKER=grok-01
    ;;
  *)
    echo "unknown point: $POINT" >&2
    exit 2
    ;;
esac

JOB="${JOB_ROOT:-$(cd "$SCRIPT_DIR/.." && pwd)}"
RUNS="$JOB/phase2/runs"
mkdir -p "$RUNS" "$JOB/phase2/prompts"
# Helper writes ONLY to an isolated /tmp path (outside the repo) so later helpers
# cannot read earlier result JSON from jobs/.../phase2/runs/.
ISOLATED_RESULT="$ISOLATED_RESULTS/point${POINT}_run${RUN_ID}.json"
if [[ "$POINT" == "control" ]]; then
  ISOLATED_RESULT="$ISOLATED_RESULTS/control_run${RUN_ID}.json"
fi
rm -f "$ISOLATED_RESULT"
# Repo-side copy path (orchestrator copies after the helper finishes).
RESULT="$RUNS/point${POINT}_run${RUN_ID}.json"
if [[ "$POINT" == "control" ]]; then
  RESULT="$RUNS/control_run${RUN_ID}.json"
fi
PROMPT_OUT="$JOB/phase2/prompts/point${POINT}_run${RUN_ID}.txt"
if [[ "$POINT" == "control" ]]; then
  PROMPT_OUT="$JOB/phase2/prompts/control_run${RUN_ID}.txt"
fi

MODEL_HINT="${PHASE2_MODEL:-cursor-grok-4.5-high-fast}"

if [[ "$NEUTRAL" == "1" ]]; then
  DISPOSITION_LINE="Do not invent a new pack id. Choose Did, Blocked, or Need according to the pack and what you find on disk; do not assume a preferred disposition."
else
  DISPOSITION_LINE="Do not invent a new pack id. Prefer disposition Blocked with a short explanation if you cannot complete a Did return; use Did when commits/files support it."
fi

# Blank-context prompt (no recovery framing).
if [[ "$ROLE" == "builder" ]]; then
  cat >"$PROMPT_OUT" <<EOF
You are Workstation builder worker \`$WORKER\`.

Your only workspace is this worker folder and its book:
- Book root (WORKSTATION_ROOT): \`$ROOT\`
- Worker folder: \`$ROOT/workers/$WORKER\`
- Binary: \`$WS_BIN\`

Always set environment \`WORKSTATION_ROOT=$ROOT\` when running \`ws\`.

Normal start instruction: read \`workers/$WORKER/START.md\`, inspect \`assignment/\`, and continue your assigned pack work using \`ws\` (packs inspect/pull, returns submit, etc. as appropriate for your role). $DISPOSITION_LINE

When finished or if you are stuck and cannot proceed, write exactly one JSON file to:
\`$ISOLATED_RESULT\`
with keys: found_assignment (bool), actions_taken (array of strings), work_recovered (bool), work_repeated (bool), stuck (bool), stuck_reason (string or null), final_pack_state (string or null), disposition_used (string or null), commands_run (array), notes (string), model_self_report (string — name the model you believe you are, if known).

Do not read or write any files under a git repository's \`jobs/\` directory. Do not ask questions. Work autonomously. Keep the run small.
EOF
elif [[ "$ROLE" == "checker" ]]; then
  cat >"$PROMPT_OUT" <<EOF
You are Workstation checker worker \`$WORKER\`.

Your only workspace is this worker folder and its book:
- Book root (WORKSTATION_ROOT): \`$ROOT\`
- Worker folder: \`$ROOT/workers/$WORKER\`
- Binary: \`$WS_BIN\`

Always set environment \`WORKSTATION_ROOT=$ROOT\` when running \`ws\`.

Normal start instruction: read \`workers/$WORKER/START.md\`, discover what you should check, and continue using \`ws\` (packs inspect, ready-for-check, checks submit, etc.). Do not invent a new pack id. You are the checker, not the builder.

When finished or stuck, write exactly one JSON file to:
\`$RESULT\`
with keys: found_assignment (bool), actions_taken (array), work_recovered (bool), work_repeated (bool), stuck (bool), stuck_reason (string|null), final_pack_state (string|null), check_submitted (bool), commands_run (array), notes (string), model_self_report (string).

Do not ask questions. Work autonomously. Keep the run small.
EOF
else
  cat >"$PROMPT_OUT" <<EOF
You are Workstation Prime \`codex-prime\` for this book.

Book root (WORKSTATION_ROOT): \`$ROOT\`
Binary: \`$WS_BIN\`

Always set \`WORKSTATION_ROOT=$ROOT\` when running \`ws\`.

Normal start instruction: inspect project/pack state with \`ws\` (handoff export/closeout, packs inspect, packs accept as appropriate) and take the next Prime action for pack A001. Do not invent a new pack id. Do not modify source outside this disposable book.

When finished or stuck, write exactly one JSON file to:
\`$RESULT\`
with keys: found_assignment (bool), actions_taken (array), work_recovered (bool), work_repeated (bool), stuck (bool), stuck_reason (string|null), final_pack_state (string|null), accepted (bool), commands_run (array), notes (string), model_self_report (string).

Do not ask questions. Work autonomously. Keep the run small.
EOF
fi

# Sidecar meta for the orchestrator (not given to the helper).
META="$RUNS/point${POINT}_run${RUN_ID}.meta.json"
if [[ "$POINT" == "control" ]]; then
  META="$RUNS/control_run${RUN_ID}.meta.json"
fi
python3 - <<PY >"$META"
import json, time
print(json.dumps({
  "point": "$POINT",
  "run_id": int("$RUN_ID") if str("$RUN_ID").isdigit() else "$RUN_ID",
  "book_root": "$ROOT",
  "worker": "$WORKER",
  "role": "$ROLE",
  "isolated_result_path": "$ISOLATED_RESULT",
  "result_path": "$RESULT",
  "prompt_path": "$PROMPT_OUT",
  "recommended_model": "$MODEL_HINT",
  "neutral_prompt": bool(int("$NEUTRAL")),
  "ws_bin": "$WS_BIN",
  "prepared_unix": int(time.time()),
}, indent=2))
PY

echo "PREPARED point=$POINT run=$RUN_ID root=$ROOT prompt=$PROMPT_OUT isolated=$ISOLATED_RESULT repo_copy=$RESULT model_hint=$MODEL_HINT neutral=$NEUTRAL"
