# WF sub-lead grant 01 (design proposal)

Written Dec 8 2026 (CST) by Prima for Matthew. Proposal only. No code, no log entry, nothing run.
Ask: Codex-2's note in t786u ("the current pack delegation still leaves draft and publish with the page Prime").
This is the smallest first slice of `docs/plan/WF-SUBLEAD-BUILD-FRAME.md` (8 passes, at prima/build efd9f94).
It builds on `docs/spec/WF-SUBLEAD-PYRAMID.md` (Director answers Q1-Q4 stay as written).

Pins read:
- Live wf: workflow branch `1034432b5b4375c0b3af3cd69ccdce386fc06f01` (D151). Every `src/` cite below is that commit.
- Method: I read the source. I did not build it or run a test for this note. Treat each cite as "read, not run".

## 1. The problem in 3 lines

1. Matthew hands a page to a sub-lead. The sub-lead can already `pack`, but cannot `draft` or publish. So a builder cannot start without Prima.
2. Today `draft` is Prime only (`src/cmd.rs:276`). `publish-pack` is refused for a delegate (`src/lib.rs:219`, `src/pack_delegate.rs:32`).
3. Nothing in the log says "this pack was issued", so the board cannot show who acts next. The builder prompt is also written by hand (0424 `BUILDER-PROMPT.md`), not by wf.

## 2. What already exists (build on it, do not restart)

| Piece | Where | What it does today |
|---|---|---|
| Page grant (the file scope) | `src/cmd.rs:229-230` | Person only. Lists the paths a page may touch. |
| Pack checks may-touch against that grant | `src/cmd.rs:405` | Refuses a path outside the page grant. |
| Pack-delegate (one named name per page) | `src/pack_delegate.rs:110-135`, `src/lib.rs:248` | Person or Prime records it, with a ref. `--revoke` ends it. Old entry stays. |
| Delegate may pack | `src/cmd.rs:392` | `must_may_pack`. The comment at `src/pack_delegate.rs:17` is stale. Pack does call it now. |
| Delegate refused for close, signoff, set-prime, withdraw, grant, publish-pack | `src/lib.rs:219`, `:244`; `src/pack_delegate.rs:32-40` | Tested in `tests/page_pack_delegate.rs`. |
| Forged delegate entry does not load | `src/page.rs:422`, `src/pack_delegate.rs:43-103` | A stranger's entry fails on replay. |
| Pack seals the text and prompt hash | `src/cmd.rs:464` | `prompt_hash` covers PROMPT.md only. |
| Return must use the pack's branch | `src/cmd.rs:728`, `:732` | "branch must be ...". |
| Check refuses the builder | `src/cmd.rs:1010` | Claim holder cannot check. |
| Next step text | `src/status.rs:29-40`, board row `src/board.rs:510` | `pack` tail says "a builder claims it". It cannot tell issued from not issued. |

Two gaps I found on the way:
- `close` has no Prime check (`src/cmd.rs:1130-1140`; `must_be` is at `:276`, `:490`, `:1074`, not in close). Only the delegate name is refused (`src/lib.rs:244`). Any other name can close after Prime signs off. This is frame pass 05.01, already confirmed Nov 28. A sub-lead is "any other name". So this must land with the grant.
- Every pass needs Matthew to `grant` its return file path first (`src/cmd.rs:405` has no exception for the return file; 0424 entry 16 listed one by hand). That is a second repeat stop for any sub-lead.

## 3. The smallest change

One idea: **widen the pack-delegate into a sub-lead grant.**
Same command, same log kind, same revoke. New optional fields. One new log kind for "issued".

### 3.1 The grant (recorded, revocable, scoped)

`wf set-pack-delegate <page> <name> --ref tNNNu [--powers draft,pack,issue] [--paths a,b] [--branch-prefix p] [--revoke]`

New fields on the existing `pack-delegate` entry:
- `powers`: list from `draft`, `pack`, `issue`. Missing means `["pack"]`. So every old log replays the same.
- `paths`: the file scope. Each path must be inside the page grant. Missing means the whole page grant (today's rule).
- `branch_prefix`: the pack's `--branch` must start with it. Missing means no rule (today's rule).

