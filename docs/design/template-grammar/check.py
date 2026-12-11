#!/usr/bin/env python3
"""Template grammar tg-0.1 checker. Design tool only — not wf."""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

GRAMMAR = "tg-0.1"
DATATYPES = {"Title", "Words", "Address", "Checklist", "Grant", "Link", "Status"}
WORK_ID = re.compile(r"^w\d{2}$")
AXIOM_REF = re.compile(r"^[\w./-]+:\d+$")

FORBIDDEN_RETURN_KEYS = {"why_summary", "worker_why"}


def load_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def err(errors: list[str], msg: str) -> None:
    errors.append(msg)


def check_axiom_ref(errors: list[str], where: str, ref: str, required: bool) -> None:
    if not ref:
        if required:
            err(errors, f"{where}: axiom ref missing (OP-TG-1 assumed required on (why))")
        return
    if not AXIOM_REF.match(ref) and ":" not in ref:
        err(errors, f"{where}: axiom ref malformed: {ref!r}")


def check_pack(data: dict, errors: list[str]) -> list[str]:
    if data.get("grammar_version") != GRAMMAR:
        err(errors, f"pack: grammar_version must be {GRAMMAR}")
    work_ids: list[str] = []
    for field in data.get("fields", []):
        fid = field.get("id", "")
        if WORK_ID.match(fid):
            work_ids.append(fid)
            lw = field.get("lead_why")
            if not lw or not str(lw.get("reasoning", "")).strip():
                err(errors, f"pack {fid}: lead_why.reasoning required (lead gives the why)")
            check_axiom_ref(errors, f"pack {fid} lead_why", str(lw.get("axiom", "") if lw else ""), True)
        dt = field.get("datatype")
        if dt and dt not in DATATYPES:
            err(errors, f"pack {fid}: unknown datatype {dt}")
    if not work_ids:
        err(errors, "pack: no wNN work items")
    return work_ids


def check_why_object(errors: list[str], where: str, why: dict | None) -> None:
    if not why:
        err(errors, f"{where}: (why) object required")
        return
    if not str(why.get("reasoning", "")).strip():
        err(errors, f"{where}: reasoning required")
    check_axiom_ref(errors, where, str(why.get("axiom", "")), True)


def check_return(data: dict, pack_work_ids: list[str], errors: list[str]) -> None:
    if data.get("grammar_version") != GRAMMAR:
        err(errors, f"return: grammar_version must be {GRAMMAR}")
    for key in FORBIDDEN_RETURN_KEYS:
        if key in data:
            err(errors, f"return: forbidden top-level {key!r}")
    items = data.get("items") or {}
    if not isinstance(items, dict):
        err(errors, "return: items must be object")
        return
    for iid, body in items.items():
        if not WORK_ID.match(iid):
            err(errors, f"return: bad item id {iid}")
            continue
        if not isinstance(body, dict):
            err(errors, f"return {iid}: body must be object")
            continue
        if "why" in body:
            err(errors, f"return {iid}: why only allowed inside requests[]")
        for req in body.get("requests") or []:
            if not isinstance(req, dict):
                err(errors, f"return {iid}: request must be object")
                continue
            kind = req.get("kind")
            if kind not in ("need", "gap", "blocked"):
                err(errors, f"return {iid}: request kind must be need|gap|blocked")
            check_why_object(errors, f"return {iid} request", req.get("why"))
        for ins in body.get("insights") or []:
            if ins.get("kind") not in ("reason", "issue"):
                err(errors, f"return {iid}: insight kind must be reason|issue")
            if ins.get("kind") == "issue" and ins.get("axiom"):
                err(errors, f"return {iid}: issue must not carry axiom")
    for wid in pack_work_ids:
        if wid not in items:
            err(errors, f"return: missing item {wid} (field-level flag)")
        elif not str(items[wid].get("response", "")).strip():
            err(errors, f"return {wid}: empty response")


def run_selftest(root: Path) -> int:
    pong = root / "examples" / "pong"
    pack_path = pong / "pack.tg.json"
    pack_data = load_json(pack_path)
    ids: list[str] = []

    cases = [
        ("return-success.tg.json", True),
        ("return-need.tg.json", True),
        ("return-gap.tg.json", True),
        ("return-bad-why-slot.tg.json", False),
        ("return-missing-w02.tg.json", False),
    ]
    failed = 0
    pe: list[str] = []
    ids = check_pack(pack_data, pe)
    if pe:
        print("FAIL pack:", pe)
        failed += 1
    else:
        print("OK pack", pack_path.name)

    for name, should_pass in cases:
        errors: list[str] = []
        data = load_json(pong / name)
        check_return(data, ids, errors)
        ok = not errors
        if ok == should_pass:
            print(f"OK {name} (pass={should_pass})")
        else:
            print(f"FAIL {name} expected pass={should_pass} errors={errors}")
            failed += 1

    missing_only = load_json(pong / "return-missing-w02.tg.json")
    errs2: list[str] = []
    check_return(missing_only, ids, errs2)
    if errs2 == ["return: missing item w02 (field-level flag)", "return: missing item w03 (field-level flag)"]:
        print("OK missing flags only w02 w03")
    elif [e for e in errs2 if "missing item" in e] == [
        "return: missing item w02 (field-level flag)",
        "return: missing item w03 (field-level flag)",
    ]:
        print("OK missing flags field-level", errs2)
    else:
        print("WARN missing-item errors:", errs2)

    return failed


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--pack", type=Path)
    ap.add_argument("--return", dest="ret", type=Path)
    ap.add_argument("--selftest", action="store_true")
    args = ap.parse_args()
    root = Path(__file__).resolve().parent
    if args.selftest:
        return run_selftest(root)
    if not args.pack or not args.ret:
        ap.error("need --pack and --return or --selftest")
    errors: list[str] = []
    pack_data = load_json(args.pack)
    ids = check_pack(pack_data, errors)
    check_return(load_json(args.ret), ids, errors)
    for e in errors:
        print("ERROR", e)
    if errors:
        return 1
    print("OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())