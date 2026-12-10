#!/usr/bin/env bash
# Defect: a job file of ../outside.md is written outside the kit repo, and the return is filed.
# Expected: wf refuses the path, or does not write outside game/.
# The script exits 1 while that write still happens.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit dotdot)"
PACK="$KIT/bad.txt"
cat >"$PACK" <<'EOF'
repo: game
start: main
outcome: escape
w01: kind: write | title: T | reason: r | how: type words | file: ../outside.md | done when: exists | check: file-exists:../outside.md
w02: kind: note | title: note | reason: r | how: h | file: none | done when: d | check: n
may touch: docs/
checks: file-exists:../outside.md
stop if: none
done-when: checks pass.
EOF
WF_ROOT="$KIT" "$WF" lockout "$PAGE" 04 --reason repro --as pri >/dev/null
WF_ROOT="$KIT" "$WF" draft "$PAGE" --file "$PACK" --as pri >/dev/null
WF_ROOT="$KIT" "$WF" release "$PAGE" --as pri >/dev/null
WF_ROOT="$KIT" "$WF" lockout "$PAGE" 05 --reason repro --as pri >/dev/null
WF_ROOT="$KIT" "$WF" pack "$PAGE" 1 --as pri >/dev/null
WF_ROOT="$KIT" "$WF" release "$PAGE" --as pri >/dev/null
WF_ROOT="$KIT" "$WF" lockout "$PAGE" 05 --reason repro --as pri >/dev/null
WF_ROOT="$KIT" "$WF" issue "$PAGE" 1 --as pri >/dev/null
WF_ROOT="$KIT" "$WF" release "$PAGE" --as pri >/dev/null
work_hello "$KIT" >/dev/null
say "EXPECTED: $KIT/outside.md does not exist"
if [[ -f "$KIT/outside.md" ]]; then
  say "ACTUAL: wrote $KIT/outside.md with: $(cat "$KIT/outside.md")"
  exit 1
fi
say "ACTUAL: file was not written"
exit 0
