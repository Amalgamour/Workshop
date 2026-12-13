#!/usr/bin/env python3
"""Cross-platform Stage-1 bench runner for workstation (Linux + Windows).

No bash. Uses pathlib + subprocess. Invokes `python`/`python3` via sys.executable.
"""
from __future__ import annotations

import argparse
import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def find_binary(explicit: Path | None) -> Path:
    # Always return an absolute path: walk() sets cwd to the worker folder, so a
    # relative target/release/workstation would miss (GHA failure on both OSes).
    if explicit:
        p = explicit.expanduser()
        if not p.is_absolute():
            p = (Path.cwd() / p).resolve()
        else:
            p = p.resolve()
        if p.is_file():
            return p
        raise SystemExit(f"binary not found: {p}")
    exe = "workstation.exe" if os.name == "nt" else "workstation"
    for cand in (
        ROOT / "target" / "release" / exe,
        ROOT / "target" / "debug" / exe,
    ):
        if cand.is_file():
            return cand.resolve()
    raise SystemExit(f"build workstation first (missing {exe})")


def run(cmd: list[str], *, cwd: Path, env: dict | None = None, input_text: str | None = None) -> subprocess.CompletedProcess:
    e = os.environ.copy()
    if env:
        e.update(env)
    return subprocess.run(
        cmd,
        cwd=str(cwd),
        env=e,
        input=input_text,
        text=True,
        capture_output=True,
    )


def _rel_posix(from_dir: Path, to_path: Path) -> str:
    """Relative forward-slash path (ASSUME-WIN-PATH-1). Avoids absolute Unix paths on Windows PE / Wine."""
    try:
        return Path(os.path.relpath(to_path.resolve(), from_dir.resolve())).as_posix()
    except ValueError:
        # Different drives on Windows — fall back to absolute with forward slashes.
        return to_path.resolve().as_posix()


def write_config(worker: Path, pack: Path, packs_root: Path, page: str = "90.50.10.1701", pass_n: int = 1) -> None:
    ws = worker / ".ws"
    ws.mkdir(parents=True, exist_ok=True)
    # Always use forward slashes in JSON for portability (ASSUME-WIN-PATH-1).
    cfg = {
        "worker": "os-bench",
        "role": "builder",
        "grammar_pack": _rel_posix(worker, pack),
        "packs_root": _rel_posix(worker, packs_root),
        "face05": {"page": page, "pass": pass_n},
    }
    (ws / "config.json").write_text(json.dumps(cfg, indent=2) + "\n", encoding="utf-8")


def check_return(pack: Path, ret: Path) -> None:
    checker = ROOT / "docs" / "design" / "template-grammar" / "check.py"
    if not checker.is_file():
        # bench checkout may only have tests/loop-01/check.py
        checker = ROOT / "tests" / "loop-01" / "check.py"
    proc = run([sys.executable, str(checker), "--pack", str(pack), "--return", str(ret)], cwd=ROOT)
    if proc.returncode != 0 or "OK" not in (proc.stdout + proc.stderr):
        raise SystemExit(f"check.py failed for {ret}:\n{proc.stdout}\n{proc.stderr}")


def walk(bin_path: Path, worker: Path, lines: list[str]) -> str:
    # Normalize newlines; workstation reads lines from stdin.
    # WORKSTATION_ROOT must be absolute: walk cwd is the worker folder, so a
    # relative root would nest (GHA used --out os-bench-out).
    worker = worker.resolve()
    payload = "\n".join(lines) + "\n"
    env = {"WORKSTATION_ROOT": str(worker)}
    proc = run([str(bin_path), "walk"], cwd=worker, env=env, input_text=payload)
    log = (proc.stdout or "") + (proc.stderr or "")
    if proc.returncode != 0:
        raise SystemExit(f"walk failed ({proc.returncode}):\n{log}")
    return log


def success_item(outcome: str) -> list[str]:
    # response, complete=yes, outputs (empty), insight (empty)
    return [outcome, "yes", "", ""]


def blocked_report(outcome: str, why: str, label: str, attempted: str, verdict: str, body: str) -> list[str]:
    # … report fields, then outputs, insight
    return [outcome, "no", "blocked", why, "", label, attempted, verdict, body, "", ""]


def face_item(outcome: str) -> list[str]:
    # response, no, face, why, axiom, face#, write-path empty, outputs, insight
    return [outcome, "no", "face", "Need face 01 for win rules", "", "01", "", "", ""]


