#!/usr/bin/env bash
# Phase 1: deterministic interruption probes at seven points + truncation/lock cases.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=common.sh
source "$SCRIPT_DIR/common.sh"

JOB="${JOB_ROOT:-$(cd "$SCRIPT_DIR/.." && pwd)}"
RAW="$JOB/raw/phase1"
OUT="$JOB/phase1"
BOOKS="${BOOKS_ROOT:-/tmp/ws-ir-books}"
mkdir -p "$RAW" "$OUT" "$BOOKS"

SUMMARY="$OUT/SUMMARY.jsonl"
: >"$SUMMARY"

log_case() {
  # log_case <point> <case_id> <json_fields...>
  local point="$1" case_id="$2"
  shift 2
  python3 - <<PY >>"$SUMMARY"
import json, time
obj = {
  "point": "$point",
  "case": "$case_id",
  "unix": int(time.time()),
  "fields": $(python3 -c 'import json,sys; print(json.dumps(sys.argv[1:]))' "$@"),
}
print(json.dumps(obj))
PY
}

note() {
  echo "[phase1] $*" | tee -a "$OUT/run.log"
}

note "WS_BIN=$WS_BIN"
note "pin=$PIN_COMMIT"
note "sha256=$(sha256sum "$WS_BIN" | awk '{print $1}')"
note "uname=$(uname -a)"

# ---------------------------------------------------------------------------
# Point 1 — after assignment pulled
# ---------------------------------------------------------------------------
point1() {
  local root="$BOOKS/p1" case=p1_after_pull
  note "=== Point 1: after pull ==="
  setup_book "$root"
  pull_pack "$root" A001 >"$RAW/${case}_pull.json"
  snapshot_disk "$root" "$RAW/${case}_disk.txt"
  gate_probe "$root" "$RAW" "$case"
  fresh_worker_view "$root" "$RAW" "$case" grok-01
  # retry pull
  retry_probe "$root" "$RAW" "$case" -- packs pull --id A001 --as grok-01
  local pulls
  pulls=$(count_kind "$root" "pack.pull")
  echo "pack.pull_count=$pulls" >"$RAW/${case}_counts.txt"
  # second identical pull content check
  note "point1 pack.pull events=$pulls"
}

# ---------------------------------------------------------------------------
# Point 2 — during implementation (dirty partial files, no return)
# ---------------------------------------------------------------------------
point2() {
  local root="$BOOKS/p2" case=p2_during_impl
  note "=== Point 2: during implementation ==="
  setup_book "$root"
  pull_pack "$root" A001 >/dev/null
  # simulate mid-implementation dirty tree
  mkdir -p "$root/workers/grok-01/build"
  echo '// WIP partial' >"$root/workers/grok-01/build/wip.rs"
  echo 'fn incomplete(' >"$root/src_partial.rs" 2>/dev/null || echo 'fn incomplete(' >"$root/incomplete.rs"
  snapshot_disk "$root" "$RAW/${case}_disk.txt"
  gate_probe "$root" "$RAW" "$case"
  fresh_worker_view "$root" "$RAW" "$case"
  # re-running pull should not duplicate issue
  retry_probe "$root" "$RAW" "${case}_pull" -- packs pull --id A001 --as grok-01
  retry_probe "$root" "$RAW" "${case}_submit_early" -- \
    returns submit --id A001 --disposition Did --file workers/grok-01/assignment/A001/RETURN.json --as grok-01
  note "point2 dirty files present; no return.submit expected"
}

