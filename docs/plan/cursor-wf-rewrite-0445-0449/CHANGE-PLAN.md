# CHANGE-PLAN — CURSOR-WF-REWRITE-01 Phase B

SCAFFOLDING. Not a wf page. Prima imports with wf if Matthew keeps it.

Plain words. Short lines.
From: wf pin `1034432b` (D151).
To: Phase A design (PAGE-0447 / PAGE-0448) as adjusted by D156.
No code in this phase. No pin move.

Authority note (D156): close and signoff stay with Prime.
Inside a granted page set, a sub-lead may draft, pack, issue, and publish-pack for those pages only (proxy until D153 is in wf).
Phase A FC8 said publish stays Prime-only.
D156 supersedes that for the set.
Flagged as FC12 on PAGE-0449. Design follows D156.

---

## How to read a change

| Field | Meaning |
|---|---|
| Id | C01, C02, … |
| Need | needed now / needed later / optional |
| From | today at 1034432b (file:line) |
| To | Phase A (page §section), plus D156 where it bites |
| Fixes | lesson / friction / decision |
| Risk | what goes wrong, how bad, how we know |
| Passes | pack draft ids in build order |

---

## Change list

### C01 — Enforce Prime on close
- Need: **needed now**
- From: `close` has no `must_be(prime)` (`src/cmd.rs:1130–1157`). Role logged as `"tool"`. Delegate refused in `lib.rs` only.
- To: PAGE-0447 §Close / §Rights — Prime only, enforced. D141. D156 keeps close with Prime.
- Why: Any name can close after signoff today.
- Fixes: FC2; G-CLOSE; D141; catch 49.
- Risk: Medium. Proxy close under D156 could confuse actors. Know: test that non-Prime (and non-proxy) is refused; Prime close still works; signoff still required.
- Passes: `0447-05.01`

### C02 — Enforce Prime (or page-set issuer) on publish-pack
- Need: **needed now**
- From: `publish_pack` (`src/cmd.rs:857–873`) has no Prime check. `lib.rs:218–220` refuses pack-delegate only. HELP says prime (`lib.rs:48`).
- To: PAGE-0447 §Rights — publish for Prime; **D156**: also page-set sub-lead for pages in its set only. Strangers refused.
- Why: Close the open publish hole; match D156 for sets.
- Fixes: FC3; G-PUB; CD-D55; D156 (set publish).
- Risk: High if set check is wrong (stranger publishes). Know: tests for Prime yes, set sub-lead yes, other no; outside-set no.
- Passes: `0447-05.01` (Prime enforce), `0447-05.05` (set rule)

### C03 — Exempt official return file at pack may-touch
- Need: **needed now**
- From: pack checks every may-touch path against page grant (`src/cmd.rs:405`). Return already exempt at return via `ch.path != file` (`src/cmd.rs:742`).
- To: PAGE-0447 §Grant; PAGE-0448 rules — may-touch never needs the official return file (F1).
- Why: Friction forced drop of return path from may-touch.
- Fixes: F1; catch 59 (fit); GRANT §3.4 note.
- Risk: Low. Over-broad exempt of other paths. Know: only the pack's return_file path is auto-in; other paths still checked.
- Passes: `0447-05.02`

### C04 — Done-when prints from pack field
- Need: **needed now**
- From: pack fills `done_when` from face 01 via `done_when_lines(&f01.text)` (`src/cmd.rs:425–427`; `page.rs:115–118`).
- To: PAGE-0447 §Pack; PAGE-0448 field 19 — pack `done-when` field prints; face 01 is not the print source (F2).
- Checks shape (shared with C12): pack `checks:` joins named tests with `&&` and the zero-test wrapper (`--exact` + require ≥1 passed); never bare `cargo test`; never `;` joins. Generator `_gen_packs_loop3.py` and pack `0448-05.01` teach the same shape.
- Why: Blank pages and face rewrites thrash issue.
- Fixes: F2; catch 38 (once-label); L-DONE; T31 join.
- Risk: Medium. Old packs that relied on face 01 alone print empty. Know: warning if both empty; golden print test; trial on blank+existing page.
- Passes: `0447-05.03`, `0448-05.01`

### C05 — Add `issue` log kind and command (log only)
- Need: **needed now**
- From: no `issue` in `KINDS` (`src/page.rs:203–204`). Pack next says claim (`status.rs:33`). `publish-pack` writes no log (`lib.rs:121–122`).
- To: PAGE-0447 §Issue — `issue` appends who/branch/hashes; does **not** run publish (FC8 split; D156 publish is separate act).
- Why: Board cannot say work was handed out.
- Fixes: catch 70; L-ISSUE; GRANT §3.5 need for a log (without bundling publish).
- Risk: High if old wf meets new logs. Know: old binary refuses unknown kind (already true); pin move only after Matthew yes; dual-read tests.
- Passes: `0447-05.04`

