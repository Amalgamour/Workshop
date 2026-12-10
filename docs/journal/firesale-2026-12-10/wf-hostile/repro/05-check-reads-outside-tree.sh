#!/usr/bin/env bash
# Defect: file-exists with ../ can see a file outside the returned commit.
# wf check then says pass. The gate does not prove the commit.
# Expected: the check fails, or refuses a path that leaves the tree.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit passwd)"
PACK="$KIT/bad.txt"
cat >"$PACK" <<'EOF'
repo: game
start: main
outcome: escape
w01: kind: write | title: T | reason: r | how: type words | file: docs/new.md | done when: exists | check: file-exists:docs/new.md
w02: kind: note | title: note | reason: r | how: h | file: none | done when: d | check: n
may touch: docs/
checks: file-exists:../../../../../../etc/passwd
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
say "EXPECTED: check fails, because /etc/passwd is not in the returned commit. exit non-zero"
say "ACTUAL: exit $ec"
printf '%s\n' "$out" | head -n 8
if printf '%s\n' "$out" | grep -q 'check 05.01: pass'; then
  exit 1
fi
exit 0
