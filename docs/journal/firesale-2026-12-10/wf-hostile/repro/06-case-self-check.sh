#!/usr/bin/env bash
# Defect: the builder check compares the name as exact text.
# matthew can check a return claimed by Matthew, and the verdict is pass.
# Expected: refused, the builder may not check its own work.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit case)"
issue_default "$KIT"
work_hello "$KIT" >/dev/null
WF_ROOT="$KIT" "$WF" lockout "$PAGE" 05 --reason check --as matthew >/dev/null
set +e
out="$(WF_ROOT="$KIT" "$WF" check "$PAGE" 1 --note "looks fine" --as matthew 2>&1)"
ec=$?
set -e
say "EXPECTED: refused, the builder may not check its own work"
say "ACTUAL: exit $ec"
printf '%s\n' "$out" | head -n 6
if printf '%s\n' "$out" | grep -q 'check 05.01: pass'; then
  exit 1
fi
exit 0
