#!/bin/sh
# Throwaway hostile probes for pass 20 @ cb72758b. Run from empty temp dir mindset.
# Usage: WS_BIN=/path/to/ws sh probes-hostile-pass20.sh
# Does not modify Workshop src/ or tests/.
set -eu
WS="${WS_BIN:?set WS_BIN to built ws binary}"
ROOT="${ROOT:-/tmp/ws-hostile-probe-$$}"
export WORKSTATION_ROOT="$ROOT"
rm -rf "$ROOT" && mkdir -p "$ROOT"

ws() { "$WS" "$@" 2>&1; }

ws init --project-name probe --person codex-prime --prime codex-prime --as codex-prime --json >/dev/null
ws workers register --id builder-a --model m --provider cli --capabilities builder --as codex-prime --json >/dev/null
ws workers register --id chk --model m --provider cli --capabilities checker --as codex-prime --json >/dev/null
git -C "$ROOT" init -q && git -C "$ROOT" config user.email p@test && git -C "$ROOT" config user.name p
git -C "$ROOT" commit --allow-empty -q -m start
ws packs create --id A001 --builder builder-a --checker chk --objective x --items w01:x --as codex-prime --json >/dev/null
ws packs issue --id A001 --as codex-prime --json >/dev/null
ws packs pull --id A001 --as builder-a --json >/dev/null

EV="$ROOT/.ws/gate/events.jsonl"
cp "$EV" "$EV.full"
head -n 2 "$EV.full" > "$EV"
echo "--- truncated events ---"
ws packs list --as codex-prime --json | head -n 3
ws packs inspect --id A001 --as codex-prime --json | head -n 5
echo "--- restore + rebuild ---"
cp "$EV.full" "$EV"
ws gate rebuild --as codex-prime --json | head -n 3