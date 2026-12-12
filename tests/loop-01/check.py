#!/usr/bin/env python3
"""Template grammar tg-0.1 checker. Design tool for workstation — not locks/hardening."""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

GRAMMAR = "tg-0.1"
DATATYPES = {"Title", "Words", "Address", "Checklist", "Grant", "Link", "Status"}
WORK_ID = re.compile(r"^w\d{2}$")
# D17 / Axioms.md: cite by number. Dot orders; comma splits; only 3 takes M|P|C.
AXIOM_NUM = re.compile(
    r"^3[MPC]{1,3}$|^[1-9](?:\.[1-9])*(?:,(?:3[MPC]{1,3}|[1-9](?:\.[1-9])*))*$"
)
FORBIDDEN_RETURN_KEYS = {"why_summary", "worker_why"}
REQUEST_KINDS = {"need", "gap", "blocked", "face"}


def load_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def err(errors: list[str], msg: str) -> None:
    errors.append(msg)


def check_axiom_ref(errors: list[str], where: str, ref: str) -> None:
    """Axiom is optional (D162). When present, must be axiom-number form (D17)."""
    if not ref:
        return
    if not AXIOM_NUM.match(ref):
        err(
            errors,
            f"{where}: axiom must be axiom-number form (D17/D162), not file:line; got {ref!r}",
        )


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
            if lw:
                check_axiom_ref(errors, f"pack {fid} lead_why", str(lw.get("axiom", "")))
        dt = field.get("datatype")
        if dt and dt not in DATATYPES:
            err(errors, f"pack {fid}: unknown datatype {dt}")
    if not work_ids:
        err(errors, "pack: no wNN work items")
    return work_ids


def check_why_object(errors: list[str], where: str, why: dict | None, *, required: bool) -> None:
    if not why:
        if required:
            err(errors, f"{where}: (why) object required on a request")
        return
    if not str(why.get("reasoning", "")).strip():
        err(errors, f"{where}: reasoning required")
    check_axiom_ref(errors, where, str(why.get("axiom", "")))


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
        reqs = body.get("requests") or []
        if reqs and not isinstance(reqs, list):
            err(errors, f"return {iid}: requests must be a list")
            continue
        for req in reqs:
            if not isinstance(req, dict):
                err(errors, f"return {iid}: request must be object")
                continue
            kind = req.get("kind")
            if kind not in REQUEST_KINDS:
                err(errors, f"return {iid}: request kind must be need|gap|blocked|face")
            if kind == "gap":
                # D164: known gap outside frame; optional stage note
                if not str(req.get("gap", "")).strip():
                    err(errors, f"return {iid}: gap text required for kind=gap")
            if kind == "face":
                # D169: ask for a face (usually 01); does not create a new faced page
                face = str(req.get("face", "")).strip()
                if not face:
                    err(errors, f"return {iid}: face id required for kind=face (e.g. 01)")
            check_why_object(errors, f"return {iid} request", req.get("why"), required=True)
        # §2c / t894u report rules
        report = body.get("report")
        has_blocked = any(
            isinstance(r, dict) and r.get("kind") == "blocked" for r in (reqs or [])
        )
        if report is not None:
            if not isinstance(report, dict):
                err(errors, f"return {iid}: report must be object")
            else:
                if not has_blocked:
                    err(
                        errors,
                        f"return {iid}: report requires a blocked request (t894u / §2c)",
                    )
                attempted = str(report.get("attempted", "")).strip()
                verdict = str(report.get("verdict", "")).strip()
                rbody = str(report.get("body", "")).strip()
                if attempted not in ("yes", "no", "partial"):
                    err(
                        errors,
                        f"return {iid}: report.attempted must be yes|no|partial",
                    )
                if verdict not in ("blocked", "bad_task", "incomplete"):
                    err(
                        errors,
                        f"return {iid}: report.verdict must be blocked|bad_task|incomplete",
                    )
                if not rbody:
                    err(errors, f"return {iid}: report.body required")
                if report.get("axiom"):
                    err(errors, f"return {iid}: report must not carry axiom")
        elif has_blocked:
            err(
                errors,
                f"return {iid}: blocked request requires report (attempted/verdict/body)",
            )
        if not reqs and report is not None:
            err(errors, f"return {iid}: report forbidden on success (D163)")
        for ins in body.get("insights") or []:
            if ins.get("kind") not in ("reason", "issue"):
                err(errors, f"return {iid}: insight kind must be reason|issue")
            if ins.get("kind") in ("reason", "issue") and ins.get("axiom"):
                err(errors, f"return {iid}: reason/issue must not carry axiom (D165)")
            if not str(ins.get("text", "")).strip():
                err(errors, f"return {iid}: insight text required")
    for wid in pack_work_ids:
        if wid not in items:
            err(errors, f"return: missing item {wid} (field-level flag)")
        elif not str(items[wid].get("response", "")).strip():
            err(errors, f"return {wid}: empty response")


def run_selftest(root: Path) -> int:
    pong = root / "examples" / "pong"
    pack_path = pong / "pack.tg.json"
    pack_data = load_json(pack_path)
    failed = 0
    pe: list[str] = []
    ids = check_pack(pack_data, pe)
    if pe:
        print("FAIL pack:", pe)
        failed += 1
    else:
        print("OK pack", pack_path.name)

    cases = [
        ("return-success.tg.json", True),
        ("return-need.tg.json", True),
        ("return-gap.tg.json", True),
        ("return-face.tg.json", True),
        ("return-blocked-report.tg.json", True),
        ("return-bad-task-report.tg.json", True),
        ("return-bad-why-slot.tg.json", False),
        ("return-missing-w02.tg.json", False),
    ]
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
