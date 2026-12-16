#!/usr/bin/env python3
"""Find stale branch names, pins, and commit ids in markdown and html.

Reads git. Does not checkout, merge, or push.
Skips lines that look like a secret. Writes a text report.
"""

from __future__ import annotations

import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "scratch" / "doc-audit" / "out"
SKIP_DIR = {".git", "target", "node_modules", ".next", "out"}
SECRET = re.compile(r"(token|password|secret|api[_-]?key|BEGIN [A-Z ]*PRIVATE)", re.I)
TICK = re.compile(r"`([^`\n]{1,120})`")
HEX = re.compile(r"(?<![0-9A-Fa-f])([0-9A-Fa-f]{7,40})(?![0-9A-Fa-f])")
SHA256 = re.compile(r"(?<![0-9A-Fa-f])[0-9A-Fa-f]{64}(?![0-9A-Fa-f])")
DROW = re.compile(r"^\|\s*(D\d+)\s*\|")
LIVE_PIN = re.compile(r"live pin|workflow pin|tip of `?workflow|wf built from|built from `?[0-9a-f]{7}", re.I)
PATH_PREFIX = (
    "docs/",
    "crates/",
    "app/",
    "kernel/",
    "scratch/",
    "books/",
    "export/",
    "scripts/",
    "pages/",
    "labs/",
    "reports/",
    "src/",
    "tests/",
    ".github/",
    ".workshop/",
)
EXT = (".md", ".html", ".htm", ".rs", ".toml", ".json", ".txt", ".csv", ".png", ".svg")


def git(*args: str) -> str:
    r = subprocess.run(
        ["git", *args],
        cwd=ROOT,
        check=False,
        text=True,
        capture_output=True,
    )
    return r.stdout


def origin_branches() -> set[str]:
    names = set()
    for line in git("for-each-ref", "--format=%(refname:short)", "refs/remotes/origin").splitlines():
        name = line.strip()
        if not name or name.endswith("/HEAD"):
            continue
        if name.startswith("origin/"):
            name = name[len("origin/") :]
        names.add(name)
    return names


def files() -> list[Path]:
    found = []
    for p in ROOT.rglob("*"):
        if not p.is_file():
            continue
        if any(part in SKIP_DIR for part in p.parts):
            continue
        if p.suffix.lower() not in {".md", ".html", ".htm"}:
            continue
        if "gemini-pack-2026-12-01" in str(p) and p.name == "GEMINI-PACK-COMBINED.md":
            continue
        found.append(p)
    return found


def looks_like_path(token: str) -> bool:
    if token.startswith(PATH_PREFIX) or token.startswith(("./", "../", "/")):
        return True
    low = token.lower()
    if low.endswith(EXT):
        return True
    rel = ROOT / token
    return rel.exists()


def branch_name(token: str, branches: set[str]) -> str | None:
    """Return the branch a token names, or None if it is not branch-shaped."""
    if "..." in token or token.endswith("/...") or "/N" in token or token.startswith("grokN"):
        return None
    if re.fullmatch(r"[A-Z][A-Za-z0-9]+/[A-Za-z0-9].*", token):
        # Owner/repo, not a branch. Amalgamour/Workshop is the repo name.
        return None
    name = token
    for prefix in ("refs/remotes/origin/", "refs/heads/", "origin/"):
        if name.startswith(prefix):
            name = name[len(prefix) :]
            break
    if name in branches:
        return name
    if not re.fullmatch(r"[A-Za-z0-9][\w.-]*(?:/[\w.-]+)+", name):
        return None
    if looks_like_path(name):
        return None
    if name.startswith(
        (
            "examples/",
            "refs/",
            "wf-bin/",
            "github.com/",
            "text/",
            "t275u-repro/",
            "http://",
            "https://",
        )
    ):
        return None
    last = name.rsplit("/", 1)[-1]
    if "." in last and not last.startswith("."):
        # file.ext or temp.book, not a branch slug
        return None
    return name


def near_words(line: str, start: int, end: int) -> str:
    return line[max(0, start - 50) : min(len(line), end + 50)].lower()


def commitish(window: str) -> bool:
    keys = (
        "pin",
        "commit",
        "landed",
        "fast-forward",
        "fast forward",
        "cherry",
        "revert",
        "branch",
        "workflow",
        "built from",
        "tip",
    )
    return any(k in window for k in keys)


def resolve(sha: str) -> str:
    r = subprocess.run(
        ["git", "rev-parse", "--verify", "--quiet", f"{sha}^{{commit}}"],
        cwd=ROOT,
        text=True,
        capture_output=True,
    )
    if r.returncode != 0:
        return ""
    return r.stdout.strip()


