#!/usr/bin/env python3
"""Minimum workstation demo (ws). Not the shipped wf binary."""
from __future__ import annotations

import hashlib
import json
import sys
from datetime import datetime, timezone
from pathlib import Path

WS_DIR = Path(".ws")
PREFIX = "ws:"


def say(msg: str = "") -> None:
    print(f"{PREFIX} {msg}" if msg else PREFIX)


def err(msg: str) -> None:
    print(f"{PREFIX} Not accepted. {msg}", file=sys.stderr)


def load_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def save_json(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(".tmp")
    tmp.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    tmp.replace(path)


def pack_dir(packs_root: Path, page: str, pass_id: str) -> Path:
    return packs_root / "pages" / page / pass_id


def compute_pack_hash(folder: Path) -> str:
    h = hashlib.sha256()
    for name in ("PROMPT.md", "AGENTS.md"):
        h.update((folder / name).read_bytes())
    return h.hexdigest()


def rebuild_folder_view(packs_root: Path) -> dict:
    entries = []
    pages_root = packs_root / "pages"
    if pages_root.is_dir():
        for meta_path in sorted(pages_root.glob("*/*/pack.meta.json")):
            meta = load_json(meta_path)
            folder = meta_path.parent
            observed = compute_pack_hash(folder)
            expected = meta.get("pack_hash", "")
            ok = expected == observed
            entry = {
                "page": meta["page"],
                "title": meta.get("title", ""),
                "pass": meta["pass"],
                "state": meta.get("state", "ready"),
                "ready": ok and meta.get("state") == "ready",
                "pack_hash_expected": expected,
                "pack_hash_observed": observed,
                "path": str(folder.relative_to(packs_root)),
            }
            if not ok:
                entry["withhold_reason"] = "pack_hash mismatch"
            entries.append(entry)
    view = {
        "schema": 1,
        "scanned_at": datetime.now(timezone.utc).isoformat(),
        "packs_root": str(packs_root.resolve()),
        "entries": entries,
    }
    save_json(WS_DIR / "folder-view.json", view)
    return view


def load_config() -> dict:
    cfg_path = WS_DIR / "config.json"
    if not cfg_path.is_file():
        sys.exit(f"{PREFIX} missing {cfg_path}. Create a worker folder first.")
    return load_json(cfg_path)


def resolve_packs_root(cfg: dict) -> Path:
    raw = cfg.get("packs_path", "packs")
    p = Path(raw)
    if not p.is_absolute():
        p = (Path.cwd() / p).resolve()
    return p


def sign_in(cfg: dict) -> dict:
    worker = cfg.get("worker", "")
    role = cfg.get("role", "builder")
    cwd = str(Path.cwd())
    say(f"You are {worker}, {role}, in {cwd}. Right? (yes / no)")
    line = input("> ").strip().lower()
    if line == "no":
        say("Fix .ws/config.json or type: sign-in as <name> <role>")
        sys.exit(0)
    if line != "yes":
        err("This question takes: yes or no. Example: yes. Type answers for more.")
        return sign_in(cfg)
    event = {
        "at": datetime.now(timezone.utc).isoformat(),
        "worker": worker,
        "role": role,
        "folder": cwd,
    }
    log = WS_DIR / "sign-in.log"
    with log.open("a", encoding="utf-8") as f:
        f.write(json.dumps(event) + "\n")
    say("Signed in.")
    return {"worker": worker, "role": role}


def manual_sign_in(parts: list[str]) -> dict:
    if len(parts) != 2:
        err("This takes: sign-in as <name> <role>. Example: sign-in as grok-3 builder")
        sys.exit(1)
    worker, role = parts
    cfg = load_config()
    cfg["worker"] = worker
    cfg["role"] = role
    cfg["manual_sign_in"] = True
    save_json(WS_DIR / "config.json", cfg)
    say(f"Manual sign-in recorded for {worker}, {role}.")
    return {"worker": worker, "role": role}


def pick_ready_pack(view: dict) -> dict | None:
    for e in view.get("entries", []):
        if e.get("ready"):
            return e
    return None


def session_path(page: str, pass_id: str) -> Path:
    safe = f"{page}.{pass_id}.json".replace("/", "_")
    return WS_DIR / "sessions" / safe


def load_session(page: str, pass_id: str) -> dict | None:
    p = session_path(page, pass_id)
    if p.is_file():
        return load_json(p)
    return None


def save_session(state: dict) -> None:
    save_json(session_path(state["page"], state["pass"]), state)


def hand_back_field_names(folder: Path) -> list[str]:
    tpl = folder / "RETURN-TEMPLATE.md"
    if not tpl.is_file():
        return ["RETURN-TEMPLATE.md missing"]
    names: list[str] = []
    for line in tpl.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if ":" in line:
            names.append(line.split(":", 1)[0].strip())
    return names or ["(no fields parsed from RETURN-TEMPLATE.md)"]


def print_hand(meta: dict, folder: Path, hand: str = "full pack") -> None:
    say(f"Pack ready. Page {meta['page']} \"{meta.get('title', '')}\" · pass {meta['pass']} · hand: {hand}")
    say(f"Goal: {meta.get('goal', '')}")
    say(f"Done when: {meta.get('done_when', '')}")
    say(f"May touch: {meta.get('may_touch', '')} · Must not: {meta.get('must_not', '')}")
    say(f"Stop if: {meta.get('stop_if', '')}")
    for i, job in enumerate(meta.get("jobs", []), 1):
        say(f"Job {i} of {len(meta['jobs'])} {job['id']}: {job['text']}")
    say("Links:")
    for link in meta.get("links", []):
        say(f"  {link['path']} — {link.get('why', '')}")
    say("Hand-back fields (RETURN-TEMPLATE.md):")
    for name in hand_back_field_names(folder):
        say(f"  {name}")
    say("Commands: help · show pack · show links · show job · answers · stop")


def print_resume_frame(meta: dict, folder: Path, state: dict) -> None:
    jobs = meta.get("jobs", [])
    idx = state.get("job_index", 0)
    answered = list(state.get("answers", {}).keys())
    say(f"Resume · page {meta['page']} · pass {meta['pass']}")
    say(f"Goal: {meta.get('goal', '')}")
    if answered:
        say(f"Jobs already answered: {', '.join(answered)}")
    else:
        say("Jobs already answered: (none)")
    if idx < len(jobs):
        job = jobs[idx]
        say(f"Next job: {job['id']} — {job['text']}")
    else:
        say("Next: file return")
    say("Hand-back fields (RETURN-TEMPLATE.md):")
    for name in hand_back_field_names(folder):
        say(f"  {name}")
    say("Commands: help · show pack · show links · show job · answers · stop")


def refusal_form(kind: str) -> str:
    forms = {
        "status": "one of: done, partly-done, need, blocked, declined",
        "yesno": "yes or no",
        "why": "any words, not empty",
    }
    return forms.get(kind, "see answers")


def run_commands(state: dict, folder: Path, meta: dict, line: str) -> bool:
    """Returns False to exit loop (stop filed)."""
    low = line.strip().lower()
    if low == "help":
        say("Commands: help, show pack, show links, show job, answers, stop")
        say("Answer job prompts when asked. Why comes first.")
        return True
    if low == "answers":
        say("Status: done | partly-done | need | blocked | declined")
        say("Why: plain words before each job status.")
        return True
    if low == "show pack":
        say((folder / "PROMPT.md").read_text(encoding="utf-8"))
        return True
    if low == "show links":
        for link in meta.get("links", []):
            rel = link["path"].split(f"{meta['page']}/{meta['pass']}/")[-1]
            say(f"--- {rel} ---")
            say((folder / rel).read_text(encoding="utf-8"))
        return True
    if low == "show job":
        j = state.get("job_index", 0)
        jobs = meta.get("jobs", [])
        if j < len(jobs):
            job = jobs[j]
            say(f"{job['id']}: {job['text']}")
        else:
            say("All jobs walked.")
        return True
    if low == "stop":
        state["stopped"] = True
        save_session(state)
        say("Stopped. Session saved. Run ws again to resume.")
        return False
    err("Unknown command. Valid: help, show pack, show links, show job, answers, stop.")
    return True


def command_gate(state: dict, folder: Path, meta: dict) -> bool:
    """Between jobs: command line, or Enter to walk the next job. False = stop filed."""
    jobs = meta.get("jobs", [])
    idx = state.get("job_index", 0)
    if idx >= len(jobs):
        return True
    job = jobs[idx]
    say(
        f"Job {idx + 1} of {len(jobs)} ({job['id']}). "
        "Command (help, stop, show job, …) or Enter to continue:"
    )
    while True:
        line = input("> ").strip()
        if not line:
            return True
        if run_commands(state, folder, meta, line):
            if idx != state.get("job_index", 0):
                return True
            continue
        return False


def file_return(state: dict, meta: dict, identity: dict) -> Path:
    out_dir = WS_DIR / "outbox"
    out_dir.mkdir(parents=True, exist_ok=True)
    name = f"{meta['page']}.{meta['pass']}.return.md"
    path = out_dir / name
    lines = [
        f"# Return {meta['page']}.{meta['pass']}",
        f"pack: {meta.get('pack_hash', '')}",
        f"worker: {identity['worker']}",
        f"filed_at: {datetime.now(timezone.utc).isoformat()}",
        "",
    ]
    for jid, ans in state.get("answers", {}).items():
        lines.append(f"{jid}: {ans['status']} — {ans.get('did', '')}")
        lines.append(f"  why: {ans.get('why', '')}")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    stub = {
        "page": meta["page"],
        "pass": meta["pass"],
        "branch": meta.get("branch", ""),
        "return_file": str(path.resolve()),
        "commit": "local-demo-not-pushed",
        "note": "Compute push outside ws loop (t400u). Matthew is not a gear.",
    }
    save_json(out_dir / "PUSH-STUB.json", stub)
    say(f"Return filed: {path}")
    say("PUSH-STUB.json written. Compute delivers when ready.")
    return path


def resume_or_start(meta: dict, folder: Path, identity: dict) -> None:
    state = load_session(meta["page"], meta["pass"])
    if state and state.get("stopped") and not state.get("completed"):
        state["stopped"] = False
        save_session(state)
        print_resume_frame(meta, folder, state)
    elif state and not state.get("completed") and state.get("answers"):
        print_resume_frame(meta, folder, state)
    else:
        state = {
            "page": meta["page"],
            "pass": meta["pass"],
            "job_index": 0,
            "answers": {},
            "stopped": False,
            "completed": False,
        }
        print_hand(meta, folder)
    while True:
        if state.get("completed"):
            file_return(state, meta, identity)
            break
        if state.get("job_index", 0) < len(meta.get("jobs", [])):
            job = meta["jobs"][state["job_index"]]
            if job["id"] in state.get("answers", {}):
                state["job_index"] += 1
                continue
            if not command_gate(state, folder, meta):
                return
            if state["job_index"] >= len(meta.get("jobs", [])):
                continue
            job = meta["jobs"][state["job_index"]]
            if job["id"] in state.get("answers", {}):
                continue
            say(f"Job {state['job_index'] + 1} — why are you taking this job?")
            why = input("> ").strip()
            if not why:
                err(refusal_form("why"))
                continue
            say(f"{job['id']} status? ({refusal_form('status')})")
            status = input("> ").strip().lower()
            if status not in {"done", "partly-done", "need", "blocked", "declined"}:
                err(refusal_form("status"))
                continue
            say("What did you do? (short)")
            did = input("> ").strip()
            state.setdefault("answers", {})[job["id"]] = {
                "why": why,
                "status": status,
                "did": did,
            }
            state["job_index"] = state.get("job_index", 0) + 1
            save_session(state)
            continue
        state["completed"] = True
        save_session(state)


def main() -> None:
    WS_DIR.mkdir(exist_ok=True)
    argv = sys.argv[1:]
    if len(argv) >= 3 and argv[0:2] == ["sign-in", "as"]:
        identity = manual_sign_in(argv[2:])
    else:
        cfg = load_config()
        identity = sign_in(cfg)
        cfg = load_config()

    cfg = load_config()
    packs_root = resolve_packs_root(cfg)
    if not packs_root.is_dir():
        sys.exit(f"{PREFIX} packs path missing: {packs_root}")

    view = rebuild_folder_view(packs_root)
    ready = pick_ready_pack(view)
    if not ready:
        say("No ready pack. folder-view lists withheld packs.")
        for e in view.get("entries", []):
            if not e.get("ready"):
                say(
                    f"  {e['page']} {e['pass']}: {e.get('withhold_reason', 'not ready')} "
                    f"(expected {e.get('pack_hash_expected','')[:12]}… "
                    f"observed {e.get('pack_hash_observed','')[:12]}…)"
                )
        sys.exit(1)

    folder = packs_root / ready["path"]
    meta = load_json(folder / "pack.meta.json")
    resume_or_start(meta, folder, identity)


if __name__ == "__main__":
    main()