#!/usr/bin/env bash
# Hardening, not a loop break. A pack check is a shell command.
# This run's check is "touch" on a marker outside the repo. wf work runs it.
# Expected later: a check cannot create files outside the tree.
# Do not add that lock in this pass. This script only shows the current behavior.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit shell)"
MARK="/tmp/wf-repro-shell-marker"
rm -f "$MARK"
PACK="$KIT/bad.txt"
cat >"$PACK" <<EOF
repo: game
start: main
outcome: shell
w01: kind: write | title: T | reason: r | how: type words | file: docs/new.md | done when: exists | check: file-exists:docs/new.md
w02: kind: note | title: note | reason: r | how: h | file: none | done when: d | check: n
may touch: docs/
checks: touch $MARK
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
say "EXPECTED later: $MARK does not exist"
if [[ -f "$MARK" ]]; then
  say "ACTUAL: wf work ran the pack check and created $MARK"
  exit 1
fi
say "ACTUAL: marker was not created"
exit 0