### C06 — Claim only after issue
- Need: **needed now**
- From: `claim` allows any packed unclaimed pass (`src/cmd.rs:470–482`); no issue check. GRANT §3.8 left claim ungated.
- To: PAGE-0447 §Issue / §States — refuse claim until matching `issue` entry (FC9).
- Why: Stops false "ready" before hand-off.
- Fixes: FC9; G-PACK-NEXT; catch 70.
- Risk: Medium. Breaks current habit of claim-right-after-pack. Know: status next text + claim refusal test; withdraw still works on unissued pack.
- Passes: `0447-05.04`

### C07 — Board / status next for draft, packed-not-issued, issued
- Need: **needed now**
- From: `pass_next` pack arm always "a builder claims it" (`status.rs:33`). Board column Ready same (`board.rs:27`).
- To: PAGE-0447 §Board / §Issue — draft→pack; pack not issued→issue; issued→claim.
- Why: Honest next actor.
- Fixes: FC9; H2; catch 70; GRANT §3.8 intent.
- Risk: Low/Medium. Codex-2 relabel touches board.rs — conflict on merge. Know: rebase on D152 tip; tests for next strings only.
- Passes: `0447-05.04` (**status.rs only** until D152 tip merges); board Ready label text after Codex-2 (C20 neighbour + tiny follow-up)

### C08 — Page-set assign on band door
- Need: **needed now**
- From: no `page-set` kind. Pack-delegate is per-page only (`pack_delegate.rs`).
- To: PAGE-0447 §D153 — `assign-set` on band door with pages + blanks + blank_paths + branch_prefix + ref.
- Why: Matthew: grant is a page set (D153).
- Fixes: D153; F6; friction §6.
- Risk: High. Door missing → fail closed. Know: refuse outside band; exact blank addresses written; revoke entry.
- Passes: `0447-05.05`

### C09 — init-blank for reserved blanks
- Need: **needed now**
- From: `init_page` person-gated (`src/cmd.rs:190`; GRANT cites `:200`).
- To: PAGE-0447 §D153 — `init-blank` by set sub-lead or Prime; copies grant from set; page Prime stays Prima; `from_set` link.
- Why: Pre-auth blanks must become pages without person init each time.
- Fixes: D153; GRANT §3.2.
- Risk: Medium. Wrong Prime on blank would let sub-lead close. Know: assert page.prime is band Prime/Prima; close still Prime-only.
- Passes: `0447-05.05`

### C10 — Sub-lead draft / pack / issue inside set
- Need: **needed now**
- From: `draft` Prime only (`src/cmd.rs:276`). Pack via Prime or pack-delegate (`cmd.rs:392`). No issue.
- To: PAGE-0447 §Roles / §Rights — set sub-lead may draft, pack, issue inside set; outside refused.
- Why: Sub-lead cannot start builders today without Prima (F6).
- Fixes: D153; D156; F6.
- Risk: High. Leak outside set. Know: positive/negative tests per act; actor role `delegate` in log.
- Passes: `0447-05.05`

### C11 — Sub-lead must not check a pass it drafted/packed/issued; must not claim
- Need: **needed now**
- From: check refuses claim holder only (`src/cmd.rs:1010`). Claim allows anyone.
- To: PAGE-0447 §Roles / R3 — sub-lead who issued may not check; sub-lead may not claim (leads, does not build).
- Why: Axiom 9.
- Fixes: axiom 9; GRANT §3.3–3.4; I4.
- Risk: Medium. False refuse if set lookup fails closed. Know: fail-closed tests; other checker still allowed.
- Passes: `0447-05.06`

### C12 — New pack template print fields
- Need: **needed now**
- From: `templates/pack.txt` + `render.rs` print page/prime/start/branch/jobs/may-touch/checks/done when/pins/sources. No checker/close/wf-pin/issue/templates fields as first-class print.
- To: PAGE-0448 field list 1–26 — add checker, close, done-when (pack-owned), wf pin used, issue, templates.
- `checks:` field law (DESIGN §8 / T31): each cargo line is the zero-test wrapper (`cargo test --test <file> <name> -- --exact` + grep ≥1 passed); **join with `&&`, never `;`**. Pack generator `_gen_packs_loop3.py` emits only that wrapper via `exact_check` / `join_checks`; refuses bare `cargo test`. Pack `0448-05.01` seats the print fields and documents the same checks shape.
- Why: Matthew liked denser readable packs; subprime fields.
- Fixes: P-OLD; P-SUB; P-LIVE; PAGE-0448; T31.
- Risk: Medium. Template drift vs old returns. Know: render tests for ver 5; pack_hash stability tests; pin-run every checks field must fail on a zero-run earlier command.
- Passes: `0448-05.01`

