#!/usr/bin/env bash
# Defect: kill -9 during wf work leaves .wf-lock and an open claim, and no saved session.
# The next wf work waits about 5 seconds, then stops. Status still works.
# Expected: a dead lock does not block the same worker from continuing.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit kill9)"
issue_default "$KIT"
# Keep stdin open so wf is blocked mid-interview, then kill it.
fifo="$KIT/in.fifo"
mkfifo "$fifo"
WF_ROOT="$KIT" "$WF" work <"$fifo" >/tmp/wf-repro-kill9.out 2>&1 &
pid=$!
exec 3>"$fifo"
printf 'Matthew\nworker\n%s\nyes\nbecause\n' "$PAGE" >&3
sleep 0.8
kill -9 "$pid" 2>/dev/null || true
wait "$pid" 2>/dev/null || true
exec 3>&- || true
say "EXPECTED: the next wf work can continue. No hand delete of .wf-lock."
set +e
out="$(WF_ROOT="$KIT" "$WF" work <<EOF 2>&1
Matthew
worker
$PAGE
EOF
)"
ec=$?
set -e
say "ACTUAL: exit $ec"
printf '%s\n' "$out" | tail -n 6
if printf '%s\n' "$out" | grep -q '.wf-lock exists'; then
  exit 1
fi
exit 0
