#!/usr/bin/env python3
"""Workstation guided CLI (tg-0.1 grammar walk). D162–D169 / t885u+t886u.

Framing only: one working loop. No locks or hardening (t813u).
"""
from __future__ import annotations

import json
import sys
from datetime import datetime, timezone
from pathlib import Path

WS_DIR = Path(".ws")
PREFIX = "workstation:"


def say(msg: str = "") -> None:
    print(f"{PREFIX} {msg}" if msg else PREFIX)


def load_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def save_json(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def work_items(pack: dict) -> list[dict]:
    return [f for f in pack.get("fields", []) if str(f.get("id", "")).startswith("w")]


def sign_in(cfg: dict) -> dict:
    worker = cfg.get("worker", "builder")
    role = cfg.get("role", "builder")
    say(f"You are {worker}, {role}. Right? (yes / no)")
    if input("> ").strip().lower() != "yes":
        sys.exit(0)
    say("Signed in.")
    return {"worker": worker, "role": role}


def print_hand(pack: dict) -> None:
    p = pack.get("pack", {})
    say(f"Pack: {p.get('title', '')} · grammar {pack.get('grammar_version', '')}")
    say(f"Goals: {'; '.join(p.get('goals', []))}")
    say("Lead work items (lead why shown; you are not asked a job why):")
    for item in work_items(pack):
        lw = item.get("lead_why", {}) or {}
        say(f"  {item['id']}: {item['name']}")
        say(f"    lead why: {lw.get('reasoning', '')}")
        ax = lw.get("axiom")
        if ax:
            say(f"    axiom cite (optional): {ax}")
        say(f"    prompt: ({item.get('template_prompt_response', 'What was the outcome?')})")


def ask_yes_no(prompt: str) -> bool:
    say(prompt + " (yes / no)")
    return input("> ").strip().lower() in ("yes", "y")


def collect_item(item: dict) -> dict:
    """One work item. D163: no requests line on success."""
    iid = item["id"]
    say(f"Item {iid}: {item.get('name', '')}")
    say(item.get("template_prompt_response", "What was the outcome?"))
    response = input("> ").strip()
    if not response:
        say("Response required.")
        sys.exit(1)
    entry: dict = {"response": response}

    completed = ask_yes_no(
        f"{iid}: Did you complete this task successfully (no extra permission needed)?"
    )
    if not completed:
        say(
            f"{iid}: Request kind? need / blocked / gap (known gap outside frame) / "
            "face (ask for face 01 or other — D169)"
        )
        kind = input("> ").strip().lower()
        if kind not in ("need", "blocked", "gap", "face"):
            say("Use need, blocked, gap, or face.")
            sys.exit(1)
        say(f"{iid}: Why (reasoning). Axiom number only if it changes the outcome (optional):")
        reasoning = input("> ").strip()
        if not reasoning:
            say("Reasoning required on a request.")
            sys.exit(1)
        say(f"{iid}: Axiom number if it changes the outcome (empty to skip):")
        axiom = input("> ").strip()
        why: dict = {"reasoning": reasoning}
        if axiom:
            why["axiom"] = axiom
        req: dict = {"kind": kind, "why": why}
        if kind == "face":
            say(f"{iid}: Which face? (default 01)")
            face = input("> ").strip() or "01"
            req["face"] = face
            say("Noted. Pack comes from the template; results still return via face 05 tails (D169).")
        elif kind == "gap":
            say(f"{iid}: Describe the known gap:")
            body = input("> ").strip()
            if not body:
                say("Gap text required.")
                sys.exit(1)
            req["gap"] = body
            say(f"{iid}: Optional stage note (empty to skip):")
            stage = input("> ").strip()
            if stage:
                req["stage_note"] = stage
        else:
            say(f"{iid}: Describe the request:")
            body = input("> ").strip()
            if not body:
                say("Request text required.")
                sys.exit(1)
            if kind == "need":
                req["need"] = body
            else:
                req["blocked"] = body
        entry["requests"] = [req]

    say(f"{iid}: Optional insight — reason (plain) or issue (problem even on success)? empty / reason / issue")
    kind = input("> ").strip().lower()
    if kind in ("reason", "issue"):
        say(f"{iid}: Insight text:")
        text = input("> ").strip()
        if text:
            entry["insights"] = [{"kind": kind, "text": text}]
    return entry


def file_return(pack: dict, identity: dict, answers: dict) -> Path:
    out = WS_DIR / "outbox"
    out.mkdir(parents=True, exist_ok=True)
    path = out / "return.tg.json"
    body = {
        "grammar_version": "tg-0.1",
        "pack_ref": pack.get("pack", {}).get("title", ""),
        "worker": identity["worker"],
        "filed_at": datetime.now(timezone.utc).isoformat(),
        "items": answers,
    }
    save_json(path, body)
    say(f"Return filed: {path}")
    return path


def main() -> None:
    say("Workstation guided CLI (grammar walk). Framing loop only.")
    WS_DIR.mkdir(exist_ok=True)
    cfg_path = WS_DIR / "config.json"
    if not cfg_path.exists():
        say(f"Missing {cfg_path}. Copy sample-grammar-worker/.ws/config.json first.")
        sys.exit(1)
    cfg = load_json(cfg_path)
    pack_path = Path(cfg.get("grammar_pack", "pack.tg.json"))
    if not pack_path.is_absolute():
        pack_path = (Path.cwd() / pack_path).resolve()
    if not pack_path.exists():
        say(f"Pack not found: {pack_path}")
        sys.exit(1)
    pack = load_json(pack_path)
    identity = sign_in(cfg)
    print_hand(pack)
    answers: dict = {}
    items = work_items(pack)
    for i, item in enumerate(items, 1):
        say(f"--- Item {i} of {len(items)} ---")
        answers[item["id"]] = collect_item(item)
    out = file_return(pack, identity, answers)
    face05 = cfg.get("face05_return")
    if face05:
        face_path = Path(face05)
        if not face_path.is_absolute():
            face_path = (Path.cwd() / face_path).resolve()
        face_path.parent.mkdir(parents=True, exist_ok=True)
        face_path.write_text(out.read_text(encoding="utf-8"), encoding="utf-8")
        say(f"Face 05 return filed (via tails, no new faced page — D169): {face_path}")
    say("Done. Run: python3 docs/design/template-grammar/check.py --pack <pack> --return <return>")


if __name__ == "__main__":
    main()
