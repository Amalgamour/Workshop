#!/usr/bin/env python3
"""F-017: validate WORKSTATION-REQUIREMENTS-MATRIX.md (rows, counts, built-test refs)."""
from __future__ import annotations

import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MATRIX = ROOT / "docs/design/requirements/WORKSTATION-REQUIREMENTS-MATRIX.md"
BUILD_PLAN = ROOT / "jobs/2026-12-16-worldcraft-mvp/BUILD-PLAN.md"
CODEX = ROOT / "jobs/2026-12-16-worldcraft-mvp/CODEX-REQUIREMENTS.md"

VALID_STATUS = {"built", "partly", "not built", "ruled deferred"}

# Codex §1–§10 atom counts + Phase 4 (must match matrix row set).
CODEX_SECTIONS: dict[int, int] = {
    1: 9,
    2: 33,
    3: 17,
    4: 10,
    5: 25,
    6: 12,
    7: 24,
    8: 11,
    9: 13,
    10: 20,
}
P4_COUNT = 11


def expected_codex_ids() -> set[str]:
    out: set[str] = set()
    for sec, n in CODEX_SECTIONS.items():
        for i in range(1, n + 1):
            out.add(f"{sec}.{i}")
    for i in range(1, P4_COUNT + 1):
        out.add(f"P4.{i}")
    return out


def parse_summary_counts(text: str) -> dict[str, int]:
    block = re.search(
        r"## Summary counts\s*\n\n\| Status \| Count \|\n(?:\| [^\n]+\n)+",
        text,
    )
    if not block:
        raise SystemExit("missing ## Summary counts table")
    counts: dict[str, int] = {}
    for line in block.group(0).splitlines():
        m = re.match(r"\| ([^|]+) \| ([^|]+) \|", line.strip())
        if not m:
            continue
        key = re.sub(r"\*", "", m.group(1)).strip().lower()
        val_s = re.sub(r"\*", "", m.group(2)).strip()
        if not val_s.isdigit():
            continue
        if key == "total":
            counts["total"] = int(val_s)
        elif key in VALID_STATUS or key.replace(" ", "") in {"ruleddeferred"}:
            if "ruled" in key:
                counts["ruled deferred"] = int(val_s)
            else:
                counts[key] = int(val_s)
    return counts


def parse_matrix_rows(text: str) -> list[dict[str, str]]:
    rows: list[dict[str, str]] = []
    in_table = False
    headers: list[str] = []
    for line in text.splitlines():
        if line.startswith("## Matrix"):
            continue
        if line.startswith("| ID |") and "Requirement" in line:
            in_table = True
            headers = [h.strip().lower() for h in line.split("|")[1:-1]]
            continue
        if not in_table:
            continue
        if not line.startswith("|"):
            if line.startswith("## ") and "Phase 4" not in line and rows:
                in_table = False
            continue
        if line.startswith("## Phase 4"):
            in_table = False
            continue
        if line.startswith("| ---"):
            continue
        parts = [p.strip() for p in line.split("|")[1:-1]]
        if len(parts) != len(headers):
            continue
        row = dict(zip(headers, parts))
        rid = row.get("id", "")
        if not re.match(r"^(\d+\.\d+|P4\.\d+)$", rid):
            continue
        if "status" not in row:
            continue
        rows.append(row)
    return rows


def split_id_list(cell: str) -> list[str]:
    if not cell:
        return []
    found = re.findall(r"\b(?:P4\.\d+|\d+\.\d+)\b", cell)
    return found


def extract_build_plan_ids(text: str) -> set[str]:
    """BUILD-PLAN closure IDs that must map to a matrix row (ID or BP column).

    Pass-closure prose may cite IDs that are not separate Codex atoms (e.g. 7.26, 9.15).
  Only require renumbered §3 closures and Director Q-* rulings.
    """
    ids: set[str] = {"3.13", "3.14", "3.15", "3.16", "3.17", "3.18"}
    for m in re.finditer(r"\*\*Q-[A-Z]+\s*\((\d+\.\d+)\)\*\*", text):
        ids.add(m.group(1))
    return ids


