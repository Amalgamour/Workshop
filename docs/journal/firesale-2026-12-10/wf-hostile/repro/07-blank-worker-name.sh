#!/usr/bin/env bash
# Defect: a blank worker name claims the pass and files the return.
# Expected: wf refuses an empty name.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit blank)"
issue_default "$KIT"
set +e
out="$(work_hello "$KIT" " " 2>&1)"
ec=$?
set -e
say "EXPECTED: refused, name is empty"
say "ACTUAL: exit $ec"
if printf '%s\n' "$out" | grep -q 'claimed 05.01'; then
  say "ACTUAL: the blank name claimed 05.01"
  exit 1
fi
printf '%s\n' "$out" | head -n 8
exit 0
