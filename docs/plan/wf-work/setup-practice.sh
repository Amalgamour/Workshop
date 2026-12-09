#!/usr/bin/env bash
# Local practice kit for wf work. Does not push anything or touch packs branch.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PRAC="${1:-$ROOT/practice-wf-work}"
WF="${WF:-$ROOT/target-builder/release/wf}"
if [[ ! -x "$WF" ]]; then
  WF="$ROOT/target-builder/debug/wf"
fi
if [[ ! -x "$WF" ]]; then
  echo "Build wf first: CARGO_TARGET_DIR=target-builder cargo build -p wf" >&2
  exit 1
fi

rm -rf "$PRAC"
mkdir -p "$PRAC/game/src" "$PRAC/game/docs"
cd "$PRAC/game"
git init -q
git checkout -q -b main
echo 'a = 1' > src/a.rs
git add . && git -c user.name=wf-practice -c user.email=wf-practice@wf.work.local commit -q -m start

export WF_ROOT="$PRAC"
PAGE=10.10.10.9091

$WF init-page "$PAGE" --title practice --person mat --prime pri \
  --grant 'src/,docs/' --grant-ref t1 --as mat

$WF lockout "$PAGE" 04 --reason practice --as pri
$WF face-write "$PAGE" 04 --section goals --text 'practice wf work' --as pri
$WF release "$PAGE" --as pri

$WF lockout "$PAGE" 01 --reason practice --as pri
$WF face-write "$PAGE" 01 --text $'Goal: practice wf work.\nDone when: checks pass.' --as pri
$WF face-write "$PAGE" 06 --text 'practice note' --as pri
$WF release "$PAGE" --as pri

cat > "$PRAC/pack-old.txt" <<'EOF'
repo: game
templates: 4
start: main
outcome: practice old shape
w01: Write docs/practice.md line one
w02: kind: note | title: learned | reason: close | how: answer | file: none | done when: done | check: none
may touch: docs/
checks: file-exists:docs/practice.md
stop if: none
done-when: checks pass.
EOF

cat > "$PRAC/pack-new.txt" <<'EOF'
repo: game
start: main
outcome: practice new shape
w01: kind: build | title: Doc | reason: learn | how: type words | file: docs/new.md | done when: exists | check: file-exists:docs/new.md
w02: kind: note | title: note | reason: r | how: h | file: none | done when: d | check: n
may touch: docs/
checks: file-exists:docs/new.md
stop if: none
done-when: checks pass.
EOF

$WF lockout "$PAGE" 04 --reason pack --as pri
$WF draft "$PAGE" --file "$PRAC/pack-old.txt" --as pri
$WF release "$PAGE" --as pri
$WF lockout "$PAGE" 05 --reason pack --as pri
$WF pack "$PAGE" 1 --as pri
$WF issue "$PAGE" 1 --as pri
$WF release "$PAGE" --as pri

echo ""
echo "Practice kit ready at: $PRAC"
echo "Start:  cd $PRAC && WF_ROOT=. $WF work"
echo "Page:   $PAGE has issued 05.01 (old-shape jobs + note)."
echo "After closing 05.01, draft pack-new.txt as pass 02 for new-shape practice."