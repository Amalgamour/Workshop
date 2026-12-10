#!/usr/bin/env bash
# Defect: an empty GIT_AUTHOR_NAME overrides the per-commit identity wf sets.
# The return commit fails after the interview. The HOWTO fallback does not win.
# A truly unset identity (no config, no author env) still files the return.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit emptyauthor)"
issue_default "$KIT"
input="$(cat <<'EOF'
Matthew
worker
10.10.10.9091
yes
because
hello

done
did the thing
none
doing
nothing
learned
stopped
next
none
none
none
none
compared the file
whys ok
summary
none
yes
EOF
)"
set +e
out="$(env GIT_AUTHOR_NAME= GIT_AUTHOR_EMAIL= GIT_COMMITTER_NAME= GIT_COMMITTER_EMAIL= \
  WF_ROOT="$KIT" "$WF" work <<<"$input" 2>&1)"
ec=$?
set -e
say "EXPECTED: the return is filed. wf sets the commit identity itself."
say "ACTUAL: exit $ec"
if printf '%s\n' "$out" | grep -q 'empty ident'; then
  say "ACTUAL: return commit failed: empty ident name"
  exit 1
fi
exit 0
