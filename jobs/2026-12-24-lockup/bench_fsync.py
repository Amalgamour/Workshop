#!/usr/bin/env python3
"""Measure gate append latency (small book vs ~400 packs). Throwaway projects only."""
import json
import os
import shutil
import statistics
import subprocess
import sys
import time

WS = os.environ["WS_BIN"]
OUT = os.environ.get("BENCH_OUT", "/tmp/passa-bench.txt")
LABEL = os.environ.get("BENCH_LABEL", "unlabeled")


def run(root, *a):
    e = dict(os.environ, WORKSTATION_ROOT=root)
    return subprocess.run([WS, *a], env=e, cwd=root, capture_output=True, text=True)


def setup_small(root):
    shutil.rmtree(root, ignore_errors=True)
    os.makedirs(root)
    assert run(root, "init", "--project-name", "bench-small", "--person", "codex-prime",
               "--prime", "codex-prime", "--as", "codex-prime").returncode == 0
    for wid, cap in (("grok-01", "builder"), ("claude-01", "checker")):
        assert run(root, "workers", "register", "--id", wid, "--model", "m",
                   "--provider", "cli", "--capabilities", cap, "--as", "codex-prime",
                   "--json").returncode == 0
    assert run(root, "packs", "create", "--id", "A001", "--builder", "grok-01",
               "--checker", "claude-01", "--objective", "b", "--reason", "b",
               "--items", "w01:x", "--non-git", "--as", "codex-prime",
               "--json").returncode == 0
    assert run(root, "packs", "issue", "--id", "A001", "--as", "codex-prime",
               "--json").returncode == 0
    assert run(root, "packs", "pull", "--id", "A001", "--as", "grok-01",
               "--json").returncode == 0


def setup_many_packs(root, n=400):
    shutil.rmtree(root, ignore_errors=True)
    os.makedirs(root)
    assert run(root, "init", "--project-name", "bench-big", "--person", "codex-prime",
               "--prime", "codex-prime", "--as", "codex-prime").returncode == 0
    for wid, cap in (("grok-01", "builder"), ("claude-01", "checker")):
        assert run(root, "workers", "register", "--id", wid, "--model", "m",
                   "--provider", "cli", "--capabilities", cap, "--as", "codex-prime",
                   "--json").returncode == 0
    for i in range(1, n + 1):
        pid = f"P{i:04d}"
        r = run(root, "packs", "create", "--id", pid, "--builder", "grok-01",
                "--checker", "claude-01", "--objective", "b", "--reason", "b",
                "--items", "w01:x", "--non-git", "--as", "codex-prime", "--json")
        if r.returncode != 0:
            raise SystemExit(f"create {pid}: {r.stdout}{r.stderr}")


def time_mutations(root, trials=25):
    """Time mutating commands that hit Store::append + write_views (projects pause/resume)."""
    times = []
    # Warm: ensure unpaused
    run(root, "projects", "resume", "--why", "warm", "--as", "codex-prime", "--json")
    for i in range(trials):
        t0 = time.perf_counter()
        if i % 2 == 0:
            r = run(root, "projects", "pause", "--why", f"b{i}", "--as", "codex-prime", "--json")
        else:
            r = run(root, "projects", "resume", "--why", f"b{i}", "--as", "codex-prime", "--json")
        t1 = time.perf_counter()
        if r.returncode != 0:
            raise SystemExit(f"mutate failed: {r.stdout}{r.stderr}")
        times.append(t1 - t0)
    return times


def summarize(name, times):
    ms = [t * 1000 for t in times]
    return {
        "name": name,
        "n": len(ms),
        "mean_ms": round(statistics.mean(ms), 3),
        "median_ms": round(statistics.median(ms), 3),
        "p95_ms": round(sorted(ms)[max(0, int(len(ms) * 0.95) - 1)], 3),
        "min_ms": round(min(ms), 3),
        "max_ms": round(max(ms), 3),
    }


def main():
    small = os.environ.get("BENCH_SMALL", "/tmp/passa-bench-small")
    big = os.environ.get("BENCH_BIG", "/tmp/passa-bench-big")
    lines = [f"LABEL {LABEL}", f"WS_BIN {WS}"]
    setup_small(small)
    s = summarize("small_project_mutations", time_mutations(small))
    lines.append(json.dumps(s))
    print(s)
    n_packs = int(os.environ.get("BENCH_PACKS", "400"))
    print(f"building {n_packs} packs…", flush=True)
    setup_many_packs(big, n_packs)
    b = summarize(f"project_{n_packs}_packs_mutations", time_mutations(big))
    lines.append(json.dumps(b))
    print(b)
    with open(OUT, "w") as f:
        f.write("\n".join(lines) + "\n")
    print("wrote", OUT)


if __name__ == "__main__":
    main()