def object_kind(sha: str) -> str:
    r = subprocess.run(
        ["git", "cat-file", "-t", sha],
        cwd=ROOT,
        text=True,
        capture_output=True,
    )
    if r.returncode != 0:
        return ""
    return r.stdout.strip()


def on_origin(full: str, cache: dict[str, bool]) -> bool:
    if full in cache:
        return cache[full]
    r = subprocess.run(
        ["git", "branch", "-r", "--contains", full],
        cwd=ROOT,
        text=True,
        capture_output=True,
    )
    ok = "origin/" in r.stdout
    cache[full] = ok
    return ok


def index_rows(text: str) -> list[tuple[str, str]]:
    rows = []
    for line in text.splitlines():
        m = DROW.match(line)
        if not m:
            continue
        parts = [p.strip() for p in line.split("|")]
        # ['', id, decision, sources, status, maybe extra, '']
        if len(parts) < 5:
            continue
        rows.append((m.group(1), parts[4]))
    return rows


def status_kind(status: str) -> str:
    s = status.lower()
    if s.startswith("open"):
        return "open"
    if s.startswith("spec") or s.startswith("ruling"):
        return "decided"
    return "other"


def main() -> int:
    branches = origin_branches()
    workflow = git("rev-parse", "origin/workflow").strip()
    stale_branches: dict[str, list[str]] = defaultdict(list)
    live_branch_hits = Counter()
    pin_lines = []
    hex_hits: dict[str, list[str]] = defaultdict(list)
    sha256_hits = Counter()

    for path in files():
        rel = path.relative_to(ROOT).as_posix()
        try:
            text = path.read_text(encoding="utf-8", errors="replace")
        except OSError as e:
            print(f"read fail {rel}: {e}", file=sys.stderr)
            continue
        for n, line in enumerate(text.splitlines(), 1):
            if SECRET.search(line):
                continue
            for m in SHA256.finditer(line):
                sha256_hits[m.group(0)[:12]] += 1
            for tick in TICK.findall(line):
                token = tick.strip()
                named = branch_name(token, branches)
                if named is None:
                    continue
                if named in branches:
                    live_branch_hits[named] += 1
                else:
                    stale_branches[named].append(f"{rel}:{n}  `{token}`")
            if LIVE_PIN.search(line):
                shas = HEX.findall(line)
                if shas:
                    pin_lines.append((rel, n, shas, line.strip()[:220]))
            for m in HEX.finditer(line):
                h = m.group(1)
                if h.isdigit():
                    continue
                window = near_words(line, m.start(), m.end())
                if "blob" in window:
                    continue
                if not commitish(window):
                    continue
                hex_hits[h.lower()].append(f"{rel}:{n}")

    resolved: dict[str, str] = {}
    missing = []
    blobs = []
    not_on_origin = []
    contains_cache: dict[str, bool] = {}
    for short, places in sorted(hex_hits.items(), key=lambda kv: (-len(kv[0]), kv[0])):
        full = resolved.get(short)
        if full is None:
            full = resolve(short)
            resolved[short] = full
        if not full:
            kind = object_kind(short)
            if kind == "blob":
                blobs.append((short, places[:4], len(places)))
            elif kind == "commit":
                # Reachable as an object but not via ^{commit} verify? still record.
                missing.append((short, places[:8], len(places)))
            else:
                missing.append((short, places[:8], len(places)))
            continue
        if not on_origin(full, contains_cache):
            not_on_origin.append((short, full, places[:8], len(places)))

    index_path = ROOT / "docs/design/DECISIONS-INDEX.md"
    rows = index_rows(index_path.read_text(encoding="utf-8"))
    kinds = Counter(status_kind(s) for _, s in rows)
    spec_n = sum(1 for _, s in rows if s.lower().startswith("spec"))
    ruling_n = sum(1 for _, s in rows if s.lower().startswith("ruling"))
    ids = [i for i, _ in rows]
    dupes = [i for i, c in Counter(ids).items() if c > 1]
    nums = [int(i[1:]) for i in ids]
    missing_nums = [n for n in range(1, max(nums) + 1) if n not in set(nums)] if nums else []

    # Docs that say a decided D-number is open.
    decided = {i for i, s in rows if status_kind(s) == "decided"}
    open_calls = []
    call_re = re.compile(
        r"\b(D\d+)\b.{0,90}\b(open|unsettled|not settled|not decided)\b"
        r"|\b(open|unsettled|not settled|not decided)\b.{0,90}\b(D\d+)\b",
        re.I,
    )
    for path in files():
        rel = path.relative_to(ROOT).as_posix()
        if rel == "docs/design/DECISIONS-INDEX.md":
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        for n, line in enumerate(text.splitlines(), 1):
            if SECRET.search(line):
                continue
            m = call_re.search(line)
            if not m:
                continue
            num = next(g for g in (m.group(1), m.group(4)) if g)
            if num in decided:
                open_calls.append(f"{rel}:{n}  {num}  {line.strip()[:200]}")

    OUT.mkdir(parents=True, exist_ok=True)
    lines = []
    lines.append("Stale reference scan")
    lines.append(f"origin branches: {len(branches)}")
    lines.append(f"origin/workflow: {workflow}")
    lines.append(f"files scanned: {len(list(files()))}")
    lines.append("")
    lines.append(f"## Branch-like tokens not on origin ({len(stale_branches)})")
    for token, places in sorted(stale_branches.items(), key=lambda kv: -len(kv[1])):
        lines.append(f"{len(places):4}  {token}")
        for p in places[:6]:
            lines.append(f"      {p}")
    lines.append("")
    lines.append(f"## Live branch mentions (top)")
    for name, n in live_branch_hits.most_common(25):
        lines.append(f"{n:4}  {name}")
    lines.append("")
    lines.append(f"## Blob ids still in the repo, not commits ({len(blobs)})")
    for short, places, count in blobs[:30]:
        lines.append(f"{short}  hits={count}  {places[0] if places else ''}")
    lines.append("")
    lines.append(f"## Commit-like ids that do not resolve ({len(missing)})")
    for short, places, count in missing:
        lines.append(f"{short}  hits={count}")
        for p in places:
            lines.append(f"      {p}")
    lines.append("")
    lines.append(f"## Resolved commits not contained in any origin branch ({len(not_on_origin)})")
    for short, full, places, count in not_on_origin:
        lines.append(f"{short}  {full}  hits={count}")
        for p in places:
            lines.append(f"      {p}")
    lines.append("")
    lines.append(f"## sha256-shaped values seen (prefix only): {len(sha256_hits)}")
    lines.append("These are not git commit ids. Counted so they are not mistaken for pins.")
    lines.append("")
    lines.append("## Lines that talk about a live pin or a wf build pin")
    for rel, n, shas, text in pin_lines:
        mark = []
        for s in shas:
            full = resolve(s)
            if not full:
                mark.append(f"{s}=MISSING")
            elif full != workflow and not full.startswith(workflow) and workflow.startswith(full) is False:
                if full == workflow:
                    mark.append(f"{s}=CURRENT")
                else:
                    mark.append(f"{s}=NOT-TIP")
            else:
                mark.append(f"{s}=TIP" if full == workflow else f"{s}=OTHER")
        # clearer tip test
        marks = []
        for s in shas:
            full = resolve(s)
            if not full:
                marks.append(f"{s} missing")
            elif full == workflow:
                marks.append(f"{s} is workflow tip")
            else:
                marks.append(f"{s} is not workflow tip")
        lines.append(f"{rel}:{n}  [{'; '.join(marks)}]")
        lines.append(f"    {text}")
    lines.append("")
    lines.append("## Decisions index rows")
    lines.append(f"rows: {len(rows)}")
    lines.append(f"unique ids: {len(set(ids))}")
    lines.append(f"duplicate ids: {dupes or 'none'}")
    lines.append(f"missing numbers from 1 to {max(nums) if nums else 0}: {missing_nums or 'none'}")
    for k, n in sorted(kinds.items()):
        lines.append(f"  {k}: {n}")
    lines.append(f"  spec (status starts with spec): {spec_n}")
    lines.append(f"  ruling (status starts with ruling): {ruling_n}")
    lines.append("  printed totals in the file say spec 88, ruling 19, open 37, all 144")
    lines.append("")
    lines.append(f"## Decided D-numbers whose nearby words say open ({len(open_calls)})")
    lines.extend(open_calls[:200])
    if len(open_calls) > 200:
        lines.append(f"... {len(open_calls) - 200} more")

    text_out = "\n".join(lines) + "\n"
    (OUT / "phase2-stale.txt").write_text(text_out, encoding="utf-8")
    print(text_out.split("## Branch-like")[0])
    print(f"wrote {OUT / 'phase2-stale.txt'} ({len(lines)} lines)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