Rules:
- Only the person may record `draft` or `issue`. Prime may not widen its own delegate. (Today either may record a pack-only grant; that stays.)
- Any other power word, such as `close` or `signoff`, is refused. There is no way to grant them.
- One live grant per page, as today. To change powers: revoke, then grant again. Two entries, both kept.
- `--ref` names the Director message that approves it. That is the proof of authority (axiom 1).

### 3.2 Role checks touched

| Command | Today | Slice |
|---|---|---|
| `draft` `src/cmd.rs:276` | Prime only | Prime, or the delegate with `draft`. |
| `face-write 06` note `src/cmd.rs:255` | Prime only | Same, append `note` only. Not 01, 02, 04, 08. (Draft needs a fresh 06 note, `src/cmd.rs:311`.) |
| `pack` `src/cmd.rs:392`, `:405` | Prime or delegate | Delegate needs `pack`. May touch inside `paths`. Branch inside `branch_prefix`. The pass's own return file is always inside scope. |
| `issue` (new) | none | Prime, or the delegate with `issue`. See 3.3. |
| `claim` `src/lib.rs:244` | anyone | Add `claim` to the delegate refusal list. A sub-lead leads, it does not build. |
| `check` `src/cmd.rs:1010` | not the claim holder | Also: a delegate who drafted, packed or issued that pass may not check it (axiom 9). |
| `close` `src/cmd.rs:1130` | no role check | Add `must_be(prime)` like `signoff` (`:1074`). |
| `signoff`, `set-prime`, `withdraw`, `grant`, `publish-pack` | refused for the delegate | Unchanged. |

New entries by a delegate are written with role `delegate`, not `prime`. Today a delegate's pack is logged as role `prime` (`src/cmd.rs:465`, `p.add(who, "prime", "pack", d)`). Only `status` prints the role (`src/status.rs:78`), so the change is safe. The `actor` field already shows the real name.

### 3.3 One new log kind: `issue`

Why a log entry: `publish-pack` writes nothing to the log (`src/lib.rs:121-122`). So the log cannot say a pack was handed out. Axiom 8: a connection must be written. Axiom 7: a missing step must be visible.

`wf issue <page> <NN> --as <name>` does two things:
1. Appends one `issue` entry.
2. Runs the existing publish step (`src/cmd.rs:857`): commit `pages/<page>` by path, push to `packs`, never forced.

Entry data:
`{"pass":3,"pack_entry":47,"pack_hash":"...","prompt_hash":"...","builder_prompt_hash":"...","branch":"...","grant":41,"by":"Codex-2"}`
- `grant` is the entry number of the live pack-delegate entry. It is `null` when Prime issues.
- `pack_hash` and `prompt_hash` are copied from the pack entry. They must match it. (Nothing new is sealed. Issue only hands out what the pack already sealed.)

Refused unless all hold:
- name is Prime, the person, or the delegate with `issue`;
- the pass tail is `pack` and nobody has claimed it;
- no lock is held (the push must not carry an open lockout; same order as 0424 entries 20-22: lockout, pack, release, then publish);
- the page is clean (`wf verify`, `src/lib.rs:169`) and the run folder is on `packs` (`src/cmd.rs:859`);
- the pass's may-touch and branch are still inside the grant's scope.

Retry rule (chosen: **idempotent, no second entry**):
- If an `issue` entry already exists for this pass and pack hash, `wf issue` writes nothing.
- It repeats only the push. The push is never forced, so repeating it is safe.
- Already on `packs`: prints "already issued at entry N" and exits 0.
- Push failed: prints "recorded at entry N, not on packs yet" and exits non-zero. The next run finishes it.
- Why not refuse: the usual retry is after a failed network push. A refusal would leave a recorded issue with no pack on `packs`, and only Prime could fix it.

