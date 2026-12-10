#!/usr/bin/env bash
# Defect: the repo folder may be an absolute path. The pack is issued against it.
# Expected: wf refuses a repo folder outside the kit.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit absrepo)"
ABS="$KIT-outside-repo"
rm -rf "$ABS"
mkdir -p "$ABS"
git -C "$ABS" init -q -b main
echo a >"$ABS/a.txt"
git -C "$ABS" add a.txt
git -C "$ABS" -c user.name=t -c user.email=t@wf.work.local commit -q -m start
input="$(cat <<EOF
pri
prime
10.10.10.9091
Make a doc
none
2
file-exists:a.txt
checks pass
$ABS

write
T
r
h
a.txt
small
exists
file-exists:a.txt
no
yes
EOF
)"
set +e
out="$(WF_ROOT="$KIT" "$WF" build <<<"$input" 2>&1)"
ec=$?
set -e
say "EXPECTED: refused, repo is outside the kit"
if [[ $ec -eq 0 ]] && printf '%s\n' "$out" | grep -q 'Pack ready'; then
  say "ACTUAL: issued a pack whose repo is $ABS"
  exit 1
fi
say "ACTUAL: exit $ec"
exit 0
