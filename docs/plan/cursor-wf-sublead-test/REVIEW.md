# Sub-lead wf trial — CURSOR-WF-SUBLEAD-TEST-01

> **For Matthew**
> 1. **Tested:** Full D156 sub-lead loop on scratch band `90.50.10.0400` / pages `.0401`–`.0402`; Items A (docs, light check) and B (`tests/`, full check); refusal drills; wf @ `f8ae3863` built with `target-sublead`.
> 2. **Held:** Yes — **90/90** scripted wf steps matched expected exit codes on Loop 1 (see `RUN-LOG.md`).
> 3. **Needs decision:** Whether sub-leads may ever write face **06** notes in-set without Prima proxy (see friction F2).

Written for Matthew. Plain words.

## Step table (Loop 1)

| Phase | Steps | Result |
|---|---|---|
| Scratch setup + Prima-proxy `assign-set` | 22 | pass |
| Item A issue → publish → builder → light check → Prima close | 28 | pass |
| Item A refusal drills (sub-lead claim / early check) | 6 | pass |
| Item B issue → publish → builder → full check → Prima close | 22 | pass |
| Item B light-tier drill (pre-return) | 3 | pass (wrong refusal — see F6) |
| Pass 05.03 extra drills (unclaim) | 14 | pass |
| **Total** | **90** | **90 pass** |

Item A return commit (scratch worktree): `992a42216dfc1a9ba745fa4269cd7d2851c80062`.  
Item B return commit (scratch worktree): `6c3e720d6feb9342ff8261ae37d6c6420519ad51`.  
Kit branch commits for the same work land on `gbtest/wf-sublead-test-2026-12-09` (see PR).

## Refusal drills (exact wf lines)

| Drill | Command | Output |
|---|---|---|
| Sub-lead claim own issue | `wf claim … 1 --as SubLead` | `wf: refused: a page-set sub-lead may not claim; workers build inside the set` |
| Sub-lead check (early) | `wf check … 1 --as SubLead` | `wf: refused: 05.01 is at 'pack', this needs return or review` |
| Light check on full pack (early) | `wf check … 2 --as Checker-1` | `wf: refused: 05.02 is at 'pack', this needs return or review` |
| Sub-lead unclaim | `wf unclaim … 3 --why stuck (t1) --as SubLead` | `wf: refused: only the prime (Prima) may do this, not SubLead` |
| Prime unclaim no why | `wf unclaim … 3 --as Prima` | `wf: missing --why` |
| Prime unclaim ok | `wf unclaim … 3 --why Prima proxy clears stuck claim (t1) --as Prima` | `unclaimed 05.03. Another builder may claim after issue.` |

D157 non-blocking pack-typo on Item A return: recorded; check continued (light pass).

## Friction (Loop 2)

| # | Step | What happened | What should happen | Decision | Severity |
|---|---|---|---|---|---|
| F1 | `publish-pack` | Refused until git branch is `packs`. | Docs say publish follows issue; branch rule is implicit. | D156 | minor |
| F2 | `face-write 06` as SubLead | Refused: only Prima. | WALKTHROUGH shows sub-lead 06 note before draft; unclear vs code. | D156 / catch 64 | **major** |
| F3 | Return / pass branch | Pass work must use worktree from pack `start`; pages live on `packs`. | One documented kit layout for sub-lead + packs. | D156 | major |
| F4 | Pack `checks:` with `;` inside `bash -lc` | wf split command; checks failed until `;` → `&&`. | DESIGN §8 already warns; packer must see it at `pack` time. | D159 / C12 | major |
| F5 | Full check in scratch | Checker needed kit copy of `tests/page_set.rs` on disk for cargo. | Return should make tree match commit for OS checks (or pack names kit path). | axiom 9 | minor |
| F6 | Light-tier drill | Got tail-state refusal, not tier refusal. | Drill after return: refuse light when `check-tier: full`. | D159 | major |

No wf `src/` changes in this trial (Item B test only).

## Item results

**A — docs:** Fixed `docs/plan/cursor-wf-build/REVIEW.md` so the checker table (4 lines / 3 files) matches the suite line (no “No asserts removed”). Light check tier used.

**B — tests:** Added `sublead_issue_outside_set_refused` in `tests/page_set.rs` (nearest gap: `issue` outside set; `draft` and `publish` refusals already existed).

## Requests to Prime

1. **F2:** Confirm sub-lead may not write face 06, or grant delegate write for 06 notes inside the set only.  
2. **F3:** Seat a short “scratch + packs branch + pass worktree” recipe on the workflow band doc.  
3. **F6:** Accept that Loop 1 tier drill was weak; optional re-drill after return on a follow-up pass.

## Loop times (CST)

- Loop 1: 2026-12-09 10:38:44 → 2026-12-09 10:46:30 (approx; see git commits).

Model: Cursor (sub-lead)