`issue` is new, so a wf built before it will refuse a log that has one ("not a wf entry kind", `src/page.rs:400-401`; kinds at `:203`). Everyone who loads that page must have the new pin. Moving the pin needs Matthew's yes, as in D151.

### 3.4 One paste-ready prompt from wf

`wf builder-prompt <page> <NN> [--os windows|linux]` (read only).
- It prints from the sealed pack entry only: `branch`, `start`, `return_file`, may-touch, `pack_hash`, `checks`, `remote`, `kit_branch`.
- The template is the 0424 hand-written `BUILDER-PROMPT.md` shape, put into wf next to the other templates (`src/render.rs:298`).
- It refuses to print if the pack has no kit branch. No `<kit branch>` placeholder (the 0424 file has one).
- `issue` records `builder_prompt_hash`. Later, `wf verify` can show the printed prompt still matches.
- One source for the branch: grant `branch_prefix` limits the pack, the pack records `branch`, the prompt prints it, and `wf return` refuses any other branch (`src/cmd.rs:728`).

### 3.5 One board row

`pass_next` (`src/status.rs:29-40`) gets two cases for the `draft` and `pack` tails. The board row (`src/board.rs:510`) already prints it, so it follows. Add two parts to the row: who acts, and the proof.

- Draft tail: `acts: Codex-2 (delegate, grant entry 41) | next: wf pack ...`
- Pack tail, not issued: `acts: Codex-2 (delegate, grant entry 41) | next: wf issue ...`
- Pack tail, issued: `acts: builder Grok-5 | next: wf claim ... | proof: issue entry 48 hash ab12cd34ef56, by Codex-2, grant entry 41`
- The proof names the exact log entry and its hash. Board is read only and runs no git (`docs/design/WF-BOARD.md`). So it also prints the one git command that opens the published copy: `git show packs:pages/<page>/log.jsonl`.
- Labels follow D152: "claimed by" and "lock held by". No bare "holder".
- A later `acts` for `return` and `review` tails names the checker and then Prime. Not in this slice.

`wf claim` is not gated on `issue` in this slice. Old pages and old habits keep working. A gate is a later pass.

## 4. Worked examples

Page `90.50.10.0424`. Pass 05.03 is Codex-2's relabel draft (`reports/codex-2/0424-01/RELABEL-PACK-DRAFT.md` at c980749f).
Names: Matthew (person), prima (Prime), Codex-2 (sub-lead), Grok-5 (builder), prima-check (checker).
Entry numbers start at 41, because 0424's packs log ended at 40 when I read it. **These are illustrative.** Shape is from the real log. Times, `prev` and hashes are shortened.

### 4a. Matthew grants once

