# Shared setup for the Dec 10 wf hostile repros.
# Each script sources this, then drives one case.
# A script exits 1 when the defect is still present.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../../.." && pwd)"
WF="${WF:-$ROOT/target-builder/release/wf}"
PAGE="${PAGE:-10.10.10.9091}"

if [[ ! -x "$WF" ]]; then
  echo "Build wf first: CARGO_TARGET_DIR=target-builder cargo build --release -p wf" >&2
  exit 2
fi

say() { printf '%s\n' "$*"; }

setup_kit() {
  local name="$1"
  local kit="/tmp/wf-repro-$name"
  rm -rf "$kit"
  bash "$ROOT/docs/plan/wf-work/setup-practice-build.sh" "$kit" >/dev/null
  echo "$kit"
}

# Issue the practice pack the HOWTO way. Optional extra lines are not used.
issue_default() {
  local kit="$1"
  local input
  input="$(cat <<'EOF'
pri
prime
10.10.10.9091
Make a doc
none
2
file-exists:docs/new.md
checks pass


write
Write doc
learn
type words
docs/new.md
small
exists
file-exists:docs/new.md
no
yes
EOF
)"
  WF_ROOT="$kit" "$WF" build <<<"$input" >/dev/null
}

work_hello() {
  local kit="$1"
  local name="${2:-Matthew}"
  local input
  input="$(cat <<EOF
$name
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
  WF_ROOT="$kit" "$WF" work <<<"$input"
}