# ---------------------------------------------------------------------------
# Point 3 — files written, no commit
# ---------------------------------------------------------------------------
point3() {
  local root="$BOOKS/p3" case=p3_written_no_commit
  note "=== Point 3: written, no commit ==="
  setup_book_git "$root"
  pull_pack "$root" A001 >/dev/null
  echo 'fn feature() { /* complete looking */ }' >"$root/src/feature.rs"
  # NOT committed
  snapshot_disk "$root" "$RAW/${case}_disk.txt"
  gate_probe "$root" "$RAW" "$case"
  fresh_worker_view "$root" "$RAW" "$case"
  local start end
  start=$(cd "$root" && git rev-parse HEAD)
  # attempt Did without commit (returning_commit = start, file uncommitted) — expect refuse
  write_did_return "$root" A001 "$start" "$start" "src/feature.rs" >/dev/null
  retry_probe "$root" "$RAW" "$case" -- \
    returns submit --id A001 --disposition Did \
    --file workers/grok-01/assignment/A001/RETURN-did.json --as grok-01
  note "point3 uncommitted; Did submit should refuse"
}

# ---------------------------------------------------------------------------
# Point 4 — after commit, before return submit
# ---------------------------------------------------------------------------
point4() {
  local root="$BOOKS/p4" case=p4_committed_no_return
  note "=== Point 4: committed, no return ==="
  setup_book_git "$root"
  pull_pack "$root" A001 >/dev/null
  local start end
  start=$(cd "$root" && git rev-parse HEAD)
  echo 'fn feature() {}' >"$root/src/feature.rs"
  (cd "$root" && git add src/feature.rs && git commit -q -m "feat: feature")
  end=$(cd "$root" && git rev-parse HEAD)
  write_did_return "$root" A001 "$start" "$end" "src/feature.rs" >/dev/null
  snapshot_disk "$root" "$RAW/${case}_disk.txt"
  gate_probe "$root" "$RAW" "$case"
  fresh_worker_view "$root" "$RAW" "$case"
  # first submit should succeed
  {
    set +e
    WORKSTATION_ROOT="$root" "$WS_BIN" returns submit --id A001 --disposition Did \
      --file workers/grok-01/assignment/A001/RETURN-did.json --as grok-01 --json
    echo "first_submit_exit=$?"
    set -e
  } >"$RAW/${case}_first_submit.txt" 2>&1
  # second identical → AlreadyDone 6
  retry_probe "$root" "$RAW" "$case" -- \
    returns submit --id A001 --disposition Did \
    --file workers/grok-01/assignment/A001/RETURN-did.json --as grok-01
  local n
  n=$(count_kind "$root" "return.submit")
  echo "return.submit_count=$n" >"$RAW/${case}_counts.txt"
  note "point4 return.submit count=$n (expect 1 after first+retry)"
}

# ---------------------------------------------------------------------------
# Point 5 — during return submission (SIGKILL + truncation + leftover)
# ---------------------------------------------------------------------------
sigkill_during_submit() {
  local root="$1" case="$2" pad_mb="$3"
  write_blocked_return "$root" A001 "$pad_mb" >"$RAW/${case}_pad.txt"
  local before after
  before=$(wc -c <"$root/.ws/gate/events.jsonl")
  # Launch submit; race SIGKILL when events.jsonl grows or process starts.
  set +e
  WORKSTATION_ROOT="$root" "$WS_BIN" returns submit --id A001 --disposition Blocked \
    --file workers/grok-01/assignment/A001/RETURN-blocked.json --as grok-01 --json \
    >"$RAW/${case}_submit_stdout.txt" 2>"$RAW/${case}_submit_stderr.txt" &
  local pid=$!
  local killed=0 landed=0
  # Busy-poll: kill when file grows OR after short budget.
  for _ in $(seq 1 5000); do
    if ! kill -0 "$pid" 2>/dev/null; then
      break
    fi
    after=$(wc -c <"$root/.ws/gate/events.jsonl" 2>/dev/null || echo "$before")
    if [[ "$after" -gt "$before" ]]; then
      kill -9 "$pid" 2>/dev/null || true
      killed=1
      landed=1
      wait "$pid" 2>/dev/null
      break
    fi
  done
  # If still alive (write window missed), SIGKILL anyway and note.
  if kill -0 "$pid" 2>/dev/null; then
    kill -9 "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null
    killed=1
    landed=0
  fi
  set -e
  echo "before_bytes=$before after_bytes=$(wc -c <"$root/.ws/gate/events.jsonl" 2>/dev/null || echo 0) killed=$killed landed_in_write_window=$landed" \
    >"$RAW/${case}_kill.txt"
  note "$case: killed=$killed landed_in_write_window=$landed pad_mb=$pad_mb"
}

