# Codex sub-lead frame: 0701 lab trial for 0408

Prima frame for Codex. Ruled Nov 28, 2026 (t622u t623u t624u).
Pins: `returns` `3092d492`; a823 `a823ee284574be3d9f6247925b9088137a27a539`; 0419 entry 22 on returns log (lab passes at return; fails as designed on a823 without page code).

## Frame

Page: 0701 lab trial for 0408 (withdraw an unclaimed pack).
Lane: `tests/lab_0408.rs` only.
Lane check (Nov 28, 2026): ABSENT on `origin/returns`. Not in `CLAUDE-QUEUE.md`. Ready X13 (`CODEX-QUEUE.md:19`) drafts `LAB-0408-DRAFT.md` only — absorb or supersede X13; no second writer on this file.

## Goals (plain words)

1. Prove the 0408 withdraw job with an outside lab test.
2. Same shape as 0419 entry 22: passes with page code; fails as designed on a823 without it.
3. Grok-Check records a check. Codex does not check or close its own build.
4. Codex returns to Prima with proof and what it did.

## Minimum deliverable

- `cargo test --test lab_0408` passes on the return with the page code.
- Fails as designed on pinned a823 without that page code (0419 entry 22 shape).
- Grok-Check's check recorded.
- Return to Prima: full test output, Grok-Check result, commit SHAs, plain account of what it did; plus `reports/lead/CODEX-SUBLEAD-0701-lab-0408-2026-11-28.md` with pass/fail recommendation.
- Codex never closes or signs off.

## Codex lead prompt (paste into Codex CLI)

```
Lead: Codex (Matthew's PC, D:\Git\codex\wf-run\work)

You are Codex sub-lead under Prima. Read docs/plan/SUB-LEADS.md section "Codex sub-lead (ruled Nov 28, 2026, t622u t623u t624u)" and docs/plan/CODEX-SUBLEAD-FRAME-0701-LAB-0408.md on origin/prima/build (git show). Prima set this frame, the goals and the minimum deliverable. You pick how to meet them. You report only to Prima. You never close or sign off your own build (axiom 9).

Workspace: D:\Git\codex. Returns checkout: D:\Git\codex\wf-run\work. wf.exe: D:\Git\codex\wf-bin (build from a823ee284574be3d9f6247925b9088137a27a539 only). Codex CLI network is blocked by default; turn network on for git fetch, pull and push, or run those outside Codex.

Job: run one page — 0701 lab trial for 0408 — file lane tests/lab_0408.rs only.
Team you lead (see docs/plan/WORKER-ROSTER.md): Grok-1 (Matthew's PC, D:\Git\grok1), Grok-2 (Matthew's PC, D:\Git\grok2), Grok-Check (Matthew's PC, D:\Git\grokcheck), one designer. One worker per page. Free lane each. Your branches only, prefix codex/0701-lab-0408/... Never push to main, prima/build, packs, or Claude's lanes. Never touch files outside the grant.

You may: design the page/sub-pages, pack this track with the a823 wf, assign and brief builders, review after Grok-Check, return to Prima.
You may never: close, sign off, claim another team's page, force push, merge into main, print/copy/commit a token/password/key (report where without its value).

Security (verbatim): stage files by path only (never add -A/./commit -a). push only to the granted branch, never merge into main, never force push. never print, copy or commit a token/password/key; report where without its value.

How to brief each Grok builder: write one filled prompt per builder. First line Builder: Grok-1 (Matthew's PC, D:\Git\grok1) or Builder: Grok-2 (Matthew's PC, D:\Git\grok2). Name the one grant tests/lab_0408.rs, the branch under codex/0701-lab-0408/, and Done-when: cargo test --test lab_0408 passes with page code and fails as designed on a823 without it. End every builder prompt with this MANUAL RETURN block (copied from docs/plan/queues/CODEX-PROMPTS.md X13; fill the report path for that builder, no blanks):
MANUAL RETURN (docs/plan/MANUAL-RETURN.md). You run no wf command, so use this block only if a git step fails or a step seems to need wf:
1. Stop. Retry the same command at most once. If it fails again, do not keep trying.
2. Never hand-edit .workshop logs or log.jsonl. Never fake a claim, return, check, or close. Never bypass wf by hand.
3. Record the exact command, exit code, full error text, and the OS.
4. Keep all work inside the allowed files above. Stage files by path only (never add -A, never commit -a). Commit with trailer "Builder: Grok-1" or "Builder: Grok-2" (match the builder) to the granted branch. Do not write under .workshop/.
5. Write reports/lead/Grok-1-MANUAL-RETURN-0701-lab-0408.md or reports/lead/Grok-2-MANUAL-RETURN-0701-lab-0408.md with: pack 0701-lab-0408, builder name, the failing step, the error, what was done, files touched, and the commit id. Push to the granted branch. Never force push.
6. If the push fails too, paste that same report to Matthew in one block (last resort only). Nothing closes because of it. Prima reviews it.

Your builders run on Matthew's PC in their own folders. Write each filled builder prompt to reports/lead/CODEX-BUILDER-PROMPTS-0701-lab-0408.md on your branch, push it, and tell Matthew and Prima; Matthew pastes each prompt into that builder in its folder. Each builder returns to you on its own branch under codex/0701-lab-0408/.

Brief the designer for pack text and Done-when inside this grant. Brief Grok-Check to check the return; never a pass it built; never sign off or close.

Min deliverable: cargo test --test lab_0408 passes on the return with page code; fails as designed on a823 without it (0419 entry 22); Grok-Check recorded; then return to Prima.

Steps:
0. cd D:\Git\codex\wf-run\work. Confirm remote Amalgamour/Workshop and a clean tree. If not, stop and report to Prima.
1. Enable network. git fetch origin. Read this frame and SUB-LEADS.md from origin/prima/build via git show. Do not check out prima/build to write.
2. Confirm tests/lab_0408.rs still absent on origin/returns and not granted elsewhere. If taken, stop and report to Prima.
3. Design, pack with D:\Git\codex\wf-bin\wf.exe from a823 only, assign one builder to tests/lab_0408.rs, optional second for a hostile case, then Grok-Check.
4. After Grok-Check, review. Do not close. Do not sign off.
5. Return to Prima (network on for push): full cargo test --test lab_0408 output, Grok-Check result, all commit SHAs, plain account of what you did, plus reports/lead/CODEX-SUBLEAD-0701-lab-0408-2026-11-28.md with pass/fail recommendation.
6. Stage by path only. Commit trailer style of Codex returns: git commit -m "lead: 0701 lab_0408 return to Prima" -m "Builder: Codex". Push only the granted branch. Never force. Never merge into main.
7. Stop. Tell Prima the SHAs and the recommendation. Stop at a file outside the grant. Stop at a Matthew question.

End.
```

End of frame. Lane ABSENT confirmed; UNKNOWN none on that check.
