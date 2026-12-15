#!/usr/bin/env bash
# Capture real redraft CLI output for bench/redraft/tool-demo-transcript.txt
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
BIN="${REDRAFT_BIN:-$ROOT/target-builder/release/redraft}"
CLAY="$ROOT/docs/design/layered-intelligence/sources/CLAY-OF-EXPERIENCE-AND-LAYERED-INTELLIGENCE-draft-02.md"
DEMO="$ROOT/bench/redraft/clay-demo"
mkdir -p "$DEMO"
cd "$DEMO"
rm -rf .redraft .ws draft-*.md

run() { echo "\$ $*"; "$@"; echo; }

integrate() {
  python3 - "$@" <<'PY'
import re, sys
path, pid, old, new = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
text = open(path, encoding="utf-8").read()
pat = rf'(<!-- redraft:passage id="{re.escape(pid)}" -->\n)(.*?)(\n<!-- /redraft:passage -->)'
def sub(m):
    body = m.group(2)
    notes = ""
    if ">>> NOTE" in body:
        idx = body.index(">>> NOTE")
        notes = body[idx:]
        body = body[:idx]
    body = body.replace(old, new, 1)
    return m.group(1) + body.rstrip() + "\n" + notes + m.group(3)
text2, n = re.subn(pat, sub, text, count=1, flags=re.S)
if n != 1:
    raise SystemExit(f"passage {pid} not edited")
open(path, "w", encoding="utf-8").write(text2)
PY
}

{
  run "$BIN" init --name clay-draft-02
  run "$BIN" seed --draft 01 --from "$CLAY"
  run "$BIN" start --from 01 --to 02
  run "$BIN" note --id R001 --passage p003 --kind change --words "Mark status line for tool demo."
  run "$BIN" note --id R002 --passage p015 --kind change --words "Clarify authority sentence."
  echo "# integrate R001 (manual edit, then strike)"
  integrate draft-02.md p003 "Draft 02 for Matthew" "Draft 02 (tool demo) for Matthew"
  run "$BIN" strike R001 --by model:builder
  run "$BIN" check --base 01 --draft 02 || true
  echo "# integrate R002"
  integrate draft-02.md p015 "separate facts." "separate facts (stated clearly)."
  run "$BIN" strike R002 --by model:builder
  run "$BIN" check --base 01 --draft 02
  run "$BIN" status
  run "$BIN" reread --draft 02
} 2>&1