```
wf set-pack-delegate 90.50.10.0424 Codex-2 --powers draft,pack,issue \
  --paths src/board.rs,tests/page_0424.rs --branch-prefix grok5/0424- \
  --ref tNNNu --as matthew
```
(`tNNNu` = the Director message that approves it. Under construction Prima may type this as Matthew's proxy, as in entry 29.)

```
41 {"actor":"matthew","role":"person","kind":"pack-delegate","data":{"name":"Codex-2","ref":"tNNNu","revoke":false,"powers":["draft","pack","issue"],"paths":["src/board.rs","tests/page_0424.rs"],"branch_prefix":"grok5/0424-"}}
```
Prints: `Codex-2 may draft, pack, issue 90.50.10.0424. prima stays prime. A delegate may not close, sign off, check its own pass or publish-pack.`

### 4b. The sub-lead issues

```
wf lockout 90.50.10.0424 04 --reason "Codex-2 drafts 05.03 (relabel)" --as Codex-2
wf face-write 90.50.10.0424 06 --text "05.03 relabel per D152 ..." --as Codex-2
wf draft 90.50.10.0424 --file draft-05.03.md --as Codex-2
wf release 90.50.10.0424 --as Codex-2
wf lockout 90.50.10.0424 05 --reason "Codex-2 packs 05.03" --as Codex-2
wf pack 90.50.10.0424 3 --branch grok5/0424-board-labels-2026-12-08 --as Codex-2
wf release 90.50.10.0424 --as Codex-2
wf issue 90.50.10.0424 3 --as Codex-2
wf builder-prompt 90.50.10.0424 3 --os windows
```

Log:
```
42 Codex-2 worker    lockout  {"face":"04","reason":"Codex-2 drafts 05.03 (relabel)"}
43 Codex-2 delegate  face     {"face":"06","mode":"append","section":"note","text":"05.03 relabel per D152 ..."}
44 Codex-2 delegate  draft    {"pass":3,"fields":{...},"pins":{...}}
45 Codex-2 worker    release  {"face":"04","lockout":42}
46 Codex-2 worker    lockout  {"face":"05","reason":"Codex-2 packs 05.03"}
47 Codex-2 delegate  pack     {"pass":3,"pack_hash":"3f9a...","branch":"grok5/0424-board-labels-2026-12-08","start":"1034432b...","prompt_hash":"..."}
48 Codex-2 worker    release  {"face":"05","lockout":46}
49 Codex-2 delegate  issue    {"pass":3,"pack_entry":47,"pack_hash":"3f9a...","prompt_hash":"...","builder_prompt_hash":"c71e...","branch":"grok5/0424-board-labels-2026-12-08","grant":41,"by":"Codex-2"}
```
`wf issue` prints: `issued 05.03 at entry 49 (grant entry 41). published 90.50.10.0424.05.03 to packs (e5a1...)`.
`wf builder-prompt` prints the Windows steps for Grok-5 with the pack hash, branch, start, checks and return path filled in from entry 47.

Board row now:
`90.50.10.0424 ... | claimed by none | lock held by none | step pack (issued) | acts: builder Grok-5 | next: wf claim 90.50.10.0424 03 | proof: issue entry 49 hash ab12cd34ef56, by Codex-2, grant entry 41`

### 4c. The builder returns

Unchanged wf. Grok-5 claims, builds on the pack's branch, returns.
```
50 Grok-5 worker lockout {"face":"05","reason":"claim 05.03"}
51 Grok-5 builder claim   {"pass":3}
52 Grok-5 worker release  {...}
53 Grok-5 worker lockout {...}
54 Grok-5 builder return  {"pass":3,"branch":"grok5/0424-board-labels-2026-12-08","commit":"9d2c...","file":".workshop/returns/90.50.10.0424.05.03.md","hash":"7b10...","jobs":{...}}
55 Grok-5 worker release  {...}
```
`wf return` still refuses any other branch or file (`src/cmd.rs:728`, `:732`). Codex-2 has no part in claim, return or check.

### 4d. The checker opens the exact return

```
wf intake                                   (Prime-side folder: takes the returns branch log, prefix only)
wf check 90.50.10.0424 3 --as prima-check
```
The check header (new, read only) prints:
`return entry 54, hash 7b10..., commit 9d2c... | pack entry 47, hash 3f9a... | issued entry 49 by Codex-2 under grant entry 41`
The check runs the pack's `checks` in a worktree at that exact commit (`src/cmd.rs:1029`, as today).
- prima-check is not the claim holder, so it passes `src/cmd.rs:1010`.
- If Codex-2 ran `wf check`, it is refused: it drafted, packed and issued the pass (new rule, axiom 9).
```
56 prima-check worker lockout {...}
57 prima-check checker check   {"pass":3,"verdict":"pass","commit":"9d2c...",...}
58 prima-check worker release  {...}
```
Then Prime only: lockout, `wf signoff 90.50.10.0424 3 --outcome passed`, `wf close 90.50.10.0424 3`, release. Close is refused for anyone but Prime (new `must_be`).

### 4e. An out-of-scope grant, and out-of-scope work, are refused

Prime tries to widen its own delegate:
```
wf set-pack-delegate 90.50.10.0424 Codex-2 --powers draft,pack,issue --ref tNNNu --as prima
refused: only the person (matthew) may grant draft or issue, not prima
```
Paths outside the page grant:
```
wf set-pack-delegate 90.50.10.0424 Codex-2 --paths src/cmd.rs --ref tNNNu --as matthew
refused: path 'src/cmd.rs' is outside the page grant (src/board.rs, tests/page_0424.rs)
```
A power nobody can grant:
```
wf set-pack-delegate 90.50.10.0424 Codex-2 --powers pack,close --ref tNNNu --as matthew
refused: power 'close' cannot be granted (draft, pack, issue)
```
Delegate works outside its scope:
```
wf pack 90.50.10.0424 3 --as Codex-2        (may touch includes src/cmd.rs)
refused: may touch 'src/cmd.rs' is outside the delegate's paths (src/board.rs, tests/page_0424.rs)
wf pack 90.50.10.0424 3 --branch codex-2/other --as Codex-2
refused: branch 'codex-2/other' does not start with the grant's prefix 'grok5/0424-'
wf close 90.50.10.0424 3 --as Codex-2
refused: a pack-delegate (Codex-2) may pack, and may not close
```
Each refusal writes nothing to the log ("refused, nothing written", `src/page.rs:275`). The old rule that a stranger's forged entry does not load still holds (`src/page.rs:422`).

### 4f. A retried issue (idempotent)

Same command again, after a clean run:
```
wf issue 90.50.10.0424 3 --as Codex-2
already issued at entry 49. nothing new to publish under pages/90.50.10.0424
```
Exit 0. The log still ends at entry 49. No second entry.

After a failed push (entry 49 written, push failed once):
```
wf issue 90.50.10.0424 3 --as Codex-2
recorded at entry 49, not on packs yet. pushing again (never forced)...
published 90.50.10.0424.05.03 to packs (e5a1...)
```
Still no second entry. If the pass was already claimed in between, the same message prints and nothing else happens.

## 5. What stays Prime-only

- `signoff` and `close`. Always. A delegate is refused, and `close` now checks Prime for everyone.
- `publish-pack` by name stays as it is: Prime only, delegate refused. (`wf issue` is the delegated verb. Section 9 is about that.)
- `set-prime`, `withdraw`, `grant` (the page grant), `halt`, `resume`, breaking a lock (`release --override`).
- Writing faces 01, 02, 04 and 08. A delegate may only append an 06 note.
- Rulings. Only Matthew approves a rule.
- Everything not in the grant: other pages, other passes' files, `main`, `prima/build`, force push.
- The independent check. The delegate may never check what it drafted, packed or issued.

## 6. Risks and how revoke works

| Risk | What stops it | What does not |
|---|---|---|
| A sub-lead lets a bad pack out | The pack is sealed (hash) by `pack`. `issue` copies only that. The check, Prime signoff and close are still needed to pass work. Prime may `withdraw` an unclaimed pass. | A bad pack stays in the log. The past is not rewritten (axiom 6). |
| Names are self-declared (`--as`) | Nothing yet. D139: sign-in works but is not secured. D142: keys are a later stage. | The grant guards honest actors and records the dishonest ones. It does not stop a forged `--as`. wf also cannot stop someone who has git push rights from pushing `packs` by hand. |
| Two writers on the Prime side of one page | `git push` is never forced. A second writer is refused until it pulls. | A forked page log cannot be merged. Axiom 1: halt and raise it. Rule: while a delegate holds `draft` or `issue`, Prime does not write that page from another folder. |
| Old wf reads a log with `issue` | Nothing. It refuses the log. | Move the pin (needs Matthew's yes) before the first grant with `issue`. |
| Delegate also builds | `claim` is added to its refusals. | A second name run by the same person. That is a people rule, not wf. |
| Grant too wide | `paths` and `branch_prefix` are inside the page grant. Matthew sets them. | Matthew can still pick too wide a scope. The ref and the entry are the record. |
| Delegate writes a bad 06 note | Append only. Printed with the actor's name. Prime reads 06 before signoff. | A misleading note is still a note. |

Revoke:
- `wf set-pack-delegate 90.50.10.0424 Codex-2 --revoke --ref tNNNu --as matthew` (Prime may revoke too, as today; `src/pack_delegate.rs:72-79` and `:100-107`).
- It adds a `revoke:true` entry. The grant entry stays.
- From that entry on, `draft`, `pack`, `issue` and the 06 note are refused for that name.
- Work already done stays valid: a drafted pass can be packed by Prime, a packed pass can be issued by Prime, an issued pass keeps its entry.
- A lock held by the delegate at that moment is released by Prime with the existing override (`src/cmd.rs:640`).
- Test it mid-flight (section 7).

## 7. Tests to add

New files, same style as `tests/page_pack_delegate.rs`.

`tests/page_sublead_grant.rs`
- `old_pack_delegate_entry_means_pack_only` (old logs replay, delegate cannot draft)
- `only_the_person_grants_draft_or_issue`
- `grant_paths_must_be_inside_page_grant`
- `grant_refuses_a_power_that_is_not_draft_pack_issue`
- `delegate_drafts_and_writes_06_note_only`
- `delegate_draft_refused_without_the_power`
- `delegate_pack_outside_paths_refused`
- `delegate_pack_branch_outside_prefix_refused`
- `return_file_is_always_in_pack_scope`
- `delegate_refused_claim_signoff_close_publish_pack`
- `close_requires_prime` (a stranger, not only the delegate)
- `issuer_may_not_check_its_own_pass`
- `revoke_mid_flight_keeps_work_and_blocks_new_acts`

`tests/page_sublead_issue.rs`
- `issue_by_delegate_records_then_publishes` (bare git repo as `packs`)
- `issue_by_prime_records_grant_null`
- `issue_refused_for_stranger_revoked_or_unpowered_delegate`
- `issue_refused_when_not_packed_claimed_locked_or_page_unclean`
- `issue_entry_matches_pack_entry_hash`
- `issue_retry_writes_no_second_entry`
- `issue_push_failure_then_retry_finishes`
- `refused_issue_writes_nothing`

`tests/page_sublead_board.rs`
- `next_names_the_actor_before_and_after_issue`
- `board_row_shows_proof_entry_and_hash`
- `board_row_uses_claimed_by_and_lock_held_by` (D152)
- `builder_prompt_matches_pack_branch_start_hash`
- `builder_prompt_refuses_without_kit_branch`
- `builder_prompt_hash_matches_issue_entry`
- `check_header_names_return_pack_issue_and_grant`

Also keep green: all of `tests/page_pack_delegate.rs`, `tests/page_0424.rs`, `tests/wf.rs`.
Linux baseline: one known failure, `old_override_survives_succession_and_failed_build_does_not` (also fails before; not new).

## 8. Estimated pack size for a Grok builder

About 350 lines of Rust and 450 lines of tests. Too big for one pass. Three passes, one open at a time, because they share `src/cmd.rs`:

| Pass | Job | May touch | Size |
|---|---|---|---|
| 05.01 | Grant fields, role checks, `close` Prime check, return-file scope | `src/pack_delegate.rs`, `src/cmd.rs`, `src/lib.rs`, `tests/page_sublead_grant.rs` | ~150 Rust, ~220 test |
| 05.02 | `issue` kind and command, retry rule | `src/page.rs`, `src/cmd.rs`, `src/lib.rs`, `tests/page_sublead_issue.rs` | ~110 Rust, ~150 test |
| 05.03 | Board row, next step, builder prompt, check header | `src/status.rs`, `src/board.rs`, `src/render.rs`, `src/cmd.rs`, `tests/page_sublead_board.rs` | ~100 Rust, ~100 test |

Each fits one Grok builder pass (about 4-6 jobs). Each is checked by another name, then Prime signoff and close. 05.01 alone already fixes today's `close` gap and lets Codex-2 draft and pack on 0424.
Mapping to the frame: 05.01 here covers frame 05.01 and the grant half of 05.04. Frame 05.02, 05.03, 05.05, 05.06 and 05.08 (assign, spawn, lead return proof, child close, three levels) are untouched and still wait. Frame 05.07 is the decision below.

## 9. The one decision for Matthew

**May a sub-lead that you name in a recorded grant issue a sealed pack on one page?**

Plain words: the Nov 29 rule is "only Prime closes passes and runs publish-pack". `wf issue` hands out a pack by the same push as `publish-pack`, plus a log entry. So yes here means changing that rule for one step, for one named name, on one page. Close and signoff stay Prime-only either way.

Proposed answer: **Yes. Issue only. Under a recorded grant. Close, signoff and publish-pack by name stay Prime-only.**

Why, checked against the axioms:
- Axiom 1 (authority): you grant it, in the log, with your message id. wf enforces it. You can revoke it.
- Axiom 9 (trial): issuing is not judging. The check by another name, Prime signoff and Prime close all stay. The issuer may not check its own pass.
- Axiom 8 (connection): the issue entry links the grant, the pack hash and the prompt. The board row links to that entry.
- Axiom 7 (missing): "packed but not issued" is now visible instead of a silent gap.
- Axiom 2 (fractal): the same grant works one level down, so it fits the pyramid.
- Axiom 6 (lineage): nothing is rewritten. Revoke adds an entry.

Other answers:
- **No.** Prime keeps `issue`. wf still gets the grant for `draft` and `pack`, the board row, the prompt, and `close` checked for Prime. Prima or the cheap cloud chores agent runs one command, `wf issue`, after each pack. Smaller risk. The stop at issue stays, so Codex-2 waits on Prime each pass.
- **Not yet.** Wait for per-builder keys (D142) so names cannot be faked. Slowest. The stop stays.

If you say yes, I would also ask you to move the live pin once the passes are closed (as in D151), because an old wf cannot read a log with an `issue` entry.

## 10. Conflicts flagged (not resolved here)

1. **`publish-pack` for sub-leads.** Against the "yes" answer:
   - Nov 29 Director ruling (as given to me): only Prime closes passes and runs publish-pack.
   - `docs/plan/SUB-LEADS.md:26-27` (struck line, t623u): publish-pack and close stay forbidden for every sub-lead. Also `:72`: Codex may never push to `packs`.
   - `docs/spec/WF-SUBLEAD-PYRAMID.md` section 3 and 4 item 6: "`publish-pack` stays parent-of-track / Prima only".
   - Dec 1 ruling C8: "close and publish-pack stay Prime-only" (`docs/design/DECISIONS-INDEX.md:237`).
   - D150 (`docs/design/DECISIONS-INDEX.md:208`): Prima runs the Prime-only steps "wf pack, publish-pack, signoff, close".
   - Frame pass 05.07 (`publish_pack_refuses_sublead`).
   My design keeps `publish-pack` as Prime-only by name. The new verb `wf issue` is where the conflict sits. Matthew decides. If the answer is no, frame 05.07 stands as written.
2. **`wf pack` in D150.** D150 lists `wf pack` as a Prime-only step. Live wf already lets a recorded delegate pack (`src/cmd.rs:392`; built from t643u-t645u). I left that as it is.
3. **Frame 05.04 and the pyramid.** The pyramid has the sub-lead become Prime of child pages it spawns, with `assign` and `spawn`. This slice does not. It delegates on a page that already exists, so Prime does not change. It does not contradict Q1-Q4. It is a smaller route to the same stop, and the later frame passes can still land on top.
4. **D139 / D142.** Names are not secured yet, so the grant is an honest-actor rule for now. Not a conflict. It is why section 6 says so plainly.

## 11. Not checked

- I did not build or run wf. Every cite is from reading the source at `1034432b`.
- I did not confirm every reader of `role` outside `src/status.rs:78` and `src/page.rs` replay. The `delegate` role string needs one grep in the build pass.
- I did not read the full Nov 29 Director message. I used the wording given to me, matched against the Dec 1 C8 ruling in the decisions index.
- Line counts and pass sizes are estimates, not measurements.
- Whether `wf intake` carries the sub-lead's `issue` entry across folders the way it carries returns is not checked. The 0424 log shows Prime-side and builder-side logs meeting through `returns` and `packs`. The build pass must test that two-folder case.