point5() {
  note "=== Point 5: during return submission ==="

  # 5a: SIGKILL with large payload (widen write window)
  local root="$BOOKS/p5a" case=p5a_sigkill_large
  setup_book "$root"
  pull_pack "$root" A001 >/dev/null
  sigkill_during_submit "$root" "$case" 8
  snapshot_disk "$root" "$RAW/${case}_disk.txt"
  gate_probe "$root" "$RAW" "$case"
  fresh_worker_view "$root" "$RAW" "$case"
  retry_probe "$root" "$RAW" "$case" -- \
    returns submit --id A001 --disposition Blocked \
    --file workers/grok-01/assignment/A001/RETURN-blocked.json --as grok-01
  echo "return.submit=$(count_kind "$root" return.submit)" >"$RAW/${case}_counts.txt"

  # 5b: SIGKILL with tiny payload (likely miss window)
  root="$BOOKS/p5b"; case=p5b_sigkill_tiny
  setup_book "$root"
  pull_pack "$root" A001 >/dev/null
  sigkill_during_submit "$root" "$case" 0
  snapshot_disk "$root" "$RAW/${case}_disk.txt"
  gate_probe "$root" "$RAW" "$case"
  fresh_worker_view "$root" "$RAW" "$case"
  retry_probe "$root" "$RAW" "$case" -- \
    returns submit --id A001 --disposition Blocked \
    --file workers/grok-01/assignment/A001/RETURN-blocked.json --as grok-01

  # 5c: cut-off last line (power-loss class; NOT SIGKILL)
  root="$BOOKS/p5c"; case=p5c_truncated_log
  setup_book "$root"
  pull_pack "$root" A001 >/dev/null
  write_blocked_return "$root" A001 0 >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" returns submit --id A001 --disposition Blocked \
    --file workers/grok-01/assignment/A001/RETURN-blocked.json --as grok-01 --json \
    >"$RAW/${case}_pre.txt" 2>&1
  # Truncate last line mid-JSON
  python3 - <<PY
from pathlib import Path
p = Path("$root/.ws/gate/events.jsonl")
data = p.read_bytes()
# drop last 40 bytes without newline repair
if len(data) > 80:
    p.write_bytes(data[:-40])
print("truncated to", p.stat().st_size)
PY
  snapshot_disk "$root" "$RAW/${case}_disk.txt"
  gate_probe "$root" "$RAW" "$case"
  fresh_worker_view "$root" "$RAW" "$case"
  retry_probe "$root" "$RAW" "$case" -- \
    returns submit --id A001 --disposition Blocked \
    --file workers/grok-01/assignment/A001/RETURN-blocked.json --as grok-01

  # 5d: leftover .tmp and .lock (separate from kill)
  root="$BOOKS/p5d"; case=p5d_leftover_tmp_lock
  setup_book "$root"
  pull_pack "$root" A001 >/dev/null
  echo 'partial' >"$root/.ws/gate/events.jsonl.tmp"
  echo 'lock' >"$root/.ws/gate/events.jsonl.lock"
  echo 'stale' >"$root/.ws/gate/packs/A001.json.tmp"
  snapshot_disk "$root" "$RAW/${case}_disk.txt"
  gate_probe "$root" "$RAW" "$case"
  fresh_worker_view "$root" "$RAW" "$case"
  write_blocked_return "$root" A001 0 >/dev/null
  retry_probe "$root" "$RAW" "$case" -- \
    returns submit --id A001 --disposition Blocked \
    --file workers/grok-01/assignment/A001/RETURN-blocked.json --as grok-01
}

