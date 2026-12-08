#!/usr/bin/env python3
"""Phase C Loop 3: rewrite every pack draft to issue-ready form. Not a wf page."""
from pathlib import Path

ROOT = Path(__file__).resolve().parent / "packs"

COMMON_MUST = (
    "paths outside may-touch; punch-clock (0427) files; Codex-2 D152 relabel rewrite; "
    "v17 edits; pin move; force-push packs"
)
PACK_MISTAKES = (
    "If a sealed pack field is wrong: ask 'Does this stop work item N?' "
    "No → pack-typo note (blocking=no) and continue. "
    "Yes → mark that item not done; request a new pass. No wf re-pack (D157)."
)
CHECKS_RULE = (
    "each cargo line uses --exact; checker fails the pass if output shows "
    "`running 0 tests` / `0 passed` (DESIGN §8). Join with && (never ;): every command must pass."
)


def exact_check(test_bin: str, name: str) -> str:
    """One named cargo test that fails on missing / 0-passed (never bare cargo test)."""
    return (
        "bash -lc '"
        f"o=$(cargo test --test {test_bin} {name} -- --exact 2>&1); "
        'echo "$o"; echo "$o" | grep -qE "test result: ok\\. [1-9][0-9]* passed"'
        "'"
    )


def join_checks(*parts: str) -> str:
    """Join check commands with && so an early zero-run fails the whole field."""
    return " && ".join(parts)


def pack(
    *,
    page,
    pass_nn,
    title,
    predecessor,
    may_touch,
    outcome,
    overview,
    builder,
    checker,
    jobs,
    checks,
    done_when,
    stop_if,
    tier,
    tier_why,
    tests,
    changes,
    design,
    must_extra="",
    smoke="none — full suite named in checks covers it",
):
    lines = [
        "# DRAFT PACK ONLY — not issued. Not a wf pack.",
        "# ISSUE-READY (Phase C Loop 3). NEW PACK TEMPLATE (PAGE-0448 / DESIGN.md §6).",
        "",
        f"page: {page}",
        f"pass: {pass_nn}",
        f"title: {title}",
        "prime: Prima",
        f"predecessor: {predecessor}",
        "repo: work",
        "start: (set at pack — tip SHA of builder branch base)",
        "branch: (set at pack — real builder branch name; never pass/...)",
        f"return file: .workshop/returns/{page}.{pass_nn}.md",
        f"may-touch: {may_touch}",
        f"must not: {COMMON_MUST}" + (f"; {must_extra}" if must_extra else ""),
        "axioms: 1.7.8.9",
        f"outcome: {outcome}",
        f"overview: {overview}",
        f"builder: {builder}",
        f"checker: {checker}",
        "close: Prime only (D141; D156) — Prima closes; builder never closes",
        "jobs:",
    ]
    lines.extend(jobs)
    # Refuse bare cargo test lines — callers must pass join_checks(exact_check(...), ...)
    if "cargo test" in checks and "grep -qE" not in checks:
        raise SystemExit(f"refuse bare cargo test in checks for {page}.{pass_nn}")
    if "; bash -lc" in checks:
        raise SystemExit(f"refuse ; joins in checks for {page}.{pass_nn} — use &&")
    lines.append(f"checks: {checks}")
    lines.append(f"checks-rule: {CHECKS_RULE}")
    lines.append("done-when:")
    for i, d in enumerate(done_when, 1):
        lines.append(f"{i}. {d}")
    lines += [
        f"stop if: {stop_if}",
        "pins: (set at pack — faces 04/06/05)",
        "sources: (set at pack)",
        "pack hash: (set at pack)",
        "wf pin used: (set at pack — must equal live workflow pin at issue; today 1034432b until Matthew moves it)",
        "issue: (empty until issue)",
        "templates: 5",
        f"check-tier: {tier}",
        f"check-tier-why: {tier_why}",
        f"smoke: {smoke}",
        f"pack-mistakes: {PACK_MISTAKES}",
        "named-tests:",
    ]
    for t in tests:
        lines.append(f"- {t}")
    lines += [
        f"changes: {changes}",
        f"design-sections: {design}",
        "",
        "Model: Cursor (sub-prime)",
        "",
    ]
    return "\n".join(lines)


