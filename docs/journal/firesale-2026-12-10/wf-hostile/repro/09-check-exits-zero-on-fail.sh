#!/usr/bin/env bash
# Defect: wf check exits 0 when the verdict is fail.
# Expected: a failed check exits non-zero, so a script can stop.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit checkexit)"
PACK="$KIT/bad.txt"
cat >"$PACK" <<'EOF'
repo: game
start: main
outcome: miss
w01: kind: write | title: T | reason: r | how: type words | file: docs/new.md | done when: exists | check: file-exists:docs/new.md
w02: kind: note | title: note | reason: r | how: h | file: none | done when: d | check: n
may touch: docs/
checks: file-exists:docs/missing.md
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
WF_ROOT="$KIT" "$WF" lockout "$PAGE" 05 --reason check --as chk >/dev/null
set +e
out="$(WF_ROOT="$KIT" "$WF" check "$PAGE" 1 --note "looks fine" --as chk 2>&1)"
ec=$?
set -e
say "EXPECTED: verdict fail and exit non-zero"
say "ACTUAL: exit $ec"
printf '%s\n' "$out" | head -n 4
if [[ $ec -eq 0 ]] && printf '%s\n' "$out" | grep -q 'check 05.01: fail'; then
  exit 1
fi
exit 0