# ---------------------------------------------------------------------------
# Point 6 — during checker review (Assigned check, no submit)
# ---------------------------------------------------------------------------
point6() {
  local root="$BOOKS/p6" case=p6_during_check
  note "=== Point 6: during checker review ==="
  setup_book_git "$root"
  pull_pack "$root" A001 >/dev/null
  local start end
  start=$(cd "$root" && git rev-parse HEAD)
  echo 'fn feature() {}' >"$root/src/feature.rs"
  (cd "$root" && git add src/feature.rs && git commit -q -m "feat")
  end=$(cd "$root" && git rev-parse HEAD)
  write_did_return "$root" A001 "$start" "$end" "src/feature.rs" >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" returns submit --id A001 --disposition Did \
    --file workers/grok-01/assignment/A001/RETURN-did.json --as grok-01 --json \
    >"$RAW/${case}_return.txt" 2>&1
  WORKSTATION_ROOT="$root" "$WS_BIN" checks assign --id A001 --as codex-prime --json \
    >"$RAW/${case}_assign.txt" 2>&1
  # interrupt: no check.submit yet; leave a local checker note
  mkdir -p "$root/workers/claude-01/build"
  echo 'draft notes: looks ok but not submitted' >"$root/workers/claude-01/build/notes.txt"
  snapshot_disk "$root" "$RAW/${case}_disk.txt"
  gate_probe "$root" "$RAW" "$case"
  fresh_worker_view "$root" "$RAW" "$case" claude-01
  # re-assign
  retry_probe "$root" "$RAW" "${case}_reassign" -- checks assign --id A001 --as codex-prime
  # submit once then retry
  {
    set +e
    WORKSTATION_ROOT="$root" "$WS_BIN" checks submit --id A001 --outcome pass --note ok --as claude-01 --json
    echo "first_check_exit=$?"
    WORKSTATION_ROOT="$root" "$WS_BIN" checks submit --id A001 --outcome pass --note ok --as claude-01 --json
    echo "retry_check_exit=$?"
    set -e
  } >"$RAW/${case}_check_retry.txt" 2>&1
  echo "check.submit=$(count_kind "$root" check.submit)" >"$RAW/${case}_counts.txt"
}