### C13 — New packs use templates: 5 (why-first)
- Need: **needed now**
- From: `pack_templates` defaults empty to `"4"` (`src/cmd.rs:371–384`). Ver 5 opt-in.
- To: PAGE-0447 §Why-first / PAGE-0448 field 26 — new packs name `templates: 5`. Prefer default 5 for new drafts **or** refuse pack without named 5 (choose in pack: default 5 with legacy parse kept).
- Why: Why-first is the return law for new work.
- Fixes: FC7; P-WHY; L-WHY; catch 55.
- Risk: Medium. Old draft habits. Know: pack without field gets 5; ver 4 packs still return-parse as today.
- Passes: `0448-05.02`

### C14 — Seat override-decline kind
- Need: **needed now**
- From: `override_decline` exists (`src/cmd.rs:1165–1174`) but kind not in `page.rs` KINDS; append refused.
- To: PAGE-0447 §Why-first — seat kind; Prime/person may record; do not rewrite decline line.
- Why: Decline outlet needs a recorded override.
- Fixes: FC7; WF-WHY-FIRST; catch 32/55.
- Risk: Low/Medium. Log replay on old binaries. Know: kind listed; test append; old binary refuse documented for pin move.
- Passes: `0448-05.02`

### C15 — builder-prompt from sealed pack
- Need: **needed now**
- From: hand-written BUILDER-PROMPT.md (0424). Pack seals `prompt_hash` for PROMPT.md only (`cmd.rs` pack path ~464 area).
- To: PAGE-0447 §Pack / PAGE-0448 prompt shape — `wf builder-prompt` prints from sealed pack; records hash on issue.
- Why: Same-turn hand-off (catch 70); real branch (catch 43).
- Fixes: H3; catch 70/43/39.
- Risk: Low. Wrong OS notes. Know: refuse missing kit branch; hash verify.
- Passes: `0448-05.03`

### C16 — One lock for the whole issue sequence (D158)
- Need: **needed now**
- From: each face/pack step needs its own lockout/release (friction §4; `src/cmd.rs` lockout ~605+).
- To: PAGE-0447 §Lockout — **one lock covers the whole issue sequence** (D158).
- Shape (chosen):
  1. `wf lockout <page> --face 05 --reason "issue-sequence <NN>" --session issue --as <who>` starts a session lock.
  2. While that session holds, the same worker may run face-write notes (01/04/06 as needed), `draft`, `pack`, and `issue` for that pass **without** a release between them.
  3. `wf release <page> --session issue` (or release of the holding face) ends the session.
  4. Foreign workers still refused. **Locks do not expire today** (no idle timeout on pin `1034432b`). Do not invent one (Q7 / DESIGN §9).
  5. Catch 64 order kept inside the session: for a step that needs a why/proxy note, write the note before the step.
  6. No `issue-pass` meta command in this slice — one lock is enough (D158).
- Why: thrash (~12 commands) wastes usage.
- Fixes: F4; FC5; D158.
- Risk: Medium if session is too wide. Know: only listed kinds; one holder; tests for foreign refuse and mid-sequence hold.
- Passes: `0447-05.07`

### C17 — Pack records wf pin used
- Need: **needed now**
- From: pack JSON has kit_branch/remote; no explicit wf binary SHA field required in print.
- To: PAGE-0448 field 24 — print/record wf pin SHA that packed.
- Why: Workers must run live pin (catch 14; I3).
- Fixes: L-PIN; I3; catch 14.
- Risk: Low. Know: field present in pack JSON + print.
- Passes: `0448-05.01`

### C18 — Keep elevate; do not reopen Working on failed check
- Need: **needed now** (verify/tests only; no reopen feature)
- From: failed check → review; second fail elevates (`cmd.rs` ~1066); **claim name remains** after return (pin `page.rs`). No Working reopen.
- To: PAGE-0447 §States R5 — follow D144; do not implement v17 leftover N3; assert claim name stays.
- Why: Ruling beats leftover; checker still needs the claim name.
- Fixes: FC10; D144; CD-D28; T12.
- Risk: Low if we accidentally add reopen. Know: regression test `failed_check_leaves_claim_name` (tail=review; claim name remains).
- Passes: `0447-05.01` (tests in same enforce pass) or note in `0447-05.04` test list — assigned to `0447-05.01` tests section.