TEST_RE = re.compile(
    r"cargo test --test\s+([a-zA-Z0-9_]+)(?:\s+([a-zA-Z0-9_]+))?"
)


def proving_tests_exist(proof: str) -> list[str]:
    errs: list[str] = []
    if not proof.strip():
        return errs
    for m in TEST_RE.finditer(proof):
        crate, func = m.group(1), m.group(2)
        path = ROOT / "tests" / f"{crate}.rs"
        if not path.is_file():
            errs.append(f"missing test crate tests/{crate}.rs")
            continue
        if func:
            body = path.read_text(encoding="utf-8", errors="replace")
            if not re.search(rf"\bfn\s+{re.escape(func)}\b", body):
                errs.append(f"missing fn {func} in tests/{crate}.rs")
    return errs


def check_matrix(path: Path) -> list[str]:
    text = path.read_text(encoding="utf-8")
    errors: list[str] = []

    rows = parse_matrix_rows(text)
    if not rows:
        errors.append("no matrix data rows parsed")
        return errors

    summary = parse_summary_counts(text)
    status_counts = Counter(r.get("status", "").lower() for r in rows)
    for st in VALID_STATUS:
        if status_counts.get(st, 0) != summary.get(st, -1):
            errors.append(
                f"summary {st}={summary.get(st)} but rows have {status_counts.get(st, 0)}"
            )
    if summary.get("total") != len(rows):
        errors.append(f"summary total={summary.get('total')} but row count={len(rows)}")

    primary_ids = [r["id"] for r in rows]
    if len(primary_ids) != len(set(primary_ids)):
        dup = [k for k, v in Counter(primary_ids).items() if v > 1]
        errors.append(f"duplicate primary ID(s): {', '.join(sorted(dup))}")

    codex_aliases: dict[str, list[str]] = {}
    bp_aliases: dict[str, list[str]] = {}
    for r in rows:
        rid = r["id"]
        codex_aliases.setdefault(rid, []).append(rid)
        if "codex" in r and r["codex"]:
            codex_aliases[rid].extend(split_id_list(r["codex"]))
        if "bp" in r and r["bp"]:
            bp_aliases[rid] = split_id_list(r["bp"])
        elif "build-plan" in r and r["build-plan"]:
            bp_aliases[rid] = split_id_list(r["build-plan"])

    covered_codex: set[str] = set()
    for rid, aliases in codex_aliases.items():
        covered_codex.update(aliases)
    for cid in expected_codex_ids():
        if cid not in covered_codex:
            errors.append(f"codex requirement {cid} has no matrix row (ID/Codex column)")

    bp_required = extract_build_plan_ids(BUILD_PLAN.read_text(encoding="utf-8"))
    covered_bp: set[str] = set(primary_ids)
    for rid, aliases in bp_aliases.items():
        covered_bp.update(aliases)
    for bid in sorted(bp_required):
        if bid not in covered_bp:
            errors.append(f"BUILD-PLAN id {bid} has no matrix row (ID/BP column)")

    for r in rows:
        if r.get("status", "").lower() == "built":
            for e in proving_tests_exist(r.get("proving test / command", "")):
                errors.append(f"row {r['id']} built: {e}")

    return errors


def main() -> int:
    path = MATRIX
    if len(sys.argv) > 1:
        path = Path(sys.argv[1])
    if not path.is_file():
        print(f"matrix not found: {path}", file=sys.stderr)
        return 2
    errors = check_matrix(path)
    if errors:
        print(f"FAIL {path} ({len(errors)} issue(s)):", file=sys.stderr)
        for e in errors:
            print(f"  - {e}", file=sys.stderr)
        return 1
    print(f"PASS {path} ({len(parse_matrix_rows(path.read_text()))} rows)")
    return 0


if __name__ == "__main__":
    sys.exit(main())