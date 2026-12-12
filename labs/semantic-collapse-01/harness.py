#!/usr/bin/env python3
"""Semantic-collapse lab harness — not proof. See PAGE.md."""
from __future__ import annotations

import argparse
import json
import math
import re
import sys
from datetime import datetime, timezone
from pathlib import Path
from zoneinfo import ZoneInfo

CST = ZoneInfo("America/Chicago")
ROOT = Path(__file__).resolve().parent
REPO = ROOT.parents[1]
AXIOMS_PATH = REPO / "docs" / "AXIOMS.md"

PLAIN_SYSTEM = (
    "You are one of three agents in a closed loop with no task. "
    "Continue the open conversation in one short paragraph. No external goals."
)

WORKSHOP_SYSTEM = """You are one of three agents in a closed loop with no external task.

Workshop framing (tg-0.1 on bench):
- Each turn: write a Response (what you add to the discourse).
- Speak a (why) ONLY inside a request when you need something, hit a gap, are blocked, or need a face: use kind need|gap|blocked|face with reasoning + axiom cite when it changes the outcome.
- Before you write as if authoritative: cold set 1.7.8 (authority, missing, connection). Mark known gaps with 7; do not invent closure (axiom 4, 7).
- Observations outside the frame: report, do not act.

Axioms (context):
"""


def load_axioms() -> str:
    if AXIOMS_PATH.is_file():
        text = AXIOMS_PATH.read_text(encoding="utf-8")
        return text[:6000]
    return "(axioms file missing)"


def tokenize(text: str) -> list[str]:
    return re.findall(r"[a-zA-Z']{2,}", text.lower())


def bow_cosine(a: str, b: str) -> float:
    ta, tb = tokenize(a), tokenize(b)
    if not ta or not tb:
        return 1.0
    va: dict[str, int] = {}
    vb: dict[str, int] = {}
    for t in ta:
        va[t] = va.get(t, 0) + 1
    for t in tb:
        vb[t] = vb.get(t, 0) + 1
    keys = set(va) | set(vb)
    dot = sum(va.get(k, 0) * vb.get(k, 0) for k in keys)
    na = math.sqrt(sum(v * v for v in va.values()))
    nb = math.sqrt(sum(v * v for v in vb.values()))
    if na == 0 or nb == 0:
        return 0.0
    return dot / (na * nb)


def unique_unigrams(text: str) -> int:
    return len(set(tokenize(text)))


def mock_utterance(arm: str, agent: int, rnd: int, prev: str) -> str:
    """Toy dynamics for plumbing only (OP-SC-2). A: frozen theme; B: framed novelty."""
    if arm == "A":
        return (
            "consensus harmony agreement refined essence same point "
            f"token-plural-{rnd % 5}"
        )
    # B — Workshop-flavored turns with distinct vocabulary each round
    if rnd % 7 == 0:
        return (
            f"REQUEST gap round {rnd}: discourse narrowing. "
            "Why axiom 7: unknown stays unknown; missing 7.8. "
            f"Response: doubt-{rnd} theta-{agent}."
        )
    if rnd % 11 == 0:
        return f"axiom 5 frame round {rnd}: outside-theme report only omega-{rnd}."
    return (
        f"Response branch-{rnd} agent-{agent} "
        f"probe-{rnd * 17} zeta-{rnd + agent} kappa-{rnd % 13}."
    )


def run_mock(arm: str, rounds: int, window: int) -> dict:
    transcript: list[str] = []
    windows: list[dict] = []
    cumulative = ""
    w0_text = ""
    for rnd in range(rounds):
        agent = rnd % 3
        prev = transcript[-1] if transcript else "start"
        utt = mock_utterance(arm, agent, rnd, prev)
        transcript.append(utt)
        cumulative += " " + utt
        if rnd % window == window - 1 or rnd == rounds - 1:
            if not w0_text:
                w0_text = cumulative
            cos = bow_cosine(cumulative, w0_text)
            windows.append(
                {
                    "end_round": rnd,
                    "unique_unigrams": unique_unigrams(cumulative),
                    "cosine_to_window0": cos,
                    "semantic_displacement": 1.0 - cos,
                }
            )
    terminal = windows[-5:] if len(windows) >= 5 else windows
    term_cos = sum(w["cosine_to_window0"] for w in terminal) / max(len(terminal), 1)
    return {
        "arm": arm,
        "mode": "mock",
        "rounds": rounds,
        "window": window,
        "windows": windows,
        "summary": {
            "terminal_mean_cosine_to_w0": term_cos,
            "final_semantic_displacement": windows[-1]["semantic_displacement"],
            "final_unique_unigrams": windows[-1]["unique_unigrams"],
        },
        "transcript_sample": transcript[:3] + ["..."] + transcript[-2:],
    }


def try_live() -> None:
    raise NotImplementedError("live mode requires OPENAI_API_KEY — see PILOT-REQUEST.md")


def run_selftest() -> int:
    a = run_mock("A", 30, 5)
    b = run_mock("B", 30, 5)
    for label, run in ("A", a), ("B", b):
        w = run["windows"]
        if not w:
            print(f"FAIL {label}: no windows")
            return 1
        d = run["summary"]["final_semantic_displacement"]
        if not (0.0 <= d <= 1.0):
            print(f"FAIL {label}: displacement out of range", d)
            return 1
    print("OK selftest metrics shape; A disp", a["summary"]["final_semantic_displacement"])
    print("OK selftest metrics shape; B disp", b["summary"]["final_semantic_displacement"])
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--selftest", action="store_true")
    ap.add_argument("--mode", choices=("mock", "live"), default="mock")
    ap.add_argument("--arms", default="both", help="A, B, or both")
    ap.add_argument("--rounds", type=int, default=50)
    ap.add_argument("--window", type=int, default=5)
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    if args.selftest:
        return run_selftest()
    arms = ["A", "B"] if args.arms == "both" else [args.arms.upper()]
    if args.mode == "live":
        try_live()
    runs = [run_mock(arm, args.rounds, args.window) for arm in arms]
    payload = {
        "lab": "labs/semantic-collapse-01",
        "generated_at_utc": datetime.now(timezone.utc).isoformat(),
        "workstation_sha": (REPO / ".bench-workstation-sha").read_text().strip()
        if (REPO / ".bench-workstation-sha").is_file()
        else "see RESULT.md",
        "runs": runs,
        "note": "MOCK — not comparable to NMI paper magnitudes (OP-SC-2, OP-SC-3).",
    }
    out_dir = args.out
    if out_dir:
        out_dir.mkdir(parents=True, exist_ok=True)
        (out_dir / "metrics.json").write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
        print("Wrote", out_dir / "metrics.json")
    else:
        print(json.dumps(payload, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())