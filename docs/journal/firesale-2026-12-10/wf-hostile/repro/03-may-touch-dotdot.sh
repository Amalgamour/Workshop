#!/usr/bin/env bash
# Defect: may touch docs/../../ is accepted. The file list walks out of the repo.
# Expected: pack refuses a may-touch path that leaves the grant.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit maytouch)"
input="$(cat <<'EOF'
pri
prime
10.10.10.9091
Make a doc
none
docs/../../
file-exists:docs/new.md
checks pass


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
set +e
out="$(WF_ROOT="$KIT" "$WF" build <<<"$input" 2>&1)"
ec=$?
set -e
say "EXPECTED: refused, may touch is outside the grant"
if printf '%s\n' "$out" | grep -q 'docs/\.\./\.\./pages/'; then
  say "ACTUAL: build listed files outside the repo (docs/../../pages/...). exit $ec"
  exit 1
fi
say "ACTUAL: exit $ec"
printf '%s\n' "$out" | tail -n 20
exit 0
