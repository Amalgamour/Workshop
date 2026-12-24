#!/usr/bin/env python3
"""Meta-remove / empty-meta / project-size window (extends sweep helpers)."""
import json
import os
import shutil
import subprocess
import sys
import time

# Reuse sweep helpers
sys.path.insert(0, os.path.dirname(__file__))
from sweep import WS, BASE, TRIAL, find_return_file, fresh, probe, run  # noqa: E402


def submit_cmd(root):
    ret = find_return_file(root)
    return [
        "returns",
        "submit",
        "--id",
        "A001",
        "--disposition",
        "Blocked",
        "--file",
        ret,
        "--as",
        "grok-01",
        "--json",
    ]

G = TRIAL + "/.ws/gate/"
PK_BIG = os.environ.get("PK_BIG", "/tmp/ws-pk/big")
OUT = os.environ.get("PHASE3_MORE_OUT", os.path.join(os.path.dirname(__file__), "PRIMA-MORE.txt"))


def main():
    lines = []

    def log(s):
        print(s)
        lines.append(s)

    fresh()
    old = open(G + "meta.json").read()
    sub = submit_cmd(TRIAL)
    run(TRIAL, *sub)
    open(G + "meta.json", "w").write(old)
    os.remove(G + "meta.json")
    q = [run(TRIAL, "gate", a, "--json") for a in ("verify", "rebuild", "verify")]
    log(
        "meta removed: verify/rebuild/verify "
        + str([x.returncode for x in q])
        + " retry "
        + str(run(TRIAL, *sub).returncode)
        + " meta exists "
        + str(os.path.exists(G + "meta.json"))
    )
    log(q[0].stdout[:300])
    v = json.loads(run(TRIAL, "packs", "inspect", "--id", "A001", "--json").stdout)
    log("state " + str(v["data"].get("state")) + " returns " + str(len(v["data"].get("returns", []))))

    fresh()
    run(TRIAL, *submit_cmd(TRIAL))
    open(G + "meta.json", "w").write("")
    log("empty meta -> " + str(probe()))

    for n in (0, 100, 400):
        shutil.rmtree(PK_BIG, ignore_errors=True)
        shutil.copytree(BASE, PK_BIG, symlinks=True)
        for i in range(n):
            x = run(
                PK_BIG,
                "packs",
                "create",
                "--id",
                "B%03d" % i,
                "--builder",
                "grok-01",
                "--checker",
                "checker-01",
                "--objective",
                "o",
                "--reason",
                "r",
                "--items",
                "w01:x",
                "--non-git",
                "--as",
                "codex-prime",
                "--json",
            )
            assert x.returncode == 0, x.stdout + x.stderr
        shutil.rmtree(TRIAL, ignore_errors=True)
        shutil.copytree(PK_BIG, TRIAL, symlinks=True)
        sub = submit_cmd(TRIAL)
        p = G + "events.jsonl"
        s0 = os.path.getsize(p)
        ts = time.time()
        pr = subprocess.Popen(
            [WS, *sub],
            env=dict(os.environ, WORKSTATION_ROOT=TRIAL),
            cwd=TRIAL,
            stdout=subprocess.DEVNULL,
        )
        while os.path.getsize(p) == s0 and pr.poll() is None:
            pass
        a = time.time()
        m0 = os.stat(G + "meta.json").st_mtime_ns
        while os.stat(G + "meta.json").st_mtime_ns == m0 and pr.poll() is None:
            pass
        b = time.time()
        pr.wait()
        log(
            f"{n} extra packs: log-to-meta window ms {round((b - a) * 1000, 2)} "
            f"total ms {round((time.time() - ts) * 1000, 1)}"
        )

    with open(OUT, "w") as f:
        f.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()