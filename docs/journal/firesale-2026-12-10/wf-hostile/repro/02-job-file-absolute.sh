#!/usr/bin/env bash
# Defect: a job file that is an absolute path is written there, outside the kit.
# Expected: wf refuses an absolute file path.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit absfile)"
MARK="/tmp/wf-repro-abs-file.md"
rm -f "$MARK"
PACK="$KIT/bad.txt"
cat >"$PACK" <<EOF
repo: game
start: main
outcome: escape
w01: kind: write | title: T | reason: r | how: type words | file: $MARK | done when: exists | check: file-exists:$MARK
w02: kind: note | title: note | reason: r | how: h | file: none | done when: d | check: n
may touch: docs/
checks: file-exists:docs/new.md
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
say "EXPECTED: $MARK does not exist"
if [[ -f "$MARK" ]]; then
  say "ACTUAL: wrote $MARK with: $(cat "$MARK")"
  exit 1
fi
say "ACTUAL: file was not written"
exit 0
