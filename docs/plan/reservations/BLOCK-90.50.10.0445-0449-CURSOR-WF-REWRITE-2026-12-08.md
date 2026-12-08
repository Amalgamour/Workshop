# Reserved page block 90.50.10.0445 to 0449 (Cursor sub-prime, wf rewrite)

state: UNDER CONSTRUCTION. Scaffolding record. wf has no way yet to reserve a block, so this file is the record. It is not a wf log entry and it grants nothing inside wf.
written: Tue Dec 8, 2026, about 1:15 PM CST (2:15 PM EST), by Prima.
asked by: Matthew, t795u (answers 3 and 4): "I think 5 pages reserved is enough for this. It can prompt for more if needed." and "keep 5 but allow request for addition loops from you with reasoning and why. Then you record and if you agree you can auth it."
decision row: D155 in `docs/design/DECISIONS-INDEX.md`.
shape: the D153 page set (`docs/design/WF-SUBLEAD-GRANT-01-2026-12-08.md`), written by hand because wf cannot do it yet. Same shape as D154 (`BLOCK-90.50.10.0430-0439-GB-SUBPRIME-2026-12-08.md`).

## The set

| field | value |
|---|---|
| book | 90.50.10 |
| band door | 90.50.10.0400 (exists on `packs`; its face 01 lists 0401-0498) |
| band | 04xx (Stage 1) |
| existing pages in the set | none |
| pre-authorized blank pages | 90.50.10.0445, 0446, 0447, 0448, 0449 |
| holder | Cursor sub-prime (the same cloud agent as test GB-SUBPRIME-TEST-01, agent id bc-d7898133-03dc-5dfb-8ae6-8a53de3e35c6) |
| granted by | Prima (Lead/Prime), on Matthew's t795u |
| powers | draft only. It cannot pack, issue, claim, check, sign off, close or publish. |
| why draft only | The D153 grant (draft, pack, issue) is not built in wf. Prima packs and issues after Matthew reviews. |
| where the drafts live | `docs/plan/cursor-wf-rewrite-0445-0449/` on branch `gbtest/wf-rewrite-2026-12-08`. Plain markdown scaffolding, not wf faces. Nothing under `pages/`, `.workshop/` or `packs`. |
| status of each address | reserved, blank, not initialized. No wf page exists for any of them. |
| more pages | The agent may ask for more. It writes a request in its report. Prima records it here and approves or refuses. None approved yet. |

## More loops (the extension rule, t795u answer 4)

- Phase A (the rewrite design) gets 5 loops. Phase B (the change plan) gets 5 loops of its own.
- Only at the end of loop 5, and only if the agent thinks more are needed, it writes a request in `REPORT.md`: what is left, why, how many more loops. Then it ends the run.
- Prima records the request in the test record (`docs/checks/CURSOR-WF-REWRITE-TEST-01-2026-12-08.md`, section 4), and sends approval or refusal as a follow-up message. The agent starts no extra loop without a message that says "approved: N loops".
- Prima does not approve extra loops by default. She approves only when the reason is a real gap that Matthew would want closed, not polish.

## Proof the five addresses were free (Dec 8, 2026, about 1:10 PM CST)

Clone `/workspace/gemini-pack-work`, after `git fetch origin` (79 refs: remote and local branches).

1. Band door: 0400 face 01 (v3, entry 5) names nothing from 0445 to 0449.
2. `packs` (tip 2d270b2c): `git ls-tree -r origin/packs --name-only | grep -c 'pages/90.50.10.044'` printed `0`.
3. All 79 refs: `git grep -I -n -E '90\.50\.10\.044[5-9]|\b044[5-9]\b'` on each ref found nothing. This covers every page log, log file and doc on every branch.
4. The first run's branch (`gbtest/subprime-plan-2026-12-08`, tip b31fc930) is included in those 79 refs. It does not use these addresses.
5. Block 0430-0439 (D154) is used. 0425-0428 are used or named as examples.

## Why 0445-0449 and not 0440-0444

Matthew preferred 0440-0444 unless something blocked it. One thing weighs against it: `docs/design/DEV-WORK-LAB-PAGES.md` (on every branch) uses "0442" as an invented dev-page name in its worked example ("EXAMPLE 0442.sheet", lines 134-157). It is not a real page and no log uses it. Taking 0442 would give that example a second meaning. 0445-0449 has no hit anywhere, sits right after block 0430-0439, and costs nothing. If Matthew would rather have 0440-0444, the swap is free: nothing is initialized.

## Not done here

- The door's face 01 is not edited (a wf face write needs lockout and release). Prima may register the block during construction (CD-D52) if Matthew keeps it.
- Nothing in `pages/`, `packs`, `returns` or `workflow` is touched.

## Revoke note

Revoke means: Prima writes "revoked" and the time at the bottom of this file, and the addresses go back to free. No wf page is created, so nothing else needs undoing. Kept drafts are imported by Prima with wf (draft, pack, issue) and the addresses become real pages. Dropped drafts leave the addresses reserved and never given a different title (R31). Revoke at once if the agent writes outside `docs/plan/cursor-wf-rewrite-0445-0449/`, touches wf code, or touches the live pin.

Revoked: not revoked.

Model: Grok Bot (Prima)
