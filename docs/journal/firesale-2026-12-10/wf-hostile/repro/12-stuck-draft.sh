#!/usr/bin/env bash
# Defect: repo folder ".." is drafted, then pack fails.
# The next wf build refuses because 05.01 is still a draft.
# Expected: the bad repo is refused before a draft is stored, or wf build offers to redraft.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit stuck)"
input="$(cat <<'EOF'
pri
prime
10.10.10.9091
Make a doc
none
2
file-exists:docs/new.md
checks pass
..

write
T
r
h
docs/new.md
small
exists
file-exists:docs/new.md
no
yes
EOF
)"
WF_ROOT="$KIT" "$WF" build <<<"$input" >/dev/null 2>&1 || true
set +e
out="$(WF_ROOT="$KIT" "$WF" build <<EOF 2>&1
pri
prime
$PAGE
EOF
)"
ec=$?
set -e
say "EXPECTED: the second wf build can still draft, or the first answer was refused up front"
say "ACTUAL: exit $ec"
printf '%s\n' "$out" | tail -n 8
if printf '%s\n' "$out" | grep -q "is at 'draft'"; then
  exit 1
fi
exit 0
