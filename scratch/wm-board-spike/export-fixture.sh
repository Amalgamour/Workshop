#!/usr/bin/env bash
# Copy wf page logs from a pinned wf branch commit into fixture/pages/ (read-only export).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
WF_REF="${WF_REF:-origin/cursor/wf-work-session-2026-12-09}"
WF_SHA="${WF_SHA:-180d292ad50fed8731697539d3bbaed93e930c5f}"
REPO_ROOT="$(cd "$ROOT/../.." && pwd)"
cd "$REPO_ROOT"
git fetch origin cursor/wf-work-session-2026-12-09 2>/dev/null || true
DEST="$ROOT/fixture/pages"
mkdir -p "$DEST"
for path in $(git ls-tree -r --name-only "$WF_REF" | rg '^\.workshop/logs/.+/log\.jsonl$'); do
  addr=$(echo "$path" | sed -n 's|^\.workshop/logs/\([^/]*\)/log\.jsonl$|\1|p')
  mkdir -p "$DEST/$addr"
  git show "${WF_SHA}:${path}" > "$DEST/$addr/log.jsonl"
done
echo "exported $(find "$DEST" -name log.jsonl | wc -l) logs from wf ${WF_SHA:0:8}"
node "$ROOT/gen-board-data.mjs"