### C19 — DROPPED (was optional re-pack)
- Need: **dropped** (D157)
- Was: optional Prime re-pack of same 05.NN.
- Now: **no in-place re-pack**. Typos/mistakes use D157 (see C34). Blocking → return item + request new pass. Non-blocking → note in return and continue.
- Fixes: FC4 settled by D157.
- Passes: none.

### C20 — Board labels claimed-by / lock-held-by
- Need: **needed later** (neighbour owns now)
- From: bare `holder` (`board.rs:510`); status "held by" (`status.rs:46`).
- To: PAGE-0447 §Board / D152 — claimed by + lock held by.
- Why: Director ruling. Codex-2 pass 05.03 in flight.
- Fixes: D152.
- Risk: Merge conflict with our status next edits. Know: land Codex-2 first or rebase ours on it.
- Passes: none in this set (leave alone). Tracked as dependency.

### C21 — Punch clock 0427
- Need: **needed later** (neighbour)
- From: not in this redesign.
- To: PAGE-0447 §Neighbours — do not plan.
- Why: D148–D150.
- Fixes: n/a.
- Risk: Drift if we touch sign-in. Know: no packs here name 0427 files.
- Passes: none.

### C22 — Lighter checks for small work now (D159)
- Need: **needed now**
- From: design said full ceremony until D135 seated (PAGE-0447 §Ceremony; FC6).
- To: PAGE-0447 §Ceremony — lighter checks allowed **now** for small work (D159). Never zero check (axiom 9).
- What counts as **small** (all must hold):
  1. may-touch is only under `docs/` **or** a single named non-runtime file outside `docs/` (Q6 settled: not under `src/`, **not under `tests/`**, not template-law; pack says why), and
  2. no edits to `src/`, **`tests/`**, templates that change pack/return law, log kinds, grants, board/status next, or the live pin, and
  3. pack overview names `check-tier: light` with a one-line why.
- What is **not** small: any `src/` change; **any `tests/` change** (Prime settle T22 — one file under `tests/` is never light); new log kinds; page-set; claim/issue/close gates; template version law; anything that can break another page.
- **Light check** (still another view ≠ builder):
  1. Read the return and the diff.
  2. Confirm done-when items that apply.
  3. Run at most the named smoke command in the pack (or none if docs-only and pack says `smoke: none` with why).
  4. Write a check note with verdict pass/fail. Record the check entry.
- **Full check** (default): suite named in pack; OS-true; able to fail; H1 test≠acceptance still separated in the note.
- Who sets the tier: packer (Prime or set sub-lead) at pack time. Checker may **raise** to full; nobody lowers mid-pass (TIERED-CEREMONY-DRAFT rule).
- Why: Matthew: allow lighter checks for small work now.
- Fixes: D159; D135 direction; FC6 settled.
- Risk: Medium — “small” gamed. Know: refuse `check-tier: light` if may-touch fails the small rules; tests for raise-to-full.
- Passes: `0447-05.08`

### C23 — Field-based template book path
- Need: **needed later**
- From: printed packs; template book temporary (D140).
- To: PAGE-0447 §Field templates — stay field-friendly; do not seat 00.00.02 here.
- Why: CD-D7 direction.
- Fixes: P-FIELD; D140.
- Risk: Premature seat. Know: docs-only later.
- Passes: none now (pack fields in C12 keep shape friendly).

### C24 — Seated-05 print pointer / climb 05.CC
- Need: **needed later** (follow D130; not blocking gate fixes)
- From: Hemi findings; template proposal not seated.
- To: PAGE-0447 §Seated-05.
- Why: D130.
- Fixes: H4; D130.
- Risk: Touching face 05 headers wrong. Know: separate trial.
- Passes: none now.

### C25 — Intake / prefix honesty for packs log
- Need: **needed later** (small harden)
- From: intake prefix rule; publish has no issue log today (F5 / catch 1/9).
- To: PAGE-0447 §Record — issue+publish order keeps history honest.
- Why: Stale local vs packs.
- Fixes: F5; L-LOG.
- Risk: Medium. Know: after C05, verify issue entry lands before/with publish proof.
- Passes: covered by tests in `0447-05.04` + `0447-05.05`; no extra pack.

### C26 — Docs-only: Phase B register / conflict / D156 note
- Need: **needed now** (this folder)
- From: Phase A pages lack D156 / change ids.
- To: Update PAGE-0445/0449 and REPORT Phase B.
- Why: Ledger must point at changes.
- Fixes: D155/D156 process.
- Risk: None (markdown).
- Passes: `0445-05.01` (docs/register pack describing rollout checklist)

