#!/bin/sh
# Read-only RS05 probes for LI v2.1 clean HTML.
set -eu
CLEAN="${1:-jobs/2026-12-23-li-combine/Layered Intelligence Core Design v2.1.html}"
echo "file=$CLEAN"
echo -n "note-free: "; rg -c '>>> NOTE|<<< END NOTE' "$CLEAN" && echo FAIL || echo PASS
echo -n "open-notes: "; rg -c '\| OPEN \|' "$CLEAN" && echo FAIL || echo PASS
echo "done"