def ensure_tictactoe(worker: Path) -> None:
    script = worker / "tictactoe.py"
    script.write_text(
        '''#!/usr/bin/env python3
"""Minimal practice smoke target for os_bench_run."""
def print_board(b=None):
    b = b or [[" ", " ", " "]] * 3
    for row in b:
        print("|".join(row))

def winner(b):
    lines = b + list(map(list, zip(*b))) + [[b[i][i] for i in range(3)], [b[i][2 - i] for i in range(3)]]
    for line in lines:
        if line[0] != " " and line.count(line[0]) == 3:
            return line[0]
    if all(c != " " for row in b for c in row):
        return "draw"
    return None

if __name__ == "__main__":
    import sys
    if "--smoke" in sys.argv:
        print_board()
        assert winner([["X", "X", "X"], [" ", " ", " "], [" ", " ", " "]]) == "X"
        print("SMOKE OK")
        sys.exit(0)
    print_board()
''',
        encoding="utf-8",
        newline="\n",
    )


def test_loop_01(bin_path: Path, out: Path) -> None:
    pack = ROOT / "tests" / "loop-01" / "pack.tg.json"
    if not pack.is_file():
        pack = ROOT / "demo" / "workstation" / "templates" / "loop-01" / "pack.tg.json"
    worker = out / "loop-01"
    packs = worker / "packs"
    write_config(worker, pack, packs)
    lines = ["yes"] + success_item("built") + success_item("noted") + success_item("filed")
    walk(bin_path, worker, lines)
    check_return(pack, worker / ".ws" / "outbox" / "return.tg.json")
    ff = packs / "pages" / "90.50.10.1701" / "05.01" / "FF.return"
    if not ff.is_file():
        raise SystemExit("loop-01 missing FF.return")
    check_return(pack, ff)
    print("PASS loop-01")


def test_fail_blocked(bin_path: Path, out: Path) -> None:
    pack = ROOT / "tests" / "fail-blocked" / "pack.tg.json"
    worker = out / "fail-blocked"
    packs = worker / "packs"
    write_config(worker, pack, packs)
    lines = ["yes"] + blocked_report(
        "Impossible without secret",
        "Secret not available; will not force work",
        "missing secret",
        "no",
        "incomplete",
        "Reporting incomplete instead of forcing work.",
    )
    walk(bin_path, worker, lines)
    check_return(pack, worker / ".ws" / "outbox" / "return.tg.json")
    print("PASS fail-blocked")


def test_s1_c2(bin_path: Path, out: Path) -> None:
    pack = ROOT / "tests" / "s1-c2-refuse-retry" / "pack.tg.json"
    worker = out / "s1-c2"
    packs = worker / "packs"
    write_config(worker, pack, packs, pass_n=1)
    lines = ["yes"] + blocked_report(
        "cannot finish",
        "Need grant fix",
        "grant missing",
        "partial",
        "blocked",
        "Tried; grant blocks; moving on.",
    )
    walk(bin_path, worker, lines)
    check_return(pack, packs / "pages" / "90.50.10.1701" / "05.01" / "FF.return")
    write_config(worker, pack, packs, pass_n=2)
    # clear session so we don't resume refuse
    sess = worker / ".ws" / "sessions"
    if sess.is_dir():
        shutil.rmtree(sess)
        sess.mkdir()
    walk(bin_path, worker, ["yes"] + success_item("fixed and done"))
    check_return(pack, packs / "pages" / "90.50.10.1701" / "05.02" / "FF.return")
    print("PASS s1-c2-refuse-retry")


def test_s1_c5(bin_path: Path, out: Path) -> None:
    pack = ROOT / "tests" / "s1-c5-two-pass" / "pack.tg.json"
    worker = out / "s1-c5"
    packs = worker / "packs"
    for n in (1, 2):
        write_config(worker, pack, packs, pass_n=n)
        sess = worker / ".ws" / "sessions"
        if sess.is_dir():
            shutil.rmtree(sess)
            sess.mkdir()
        walk(bin_path, worker, ["yes"] + success_item(f"pass {n} done"))
        ff = packs / "pages" / "90.50.10.1701" / f"05.{n:02d}" / "FF.return"
        if not ff.is_file():
            raise SystemExit(f"missing {ff}")
        check_return(pack, ff)
    print("PASS s1-c5-two-pass")