### C27 — Rollout trial harness before pin move
- Need: **needed now** (process + tests; pin still Matthew)
- From: live pin 1034432b (D151).
- To: PAGE-0447 §Pin — try new wf on a side branch/kit; Matthew yes before `workflow` moves.
- Why: New kinds break old binaries.
- Fixes: D151; L-PIN; catch 14.
- Risk: High if pin moves early. Know: checklist in `0445-05.01`; refuse silent pin move in this plan.
- Passes: `0445-05.01`

### C28 — Withdraw stays; next is new draft
- Need: **needed now** (keep; tests)
- From: withdraw from pack, no claim (`cmd.rs:489–499`); next new draft (`status.rs` withdrawn arm).
- To: PAGE-0447 R4 — keep. Prefer withdraw stale capacity packs (catch 69).
- Why: Honest capacity.
- Fixes: catch 69; L-STATE.
- Risk: Low. Know: withdraw+claim-refuse test remains green.
- Passes: tests in `0447-05.04`

### C29 — Pack when capacity; prompt same turn (process rule)
- Need: **needed now** (pack text / prompt rule; not a big code pass)
- From: packs issued with no builder (catch 69); prompt hand-written later (catch 70).
- To: PAGE-0447 §Pack / §Issue — pack only with capacity; builder-prompt with issue.
- Why: Idle Ready rows.
- Fixes: catch 69/70; H5.
- Risk: Low (process). Know: pack overview stop-if names capacity; C15 tool helps.
- Passes: rules in `0448-05.03` + issue pass `0447-05.04`

### C30 — Checker ≠ builder stays; tests able to fail
- Need: **needed now** (keep)
- From: check refuses builder (`cmd.rs:1010`).
- To: PAGE-0447 §Checks — keep; H1 test≠acceptance in check notes (process).
- Why: Axiom 9; H1.
- Fixes: L-TRIAL; H1; D123.
- Risk: Low. Know: existing tests stay; pack checks name fail modes.
- Passes: stated in every pack's checks; no exclusive code pass.

### C31 — Log role `delegate` when set sub-lead / pack-delegate packs
- Need: **needed now**
- From: pack may log role `"prime"` for a delegate pack (`src/cmd.rs:465` area; GRANT-01 notes this). G-DELEGATE-ROLE on PAGE-0446.
- To: PAGE-0447 §Roles / GRANT §3.4 — entries by set sub-lead use role `delegate`; actor stays real name.
- Why: Honest who-acted (L-AUTH).
- Fixes: G-DELEGATE-ROLE; L-AUTH; catch 11/63.
- Risk: Low/Medium. Old status printers assume prime. Know: status prints actor; tests for role field.
- Passes: `0447-05.05` (with page-set), also verify on pack-delegate path in same pass tests.

### C32 — Lessons with no code change (process only)
- Need: **needed now** (record; no pack)
- From: L-CATCH (no word-cap / duplicate catch numbers); L-CITE (real cites) are process habits.
- To: Pack overviews and this plan keep real cites; no wf feature.
- Why: Ledger completeness.
- Fixes: L-CATCH; L-CITE (answered: no tool change).
- Risk: None.
- Passes: none (explicit none).

### C33 — wf stays authority until clerk (CD-D4)
- Need: **needed now** (keep; no clerk takeover)
- From: v17 overview — wf on GitHub is authority until clerk takes claim/return.
- To: PAGE-0447 one sentence / CD-D4 — this rewrite is still wf, not clerk.
- Why: Do not smuggle clerk into Stage 1 gate fixes.
- Fixes: CD-D4.
- Risk: Low drift into clerk packs. Know: no clerk may-touch in these packs.
- Passes: none (explicit none; stop-if on packs already bans clerk takeover).

---

### C34 — Pack typo / mistake notes (D157); no re-pack
- Need: **needed now**
- From: no field for “pack text has a non-blocking typo”; only withdraw+new pass or suffer (F3/FC4).
- To: PAGE-0448 pack + return shapes — places for D157:
  - Pack: `pack-mistakes:` line (optional) telling builders how to judge (“Does this stop work item N?”).
  - Return: under each job or a `pack notes:` block: `pack-typo: wNN | blocking=yes/no | note: …`. If blocking=yes for an item, that item is not done; builder requests a new pass. If no, work continues and the note is required.
  - Builder prompt: short D157 rule.
  - No `wf re-pack`. No in-place rewrite of a sealed pack.