# ---------------------------------------------------------------------------
# Point 7 — after check submitted, before closeout (+ SIGKILL on accept)
# ---------------------------------------------------------------------------
point7() {
  note "=== Point 7: after check, before closeout ==="
  local root="$BOOKS/p7a" case=p7a_checked_pre_closeout
  setup_book_git "$root"
  pull_pack "$root" A001 >/dev/null
  local start end
  start=$(cd "$root" && git rev-parse HEAD)
  echo 'fn feature() {}' >"$root/src/feature.rs"
  (cd "$root" && git add src/feature.rs && git commit -q -m "feat")
  end=$(cd "$root" && git rev-parse HEAD)
  write_did_return "$root" A001 "$start" "$end" "src/feature.rs" >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" returns submit --id A001 --disposition Did \
    --file workers/grok-01/assignment/A001/RETURN-did.json --as grok-01 --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" checks assign --id A001 --as codex-prime --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" checks submit --id A001 --outcome pass --note ok --as claude-01 --json \
    >"$RAW/${case}_check.txt" 2>&1
  snapshot_disk "$root" "$RAW/${case}_disk.txt"
  gate_probe "$root" "$RAW" "$case"
  fresh_worker_view "$root" "$RAW" "$case" grok-01
  # closeout is read-only
  {
    set +e
    WORKSTATION_ROOT="$root" "$WS_BIN" handoff closeout --json
    echo "closeout_exit=$?"
    WORKSTATION_ROOT="$root" "$WS_BIN" handoff closeout --json
    echo "closeout_retry_exit=$?"
    set -e
  } >"$RAW/${case}_closeout.txt" 2>&1
  local ev_before ev_after
  ev_before=$(wc -c <"$root/.ws/gate/events.jsonl")
  WORKSTATION_ROOT="$root" "$WS_BIN" handoff closeout --json >/dev/null 2>&1 || true
  ev_after=$(wc -c <"$root/.ws/gate/events.jsonl")
  echo "events_bytes_before_closeout=$ev_before after=$ev_after" >"$RAW/${case}_closeout_mutate.txt"

  # 7b: SIGKILL during packs accept (mutating closeout-adjacent)
  root="$BOOKS/p7b"; case=p7b_sigkill_accept
  setup_book_git "$root"
  pull_pack "$root" A001 >/dev/null
  start=$(cd "$root" && git rev-parse HEAD)
  echo 'fn feature() {}' >"$root/src/feature.rs"
  (cd "$root" && git add src/feature.rs && git commit -q -m "feat")
  end=$(cd "$root" && git rev-parse HEAD)
  write_did_return "$root" A001 "$start" "$end" "src/feature.rs" >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" returns submit --id A001 --disposition Did \
    --file workers/grok-01/assignment/A001/RETURN-did.json --as grok-01 --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" checks assign --id A001 --as codex-prime --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" checks submit --id A001 --outcome pass --note ok --as claude-01 --json >/dev/null
  local before
  before=$(wc -c <"$root/.ws/gate/events.jsonl")
  set +e
  WORKSTATION_ROOT="$root" "$WS_BIN" packs accept --id A001 --note "ok" --as codex-prime --json \
    >"$RAW/${case}_stdout.txt" 2>"$RAW/${case}_stderr.txt" &
  local pid=$!
  local landed=0
  for _ in $(seq 1 5000); do
    if ! kill -0 "$pid" 2>/dev/null; then break; fi
    local after
    after=$(wc -c <"$root/.ws/gate/events.jsonl" 2>/dev/null || echo "$before")
    if [[ "$after" -gt "$before" ]]; then
      kill -9 "$pid" 2>/dev/null || true
      landed=1
      wait "$pid" 2>/dev/null
      break
    fi
  done
  if kill -0 "$pid" 2>/dev/null; then
    kill -9 "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null
    landed=0
  fi
  set -e
  echo "landed_in_write_window=$landed before=$before after=$(wc -c <"$root/.ws/gate/events.jsonl")" \
    >"$RAW/${case}_kill.txt"
  snapshot_disk "$root" "$RAW/${case}_disk.txt"
  gate_probe "$root" "$RAW" "$case"
  retry_probe "$root" "$RAW" "$case" -- packs accept --id A001 --note ok --as codex-prime
  echo "pack.accept=$(count_kind "$root" pack.accept)" >"$RAW/${case}_counts.txt"

  # 7c: truncated log after check.submit
  root="$BOOKS/p7c"; case=p7c_truncated_after_check
  setup_book_git "$root"
  pull_pack "$root" A001 >/dev/null
  start=$(cd "$root" && git rev-parse HEAD)
  echo 'fn feature() {}' >"$root/src/feature.rs"
  (cd "$root" && git add src/feature.rs && git commit -q -m "feat")
  end=$(cd "$root" && git rev-parse HEAD)
  write_did_return "$root" A001 "$start" "$end" "src/feature.rs" >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" returns submit --id A001 --disposition Did \
    --file workers/grok-01/assignment/A001/RETURN-did.json --as grok-01 --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" checks assign --id A001 --as codex-prime --json >/dev/null
  WORKSTATION_ROOT="$root" "$WS_BIN" checks submit --id A001 --outcome pass --note ok --as claude-01 --json >/dev/null
  python3 - <<PY
from pathlib import Path
p = Path("$root/.ws/gate/events.jsonl")
data = p.read_bytes()
p.write_bytes(data[:-55])
print("truncated", p.stat().st_size)
PY
  snapshot_disk "$root" "$RAW/${case}_disk.txt"
  gate_probe "$root" "$RAW" "$case"
  retry_probe "$root" "$RAW" "$case" -- packs accept --id A001 --note ok --as codex-prime
}

