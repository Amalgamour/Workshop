#!/usr/bin/env bash
# Defect: a corrupt saved session strands the open claim.
# Yes: "no saved session". No: "Nothing ready". wf work cannot finish the pass.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit badsession)"
issue_default "$KIT"
WF_ROOT="$KIT" "$WF" work <<EOF >/dev/null
Matthew
worker
$PAGE
yes
because
stop
EOF
SESS="$KIT/.workshop/work-sessions/${PAGE}.05.01.json"
printf '{not json\n' >"$SESS"
set +e
out="$(WF_ROOT="$KIT" "$WF" work <<EOF 2>&1
Matthew
worker
$PAGE
no
EOF
)"
ec=$?
set -e
say "EXPECTED: saying no continues the open pack, or wf names the broken session file"
say "ACTUAL: exit $ec"
printf '%s\n' "$out" | tail -n 6
if printf '%s\n' "$out" | grep -q 'Nothing ready'; then
  exit 1
fi
exit 0
