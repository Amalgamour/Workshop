#!/usr/bin/env python3
"""Stage 0.5 acceptance driver (Linux + Windows). Prefer `cargo test --test stage05_gate_acceptance`.

This script mirrors the Rust trial for manual WHITE01 runs. No grep — JSON + exit codes only.
Usage:
  python scripts/stage05_acceptance.py --bin target/release/ws
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


def run(bin_path: Path, root: Path, args: list[str]) -> tuple[int, dict, str]:
    env = os.environ.copy()
    env["WORKSTATION_ROOT"] = str(root)
    p = subprocess.run(
        [str(bin_path), *args],
        cwd=root,
        env=env,
        capture_output=True,
        text=True,
    )
    raw = (p.stdout or "") + (p.stderr or "")
    try:
        data = json.loads(p.stdout) if p.stdout.strip().startswith("{") else {}
    except json.JSONDecodeError:
        data = {}
    return p.returncode, data, raw


def expect_ok(code: int, data: dict, raw: str, ctx: str) -> None:
    if code != 0:
        raise SystemExit(f"FAIL {ctx}: exit {code}\n{raw}")
    if data and data.get("ok") is False:
        raise SystemExit(f"FAIL {ctx}: ok=false\n{raw}")


def trial(bin_path: Path, root: Path) -> None:
    code, data, raw = run(
        bin_path,
        root,
        [
            "init",
            "--project-name",
            "seqaddr-stage05",
            "--person",
            "codex-prime",
            "--prime",
            "codex-prime",
            "--title",
            "Stage 0.5 trial",
            "--grant",
            "src/",
            "--as",
            "codex-prime",
        ],
    )
    expect_ok(code, data, raw, "init")

    for wid, model, caps in (("grok-01", "grok", "builder"), ("claude-01", "claude", "checker")):
        code, data, raw = run(
            bin_path,
            root,
            [
                "workers",
                "register",
                "--id",
                wid,
                "--model",
                model,
                "--provider",
                "cli",
                "--capabilities",
                caps,
                "--as",
                "codex-prime",
                "--json",
            ],
        )
        expect_ok(code, data, raw, f"register {wid}")

    code, data, raw = run(
        bin_path,
        root,
        [
            "packs",
            "create",
            "--id",
            "A001",
            "--builder",
            "grok-01",
            "--checker",
            "claude-01",
            "--objective",
            "Investigate lattice point A=1 B=0 Z=0",
            "--items",
            "w01:owner,w02:neighbors,w03:stub",
            "--as",
            "codex-prime",
            "--json",
        ],
    )
    expect_ok(code, data, raw, "create")
    code, data, raw = run(
        bin_path, root, ["packs", "issue", "--id", "A001", "--as", "codex-prime", "--json"]
    )
    expect_ok(code, data, raw, "issue")
    code, data, raw = run(
        bin_path, root, ["packs", "pull", "--id", "A001", "--as", "grok-01", "--json"]
    )
    expect_ok(code, data, raw, "pull")
    ret = Path(data["data"]["empty_return"])
    body = json.loads(ret.read_text(encoding="utf-8"))
    body["disposition"] = "Did"
    body["items"]["w01"]["done"] = True
    body["items"]["w02"]["done"] = True
    body["items"]["w03"]["done"] = True
    ret2 = ret.with_name("RETURN-filled.json")
    ret2.write_text(json.dumps(body, indent=2), encoding="utf-8")
    code, data, raw = run(
        bin_path,
        root,
        [
            "returns",
            "submit",
            "--id",
            "A001",
            "--disposition",
            "Did",
            "--file",
            str(ret2),
            "--as",
            "grok-01",
            "--json",
        ],
    )
    expect_ok(code, data, raw, "return")
    code, data, raw = run(
        bin_path, root, ["checks", "assign", "--id", "A001", "--as", "codex-prime", "--json"]
    )
    expect_ok(code, data, raw, "assign check")
    code, data, raw = run(
        bin_path,
        root,
        [
            "checks",
            "submit",
            "--id",
            "A001",
            "--outcome",
            "pass",
            "--note",
            "ok",
            "--as",
            "claude-01",
            "--json",
        ],
    )
    expect_ok(code, data, raw, "check pass")
    code, data, raw = run(bin_path, root, ["handoff", "export", "--json"])
    expect_ok(code, data, raw, "handoff")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True, type=Path)
    args = ap.parse_args()
    if not args.bin.is_file():
        raise SystemExit(f"binary not found: {args.bin}")
    for i in (1, 2):
        root = Path(tempfile.mkdtemp(prefix=f"ws-stage05-{i}-"))
        try:
            trial(args.bin, root)
            print(f"PASS trial {i} in {root}")
        finally:
            shutil.rmtree(root, ignore_errors=True)
    print("PASS stage05_acceptance twice")


if __name__ == "__main__":
    main()
