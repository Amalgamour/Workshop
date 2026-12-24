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

VALID_STATUS = {"built", "partly", "not built", "ruled deferred"}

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
STAGE1_IDS = {
    "A-LOCK-1",
    "A-LOCK-2",
    "A-LOCK-3",
    "A-LOCK-4",
    "A-LOCK-5",
    "C-GAP-1",
    "C-GAP-2",
    "C-GAP-4",
    "C-STOP-1",
    "C-STOP-2",
    "C-STOP-3",
    "C-STOP-4",
    "C-STOP-5",
    "C-STOP-6",
}
ROW_ID_RE = re.compile(r"^(\d+\.\d+|P4\.\d+|A-LOCK-\d+|C-GAP-\d+|C-STOP-\d+)$")


def id_sort_key(rid: str) -> tuple:
    if rid.startswith("P4."):
        return (99, int(rid.split(".")[1]))
    if rid.startswith("A-LOCK-"):
        return (100, int(rid.split("-")[-1]))
    if rid.startswith("C-GAP-"):
        return (101, int(rid.split("-")[-1]))
    if rid.startswith("C-STOP-"):
        return (102, int(rid.split("-")[-1]))
    sec, num = rid.split(".")
    return (int(sec), int(num))


def expected_codex_ids() -> set[str]:
    out: set[str] = set()
    for sec, n in CODEX_SECTIONS.items():
        for i in range(1, n + 1):
            out.add(f"{sec}.{i}")
    for i in range(1, P4_COUNT + 1):
        out.add(f"P4.{i}")
    return out


def expected_official_row_ids() -> set[str]:
    """Primary ID column: §3 is 3.1–3.11 and 3.13–3.18 (no 3.12)."""
    out: set[str] = set()
    for sec, n in CODEX_SECTIONS.items():
        if sec == 3:
            for i in range(1, 12):
                out.add(f"3.{i}")
            for i in range(13, 19):
                out.add(f"3.{i}")
            continue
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
        elif key in VALID_STATUS or "ruled" in key:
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
        if not ROW_ID_RE.match(rid):
            continue
        if "status" not in row:
            continue
        rows.append(row)
    return rows


def split_id_list(cell: str) -> list[str]:
    if not cell:
        return []
    return re.findall(r"\b(?:P4\.\d+|\d+\.\d+)\b", cell)


def extract_build_plan_ids(text: str) -> set[str]:
    ids: set[str] = {"3.13", "3.14", "3.15", "3.16", "3.17", "3.18"}
    for m in re.finditer(r"\*\*Q-[A-Z]+\s*\((\d+\.\d+)\)\*\*", text):
        ids.add(m.group(1))
    return ids


TEST_RE = re.compile(
    r"cargo test --test\s+([a-zA-Z0-9_]+)(?:\s+([a-zA-Z0-9_]+))?"
)


def proving_tests_exist(proof: str) -> list[str]:
    errs: list[str] = []
    matches = list(TEST_RE.finditer(proof))
    if not matches:
        if proof.strip():
            errs.append("built row needs `cargo test --test <crate> <fn>` in proof")
        else:
            errs.append("built row has blank proof")
        return errs
    for m in matches:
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


def check_matrix_text(text: str) -> list[str]:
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

    for r in rows:
        st = r.get("status", "").strip().lower()
        if st not in VALID_STATUS:
            errors.append(f"row {r['id']}: unknown status {st!r}")

    primary_ids = [r["id"] for r in rows]
    if len(primary_ids) != len(set(primary_ids)):
        dup = [k for k, v in Counter(primary_ids).items() if v > 1]
        errors.append(f"duplicate primary ID(s): {', '.join(sorted(dup))}")

    official_expected = expected_official_row_ids()
    expected_all = official_expected | STAGE1_IDS
    primary_set = set(primary_ids)
    missing_official = sorted(expected_all - primary_set, key=id_sort_key)
    extra_official = sorted(primary_set - expected_all, key=id_sort_key)
    if missing_official:
        errors.append(
            "missing official row ID(s): " + ", ".join(missing_official)
        )
    if extra_official:
        errors.append("unexpected official row ID(s): " + ", ".join(extra_official))

    covered_codex: list[str] = []
    for r in rows:
        cell = r.get("codex", "").strip()
        for cid in split_id_list(cell):
            covered_codex.append(cid)
    codex_counts = Counter(covered_codex)
    for cid, n in sorted(codex_counts.items(), key=lambda x: id_sort_key(x[0])):
        if n > 1:
            errors.append(f"duplicate Codex column id {cid} ({n} rows)")
    covered_codex_set = set(covered_codex)
    for cid in sorted(expected_codex_ids(), key=id_sort_key):
        if cid not in covered_codex_set:
            errors.append(f"codex requirement {cid} missing from Codex column")

    bp_required = extract_build_plan_ids(
        BUILD_PLAN.read_text(encoding="utf-8") if BUILD_PLAN.is_file() else ""
    )
    covered_bp: set[str] = set(primary_ids)
    for r in rows:
        for bid in split_id_list(r.get("bp", "")):
            covered_bp.add(bid)
    for bid in sorted(bp_required, key=id_sort_key):
        if bid not in covered_bp:
            errors.append(f"BUILD-PLAN id {bid} has no matrix row (ID/BP column)")

    for r in rows:
        if r.get("status", "").lower() == "built":
            for e in proving_tests_exist(r.get("proving test / command", "")):
                errors.append(f"row {r['id']} built: {e}")

    return errors


