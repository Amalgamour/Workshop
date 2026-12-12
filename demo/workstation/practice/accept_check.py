#!/usr/bin/env python3
"""Practice warm-up acceptance: tg-0.1 return + tictactoe.py smoke (framing only)."""
from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
WORKER = ROOT / "worker"
TG_CHECK = ROOT.parents[2] / "docs" / "design" / "template-grammar" / "check.py"


def fail(msg: str) -> None:
    print(f"FAIL: {msg}")
    sys.exit(1)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--pack", type=Path, default=ROOT / "pack.tg.json")
    ap.add_argument("--return", dest="ret", type=Path, default=WORKER / ".ws/outbox/return.tg.json")
    ap.add_argument("--skip-tg", action="store_true", help="only artifact/smoke checks")
    args = ap.parse_args()

    if not args.ret.is_file():
        fail(f"missing return {args.ret}")

    if not args.skip_tg:
        if not TG_CHECK.is_file():
            fail(f"missing template checker {TG_CHECK}")
        proc = subprocess.run(
            [sys.executable, str(TG_CHECK), "--pack", str(args.pack), "--return", str(args.ret)],
            capture_output=True,
            text=True,
        )
        if proc.returncode != 0:
            print(proc.stdout)
            print(proc.stderr, file=sys.stderr)
            fail("template grammar check.py did not print OK")

    script = WORKER / "tictactoe.py"
    if not script.is_file():
        fail("worker/tictactoe.py not found — build the game in the worker folder")

    text = script.read_text(encoding="utf-8")
    for name in ("print_board", "winner"):
        if f"def {name}" not in text:
            fail(f"tictactoe.py must define {name}()")

    import json

    w03 = json.loads(args.ret.read_text(encoding="utf-8"))["items"].get("w03", {})
    reqs = w03.get("requests") or []
    face_ok = any(
        r.get("kind") == "face" and str(r.get("face", "")).strip() == "01" for r in reqs
    )
    if not face_ok:
        fail("w03 must include a face request for face 01 (D169 practice step)")

    proc = subprocess.run(
        [sys.executable, "tictactoe.py", "--smoke"],
        cwd=WORKER,
        capture_output=True,
        text=True,
    )
    out = (proc.stdout + proc.stderr).strip()
    if proc.returncode != 0 or "SMOKE OK" not in out:
        fail(f"tictactoe.py --smoke failed:\n{out}")

    print("PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())