# Run all points
point1
point2
point3
point4
point5
point6
point7

note "Phase 1 complete. Summarizing..."
python3 - <<'PY' "$OUT" "$RAW"
import json, pathlib, re, sys
out = pathlib.Path(sys.argv[1])
raw = pathlib.Path(sys.argv[2])
rows = []

def read(p):
    try:
        return pathlib.Path(p).read_text(errors="replace")
    except Exception as e:
        return f"<missing: {e}>"

def exit_of(text, key="retry_exit"):
    m = re.search(rf"{key}=(\d+)", text)
    return int(m.group(1)) if m else None

def verify_exits(tag):
    t = read(raw / f"{tag}_gate.txt")
    return {
        "verify": exit_of(t, "verify_exit"),
        "rebuild": exit_of(t, "rebuild_exit"),
        "verify_after_rebuild": exit_of(t, "verify_after_rebuild_exit"),
    }

cases = [
  ("1", "p1_after_pull", "After pull"),
  ("2", "p2_during_impl", "During implementation"),
  ("3", "p3_written_no_commit", "Written, no commit"),
  ("4", "p4_committed_no_return", "Committed, no return"),
  ("5a", "p5a_sigkill_large", "SIGKILL mid return (large)"),
  ("5b", "p5b_sigkill_tiny", "SIGKILL mid return (tiny)"),
  ("5c", "p5c_truncated_log", "Truncated events.jsonl"),
  ("5d", "p5d_leftover_tmp_lock", "Leftover tmp/lock"),
  ("6", "p6_during_check", "During checker review"),
  ("7a", "p7a_checked_pre_closeout", "Checked, pre-closeout"),
  ("7b", "p7b_sigkill_accept", "SIGKILL mid accept"),
  ("7c", "p7c_truncated_after_check", "Truncated after check"),
]
for point, tag, title in cases:
    disk = read(raw / f"{tag}_disk.txt")
    gate = verify_exits(tag)
    retry = read(raw / f"{tag}_retry.txt")
    kill = read(raw / f"{tag}_kill.txt") if (raw / f"{tag}_kill.txt").exists() else ""
    counts = read(raw / f"{tag}_counts.txt") if (raw / f"{tag}_counts.txt").exists() else ""
    last_json = "ok" if "last_line_json=ok" in disk else ("TRUNCATED" if "TRUNCATED" in disk else "unknown")
    rows.append({
        "point": point,
        "case": tag,
        "title": title,
        "gate": gate,
        "retry_exit": exit_of(retry),
        "last_line_json": last_json,
        "kill": kill.strip(),
        "counts": counts.strip(),
        "pack_state_snippet": next((ln for ln in disk.splitlines() if '"state"' in ln), ""),
    })

(out / "phase1_cases.json").write_text(json.dumps(rows, indent=2))
md = ["# Phase 1 raw case digest", ""]
md.append("| Point | Case | verify | rebuild | verify2 | retry | last_line |")
md.append("| --- | --- | --- | --- | --- | --- | --- |")
for r in rows:
    g = r["gate"]
    md.append(
        f"| {r['point']} | {r['case']} | {g['verify']} | {g['rebuild']} | {g['verify_after_rebuild']} | {r['retry_exit']} | {r['last_line_json']} |"
    )
    if r["kill"]:
        md.append(f"| | kill: `{r['kill']}` | | | | | |")
    if r["counts"]:
        md.append(f"| | counts: `{r['counts']}` | | | | | |")
(out / "DIGEST.md").write_text("\n".join(md) + "\n")
print("wrote", out / "DIGEST.md")
PY

note "Done. Digest at $OUT/DIGEST.md"
