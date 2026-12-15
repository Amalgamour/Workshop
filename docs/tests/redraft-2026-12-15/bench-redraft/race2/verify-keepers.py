#!/usr/bin/env python3
"""Verify race2 keepers appear verbatim in FAP Drafts 01, 02, and 03."""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DRAFT01 = ROOT / "bench/redraft/race2/source/FAP-draft-01.md"
DRAFT02 = ROOT / (
    "docs/design/layered-intelligence/sources/"
    "Sequence-Addressing-Fractal-Autonomy-and-Protected-Promotion-02-2026-09-23.theory.paper.md"
)
DRAFT03 = ROOT / (
    "docs/design/layered-intelligence/sources/"
    "Sequence-Addressing-Fractal-Autonomy-and-Protected-Promotion-03-2026-09-23.theory.paper.md"
)
KEEPERS = Path(__file__).resolve().parent / "keepers.md"


def keeper_quotes(text: str) -> list[str]:
    quotes: list[str] = []
    for line in text.splitlines():
        if not re.match(r"\|\s*K\d+\s*\|", line):
            continue
        m = re.search(r"\|\s*`([^`]+)`\s*\|", line)
        if m:
            quotes.append(m.group(1))
    return quotes


def main() -> int:
    drafts = {"01": DRAFT01.read_text(encoding="utf-8"), "02": DRAFT02.read_text(encoding="utf-8"), "03": DRAFT03.read_text(encoding="utf-8")}
    quotes = keeper_quotes(KEEPERS.read_text(encoding="utf-8"))
    if not quotes:
        print("ERROR: no keeper quotes found")
        return 1
    failed: list[str] = []
    for q in quotes:
        for label, body in drafts.items():
            if q not in body:
                failed.append(f"{q[:72]!r}... missing in Draft {label}")
                break
    print(f"keepers: {len(quotes)}")
    print(f"draft01: {DRAFT01.relative_to(ROOT)}")
    print(f"draft02: {DRAFT02.relative_to(ROOT)}")
    print(f"draft03: {DRAFT03.relative_to(ROOT)}")
    print(f"matched_all_three: {len(quotes) - len(failed)}/{len(quotes)}")
    for msg in failed:
        print(f"FAIL: {msg}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())