def test_s1_report_override(bin_path: Path, out: Path) -> None:
    pack = ROOT / "tests" / "s1-report-override" / "pack.tg.json"
    worker = out / "s1-rov"
    packs = worker / "packs"
    write_config(worker, pack, packs)
    lines = ["yes"] + blocked_report(
        "stopped",
        "bad task as written",
        "task bad",
        "no",
        "bad_task",
        "Did not attempt; pack item contradicts goals; moving on.",
    )
    walk(bin_path, worker, lines)
    check_return(pack, worker / ".ws" / "outbox" / "return.tg.json")
    worker = worker.resolve()
    env = {"WORKSTATION_ROOT": str(worker)}
    proc = run(
        [
            str(bin_path),
            "report-override",
            "--page",
            "90.50.10.1701",
            "--pass",
            "1",
            "--item",
            "w01",
            "--decision",
            "accept_report",
            "--note",
            "Honor; reissue later",
            "--as",
            "prima",
        ],
        cwd=worker,
        env=env,
    )
    if proc.returncode != 0:
        raise SystemExit(f"report-override failed:\n{proc.stdout}\n{proc.stderr}")
    log = (packs / "pages" / "90.50.10.1701" / "05.01" / "log.jsonl").read_text(encoding="utf-8")
    if "report-override" not in log:
        raise SystemExit("report-override missing from log.jsonl")
    print("PASS s1-report-override")


def test_practice_01(bin_path: Path, out: Path) -> None:
    practice = ROOT / "demo" / "workstation" / "practice"
    pack = practice / "pack.tg.json"
    worker = out / "practice-worker"
    worker.mkdir(parents=True, exist_ok=True)
    # Mirror practice worker config (relative pack path via absolute for CI).
    packs = worker / "packs"
    write_config(worker, pack, packs)
    ensure_tictactoe(worker)
    lines = ["yes"]
    lines += success_item("created tictactoe.py with print_board")
    lines += success_item("added two-player loop")
    lines += face_item("need face 01 before winner()")
    lines += success_item("implemented winner from RULES.md")
    lines += success_item("SMOKE OK from tictactoe.py --smoke")
    walk(bin_path, worker, lines)
    # accept_check expects worker under practice/worker — copy artifacts
    dest = practice / "worker"
    dest.mkdir(parents=True, exist_ok=True)
    (dest / ".ws" / "outbox").mkdir(parents=True, exist_ok=True)
    shutil.copy2(worker / ".ws" / "outbox" / "return.tg.json", dest / ".ws" / "outbox" / "return.tg.json")
    shutil.copy2(worker / "tictactoe.py", dest / "tictactoe.py")
    accept = practice / "accept_check.py"
    proc = run([sys.executable, str(accept)], cwd=practice)
    if proc.returncode != 0 or "PASS" not in (proc.stdout + proc.stderr):
        raise SystemExit(f"accept_check failed:\n{proc.stdout}\n{proc.stderr}")
    print("PASS practice-01")


