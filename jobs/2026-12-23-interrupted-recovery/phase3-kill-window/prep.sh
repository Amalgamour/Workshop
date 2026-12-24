#!/usr/bin/env bash
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=ir-common.sh
source "$SCRIPT_DIR/ir-common.sh"

PK_BASE="${PK_BASE:-/tmp/ws-pk/base}"
PK_TRIAL="${PK_TRIAL:-/tmp/ws-pk/trial}"

setup_book "$PK_BASE"
pull_pack "$PK_BASE" A001 >/dev/null
write_blocked_return "$PK_BASE" A001 0

echo "Base project ready at $PK_BASE"