def main():
    items = []

    items.append(
        (
            "0447-05.01-PACK-DRAFT.md",
            pack(
                page="90.50.10.0447",
                pass_nn="05.01",
                title="wf-close-publish-enforce",
                predecessor="none (first code pass on rewrite track)",
                may_touch=(
                    "src/cmd.rs, src/lib.rs, tests/wf.rs, tests/page_pack_delegate.rs "
                    "(extend or add tests/page_close_prime.rs)"
                ),
                outcome=(
                    "Close requires Prime. Publish-pack requires Prime "
                    "(set half lands in 05.05). After return/check-fail, tail stays review and the claim name remains."
                ),
                overview=(
                    "C01 C02-base C18. DESIGN §4.2 close/publish, §3 failed-check. "
                    "Pin today: close cmd.rs:1130–1157 (no must_be; role tool at :1155); "
                    "publish cmd.rs:857–873; refuse delegate lib.rs:218–220; HELP close lib.rs:36 omits prime. "
                    "Do not reopen Working (D144). Leave board.rs labels to Codex-2."
                ),
                builder="Local Grok (named at issue)",
                checker="Codex-2 (other view; not the builder)",
                jobs=[
                    "w01: Add must_be(prime) to close; keep signoff-before-close; log role prime (not tool).",
                    "w02: Add Prime must_be (or equivalent) on publish-pack path; keep pack-delegate refuse.",
                    "w03: Add/extend named-tests below.",
                    "w04: Prove failed check leaves tail=review and claim name still set; second fail still elevates (cmd.rs:1065–1066).",
                ],
                checks=join_checks(
                    exact_check("wf", "close_refuses_non_prime"),
                    exact_check("wf", "prime_close_after_signoff_ok"),
                    exact_check("wf", "publish_pack_refuses_non_prime"),
                    exact_check("wf", "publish_pack_prime_ok"),
                    exact_check("wf", "failed_check_leaves_claim_name"),
                    exact_check("wf", "second_failed_check_elevates"),
                    exact_check("wf", "builder_cannot_check_own_work"),
                ),
                done_when=[
                    "Non-Prime close after signoff is refused with a clear reason.",
                    "Prime close after signoff still writes the close record.",
                    "Non-Prime publish-pack is refused; Prime publish-pack still works.",
                    "After fail: tail is review; claim name still present; second fail elevates.",
                    "Checker (Codex-2) ≠ builder accepts.",
                    "Prime closes.",
                ],
                stop_if=(
                    "would reopen Working after fail (D144); would edit board.rs labels; "
                    "would touch 0427; would implement set-publish here (that is 05.05)"
                ),
                tier="full",
                tier_why="Touches src/cmd.rs and src/lib.rs close/publish gates — not small work (D159).",
                tests=[
                    "close_refuses_non_prime — stranger after signoff cannot close (DESIGN §4.2 / D141).",
                    "prime_close_after_signoff_ok — Prima close still writes record (DESIGN §5 step 11).",
                    "publish_pack_refuses_non_prime — stranger publish refused (DESIGN §4.2 / FC3).",
                    "publish_pack_prime_ok — Prima publish still works on packs branch.",
                    "failed_check_leaves_claim_name — claim name remains after fail; tail=review (DESIGN §3 / C18).",
                    "second_failed_check_elevates — elevate entry appears (cmd.rs:1065–1066).",
                    "builder_cannot_check_own_work — regression kept (DESIGN §2).",
                ],
                changes="C01, C02 (Prime half), C18",
                design="§2 roles, §3 states, §4.2 close/publish/check, §5 steps 10–11, §11 logs",
            ),
        )
    )

    items.append(
        (
            "0447-05.02-PACK-DRAFT.md",
            pack(
                page="90.50.10.0447",
                pass_nn="05.02",
                title="wf-return-file-exempt-at-pack",
                predecessor="0447-05.01",
                may_touch="src/cmd.rs, tests/wf.rs (extend may_touch_outside_grant_is_refused neighbours)",
                outcome=(
                    "At pack, the official return_file path is treated in-scope without listing it in may-touch "
                    "or widening the page grant. Other paths still checked against grant."
                ),
                overview=(
                    "C03 F1. DESIGN §6 may-touch rule. Today pack checks every may-touch path at cmd.rs:405; "
                    "return already exempts return file at return filter cmd.rs:742. "
                    "Mirror that exemption at pack for the pack's own return_file only."
                ),
                builder="Local Grok (named at issue)",
                checker="Codex-2 (other view; not the builder)",
                jobs=[
                    "w01: At pack, treat pack return_file as in-scope even if not in page grant / may-touch list.",
                    "w02: Keep refusing other out-of-grant may-touch paths.",
                    "w03: Add named-tests; do not silently widen grant.",
                ],
                checks=join_checks(
                    exact_check("wf", "pack_return_file_listed_outside_grant_ok"),
                    exact_check("wf", "may_touch_outside_grant_is_refused"),
                    exact_check("wf", "return_file_still_exempt_at_return"),
                ),
                done_when=[
                    "Pack succeeds when may-touch omits the official return_file path.",
                    "Pack still refuses a foreign out-of-grant path in may-touch.",
                    "Return-time exempt at cmd.rs:742 still works (regression).",
                    "Checker (Codex-2) ≠ builder accepts.",
                    "Prime closes.",
                ],
                stop_if="would widen grant silently; would skip all may-touch checks; would exempt arbitrary paths",
                tier="full",
                tier_why="Touches pack grant logic in src/cmd.rs — full suite required (D159).",
                tests=[
                    "pack_return_file_exempt_from_grant — pack ok without return_file in may-touch (DESIGN §6 / F1).",
                    "may_touch_outside_grant_is_refused — foreign path still refused (regression DESIGN §4.2 pack).",
                    "return_file_still_exempt_at_return — builder return with only return file outside grant ok (cmd.rs:742).",
                ],
                changes="C03",
                design="§4.2 pack/return, §6 pack template may-touch",
            ),
        )
    )

    items.append(
        (
            "0447-05.03-PACK-DRAFT.md",
            pack(
                page="90.50.10.0447",
                pass_nn="05.03",
                title="wf-done-when-from-pack",
                predecessor="0447-05.02",
                may_touch="src/cmd.rs, src/page.rs, src/render.rs, templates/pack.txt, tests/wf.rs, tests/page_why_first.rs",
                outcome="Printed done-when comes from the pack done-when field, not face 01 scrape.",
                overview=(
                    "C04 F2. DESIGN §6 done-when. Today cmd.rs:425 calls done_when_lines(&f01.text). "
                    "New: draft/pack field is the print source; face 01 is not. "
                    "Warning if pack field empty. Sealed done-when does not change when face 01 is rewritten."
                ),
                builder="Local Grok (named at issue)",
                checker="Codex-2 (other view; not the builder)",
                jobs=[
                    "w01: Read done-when from draft/pack fields into pack print.",
                    "w02: Stop using face 01 as the print source (keep face 01 for other pins).",
                    "w03: Do not require face 01 rewrite to change done-when before pack.",
                    "w04: Add named-tests including sealed stability after face rewrite.",
                ],
                checks=join_checks(
                    exact_check("wf", "pack_done_when_from_pack_field"),
                    exact_check("wf", "sealed_done_when_ignores_later_face01"),
                ),
                done_when=[
                    "Pack print shows the pack-field done-when text.",
                    "Face 01 change after pack does not rewrite sealed done-when.",
                    "Empty pack done-when warns (or refuses — pick refuse if both empty).",
                    "Checker (Codex-2) ≠ builder accepts.",
                    "Prime closes.",
                ],
                stop_if="would keep face 01 as sole print source; would rewrite sealed pack text after pack",
                tier="full",
                tier_why="Touches pack fill and templates — full render/cmd suite (D159).",
                tests=[
                    "pack_done_when_from_pack_field — print matches pack field, not face 01 (DESIGN §6 / F2).",
                    "sealed_done_when_ignores_later_face01 — face rewrite after pack leaves sealed text (DESIGN §6).",
                    "empty_done_when_warns_or_refuses — clear signal when field missing.",
                ],
                changes="C04",
                design="§6 pack template done-when, §11 logs",
            ),
        )
    )

    items.append(
        (
            "0447-05.04-PACK-DRAFT.md",
            pack(
                page="90.50.10.0447",
                pass_nn="05.04",
                title="wf-issue-and-claim-gate",
                predecessor="0447-05.03",
                may_touch="src/cmd.rs, src/page.rs, src/status.rs, src/lib.rs, tests/wf.rs (add tests/page_issue.rs)",
                outcome=(
                    "issue log kind + command exist (log only). Claim refused until matching issue. "
                    "status next: pack-not-issued→issue; issued→claim. publish-pack stays a separate act."
                ),
                overview=(
                    "C05 C06 C07. DESIGN §3 states, §4.3 issue, §5 steps 4–8, §10 board/next. "
                    "Today: no issue in KINDS page.rs:203–204; claim at pack cmd.rs:470–482; "
                    "pass_next pack→claim status.rs:33; board Ready→claim board.rs:27. "
                    "Do not edit board.rs labels until D152 tip merges (status.rs only for next text)."
                ),
                builder="Local Grok (named at issue)",
                checker="Codex-2 (other view; not the builder)",
                jobs=[
                    "w01: Add issue to KINDS; implement wf issue <page> <NN> appending pack_hash/prompt hashes/branch/by/set.",
                    "w02: issue does not run publish-pack (FC8).",
                    "w03: claim refuses until matching issue entry for that pass.",
                    "w04: status.rs pass_next: pack not issued → issue; issued → claim; draft → pack.",
                    "w05: Tests listed below; withdraw still works on unissued pack.",
                    "w06: Do not edit board.rs labels in this pass (Codex-2 D152 neighbour).",
                ],
                checks=join_checks(
                    exact_check("wf", "claim_refuses_before_issue"),
                    exact_check("wf", "claim_ok_after_issue"),
                    exact_check("wf", "status_next_pack_not_issued"),
                ),
                done_when=[
                    "issue appends a log entry and does not publish.",
                    "claim before issue is refused; claim after issue succeeds.",
                    "status next for packed-not-issued says issue; after issue says claim.",
                    "withdraw on unissued pack still works; later claim refused.",
                    "Checker (Codex-2) ≠ builder accepts.",
                    "Prime closes.",
                ],
                stop_if="would bundle publish into issue; would edit board.rs labels; would allow claim without issue",
                tier="full",
                tier_why="New log kind + claim gate + status next — core workflow (D159 full).",
                tests=[
                    "issue_appends_without_publish — issue entry present; packs branch untouched (DESIGN §4.3 / §11).",
                    "claim_refuses_before_issue — packed unissued claim refused (DESIGN §3 / §4.2 claim).",
                    "claim_ok_after_issue — after issue, builder claim works (DESIGN §5 step 8).",
                    "status_next_pack_not_issued — next string names issue (DESIGN §10).",
                    "status_next_issued — next string names claim (DESIGN §10).",
                    "withdraw_unissued_still_works — withdraw before claim ok (DESIGN §4.1 withdraw).",
                ],
                changes="C05, C06, C07",
                design="§3 states, §4.2 claim, §4.3 issue, §5, §10 board/next, §11 logs",
            ),
        )
    )

    items.append(
        (
            "0447-05.05-PACK-DRAFT.md",
            pack(
                page="90.50.10.0447",
                pass_nn="05.05",
                title="wf-page-set-grant",
                predecessor="0447-05.04",
                may_touch=(
                    "src/cmd.rs, src/page.rs, src/lib.rs, src/pack_delegate.rs, "
                    "tests/page_pack_delegate.rs, tests/page_issue.rs (add tests/page_set.rs)"
                ),
                outcome=(
                    "Band-door page-set works: assign-set, init-blank, sub-lead draft/pack/issue inside set; "
                    "publish-pack allowed for set pages (D156); close still Prime."
                ),
                overview=(
                    "C08 C09 C10 C02-set C31. DESIGN §2 sub-lead, §12 page-set. "
                    "D153 D156. Fail closed if door missing. Sub-lead never closes/signoffs. "
                    "When set sub-lead packs, log role delegate not fake prime (today cmd.rs:465)."
                ),
                builder="Local Grok (named at issue)",
                checker="Codex-2 (other view; not the builder)",
                jobs=[
                    "w01: page-set kind on band door; assign-set + revoke entry.",
                    "w02: init-blank for listed blanks only; from_set link; page.prime stays Prima.",
                    "w03: draft/pack/issue allowed for set sub-lead inside set; refused outside.",
                    "w04: publish-pack allowed for Prime or set sub-lead on set pages; refused outside / stranger.",
                    "w05: Log role delegate (not prime) when set sub-lead packs (C31).",
                    "w06: Add named-tests for each refuse/allow.",
                ],
                checks=join_checks(
                    exact_check("page_set", "assign_set_init_blank_inside_outside"),
                    exact_check("page_set", "publish_set_rules"),
                    exact_check("page_set", "close_still_prime"),
                ),
                done_when=[
                    "Outside-set draft/pack/issue by sub-lead is refused.",
                    "Inside-set draft/pack/issue by sub-lead succeeds.",
                    "init-blank only for listed blank; wrong blank refused.",
                    "publish-pack set rule matches D156; stranger refused.",
                    "close still Prime-only after set work.",
                    "Pack by sub-lead logs role delegate.",
                    "Checker (Codex-2) ≠ builder accepts.",
                    "Prime closes.",
                ],
                stop_if="would let sub-lead close or signoff; would publish outside set; would implement pyramid Q4 close",
                tier="full",
                tier_why="New page-set grant surface and publish rights — full integration tests (D159).",
                tests=[
                    "assign_set_and_revoke — door entry then revoke (DESIGN §12 / D153).",
                    "init_blank_listed_ok — listed blank becomes page; prime stays Prima (DESIGN §4.3 / §12).",
                    "init_blank_unlisted_refused — fail closed.",
                    "sublead_draft_outside_set_refused — (DESIGN §2 / §12).",
                    "sublead_draft_pack_issue_inside_ok — (DESIGN §2 / D156).",
                    "publish_pack_set_sublead_ok — set page only (DESIGN §4.2 publish / D156).",
                    "publish_pack_outside_set_refused — fail closed.",
                    "sublead_pack_logs_delegate_role — not fake prime (DESIGN §11 / C31).",
                    "close_still_prime_only — regression after set (DESIGN §2 / D141).",
                ],
                changes="C08, C09, C10, C02 (set half), C31",
                design="§2 roles, §4.2–4.3, §11 logs, §12 page-set",
            ),
        )
    )

    items.append(
        (
            "0447-05.06-PACK-DRAFT.md",
            pack(
                page="90.50.10.0447",
                pass_nn="05.06",
                title="wf-sublead-cannot-claim-or-check",
                predecessor="0447-05.05",
                may_touch="src/cmd.rs, src/lib.rs, tests/page_set.rs, tests/wf.rs",
                outcome="Set sub-lead who issued a pass may not claim it or check it. Other views still can.",
                overview=(
                    "C11. DESIGN §2 sub-lead may-not; §4.2 claim/check. "
                    "Today check only refuses claim holder (cmd.rs:1010). "
                    "New: also refuse the issuing sub-lead actor."
                ),
                builder="Local Grok (named at issue)",
                checker="Codex-2 (other view; not the builder; not the issuing sub-lead)",
                jobs=[
                    "w01: check refuses actor who drafted/packed/issued the pass as set sub-lead.",
                    "w02: claim refuses set sub-lead (even after issue).",
                    "w03: Other checker still ok; ordinary builder claim still ok.",
                ],
                checks=join_checks(
                    exact_check("page_set", "sublead_cannot_claim"),
                    exact_check("page_set", "sublead_cannot_check"),
                    exact_check("page_set", "other_checker_ok"),
                ),
                done_when=[
                    "Issuing sub-lead claim is refused.",
                    "Issuing sub-lead check is refused.",
                    "A different view can check; a non-sub-lead builder can claim.",
                    "Checker (Codex-2) ≠ builder accepts.",
                    "Prime closes.",
                ],
                stop_if="would let issuer check its own issued pass; would block all checks on set pages",
                tier="full",
                tier_why="Role refusal on claim/check — src gates, full tests (D159).",
                tests=[
                    "sublead_cannot_claim — set sub-lead claim refused (DESIGN §2 / §4.2).",
                    "sublead_cannot_check_own_issue — issuer check refused (DESIGN §2 / §4.2).",
                    "other_checker_still_ok — non-issuer check passes role gate.",
                    "ordinary_builder_claim_ok — non-sub-lead claim after issue still works.",
                ],
                changes="C11",
                design="§2 roles, §4.2 claim/check",
            ),
        )
    )

    items.append(
        (
            "0447-05.07-PACK-DRAFT.md",
            pack(
                page="90.50.10.0447",
                pass_nn="05.07",
                title="wf-issue-session-one-lock",
                predecessor="0447-05.06",
                may_touch="src/cmd.rs, src/page.rs, tests/wf.rs (add tests/page_issue_session.rs)",
                outcome=(
                    "One lockout --session issue covers notes+draft+pack+issue without mid release. "
                    "release --session issue ends it. Foreign workers refused. Idle rule kept."
                ),
                overview=(
                    "C16 D158. DESIGN §5 step 1/7, §9 lock. "
                    "Today lockout faces 01/04/05 cmd.rs:605–615; release cmd.rs:638–658; try_out :618–636. "
                    "Catch 64: note before step still required inside the session."
                ),
                builder="Local Grok (named at issue)",
                checker="Codex-2 (other view; not the builder)",
                jobs=[
                    "w01: Add --session issue to lockout; record session in log.",
                    "w02: Allow draft/pack/issue (+ needed face notes) under that session without mid release.",
                    "w03: release --session issue ends it; foreign worker refused; Locks do not expire today (no idle timeout on the pin); do not invent one (Q7).",
                    "w04: Tests: full sequence one session; mid-sequence foreign refuse; catch 64 note-before-step still required.",
                ],
                checks=join_checks(
                    exact_check("page_issue_session", "issue_session_full_sequence"),
                    exact_check("page_issue_session", "foreign_refused"),
                    exact_check("page_issue_session", "catch64_note_still_required"),
                ),
                done_when=[
                    "One session runs face note → draft → pack → issue without mid release.",
                    "Foreign worker is refused while session holds.",
                    "release --session issue clears the hold.",
                    "Catch 64 note-before-step still enforced.",
                    "Checker (Codex-2) ≠ builder accepts.",
                    "Prime closes.",
                ],
                stop_if="would remove catch 64; would allow second lockout; would invent a lock idle timeout the pin does not have",
                tier="full",
                tier_why="Lock semantics affect every issue sequence — full tests (D159).",
                tests=[
                    "issue_session_full_sequence — notes+draft+pack+issue under one lock (DESIGN §9 / D158).",
                    "issue_session_foreign_refused — other worker blocked (DESIGN §9).",
                    "issue_session_release_ends — release --session issue clears hold.",
                    "catch64_note_before_step_inside_session — note still required (DESIGN §5 / §9).",
                ],
                changes="C16",
                design="§5 pass loop, §9 lock (D158)",
            ),
        )
    )

    items.append(
        (
            "0447-05.08-PACK-DRAFT.md",
            pack(
                page="90.50.10.0447",
                pass_nn="05.08",
                title="wf-light-check-tier-small-work",
                predecessor="0447-05.07",
                may_touch="src/cmd.rs, src/page.rs, src/render.rs, templates/pack.txt, tests/wf.rs (add tests/page_check_tier.rs)",
                outcome=(
                    "Packs may name check-tier light for small work; wf refuses light when may-touch is not small; "
                    "checker may raise to full; never skip check."
                ),
                overview=(
                    "C22 D159. DESIGN §8 check tiers. "
                    "Small = docs-only OR one non-runtime file (Q6 default), no src/, no log-kind/grant/board/pin/template-law. "
                    "Light = other view reads return+diff+done-when, optional smoke, writes check entry. Default full. Never zero."
                ),
                builder="Local Grok (named at issue)",
                checker="Codex-2 (other view; not the builder)",
                jobs=[
                    "w01: Add check-tier field (full|light) to pack; default full.",
                    "w02: Refuse light if may-touch fails small rules.",
                    "w03: Checker may raise light→full; cannot lower mid-pass.",
                    "w04: Light path still records check by non-builder; never empty check.",
                    "w05: Add named-tests for refuse/raise/never-zero.",
                ],
                checks=join_checks(
                    exact_check("page_check_tier", "light_refused_on_src"),
                    exact_check("page_check_tier", "raise_to_full"),
                    exact_check("page_check_tier", "never_zero_check"),
                ),
                done_when=[
                    "Light refused when may-touch includes src/.",
                    "Light accepted for docs-only (or one allowed non-runtime file with why).",
                    "Checker can raise light→full; cannot lower.",
                    "Light path still writes a check entry by a non-builder.",
                    "Checker (Codex-2) ≠ builder accepts.",
                    "Prime closes.",
                ],
                stop_if="would allow zero check; would let anyone lower tier mid-pass; would treat src/ as small",
                tier="full",
                tier_why="Implements the tier gate itself in src/ — the meta-pass is full (D159).",
                tests=[
                    "light_refused_on_src_may_touch — pack/check refuses light with src/ (DESIGN §8).",
                    "light_ok_docs_only — docs-only may-touch + why accepted.",
                    "light_ok_one_non_runtime_file — Q6 default path with why (DESIGN §17 Q6).",
                    "checker_raise_light_to_full — raise works; lower refused (DESIGN §8).",
                    "never_zero_check — missing check entry fails close/signoff path (axiom 9).",
                ],
                changes="C22",
                design="§8 check tiers, §17 Q6",
            ),
        )
    )

    items.append(
        (
            "0448-05.01-PACK-DRAFT.md",
            pack(
                page="90.50.10.0448",
                pass_nn="05.01",
                title="wf-new-pack-print-fields",
                predecessor="0447 template work landed or stacked",
                may_touch="templates/pack.txt, templates/prompt.txt, src/render.rs, src/cmd.rs (pack fill only), tests/wf.rs, tests/page_why_first.rs",
                outcome=(
                    "Printed pack includes checker, close, pack done-when, wf pin used, issue, templates, "
                    "check-tier, pack-mistakes, smoke per PAGE-0448 / DESIGN §6."
                ),
                overview=(
                    "C12 C17. DESIGN §6. Keep dense overview/stop-if/may-touch. "
                    "No Prime packing recipe in builder overview (catch 39). Record wf pin SHA at pack."
                ),
                builder="Local Grok (named at issue)",
                checker="Codex-2 (other view; not the builder)",
                jobs=[
                    "w01: Extend templates/pack.txt and fill map for new fields.",
                    "w02: Record wf pin SHA used at pack.",
                    "w03: Render tests for new fields; pack_hash stability notes.",
                    "w04: Prompt omits Prime packing recipe (catch 39).",
                ],
                checks=join_checks(
                    exact_check("wf", "pack_print_includes_checker_close_tier"),
                    exact_check("wf", "pack_records_wf_pin"),
                ),
                done_when=[
                    "Print shows checker, close, done-when, wf pin, templates, check-tier, pack-mistakes, smoke.",
                    "wf pin SHA is recorded in pack entry.",
                    "Builder overview has no Prime packing recipe.",
                    "Checker (Codex-2) ≠ builder accepts.",
                    "Prime closes.",
                ],
                stop_if="would put Prime recipe in builder overview; would change pack_hash meaning silently",
                tier="full",
                tier_why="Touches templates and render — full print tests (D159).",
                tests=[
                    "pack_print_includes_new_fields — checker/close/tier/mistakes/smoke present (DESIGN §6).",
                    "pack_records_wf_pin — pin SHA in pack entry (DESIGN §6 / §14).",
                    "prompt_omits_prime_recipe — catch 39 (DESIGN §6).",
                ],
                changes="C12, C17",
                design="§6 pack template",
            ),
        )
    )

    items.append(
        (
            "0448-05.02-PACK-DRAFT.md",
            pack(
                page="90.50.10.0448",
                pass_nn="05.02",
                title="wf-templates5-default-and-override-decline",
                predecessor="0448-05.01",
                may_touch="src/cmd.rs, src/page.rs, src/why_first.rs, templates/v5/return.txt, templates/v5/prompt.txt, tests/page_why_first.rs",
                outcome=(
                    "New packs default templates:5. override-decline kind seated in KINDS. "
                    "Legacy template 4 still parses."
                ),
                overview=(
                    "C13 C14 Q3. DESIGN §4.3 override-decline, §7 return, §17 Q3. "
                    "Today pack_templates empty→4 (cmd.rs:371–384); override_decline unseated "
                    "(cmd.rs:1165–1174; not in KINDS page.rs:203–204)."
                ),
                builder="Local Grok (named at issue)",
                checker="Codex-2 (other view; not the builder)",
                jobs=[
                    "w01: Default pack_templates empty → 5; keep accepting 1–4 when named.",
                    "w02: Seat override-decline in KINDS; wire CLI to override_decline.",
                    "w03: Tests: default 5; legacy 4 return still ok; override-decline appends without rewriting decline.",
                ],
                checks=join_checks(
                    exact_check("page_why_first", "plain_draft_packs_as_5"),
                    exact_check("page_why_first", "override_decline_seated"),
                    exact_check("page_why_first", "v4_return_still_ok"),
                ),
                done_when=[
                    "Plain draft packs as templates 5.",
                    "Draft naming 4 still packs as 4; v4 return shape still accepted.",
                    "override-decline appends and is in KINDS; does not rewrite the decline line.",
                    "Checker (Codex-2) ≠ builder accepts.",
                    "Prime closes.",
                ],
                stop_if="would break old template-4 returns; would rewrite decline text in place",
                tier="full",
                tier_why="KINDS + template default + why-first — full suite (D159).",
                tests=[
                    "plain_draft_packs_as_5 — empty templates field → 5 (DESIGN §6 / §17 Q3).",
                    "draft_naming_4_still_packs_as_4 — legacy path (DESIGN §17 Q3).",
                    "v4_return_still_accepted — regression (tests/page_why_first.rs neighbours).",
                    "override_decline_seated_in_kinds — kind accepted (DESIGN §4.3).",
                    "override_decline_does_not_rewrite_job — decline line unchanged (DESIGN §4.3).",
                ],
                changes="C13, C14",
                design="§4.3 override-decline, §6 templates, §7 return, §17 Q3",
            ),
        )
    )

    items.append(
        (
            "0448-05.03-PACK-DRAFT.md",
            pack(
                page="90.50.10.0448",
                pass_nn="05.03",
                title="wf-builder-prompt-command",
                predecessor="0448-05.02",
                may_touch="src/cmd.rs, src/render.rs, src/lib.rs (HELP), templates/prompt.txt, templates/v5/prompt.txt, tests/wf.rs",
                outcome="wf builder-prompt prints the sealed prompt read-only from the packed pass.",
                overview=(
                    "C15. DESIGN §4.3 builder-prompt, §5 step 6. "
                    "Same turn as hand-off. Refuse missing kit/branch as required. Hash hooks for issue entry."
                ),
                builder="Local Grok (named at issue)",
                checker="Codex-2 (other view; not the builder)",
                jobs=[
                    "w01: Implement builder-prompt read-only command.",
                    "w02: Refuse missing kit/branch as required by current kit rules.",
                    "w03: Hash hooks usable by issue entry.",
                    "w04: Tests for print contents and refuse cases.",
                ],
                checks=join_checks(
                    exact_check("wf", "builder_prompt_prints_sealed"),
                    exact_check("wf", "builder_prompt_refuses_unpacked"),
                ),
                done_when=[
                    "Prompt shows real branch/start/may-touch/pack hash from sealed pack.",
                    "Unpacked / missing pass refused clearly.",
                    "Command writes no log entry (read-only).",
                    "Checker (Codex-2) ≠ builder accepts.",
                    "Prime closes.",
                ],
                stop_if="would mutate the pack; would invent branch/start; would skip hash hooks for issue",
                tier="full",
                tier_why="New command in src/cmd.rs — full tests (D159).",
                tests=[
                    "builder_prompt_prints_sealed — branch/start/may-touch/hash present (DESIGN §4.3 / §5).",
                    "builder_prompt_refuses_unpacked — clear refuse before pack.",
                    "builder_prompt_is_readonly — no new log kind/entry.",
                ],
                changes="C15",
                design="§4.3 builder-prompt, §5 step 6",
            ),
        )
    )

    items.append(
        (
            "0448-05.04-PACK-DRAFT.md",
            pack(
                page="90.50.10.0448",
                pass_nn="05.04",
                title="wf-pack-typo-fields-d157",
                predecessor="0448-05.03",
                may_touch=(
                    "templates/pack.txt, templates/prompt.txt, templates/v5/return.txt, "
                    "src/render.rs, src/why_first.rs (parse only if needed), tests/page_why_first.rs"
                ),
                outcome=(
                    "Pack prints pack-mistakes guidance. Return accepts pack-typo notes "
                    "(wNN | blocking=yes/no | note). No re-pack command."
                ),
                overview=(
                    "C34 D157. DESIGN §7 typo, §13. "
                    "Builder finds sealed mistake → blocking question. "
                    "Checker reads pack-typo notes; may fail a waved blocking typo."
                ),
                builder="Local Grok (named at issue)",
                checker="Codex-2 (other view; not the builder)",
                jobs=[
                    "w01: Add pack-mistakes guidance field to pack print.",
                    "w02: Add pack-typo lines to return template (wNN | blocking=yes/no | note).",
                    "w03: Builder prompt includes D157 rule.",
                    "w04: Tests: parse notes; sealed pack still immutable; no re-pack command.",
                ],
                checks=join_checks(
                    exact_check("page_why_first", "pack_typo_nonblocking_accepted"),
                    exact_check("page_why_first", "pack_typo_blocking_not_done"),
                    exact_check("page_why_first", "no_repack_command"),
                ),
                done_when=[
                    "Pack print includes pack-mistakes text.",
                    "Return with pack-typo blocking=no is accepted and job may stay done.",
                    "Return with pack-typo blocking=yes does not count that item done.",
                    "No wf re-pack command exists / is refused.",
                    "Checker (Codex-2) ≠ builder accepts.",
                    "Prime closes.",
                ],
                stop_if="would add wf re-pack; would rewrite sealed pack in place; would hide typos from checker",
                tier="full",
                tier_why="Touches return parse and templates — full why-first suite (D159).",
                tests=[
                    "pack_print_includes_pack_mistakes — field present (DESIGN §6 / §13).",
                    "pack_typo_nonblocking_accepted — blocking=no continues (DESIGN §7 / D157).",
                    "pack_typo_blocking_not_done — blocking=yes item not done (DESIGN §7).",
                    "no_repack_command — HELP/dispatch have no re-pack (DESIGN §13).",
                    "checker_sees_pack_typo_in_return — note visible to checker.",
                ],
                changes="C34",
                design="§6 pack-mistakes, §7 return typo, §13 typo handling",
            ),
        )
    )

    items.append(
        (
            "0445-05.01-PACK-DRAFT.md",
            pack(
                page="90.50.10.0445",
                pass_nn="05.01",
                title="wf-rewrite-rollout-checklist",
                predecessor="code passes 0447/0448 drafted",
                may_touch="docs/plan/cursor-wf-rewrite-0445-0449/ only",
                outcome="Written rollout/rollback checklist and pin-move gate; no pin moved.",
                overview=(
                    "C26 C27 D151. DESIGN §14 rollout. Try new wf before workflow moves. "
                    "Document Codex-2 rebase note for C07/C20. Ban issue on live Stage 1 until pin accepted."
                ),
                builder="Cursor (sub-prime) docs",
                checker="Gemini cold read (or Prima); not the builder",
                jobs=[
                    "w01: Write trial script steps (throwaway page only).",
                    "w02: Write rollback: keep or restore pin 1034432b with Director yes.",
                    "w03: List merge order with Codex-2 D152 relabel.",
                    "w04: State Matthew yes required for pin move.",
                    "w05: Ban issue on live Stage 1 pages until pin accepted; trial throwaway only.",
                    "w06: Merge order: D152 relabel → status next (C07) → board Ready text if still needed.",
                ],
                checks=(
                    "test -f docs/plan/cursor-wf-rewrite-0445-0449/ROLLOUT-CHECKLIST.md && "
                    'rg -nE "trial before|1034432b|throwaway|cannot load|issue" '
                    "docs/plan/cursor-wf-rewrite-0445-0449/ROLLOUT-CHECKLIST.md"
                ),
                done_when=[
                    "Checklist names trial on throwaway addresses before any pin move.",
                    "Rollback names pin 1034432b and Director yes.",
                    "In-flight neighbours (D152 / 0427) named and left alone.",
                    "No line instructs moving the workflow pin in this pass.",
                    "Checker accepts.",
                    "Prime closes.",
                ],
                stop_if="would move workflow pin; would edit pages/ or .workshop/; would issue on live Stage 1",
                tier="light",
                tier_why=(
                    "may-touch is docs/plan/cursor-wf-rewrite-0445-0449/ only; no src/, no template-law, "
                    "no log-kind/grant/board/pin edits (D159 small + DESIGN §8)."
                ),
                smoke="rg -n 'pin move|1034432b|throwaway' docs/plan/cursor-wf-rewrite-0445-0449/REPORT.md docs/plan/cursor-wf-rewrite-0445-0449/DESIGN.md",
                tests=[
                    "rollout_checklist_names_trial_before_pin — doc contains trial-before-move (DESIGN §14).",
                    "rollout_rollback_names_1034432b — rollback cites pin (DESIGN §14).",
                    "rollout_forbids_live_stage1_issue — ban stated (DESIGN §14).",
                    "rollout_leaves_codex2_alone — D152/0427 named out of scope (DESIGN §15).",
                ],
                changes="C26, C27",
                design="§14 rollout, §15 neighbours",
                must_extra="no src/ edits; no template edits",
            ),
        )
    )

    for name, body in items:
        path = ROOT / name
        path.write_text(body)
        print("wrote", path.name, "lines", body.count("\n") + 1)

    print("total", len(items))


if __name__ == "__main__":
    main()
