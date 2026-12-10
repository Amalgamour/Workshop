#!/usr/bin/env bash
# Defect: wf show --full prints a raw ESC from the return.
# The screen can be cleared. The 05 view is supposed to escape it as \u{1b}.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
KIT="$(setup_kit esc)"
issue_default "$KIT"
# The typed line contains ESC. printf so the byte is real.
input="$(printf 'Matthew\nworker\n%s\nyes\nbecause\nhello\033[2Jworld\n\ndone\ndid\nnone\ndoing\nnothing\nlearned\nstopped\nnext\nnone\nnone\nnone\nnone\ncompared\nwhys\nsum\nnone\nyes\n' "$PAGE")"
WF_ROOT="$KIT" "$WF" work <<<"$input" >/dev/null
out="$(WF_ROOT="$KIT" "$WF" show "$PAGE" 05.01 --full 2>&1 || true)"
say "EXPECTED: the view shows \u{1b} and does not contain a raw ESC byte"
if printf '%s' "$out" | grep -q $'\033'; then
  say "ACTUAL: wf show --full contains a raw ESC byte"
  exit 1
fi
say "ACTUAL: no raw ESC"
exit 0
