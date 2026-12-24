#!/usr/bin/env python3
"""Kill-window sweep during returns submit. Paths via env (see README)."""
import collections
import json
import os
import random
import shutil
import subprocess
import sys
import time

WS = os.environ["WS_BIN"]
BASE = os.environ.get("PK_BASE", "/tmp/ws-pk/base")
TRIAL = os.environ.get("PK_TRIAL", "/tmp/ws-pk/trial")
OUT = os.environ.get("PHASE3_OUT", os.path.join(os.path.dirname(__file__), "PRIMA-RUN.txt"))

SUB = [
    "returns",
    "submit",
    "--id",
    "A001",
    "--disposition",
    "Blocked",
    "--file",
    "workers/grok-01/assignment/A001/RETURN-blocked.json",
    "--as",
    "grok-01",
    "--json",
]


def find_return_file(root: str) -> str:
    import glob

    g = glob.glob(os.path.join(root, "workers/grok-01/assignment/A001/r*/RETURN-blocked.json"))
    if not g:
        raise FileNotFoundError(root)
    rel = os.path.relpath(g[0], root)
    return rel


def run(root, *a):
    e = dict(os.environ, WORKSTATION_ROOT=root)
    return subprocess.run([WS, *a], env=e, cwd=root, capture_output=True, text=True)


def fresh():
    shutil.rmtree(TRIAL, ignore_errors=True)
    shutil.copytree(BASE, TRIAL, symlinks=True)


def probe():
    ev_path = TRIAL + "/.ws/gate/events.jsonl"
    ev = open(ev_path).read()
    lines = [l for l in ev.split("\n") if l.strip()]
    try:
        json.loads(lines[-1])
        whole = True
    except Exception:
        whole = False
    m = open(TRIAL + "/.ws/gate/meta.json").read()
    try:
        mn = json.loads(m)["next_event"]
    except Exception:
        mn = "UNREADABLE(%d bytes)" % len(m)
    v = run(TRIAL, "gate", "verify", "--json")
    rb = run(TRIAL, "gate", "rebuild", "--json")
    v2 = run(TRIAL, "gate", "verify", "--json")
    ret_file = find_return_file(TRIAL)
    t = run(
        TRIAL,
        "returns",
        "submit",
        "--id",
        "A001",
        "--disposition",
        "Blocked",
        "--file",
        ret_file,
        "--as",
        "grok-01",
        "--json",
    )
    return (
        whole,
        len(lines),
        mn,
        v.returncode,
        rb.returncode,
        v2.returncode,
        t.returncode,
        (v.stdout + v.stderr).strip()[:300],
    )


def main():
    global SUB
    fresh()
    ret = find_return_file(TRIAL)
    SUB = [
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

    lines_out = []

    def log(s):
        print(s)
        lines_out.append(s)

    # Simulated exact window: whole line, old meta
    fresh()
    old = open(TRIAL + "/.ws/gate/meta.json").read()
    x = run(TRIAL, *SUB)
    log(f"submit {x.returncode}")
    open(TRIAL + "/.ws/gate/meta.json", "w").write(old)
    log(f"SIM {probe()}")

    fresh()
    t0 = time.time()
    run(TRIAL, *SUB)
    T = time.time() - t0
    log(f"normal submit secs {round(T, 3)}")

    for mode in ("random", "on-log-change"):
        c = collections.Counter()
        ex = {}
        for _i in range(int(os.environ.get("SWEEP_TRIALS", "250"))):
            fresh()
            p = TRIAL + "/.ws/gate/events.jsonl"
            s0 = os.path.getsize(p)
            e = dict(os.environ, WORKSTATION_ROOT=TRIAL)
            pr = subprocess.Popen(
                [WS, *SUB], env=e, cwd=TRIAL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL
            )
            if mode == "random":
                time.sleep(random.random() * T * 1.1)
            else:
                while os.path.getsize(p) == s0 and pr.poll() is None:
                    pass
            fin = pr.poll() is not None
            pr.kill()
            pr.wait()
            q = probe()
            k = (
                "finished" if fin else "killed",
                "lastline ok" if q[0] else "TORN",
                "events",
                q[1],
                "meta",
                q[2],
                "verify",
                q[3],
                "rebuild",
                q[4],
                "verify2",
                q[5],
                "retry",
                q[6],
            )
            c[k] += 1
            ex.setdefault(k, q[7])
        log("==" + mode)
        for k, n in c.most_common():
            log(f"{n} {k}")
        for k in ex:
            if k[7] != 0:
                log(f"  msg: {k[1:6]} {ex[k]}")

    with open(OUT, "w") as f:
        f.write("\n".join(lines_out) + "\n")


if __name__ == "__main__":
    main()