def check_matrix(path: Path) -> list[str]:
    return check_matrix_text(path.read_text(encoding="utf-8"))


def remove_row_line(text: str, rid: str) -> tuple[str, str | None]:
    """Remove one data row; return (new_text, status_removed)."""
    status_removed: str | None = None
    out_lines: list[str] = []
    for line in text.splitlines():
        m = re.match(rf"\| {re.escape(rid)} \|", line)
        if m and status_removed is None:
            parts = [p.strip() for p in line.split("|")[1:-1]]
            if len(parts) >= 5:
                status_removed = parts[4].lower()
            continue
        out_lines.append(line)
    return "\n".join(out_lines), status_removed


def adjust_summary_counts(text: str, status_removed: str) -> str:
    summary = parse_summary_counts(text)
    summary["total"] = summary.get("total", 185) - 1
    if status_removed in summary:
        summary[status_removed] = summary[status_removed] - 1

    def repl_line(line: str) -> str:
        m = re.match(r"\| ([^|]+) \| ([^|]+) \|", line.strip())
        if not m:
            return line
        key = re.sub(r"\*", "", m.group(1)).strip().lower()
        if key == "total":
            return f"| **total** | **{summary['total']}** |"
        if key in summary:
            return f"| {key} | {summary[key]} |"
        if "ruled" in key and "ruled deferred" in summary:
            return f"| ruled deferred | {summary['ruled deferred']} |"
        return line

    in_summary = False
    out: list[str] = []
    for line in text.splitlines():
        if line.startswith("## Summary counts"):
            in_summary = True
        elif in_summary and line.startswith("## "):
            in_summary = False
        if in_summary and line.startswith("|") and "---" not in line:
            out.append(repl_line(line))
        else:
            out.append(line)
    return "\n".join(out)


def run_self_test() -> int:
    if not MATRIX.is_file():
        print("self-test: matrix missing", file=sys.stderr)
        return 2
    baseline = MATRIX.read_text(encoding="utf-8")
    if check_matrix_text(baseline):
        print("self-test: baseline matrix must pass before mutations", file=sys.stderr)
        return 2

    failures: list[str] = []

    # Every official and Stage 1 row deleted once (totals adjusted)
    for rid in sorted(expected_official_row_ids() | STAGE1_IDS, key=id_sort_key):
        t, st = remove_row_line(baseline, rid)
        if st is None:
            failures.append(f"delete {rid}: row line not found")
            continue
        t2 = adjust_summary_counts(t, st)
        if check_matrix_text(t2):
            continue
        failures.append(f"delete {rid}: checker should FAIL")

    # Blank proof on a built row
    t = baseline.replace(
        "`cargo test --test practice_matrix_rows row_2_1_workers_list_json`",
        "",
        1,
    )
    if not check_matrix_text(t):
        failures.append("blank proof on 2.1: checker should FAIL")

    # Bad status
    t = baseline.replace(
        "| 2.1 | 2.1 | 2.1 | workstation workers list | built |",
        "| 2.1 | 2.1 | 2.1 | workstation workers list | bogus |",
        1,
    )
    if not check_matrix_text(t):
        failures.append("bogus status on 2.1: checker should FAIL")

    # Duplicate ID
    m = re.search(r"^(\| 2\.1 \|.*)$", baseline, re.M)
    if m:
        t = baseline.replace(m.group(1), m.group(1) + "\n" + m.group(1), 1)
        if not check_matrix_text(t):
            failures.append("duplicate 2.1: checker should FAIL")

    if failures:
        print(f"SELF-TEST FAIL ({len(failures)}):", file=sys.stderr)
        for f in failures[:20]:
            print(f"  - {f}", file=sys.stderr)
        if len(failures) > 20:
            print(f"  ... and {len(failures) - 20} more", file=sys.stderr)
        return 1
    n = len(expected_official_row_ids() | STAGE1_IDS)
    print(f"SELF-TEST PASS ({n} row deletions + blank proof + bad status + duplicate)")
    return 0


def main() -> int:
    if "--self-test" in sys.argv:
        return run_self_test()

    path = MATRIX
    args = [a for a in sys.argv[1:] if not a.startswith("-")]
    if args:
        path = Path(args[0])
    if not path.is_file():
        print(f"matrix not found: {path}", file=sys.stderr)
        return 2
    errors = check_matrix(path)
    if errors:
        print(f"FAIL {path} ({len(errors)} issue(s)):", file=sys.stderr)
        for e in errors:
            print(f"  - {e}", file=sys.stderr)
        return 1
    print(f"PASS {path} ({len(parse_matrix_rows(path.read_text(encoding='utf-8')))} rows)")
    return 0


if __name__ == "__main__":
    sys.exit(main())