#!/usr/bin/env python3
"""Workstation walk using template grammar tg-0.1 (no per-job why prompt)."""
from __future__ import annotations

import json
import sys
from datetime import datetime, timezone
from pathlib import Path

WS_DIR = Path(".ws")
PREFIX = "ws:"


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
    say("Lead work items (why is from the lead — not asked here):")
    for item in work_items(pack):
        lw = item.get("lead_why", {})
        say(f"  {item['id']}: {item['name']}")
        say(f"    lead why: {lw.get('reasoning', '')}")
        say(f"    prompt: ({item.get('template_prompt_response', 'What was the outcome?')})")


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
    WS_DIR.mkdir(exist_ok=True)
    cfg = load_json(WS_DIR / "config.json")
    pack_path = Path(cfg.get("grammar_pack", "pack.tg.json"))
    if not pack_path.is_absolute():
        pack_path = (Path.cwd() / pack_path).resolve()
    pack = load_json(pack_path)
    identity = sign_in(cfg)
    print_hand(pack)
    answers: dict = {}
    items = work_items(pack)
    for i, item in enumerate(items, 1):
        iid = item["id"]
        say(f"Item {i} of {len(items)} ({iid}). Response:")
        response = input("> ").strip()
        if not response:
            say("Response required.")
            sys.exit(1)
        entry: dict = {"response": response}
        say(f"Requests for {iid} (empty if none):")
        req_line = input("> ").strip()
        if req_line:
            entry["requests"] = [{"kind": "need", "need": req_line, "why": {"reasoning": req_line, "axiom": "Axioms.md:7"}}]
        answers[iid] = entry
    file_return(pack, identity, answers)
    say("Run check.py against pack.tg.json and return.tg.json when ready.")


if __name__ == "__main__":
    main()