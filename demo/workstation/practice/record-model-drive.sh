#!/usr/bin/env bash
# Visible terminal drive: model-style plain-text session on the practice pack.
# Used for Matthew's screen recording (t947u). Run inside xfce4-terminal.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
BIN="${BIN:-$ROOT/target/release/workstation}"
WORKER="$ROOT/demo/workstation/practice/worker"
INPUT="$ROOT/demo/workstation/practice/mvp-demo-input.txt"

if [[ ! -x "$BIN" ]]; then
  echo "missing $BIN — cargo build --release first" >&2
  exit 1
fi

cd "$WORKER"
rm -rf .ws/sessions .ws/outbox .ws/sign-in.log .ws/folder-view.json .ws/level-rules.txt
mkdir -p .ws/outbox .ws/sessions
rm -f ../packs/pages/90.50.10.1701/05.01/FF.return ../packs/pages/90.50.10.1701/05.01/log.jsonl
[[ -f ../tictactoe.sample.py ]] && cp -f ../tictactoe.sample.py ./tictactoe.py || true

export WORKSTATION_ROOT=.
export TERM=xterm-256color
clear
echo "=== MODEL DRIVE (plain-text workstation session) ==="
echo "worker=$WORKER"
echo "bin=$BIN"
echo "=== feeding the same commands a model types on stdin ==="
sleep 2

# Slow-feed lines so the screen is readable on video
while IFS= read -r line || [[ -n "$line" ]]; do
  printf '%s\n' "$line"
  sleep 0.15
done < "$INPUT" | "$BIN"

echo
echo "=== DONE — board should show DONE; return.tg.json filed ==="
ls -la .ws/outbox/ || true
sleep 4