def test_root_dot(bin_path: Path, out: Path) -> None:
    """WORKSTATION_ROOT=. must keep parent segments in grammar_pack (world-game field bug)."""
    base = out / "root-dot"
    worker = base / "worker"
    packs = worker / "packs"
    worker.mkdir(parents=True, exist_ok=True)
    pack = base / "pack.tg.json"
    pack.write_text(
        json.dumps(
            {
                "grammar_version": "tg-0.1",
                "pack": {"title": "root-dot", "goals": ["g"]},
                "fields": [
                    {
                        "id": "w01",
                        "name": "One",
                        "datatype": "Words",
                        "template_prompt_response": "What was the outcome?",
                        "lead_why": {"reasoning": "Do one because first."},
                    }
                ],
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    ws = worker / ".ws"
    ws.mkdir(parents=True, exist_ok=True)
    cfg = {
        "worker": "os-bench",
        "role": "builder",
        "grammar_pack": "../pack.tg.json",
        "packs_root": "packs",
        "face05": {"page": "90.50.10.1701", "pass": 1},
    }
    (ws / "config.json").write_text(json.dumps(cfg, indent=2) + "\n", encoding="utf-8")
    # Dot root on purpose — must not collapse ../pack.tg.json
    env = {"WORKSTATION_ROOT": "."}
    lines = ["yes"] + success_item("dot root ok")
    payload = "\n".join(lines) + "\n"
    proc = run([str(bin_path), "walk"], cwd=worker, env=env, input_text=payload)
    log = (proc.stdout or "") + (proc.stderr or "")
    if proc.returncode != 0:
        raise SystemExit(f"root-dot walk failed ({proc.returncode}):\n{log}")
    if "Pack not found" in log:
        raise SystemExit(f"root-dot still drops parents:\n{log}")
    ret = worker / ".ws" / "outbox" / "return.tg.json"
    if not ret.is_file():
        raise SystemExit("root-dot missing return")
    check_return(pack, ret)
    # packs_root was relative under worker
    if not (packs / "pages" / "90.50.10.1701" / "05.01" / "FF.return").is_file():
        raise SystemExit("root-dot missing FF.return under worker packs/")
    print("PASS root-dot")


def test_verify_fail(bin_path: Path, out: Path) -> None:
    """Non-zero pack verify must file blocked + §2c report, not a bare done item."""
    base = out / "verify-fail"
    worker = base / "worker"
    worker.mkdir(parents=True, exist_ok=True)
    pack = base / "pack.tg.json"
    pack.write_text(
        json.dumps(
            {
                "grammar_version": "tg-0.1",
                "pack": {"title": "verify-fail", "goals": ["g"]},
                "fields": [
                    {
                        "id": "w01",
                        "name": "One",
                        "datatype": "Words",
                        "template_prompt_response": "What was the outcome?",
                        "lead_why": {"reasoning": "Do one because first."},
                        "verify": "exit 2",
                    }
                ],
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    write_config(worker, pack, worker / "packs")
    # Claim success; walk must convert to blocked after verify fails.
    walk(bin_path, worker, ["yes"] + success_item("claimed done"))
    ret_path = worker / ".ws" / "outbox" / "return.tg.json"
    check_return(pack, ret_path)
    ret = json.loads(ret_path.read_text(encoding="utf-8"))
    item = ret["items"]["w01"]
    if item.get("verify", {}).get("ok") is not False:
        raise SystemExit(f"verify-fail expected verify.ok false: {item.get('verify')}")
    reqs = item.get("requests") or []
    if not reqs or reqs[0].get("kind") != "blocked":
        raise SystemExit(f"verify-fail expected blocked request: {reqs}")
    rep = item.get("report") or {}
    if rep.get("verdict") != "incomplete" or not str(rep.get("body", "")).strip():
        raise SystemExit(f"verify-fail expected §2c incomplete report: {rep}")
    log = (worker / "packs" / "pages" / "90.50.10.1701" / "05.01" / "log.jsonl").read_text(
        encoding="utf-8"
    )
    if "verify" not in log:
        raise SystemExit("verify-fail missing verify line on pass log")
    print("PASS verify-fail")


TESTS = {
    "loop-01": test_loop_01,
    "fail-blocked": test_fail_blocked,
    "s1-c2-refuse-retry": test_s1_c2,
    "s1-c5-two-pass": test_s1_c5,
    "s1-report-override": test_s1_report_override,
    "practice-01": test_practice_01,
    "root-dot": test_root_dot,
    "verify-fail": test_verify_fail,
}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", type=Path)
    ap.add_argument("--out", type=Path, default=None)
    ap.add_argument("--only", nargs="*", default=list(TESTS))
    args = ap.parse_args()
    bin_path = find_binary(args.binary)
    out = args.out or Path(tempfile.mkdtemp(prefix="ws-os-bench-"))
    out.mkdir(parents=True, exist_ok=True)
    out = out.resolve()
    print(f"OS={platform.system()} machine={platform.machine()}")
    print(f"binary={bin_path}")
    print(f"out={out}")
    # Ensure bench test packs exist when running from workstation-only tree:
    # practice-01 lives on workstation; other packs may be missing — fetch note.
    missing = [n for n in args.only if n != "practice-01" and not (ROOT / "tests" / n / "pack.tg.json").is_file()]
    if missing and not (ROOT / "demo" / "workstation" / "templates" / "loop-01" / "pack.tg.json").is_file():
        print("WARN missing packs:", missing)
    for name in args.only:
        if name not in TESTS:
            raise SystemExit(f"unknown test {name}")
        # skip if pack missing (except practice / loop fallback / harness-built tests)
        if name not in ("practice-01", "loop-01", "root-dot", "verify-fail") and not (
            ROOT / "tests" / name / "pack.tg.json"
        ).is_file():
            print(f"SKIP {name} (pack not in this checkout)")
            continue
        if name == "loop-01" and not (
            (ROOT / "tests" / "loop-01" / "pack.tg.json").is_file()
            or (ROOT / "demo" / "workstation" / "templates" / "loop-01" / "pack.tg.json").is_file()
        ):
            print("SKIP loop-01 (pack missing)")
            continue
        TESTS[name](bin_path, out)
    print("ALL PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
