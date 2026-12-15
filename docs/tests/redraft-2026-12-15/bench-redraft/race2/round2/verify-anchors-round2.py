#!/usr/bin/env python3
"""Verify round-2 note anchors appear exactly once in a writer Draft 02."""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
ROUND2 = Path(__file__).resolve().parent
DRAFT_X = "origin/cursor/redraft-race2-r1-x:draft/FAP-draft-02.md"
DRAFT_Y = "origin/cursor/redraft-race2-r1-y:draft/FAP-draft-02.md"


def extract_anchors(notes_path: Path) -> list[str]:
    text = notes_path.read_text(encoding="utf-8")
    anchors: list[str] = []
    for m in re.finditer(r"\*\*Anchor[^:]*:\*\*\s*`([^`]+)`", text):
        anchors.append(m.group(1))
    return anchors


def check_file_body(body: str, notes: Path) -> tuple[int, int, list[str]]:
    anchors = extract_anchors(notes)
    bad: list[str] = []
    for a in anchors:
        n = body.count(a)
        if n != 1:
            bad.append(f"count={n}: {a[:80]!r}")
    return len(anchors), len(anchors) - len(bad), bad


def git_show(ref: str) -> str:
    import subprocess

    r = subprocess.run(
        ["git", "show", ref],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    return r.stdout


def main() -> int:
    pairs = [
        ("X", git_show(DRAFT_X), ROUND2 / "notes-round2-X.md"),
        ("Y", git_show(DRAFT_Y), ROUND2 / "notes-round2-Y.md"),
    ]
    failed = False
    for label, body, notes in pairs:
        total, ok, bad = check_file_body(body, notes)
        print(f"{label}: {ok}/{total} anchors exactly once")
        for b in bad:
            print(f"  FAIL {b}")
            failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())