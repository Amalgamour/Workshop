#!/usr/bin/env python3
"""practice-01 bench checker: tg return + w03 face + optional tictactoe --smoke."""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
TG = REPO / "docs" / "design" / "template-grammar" / "check.py"


def fail(msg: str) -> int:
    print(f"FAIL: {msg}")
    return 1


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--pack", type=Path, required=True)
    ap.add_argument("--return", dest="ret", type=Path, required=True)
    ap.add_argument("--worker", type=Path, help="directory containing tictactoe.py for smoke")
    args = ap.parse_args()

    if not TG.is_file():
        return fail(f"missing {TG}")
    proc = subprocess.run(
        [sys.executable, str(TG), "--pack", str(args.pack), "--return", str(args.ret)],
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        print(proc.stdout)
        print(proc.stderr, file=sys.stderr)
        return fail("template grammar check")

    data = json.loads(args.ret.read_text(encoding="utf-8"))
    reqs = (data.get("items") or {}).get("w03", {}).get("requests") or []
    if not any(r.get("kind") == "face" and str(r.get("face")) == "01" for r in reqs):
        return fail("w03 must include face request for 01")

    if args.worker:
        script = args.worker / "tictactoe.py"
        if not script.is_file():
            return fail(f"missing {script}")
        proc = subprocess.run(
            [sys.executable, "tictactoe.py", "--smoke"],
            cwd=args.worker,
            capture_output=True,
            text=True,
        )
        if proc.returncode != 0 or "SMOKE OK" not in (proc.stdout + proc.stderr):
            return fail("tictactoe.py --smoke")

    print("OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())