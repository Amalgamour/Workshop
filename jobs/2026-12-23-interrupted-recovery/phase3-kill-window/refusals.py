#!/usr/bin/env python3
"""Tamper / lag cases on pinned ws @ fc3f249. Paths: WS_BIN, PK_BASE, PK_TRIAL (throwaway)."""
import json
import os
import shutil
import subprocess
import sys
import time

WS = os.environ.get("WS_BIN")
BASE = os.environ.get("PK_BASE", "/tmp/ws-pk/base")
TRIAL = os.environ.get("PK_TRIAL", "/tmp/ws-pk/refusals-t")
OUT = os.environ.get(
    "REFUSALS_OUT",
    os.path.join(os.path.dirname(__file__), "REFUSALS-OUTPUT.txt"),
)
PIN = "fc3f249568558e8c403736544aa63f9ba15bf794"


def die(msg: str) -> None:
    print(msg, file=sys.stderr)
    sys.exit(2)


if not WS:
    die("WS_BIN required")
if not os.path.isfile(BASE + "/.ws/gate/events.jsonl"):
    die(f"run prep.sh first; missing {BASE}/.ws/gate/events.jsonl")


def find_return_file(root: str) -> str:
    import glob

    g = glob.glob(os.path.join(root, "workers/grok-01/assignment/A001/r*/RETURN-blocked.json"))
    if not g:
        raise FileNotFoundError(root)
    return os.path.relpath(g[0], root)


def run(root, *a):
    e = dict(os.environ, WORKSTATION_ROOT=root)
    return subprocess.run([WS, *a], env=e, cwd=root, capture_output=True, text=True)


def submit_ok(root) -> None:
    rel = find_return_file(root)
    x = run(
        root,
        "returns",
        "submit",
        "--id",
        "A001",
        "--disposition",
        "Blocked",
        "--file",
        rel,
        "--as",
        "grok-01",
        "--json",
    )
    if x.returncode != 0:
        raise RuntimeError("baseline submit failed: " + x.stderr[:400])


def fresh_trial() -> str:
    shutil.rmtree(TRIAL, ignore_errors=True)
    shutil.copytree(BASE, TRIAL, symlinks=True)
    return TRIAL


def gate_paths(root: str):
    g = root + "/.ws/gate/"
    return g + "events.jsonl", g + "meta.json"


def read_events(path: str):
    lines = [l for l in open(path).read().splitlines() if l.strip()]
    return [json.loads(l) for l in lines]


def probe(root: str, case: str) -> dict:
    v = run(root, "gate", "verify", "--json")
    msg = (v.stdout + v.stderr).strip().replace("\n", " ")[:500]
    return {
        "case": case,
        "verify_exit": v.returncode,
        "refused": v.returncode != 0,
        "msg": msg,
    }


def make_cases():
    """Return list of (name, setup_fn). Each mutates TRIAL."""
    cases = []

    def trunc(_root):
        fresh_trial()
        submit_ok(TRIAL)
        ev_p, _ = gate_paths(TRIAL)
        raw = open(ev_p, "rb").read()
        open(ev_p, "wb").write(raw[:-20])

    cases.append(("record_cut_short", trunc))

    def meta_ahead(_root):
        fresh_trial()
        submit_ok(TRIAL)
        _, meta_p = gate_paths(TRIAL)
        meta = json.loads(open(meta_p).read())
        meta["next_event"] = meta["next_event"] + 2
        open(meta_p, "w").write(json.dumps(meta, indent=2))

    cases.append(("meta_json_ahead_of_log", meta_ahead))

    def meta_two(_root):
        fresh_trial()
        submit_ok(TRIAL)
        _, meta_p = gate_paths(TRIAL)
        meta = json.loads(open(meta_p).read())
        meta["next_event"] = max(1, meta["next_event"] - 2)
        open(meta_p, "w").write(json.dumps(meta, indent=2))

    cases.append(("meta_json_two_or_more_behind", meta_two))

    def seq_break(_root):
        fresh_trial()
        submit_ok(TRIAL)
        ev_p, _ = gate_paths(TRIAL)
        events = read_events(ev_p)
        dup = events[-1].copy()
        with open(ev_p, "a") as f:
            f.write(json.dumps(dup) + "\n")

    cases.append(("event_numbering_break", seq_break))

    def bad_last(_root):
        fresh_trial()
        submit_ok(TRIAL)
        ev_p, _ = gate_paths(TRIAL)
        raw = open(ev_p).read()
        lines = raw.splitlines()
        lines[-1] = lines[-1][:-3] + "@@@"
        open(ev_p, "w").write("\n".join(lines) + "\n")

    cases.append(("malformed_last_line", bad_last))

    def empty_meta(_root):
        fresh_trial()
        submit_ok(TRIAL)
        _, meta_p = gate_paths(TRIAL)
        open(meta_p, "w").write("")

    cases.append(("empty_meta_json", empty_meta))

    def hand_line(_root):
        fresh_trial()
        submit_ok(TRIAL)
        ev_p, _ = gate_paths(TRIAL)
        events = read_events(ev_p)
        last = events[-1]
        n = int(last["n"]) + 1
        forged = {
            "n": n,
            "unix": int(time.time()),
            "kind": "gate.note",
            "actor": "tamper-probe",
            "body": {"note": "hand-appended whole line"},
        }
        with open(ev_p, "a") as f:
            f.write(json.dumps(forged) + "\n")

    cases.append(("hand_added_whole_line", hand_line))

    return cases


def main():
    lines = [
        f"# refusals.py output — pinned ws @ {PIN}",
        f"# WS_BIN={WS}",
        f"# PK_BASE={BASE}",
        f"# recorded {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}",
        "",
        "Expected on fc3f249 today: every case verify exit != 0 (refuse).",
        "After authorized patch: hand_added_whole_line recovers; others still refuse (SIM via sweep.py).",
        "",
    ]
    results = []
    for name, setup in make_cases():
        try:
            setup(TRIAL)
            r = probe(TRIAL, name)
        except Exception as e:
            r = {"case": name, "verify_exit": -1, "refused": False, "msg": f"SETUP_ERROR: {e}"}
        results.append(r)
        lines.append(
            f"{r['case']}: verify_exit={r['verify_exit']} refused={r['refused']}"
        )
        lines.append(f"  {r['msg'][:480]}")
        lines.append("")

    failed = [r for r in results if not r["refused"]]
    if failed:
        lines.append("FAIL: expected all to refuse today:")
        for r in failed:
            lines.append(f"  - {r['case']} exit={r['verify_exit']}")
        text = "\n".join(lines)
        open(OUT, "w").write(text)
        print(text)
        sys.exit(1)

    lines.append("PASS: all cases refused on pinned build.")
    text = "\n".join(lines)
    open(OUT, "w").write(text)
    print(text)


if __name__ == "__main__":
    main()