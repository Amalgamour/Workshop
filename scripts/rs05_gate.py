#!/usr/bin/env python3
"""RS05 final-read checks on clean redraft outputs."""
import re
import sys
from pathlib import Path


def check_md(path: Path) -> list[str]:
    fails = []
    text = path.read_text(encoding="utf-8")
    outside = []
    in_fence = False
    for line in text.splitlines():
        if line.strip().startswith("```"):
            in_fence = not in_fence
            continue
        if not in_fence:
            outside.append(line)
    body = "\n".join(outside)
    if re.search(r">>> NOTE .* \| OPEN \|", body):
        fails.append("OPEN note markers outside fences")
    for i, line in enumerate(outside, 1):
        if not line.strip():
            continue
        if line.startswith(("-", "*", "1.", "2.", "3.", "4.", "5.", "6.", "7.", "8.", "9.", "|", "#", ">")):
            continue
        if re.match(r"^[a-z]", line):
            fails.append(f"line {i} lowercase continuation: {line[:60]!r}")
    if text.count("```") % 2:
        fails.append("unbalanced fences")
    return fails


def check_html(path: Path) -> list[str]:
    fails = []
    text = path.read_text(encoding="utf-8")
    if ">>> NOTE" in text:
        fails.append("note markers in html")
    for i, line in enumerate(text.splitlines(), 1):
        if "<tr>" in line and line.count("<tr>") > 1:
            fails.append(f"line {i} multiple tr in one line")
    return fails


def main():
    root = Path(__file__).resolve().parents[1] / "docs/design/cores/redraft"
    targets = [
        root / "Redraft Core Design - Draft 03.html",
        root / "Redraft Core Design - Draft 03 - Public.html",
        root / "Redraft Core Design - Draft 03 - Public.md",
    ]
    ok = True
    for p in targets:
        fails = check_md(p) if p.suffix == ".md" else check_html(p)
        print(p.name, "PASS" if not fails else "FAIL", fails)
        ok = ok and not fails
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()