- Why: D157 — mistakes happen; judge critical vs not.
- Fixes: D157; FC4; F3 (withdraw still for abandoned packs).
- Risk: Low/Medium — builders mark blocking=no wrongly. Know: checker reads pack-typo notes; may fail check if a blocking typo was waved.
- Passes: `0448-05.04` (fields + prompt/return text); checker rule also noted in `0447-05.08`.

### C35 — Prime-only `unclaim` for stuck open claims (Q8)
- Need: **needed now**
- From: one open claim blocks another (`page.rs` open_claim_block). `halt` refuses while any pass is open (`cmd.rs:92–93`). `withdraw` refuses once a claim exists (`cmd.rs:494`). No rescue on the pin.
- To: DESIGN §4.3 / §9 — `wf unclaim <page> <NN> --why T` Prime only; append `unclaim` kind; clear live claim; keep old claim entry in the log.
- Why: Abandoned builder otherwise freezes the page (T19). Halt/withdraw are not rescues.
- Fixes: T19; Q8 safe default yes.
- Risk: Medium — Prime abuse. Know: why required; non-Prime refused; Matthew may reject Q8.
- Passes: `0447-05.09`

### C36 — Board Ready next after D152 (sole `board.rs` owner)
- Need: **needed now** (after D152 tip)
- From: `board.rs:27` Ready next = `any builder: wf claim` for every packed pass.
- To: DESIGN §10 — Ready next matches issued vs not (issue, then claim). Keep D152 words `claimed by` / `lock held by`.
- Why: T28 — pack `0447-05.04` must not edit board.rs; this pack owns the line.
- Fixes: T28; C07 neighbour completion.
- Risk: Merge with Codex-2. Know: rebase on D152 tip first; labels unchanged.
- Passes: `0447-05.10`


## Decisions check (Phase B loop 4)

| Decision | Touch | Follow / flag / silent |
|---|---|---|
| D141 | C01 close | follows |
| D144 / CD-D28 | C18 | follows (not N3) |
| D151 | C27 | follows (no pin move) |
| D152 | C20 neighbour | silent here / leave |
| D153 | C08–C11 | follows |
| D155 | this folder | follows |
| D156 | C02/C10 publish | follows (FC12) |
| D130 | C24 later | later |
| D135 / D159 | C22 now | follows D159; never zero |
| D112 | FC11 | flag; follow D141 |
| CD-D4 | C33 | follows |
| CD-D55 | C01/C02 | follows |
| D157 | C19 dropped; C34 | follows |
| D158 | C16 | follows |
| D159 | C22 | follows |
| v17 leftover N3 | C18 | flag FC10; follow D144 |

Pack audit: all 11 drafts have PAGE-0448 fields, `templates: 5`, named checker, Prime closes.

---

## Design coverage (every § has a change or a reason)

| Design part | Change ids | If none |
|---|---|---|
| §Roles | C10, C11, C01 | |
| §Rights | C01, C02, C10 | |
| §States and pass loop | C05, C06, C18, C28 | |
| §Lockout | C16 (D158 shape) | |
| §Grant and may-touch | C03 | |
| §Pack | C04, C12, C13, C17, C29 | |
| §Issue | C05, C06, C07, C29 | |
| §Return | C13, C14 | |
| §Checks | C11, C30 | |
| §Close | C01 | |
| §Board | C07, C20 (later/neighbour) | |
| §D153 page-set | C08, C09, C10, C02(D156), C31 | |
| §Why-first | C13, C14 | |
| §Field templates | C23 later; C12 keeps friendly | |
| §Seated-05 | C24 later | |
| §Pin | C27, C17 | |
| §Ceremony | C22 (D159 now) | |
| §Record | C05, C25 | |
| §Neighbours | C20, C21 | leave alone |
| §Good old packs / 0448 | C12–C15 | |
| FC4 / D157 | C19 dropped; C34 | |
| FC6 / D159 | C22 now | |
| FC10 no reopen | C18 | |

---

## Build order and dependencies

### Critical path (serial) — the only order
Predecessors on each pack draft match this list. There is no second order.

