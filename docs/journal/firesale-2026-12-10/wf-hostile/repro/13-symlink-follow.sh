#!/usr/bin/env bash
# Defect: wf work follows a symlink at the document path.
# The typed words land outside the repo. The commit stores the link, not the words.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit symlink)"
issue_default "$KIT"
TARGET="/tmp/wf-repro-symlink-target.md"
rm -f "$TARGET"
ln -s "$TARGET" "$KIT/game/docs/new.md"
work_hello "$KIT" >/dev/null
say "EXPECTED: the words are in the repo file, not at $TARGET"
if [[ -f "$TARGET" ]]; then
  say "ACTUAL: wrote through the symlink. target contains: $(cat "$TARGET")"
  exit 1
fi
say "ACTUAL: symlink was not followed"
exit 0
