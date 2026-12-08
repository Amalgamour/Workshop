# Reserved page block 90.50.10.0430 to 0439 (Grok Build sub-prime)

state: UNDER CONSTRUCTION. Scaffolding record. wf has no way yet to reserve a block, so this file is the record. It is not a wf log entry and it grants nothing inside wf.
written: Tue Dec 8, 2026, about 12:15 PM CST (1:15 PM EST), by Prima.
asked by: Matthew, t791u: "pick a block and reserve it." (his answer to my question 2 in t790u: a reserved 10-page section for the Grok Build sub-prime.)
decision row: D154 in `docs/design/DECISIONS-INDEX.md`.
shape: the D153 page set (`docs/design/WF-SUBLEAD-GRANT-01-2026-12-08.md`), written by hand because wf cannot do it yet.

## The set

| field | value |
|---|---|
| book | 90.50.10 |
| band door | 90.50.10.0400 (exists on `packs`; its face 01 lists 0401-0498) |
| band | 04xx (Stage 1, "WF for daily use") |
| existing pages in the set | none |
| pre-authorized blank pages | 90.50.10.0430, 0431, 0432, 0433, 0434, 0435, 0436, 0437, 0438, 0439 |
| holder | Grok Build sub-prime (one Cursor cloud agent run, test GB-SUBPRIME-TEST-01) |
| granted by | Prima (Lead/Prime), on Matthew's t791u |
| powers | draft only. The agent writes drafts. It cannot pack, issue, claim, check, sign off, close or publish. |
| why draft only | The D153 grant (draft, pack, issue) is not built in wf yet. Prima packs and issues after Matthew reviews. |
| where the drafts live | `docs/plan/gb-subprime-0430-0439/` on branch `gbtest/subprime-plan-2026-12-08`. Plain markdown scaffolding, not wf faces. No file is written under `pages/`, `.workshop/` or `packs`. |
| status of each address | reserved, blank, not initialized. No wf page exists for any of them. |

## Proof the ten addresses were free (Dec 8, 2026, about 12:10 PM CST)

Clone `/workspace/gemini-pack-work`, after `git fetch origin` on all branches (79 refs: remote and local branches).

1. Band door: 0400 face 01 (v3, entry 5) lists 0401 to 0412, 0497 and 0498. It names nothing from 0430 to 0439. The door text says the band is 0401-0498.
2. `packs` (tip 2d270b2c): `git ls-tree -r origin/packs --name-only | grep -c 'pages/90.50.10.043'` printed `0`. The pages that exist in 04xx are 0400, 0403, 0404, 0407, 0408, 0415, 0416, 0418, 0419, 0422, 0423, 0424, 0426.
3. `returns`: no path containing `043[0-9]`.
4. All 79 refs: `git grep -I -n -E '(90\.50\.10\.043[0-9]|\b043[0-9]\b)'` on each ref found nothing. This covers every page log, every log file, and every doc and plan text on every branch.
5. Nearby addresses in use, avoided: 0425 (Stage 1 PAGES.csv row), 0426 (split-commands), 0427 (punch clock, D148), 0428 (example address in the grant design), 0442 (example in DEV-WORK-LAB-PAGES.md), 0491, 0497-0499.

Result: no page, no log and no text on any branch uses 0430 to 0439.

## Why this band and block

- Door 0400 already exists, so the set has a real door to hang on. A new band (for example 0800) has no door, and starting a door is a person-only wf step.
- 0430 to 0439 is a clean run of ten that touches no used or example address.
- Flag for Matthew: 04xx is the Stage 1 band. This block holds planning for the whole Workshop build, not a Stage 1 job. The alternative is a fresh band (0800 is free; `workflow-loop.003.md` section 2 says 0800-0999 is unassigned), but that needs a person to start its door. Prima chose the existing door to keep the test moving. Moving later is cheap: nothing is initialized.

## Not done here

- The door's face 01 is not edited. Adding the block to the registry is a wf face write (needs lockout and release). Prima may register it during construction (CD-D52) after the run, if Matthew keeps the block.
- Nothing in `pages/`, `packs`, `returns` or `workflow` is touched.

## Revoke note

Revoke means: Prima writes "revoked" and the time at the bottom of this file, and the addresses go back to free. Nothing else needs undoing, because no wf page is created. If the agent's drafts are kept, Prima imports them with wf (draft, then pack, then issue) and the addresses become real pages. If they are dropped, the addresses stay reserved and are never given a different title (R31: once an address is given a title, that pairing is fixed). Revoke at once if the agent writes outside `docs/plan/gb-subprime-0430-0439/`.

Revoked: not revoked.

Model: Grok Bot (Prima)