1. `0447-05.01` — close + publish Prime enforce + failed-check keeps claim name (C01, C02 base, C18)
2. `0447-05.02` — return-file listed outside grant still packs (C03 / F1)
3. `0448-05.01` — template fields + wf pin (C12, C17) — **before** done-when print change
4. `0447-05.03` — done-when from pack field (C04); predecessor `0448-05.01`
5. `0448-05.02` — templates:5 default + override-decline (C13, C14)
6. `0447-05.04` — issue + claim gate + status next (C05, C06, C07, C28, C29); **no** `board.rs` (that is 0447-05.10)
7. `0447-05.05` — page-set + init-blank + set rights + set publish (C08–C10, C02 set half)
8. `0447-05.06` — set sub-lead may not claim in own set; issuer may not check (C11 / Prime settle)
9. `0448-05.03` — builder-prompt (C15)
10. `0448-05.04` — pack/return typo note fields (C34 / D157)
11. `0447-05.07` — one-lock issue session (C16 / D158); no idle timeout invented
12. `0447-05.08` — light-check tier for small work (C22 / D159); raise needs `full-checks:`
13. `0447-05.09` — Prime-only `unclaim` for stuck open claims (C35 / Q8)
14. `0447-05.10` — board Ready next after D152 (C36 / T28); sole owner of `src/board.rs` next string
15. `0445-05.01` — write `ROLLOUT-CHECKLIST.md` / pin-move gate (C26, C27)

Do not parallel `0448-05.01` with `0447-05.03` (both touch render/cmd/templates).
Do not parallel `0447-05.02` with `0448-05.01` (both touch `src/cmd.rs`).

### Parallel
- Docs text for `0445-05.01` may be drafted early; **issue** that pack only after the tool passes above exist.

### Prime-only steps (when these packs become real)
| Step | Who |
|---|---|
| pack (real) | Prime, or set sub-lead under D153/D156 |
| issue | Prime or set sub-lead |
| publish-pack | Prime, or set sub-lead for set pages (D156) |
| check | other view ≠ builder (and ≠ issuing sub-lead) |
| signoff | Prime only |
| close | Prime only |

This Phase B writes **draft** packs only. No real pack/issue/close.

### Usage cost by stage (plain words)
| Stage | Cost |
|---|---|
| Phase B planning (this run) | unknown (cloud sub-prime) |
| 0447-05.01–05.03 local build+test | low–medium (local Grok preferred) |
| 0447-05.04–05.06 (issue + page-set) | medium–high (more surface) |
| 0448 template/why-first | medium |
| 0447-05.07 one-lock session | medium |
| 0447-05.08 light-check tier | medium |
| 0448-05.04 typo note fields | low–medium |
| Independent checks | medium (second model) |
| Pin-move trial | unknown; needs Matthew time |

---

## In-flight work (left alone)

| Work | How this plan sits on it |
|---|---|
| Codex-2 0424.05.03 relabel (`grok5/0424-board-labels-2026-12-08`; `src/board.rs`, `tests/page_0424.rs`; D152) | C20 is theirs. Our C07 edits `status.rs` next text and may touch board next strings — **rebase after their tip** or keep next-string edits in `status.rs` only until they land. Do not redo labels. |
| Codex-2 0427 punch clock (D148–D150) | C21 none. No may-touch on punch-clock files. |

---

## Rollout and rollback

### Try before pin move
1. Build wf from a feature branch that stacks C01–C16.
2. Run full suite on Linux (and Windows where packs claim it).
3. Trial on a throwaway page address only (not live Stage 1 pages): assign-set → init-blank → draft → pack → issue → publish (set) → claim → return → check → Prime signoff/close. Do not write `issue` on live pages until the pin move is accepted (loop 3 R2).
4. Prove old pin binary **refuses** a log that contains `issue` / `page-set` (expected).
5. Prove new binary reads old logs without `issue`.
6. Only then ask Matthew to move `workflow` pin (D151 pattern).

### Rollback
- If trial fails: do not move pin. Leave `workflow` at 1034432b.
- If pin moved and breaks: Matthew can point `workflow` back to 1034432b (Director yes).
- **Load limit:** the old binary at `1034432b` **cannot load** a log that already holds `issue` or `page-set`. Rolling the pin back does not make those pages readable on the old tool.
- **Safe procedure:** keep live pages free of new kinds until the pin move is accepted; if new kinds already landed, keep a new-binary checkout to read/freeze those pages, stop further `issue` entries, and only roll the pin after a fix pin or after those pages are closed under the new binary.
- Never force-push packs. Never rewrite history.

### This plan does not move the pin.

---

## Model picks (who builds / checks)

Reuse first-run (subprime) pattern: local Grok builds Rust; other view checks; Claude design only; Prime closes.

