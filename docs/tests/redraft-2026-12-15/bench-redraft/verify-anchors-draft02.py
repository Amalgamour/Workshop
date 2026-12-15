#!/usr/bin/env python3
"""Verify review quotes in notes-draft02.md and keepers-draft02.md exist verbatim in Draft 02."""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DRAFT = ROOT / "docs/design/layered-intelligence/sources/CLAY-OF-EXPERIENCE-AND-LAYERED-INTELLIGENCE-draft-02.md"
NOTES = Path(__file__).resolve().parent / "notes-draft02.md"
KEEPERS = Path(__file__).resolve().parent / "keepers-draft02.md"


def backtick_quotes(text: str, *, skip_doc_paths: bool) -> list[str]:
    quotes = re.findall(r"`([^`]+)`", text)
    if skip_doc_paths:
        quotes = [q for q in quotes if not q.startswith("docs/") and q != "theory.paper"]
    return quotes


def main() -> int:
    draft = DRAFT.read_text(encoding="utf-8")
    nq = backtick_quotes(NOTES.read_text(encoding="utf-8"), skip_doc_paths=True)
    kq = backtick_quotes(KEEPERS.read_text(encoding="utf-8"), skip_doc_paths=False)
    failed: list[tuple[str, str]] = []
    for label, q in [("note", x) for x in nq] + [("keeper", x) for x in kq]:
        if q not in draft:
            failed.append((label, q))
    matched = len(nq) + len(kq) - len(failed)
    print(f"draft: {DRAFT.relative_to(ROOT)}")
    print(f"notes_anchors: {len(nq)} matched {len(nq) - sum(1 for l,_ in failed if l=='note')}")
    print(f"keepers: {len(kq)} matched {len(kq) - sum(1 for l,_ in failed if l=='keeper')}")
    print(f"total_matched: {matched}/{len(nq)+len(kq)}")
    for label, q in failed:
        print(f"FAIL [{label}]: {q[:100]!r}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())