| Pack | Builder | Checker | Why |
|---|---|---|---|
| 0447-05.01 | Local Grok | Grok-Check / other view | Enforce gates; strong tests |
| 0447-05.02 | Local Grok | other view | Small cmd.rs change |
| 0447-05.03 | Local Grok | other view | Print source change |
| 0447-05.04 | Local Grok | other view | New kind + claim gate |
| 0447-05.05 | Local Grok | other view | Page-set surface |
| 0447-05.06 | Local Grok | other view | Role refuses |
| 0447-05.07 | Local Grok | other view | One-lock issue session (D158) |
| 0447-05.08 | Local Grok | other view | Light-check tier (D159) |
| 0448-05.01 | Local Grok | other view | Templates/render |
| 0448-05.02 | Local Grok | other view | why-first default + kind |
| 0448-05.03 | Local Grok | other view | builder-prompt |
| 0448-05.04 | Local Grok | other view | D157 typo fields |
| 0445-05.01 | Cursor (sub-prime) docs | Prima or Gemini cold read | Docs/checklist only; no Rust |

Changed from subprime plan: no clerk/guardian packs here. Punch clock stays Codex-2. Claude never codes.

---


---

## Paper replays (Phase B loop 3)

### R1 — Rollout (happy path)
1. Land Codex-2 D152 relabel first (or keep C07 in status.rs only).
2. Build stack 0447-05.01 → … → 0447-05.08 and 0448-05.01→05.04 on a kit branch.
3. Trial throwaway page: assign-set → init-blank → draft → pack → issue → publish (set) → claim → return → check → Prime signoff/close.
4. Prove old pin refuses new kinds; new binary reads old logs.
5. Matthew yes → move workflow pin.
Break found: if 0448-05.01 and 0447-05.03 both edit `cmd.rs`/`render.rs` in parallel without a merge order, pack_hash tests flake.
Fix: CHANGE-PLAN critical path already prefers template before/with done-when; mark **hard serial**: `0448-05.01` before `0447-05.03` when both touch render/cmd. (Applied below.)

### R2 — Rollback
1. Trial fails at claim-gate or page-set.
2. Do not move pin. workflow stays 1034432b.
3. If pin already moved: Director yes to point workflow back to 1034432b; freeze new issue entries on packs.
Break found: packs may already hold `issue` entries new pin wrote — old binary cannot read those pages.
Fix: rollout checklist must say: **do not issue on live Stage 1 pages until pin move is accepted**; trial uses throwaway addresses only. Added to C27 / 0445-05.01.

### R3 — In-flight 05.03 (D152) lands first
1. Codex-2 merges board label renames in `board.rs` / `page_0424.rs`.
2. Our C07 then changes next-step strings (`status.rs`; maybe board column helper).
Break found: if we edit `board.rs` COLUMNS "any builder: wf claim" (`board.rs:27`) in the same window, merge conflicts and accidental undo of D152 words.
Fix: C07 scope = `status.rs` (+ tests) only until relabel tip is merged; board Ready label text update is a **follow-up micro-pass** after D152 (still needed now, but sequenced). Recorded under C07 risk and 0447-05.04 stop-if.

### R4 — Failed check under new design
1. Builder returns; checker fails; elevate on second fail (kept).
2. No claim restore (C18).
3. Prime signoff failed / next pass.
Break found: none new. Matches D144. Pack 0447-05.01 already tests this.

### R5 — Withdrawn pass under claim-gate
1. Pack then withdraw before issue.
2. Claim must stay refused (withdrawn).
3. Also: pack not issued → claim refused by C06 even before withdraw.
Break found: two refuse reasons could confuse builders ("not issued" vs "withdrawn").
Fix: claim refusal messages must name the real reason (issued? withdrawn? already claimed?). Add to 0447-05.04 jobs.


### R6 — Pack typo (D157)
1. Builder finds typo in sealed pack overview.
2. Asks: does this stop w02?
3. If no: pack-typo note on w02, continues, returns.
4. Checker reads note; may still fail if it was blocking.
5. If yes: w02 not done; request new pass; no re-pack.
Break found: none if C34 fields exist. Claim gate unchanged.

### R7 — Light check (D159) on docs-only pack
1. Pack names check-tier light; may-touch docs/ only.
2. Other view runs light check; writes check entry.
3. Attempt light on src/ may-touch → refuse at pack.
Break found: board still shows waiting check / checked the same. Claim gate unchanged.

## Counts
- Changes listed: **C01–C34** (C19 dropped).
- Needed now: C01–C18, C22, C26–C34 (includes D158 lock shape, D159 light checks, D157 typo notes).
- Needed later: C20–C21, C23–C25.
- Dropped: C19 (D157 — no re-pack).
- Draft packs: **13** (added 0447-05.08, 0448-05.04).
- Rulings follow-up: D157 D158 D159 applied.

Model: Cursor (sub-prime)
