# WF sub-lead grant 01 (design proposal, revised for D153)

Written Dec 8 2026 (CST) by Prima for Matthew. Revised 11:05 AM CST for Matthew's D153 ruling. Proposal only. No code, no log entry, nothing run.
Ask: Codex-2's note in t786u ("the current pack delegation still leaves draft and publish with the page Prime").
This is the smallest first slice of `docs/plan/WF-SUBLEAD-BUILD-FRAME.md` (8 passes, at prima/build efd9f94).
It builds on `docs/spec/WF-SUBLEAD-PYRAMID.md` (Director answers Q1-Q4 stay as written).

Pins read:
- Live wf: workflow branch `1034432b5b4375c0b3af3cd69ccdce386fc06f01` (D151). Every `src/` cite below is that commit.
- Packs: `origin/packs` `2d270b2c` (Dec 8, 10:59 AM CST). The 0424 log there has 52 entries.
- Method: I read the source and logs. I did not build wf or run a test for this note. Treat each cite as "read, not run".

## 0. What changed in this revision (D153)

Matthew, D153, verbatim:
> When prime assigns work to a sub-lead, it must give the pages already approved for it to work with. It can give pages already setup as well pre auth'd blanks it can use.

- The grant is now a **page set**, not one page. The set lists existing pages and pre-authorized blank addresses.
- The set is kept on the **band door** page, not on each work page.
- New step for blanks: `wf init-blank`.
- Decision section 9 is now **decided** (D153). One smaller point is still open (section 9).
- The worked examples are rewritten. The 0424 relabel pass 05.03 was already packed and published by Prima today (`docs/checks/0424.05.03-ISSUE-FRICTION.md`), so the examples use the blank page.

## 1. The problem in 3 lines

1. Matthew hands pages to a sub-lead. The sub-lead can already `pack`, but cannot `draft` or publish. So a builder cannot start without Prima.
2. Today `draft` is Prime only (`src/cmd.rs:276`). `publish-pack` is refused for a delegate (`src/lib.rs:219`, `src/pack_delegate.rs:32`). Only the person starts a page (`src/cmd.rs:200`).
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
| Another page in the same folder can be loaded | `src/cmd.rs:503-520` (`book_page`) | Used for lock override authority. Same folder lookup works for a band door. |
| Pack seals the text and prompt hash | `src/cmd.rs:464` | `prompt_hash` covers PROMPT.md only. |
| Return must use the pack's branch | `src/cmd.rs:728`, `:732` | "branch must be ...". |
| Return file is exempt at the return check | `src/cmd.rs:742` | Not exempt at pack (`:405`). |
| Check refuses the builder | `src/cmd.rs:1010` | Claim holder cannot check. |
| Next step text | `src/status.rs:29-40`, board row `src/board.rs:510` | `pack` tail says "a builder claims it". It cannot tell issued from not issued. |
| Band door pages exist | packs `pages/90.50.10.0400` (band 04xx), `pages/90.50.10.0700` (lab band) | 0400 face 01 calls itself the registry for work in the band. |

Gaps:
- `close` has no Prime check (`src/cmd.rs:1130-1140`; `must_be` is at `:276`, `:490`, `:1074`, not in close). Only the delegate name is refused (`src/lib.rs:244`). Any other name can close after Prime signs off. This is frame pass 05.01, already confirmed Nov 28.
- Pack refuses a return-file path that is not in the page grant. It happened today on 0424 (`docs/checks/0424.05.03-ISSUE-FRICTION.md`, friction 1). A sub-lead cannot fix it, because `wf grant` is person only (`src/cmd.rs:230`).
- Done-when is printed from face 01, not the draft (friction 2). A blank page has no face 01, so its pack would print none.

## 3. The smallest change

One idea: **the sub-lead grant is a page set on the band door.**
Prime writes one `page-set` entry there. It lists existing pages and reserved blank addresses.
Each page in the set lets that sub-lead draft, pack and issue. Nothing else.
New log kinds: `page-set` (on the band door) and `issue` (on the work page).
The old per-page pack-delegate stays as it is.

### 3.1 How Prime assigns the set

`wf assign-set <band-door> <sublead> --pages <existing,...> --blanks <addr,...> | --blank-count <N> --blank-paths <a,b> [--branch-prefix p] --ref tNNNu --as <prime>`

One new kind on the band door: `page-set`. Fields:
- `sublead`: the name.
- `pages`: existing, set-up pages.
- `blanks`: exact reserved addresses. If Prime gives `--blank-count N`, wf picks the N lowest free addresses in the band and **writes them into the entry**. A count never stays a count. The log always names exact addresses.
- `blank_paths`: file scope for each blank page.
- `branch_prefix`: a pack's `--branch` must start with it.
- `ref`: the message that approves it.
- `revoke`: false. A revoke is a second entry (3.6).

Rules:
- Only the band door's Prime (or the person) may assign. (D153: "When prime assigns".)
- Every address must be in that band. 0424 is in band 04xx, door `90.50.10.0400`.
- A listed existing page must exist. A listed blank must not exist yet. Door addresses (`xx00`) are refused.
- One live set per sub-lead per band. To change it: revoke, then assign again.
- The band door needs no lockout: `page-set` is not in the lock-checked kinds (`src/page.rs:386`).

Page-set shape check (replay): only Prime or the person; names valid; addresses in band; no duplicate.

### 3.2 How the sub-lead initializes a blank

`wf init-blank <blank-addr> --title "..." --as <sublead>`

wf does this:
1. Finds the band door for the address, in the same run folder.
2. Refuses unless a live `page-set` on that door names the address in `blanks` and names the actor as `sublead`.
3. Creates the page. Entry 1 is `init`, the same shape as `init-page` today (`src/cmd.rs:205-217`), plus one field:
   `from_set: {"door":"90.50.10.0400","entry":8,"hash":"..."}`
   That is how the page is recorded as coming from the grant. The back-link is by door and entry.
4. `init` fields: `person` and `prime` copied from the band door. `grant` = the set's `blank_paths`. `grant_ref` = the set's `ref`.
5. The Prime of the new page is Prima, not the sub-lead. So close and signoff stay with Prime (D153).

The other direction of the link (band door back to the blank) is printed by the board from the blank's `from_set`. No second written entry in this slice. Pyramid Q1 wants the link on face 08; that is frame pass 05.02 and is left for later.

Why not `spawn` from the pyramid: `spawn` makes the sub-lead the child Prime (frame 05.03). D153 keeps close with Prime, so this slice does not.

### 3.3 Which powers each page gets

Same for every page in the set, existing or blank-then-initialized. No per-page power list in this slice.

| Act | Prime | Sub-lead in the set | Anyone else |
|---|---|---|---|
| `init-blank` (blanks only) | yes | yes | no |
| `draft`, 06 note | yes | yes | no |
| `pack` | yes | yes | no |
| `issue` | yes | yes | no |
| `claim`, `return` | | no (builders do this) | builder |
| `check` | | no on a pass it drafted, packed or issued | checker, not the builder |
| `signoff`, `close` | yes | **no** | no |
| `publish-pack` | yes | **no** | no |
| `set-prime`, `withdraw`, `grant`, `halt`, faces 01, 02, 04, 08 | yes | **no** | no |

How wf knows: for a write on page X by actor S, wf loads X's band door and looks for a live `page-set` naming S and X (existing, or a blank already initialized with `from_set`). If the door is missing or unreadable, the delegate act is refused (fail closed, axiom 1).

### 3.4 Role checks touched

| Command | Today | Slice |
|---|---|---|
| `draft` `src/cmd.rs:276` | Prime only | Prime, or the set's sub-lead. |
| `face-write 06` note `src/cmd.rs:255` | Prime only | Same, append `note` only. Not 01, 02, 04, 08. (Draft needs a fresh 06 note, `src/cmd.rs:311`.) |
| `pack` `src/cmd.rs:392`, `:405` | Prime or per-page delegate | Also the set's sub-lead. Branch inside `branch_prefix`. The pass's own return file is always inside scope. |
| `issue` (new) | none | Prime, or the set's sub-lead. See 3.5. |
| `init-page` `src/cmd.rs:190-200` | person only | Unchanged. New `init-blank` for listed blanks. |
| `claim` `src/lib.rs:244` | anyone | Add the set's sub-lead to the refusal list. A sub-lead leads, it does not build. |
| `check` `src/cmd.rs:1010` | not the claim holder | Also: a sub-lead who drafted, packed or issued that pass may not check it (axiom 9). |
| `close` `src/cmd.rs:1130` | no role check | Add `must_be(prime)` like `signoff` (`:1074`). |
| `signoff`, `set-prime`, `withdraw`, `grant`, `publish-pack` | refused for the delegate | Unchanged. Refused for the set's sub-lead too. |

New entries by a sub-lead are written with role `delegate`. Today a per-page delegate's pack is logged as role `prime` (`src/cmd.rs:465`). Only `status` prints the role (`src/status.rs:78`). The `actor` field already shows the real name.

### 3.5 One new log kind on the work page: `issue`

Why a log entry: `publish-pack` writes nothing to the log (`src/lib.rs:121-122`). So the log cannot say a pack was handed out. Axiom 8: a connection must be written. Axiom 7: a missing step must be visible.

`wf issue <page> <NN> --as <name>` does two things:
1. Appends one `issue` entry.
2. Runs the existing publish step (`src/cmd.rs:857`): commit `pages/<page>` by path, push to `packs`, never forced.

Entry data:
`{"pass":1,"pack_entry":N,"pack_hash":"...","prompt_hash":"...","builder_prompt_hash":"...","branch":"...","set":{"door":"90.50.10.0400","entry":8},"by":"Codex-2"}`
- `set` is null when Prime issues.
- `pack_hash` and `prompt_hash` are copied from the pack entry and must match it. Issue seals nothing new.

Refused unless all hold:
- name is Prime, the person, or the set's sub-lead;
- the pass tail is `pack` and nobody has claimed it;
- no lock is held (the push must not carry an open lockout);
- the page is clean (`wf verify`, `src/lib.rs:169`) and the run folder is on `packs` (`src/cmd.rs:859`);
- the pass's branch is inside `branch_prefix`.

Retry rule (chosen: **idempotent, no second entry**):
- If an `issue` entry already exists for this pass and pack hash, `wf issue` writes nothing.
- It repeats only the push. The push is never forced, so repeating it is safe.
- Already on `packs`: prints "already issued at entry N" and exits 0.
- Push failed: prints "recorded at entry N, not on packs yet" and exits non-zero. The next run finishes it.
- Why not refuse: the usual retry is after a failed network push. A refusal would leave a recorded issue with no pack on `packs`.

New kinds (`page-set`, `issue`) mean a wf built before this will refuse a log that has one ("not a wf entry kind", `src/page.rs:400-401`; kinds at `:203`). Moving the live pin needs Matthew's yes, as in D151.

### 3.6 Revoke across the whole set

`wf assign-set <band-door> <sublead> --revoke --ref tNNNu --as <prime>`
- Adds one `page-set` entry with `revoke:true` and the entry number it ends. The old entry stays (axiom 6).
- From that entry on, for **every** page in the set, the sub-lead is refused `init-blank`, `draft`, the 06 note, `pack` and `issue`.
- A blank it never initialized stays reserved. Nobody else may take it unless Prime assigns it again.
- Work already done stays valid. Prime may pack a drafted pass, issue a packed pass, and withdraw an unclaimed pass.
- A page lock held by the sub-lead is released by Prime with the existing override (`src/cmd.rs:640`).
- To drop one page only: revoke the set, assign a new set without that page. Two entries. No partial-revoke flag in this slice.

### 3.7 One paste-ready prompt from wf

`wf builder-prompt <page> <NN> [--os windows|linux]` (read only).
- Prints from the sealed pack entry only: `branch`, `start`, `return_file`, may-touch, `pack_hash`, `checks`, `remote`, `kit_branch`.
- Template: the 0424 hand-written `BUILDER-PROMPT.md` shape, put into wf next to the other templates (`src/render.rs:298`).
- Refuses to print if the pack has no kit branch. No `<kit branch>` placeholder.
- `issue` records `builder_prompt_hash`, so `wf verify` can show the printed prompt still matches.
- One source for the branch: the set's `branch_prefix` limits the pack, the pack records `branch`, the prompt prints it, and `wf return` refuses any other branch (`src/cmd.rs:728`).

### 3.8 One board row

`pass_next` (`src/status.rs:29-40`) gets new cases for the `draft` and `pack` tails. The board row (`src/board.rs:510`) already prints it. Add who acts, and the proof.

- Draft tail: `acts: Codex-2 (set 0400 entry 8) | next: wf pack ...`
- Pack tail, not issued: `acts: Codex-2 (set 0400 entry 8) | next: wf issue ...`
- Pack tail, issued: `acts: builder Grok-5 | next: wf claim ... | proof: issue entry N hash ..., by Codex-2, set 0400 entry 8`
- A reserved blank that is not initialized shows as one line under its band door: `blank 90.50.10.0425 reserved for Codex-2 (set entry 8)`.
- Board is read only and runs no git. It also prints `git show packs:pages/<page>/log.jsonl`.
- Labels follow D152: "claimed by" and "lock held by". No bare "holder".

`wf claim` is not gated on `issue` in this slice.

## 4. Worked examples

Set: existing page `90.50.10.0424`, blank `90.50.10.0425`. Both in band 04xx, door `90.50.10.0400`.
- 0425 has no page on packs `2d270b2c`. It is an example address, to confirm free before real use.
- 0424 has 05.03 packed and published by Prima (entries 41-52). So the new work is on the blank.
Names: Matthew (person), prima (Prime), Codex-2 (sub-lead), Grok-5 (builder), prima-check (checker).
**All entry numbers below are illustrative.** Shape is from the real logs. Hashes are shortened.

### 4a. Prime grants a set: one existing page and one blank

```
wf assign-set 90.50.10.0400 Codex-2 --pages 90.50.10.0424 --blanks 90.50.10.0425 \
  --blank-paths src/board.rs,tests/page_0424.rs --branch-prefix grok5/0425- \
  --ref tNNNu --as prima
```
Band door log:
```
8 prima prime page-set {"sublead":"Codex-2","pages":["90.50.10.0424"],"blanks":["90.50.10.0425"],"blank_paths":["src/board.rs","tests/page_0424.rs"],"branch_prefix":"grok5/0425-","ref":"tNNNu","revoke":false}
```
Prints: `set for Codex-2 on 90.50.10.0400 entry 8: pages 90.50.10.0424; blanks 90.50.10.0425. It may init-blank, draft, pack, issue there. It may not sign off, close or publish-pack.`

### 4b. The sub-lead inits the blank and issues

```
wf init-blank 90.50.10.0425 --title "board labels, second page" --as Codex-2
```
0425 log:
```
1 Codex-2 delegate init {"address":"90.50.10.0425","title":"board labels, second page","person":"matthew","prime":"prima","grant":["src/board.rs","tests/page_0424.rs"],"grant_ref":"tNNNu","from_set":{"door":"90.50.10.0400","entry":8,"hash":"5c1d..."}}
```
Then the usual loop, run by Codex-2:
```
wf lockout 90.50.10.0425 04 --reason "06 note" --as Codex-2
wf face-write 90.50.10.0425 06 --text "..." --as Codex-2
wf release 90.50.10.0425 --as Codex-2
wf lockout 90.50.10.0425 04 --reason "draft 05.01" --as Codex-2
wf draft 90.50.10.0425 --file draft-05.01.md --as Codex-2
wf release 90.50.10.0425 --as Codex-2
wf lockout 90.50.10.0425 05 --reason "pack 05.01" --as Codex-2
wf pack 90.50.10.0425 1 --branch grok5/0425-board-2026-12-08 --as Codex-2
wf release 90.50.10.0425 --as Codex-2
wf issue 90.50.10.0425 1 --as Codex-2
wf builder-prompt 90.50.10.0425 1 --os windows
```
0425 log:
```
2 Codex-2 worker   lockout {...}
3 Codex-2 delegate face    {"face":"06","mode":"append","section":"note",...}
4 Codex-2 worker   release {...}
5 Codex-2 worker   lockout {...}
6 Codex-2 delegate draft   {"pass":1,...}
7 Codex-2 worker   release {...}
8 Codex-2 worker   lockout {...}
9 Codex-2 delegate pack    {"pass":1,"pack_hash":"3f9a...","branch":"grok5/0425-board-2026-12-08","start":"1034432b..."}
10 Codex-2 worker  release {...}
11 Codex-2 delegate issue  {"pass":1,"pack_entry":9,"pack_hash":"3f9a...","builder_prompt_hash":"c71e...","branch":"grok5/0425-board-2026-12-08","set":{"door":"90.50.10.0400","entry":8},"by":"Codex-2"}
```
`wf issue` prints: `issued 05.01 at entry 11 (set 0400 entry 8). published 90.50.10.0425.05.01 to packs (...)`.
The publish step commits `pages/90.50.10.0425` by path, so the init and the grant link go to `packs` with it.

Face 01 on a blank is empty. Prime writes it before the sub-lead drafts, or the draft's done-when is used (open point, section 9).

Board row:
`90.50.10.0425 ... | claimed by none | lock held by none | step pack (issued) | acts: builder Grok-5 | next: wf claim 90.50.10.0425 01 | proof: issue entry 11 hash ab12cd34ef56, by Codex-2, set 0400 entry 8`

### 4c. The builder returns

Unchanged wf.
```
12 Grok-5 worker  lockout {...}
13 Grok-5 builder claim   {"pass":1}
14 Grok-5 worker  release {...}
15 Grok-5 worker  lockout {...}
16 Grok-5 builder return  {"pass":1,"branch":"grok5/0425-board-2026-12-08","commit":"9d2c...","file":".workshop/returns/90.50.10.0425.05.01.md","hash":"7b10...",...}
17 Grok-5 worker  release {...}
```
`wf return` still refuses any other branch or file (`src/cmd.rs:728`, `:732`). Codex-2 has no part in claim, return or check.

### 4d. The checker opens the exact return

```
wf intake
wf check 90.50.10.0425 1 --as prima-check
```
The check header (new, read only) prints:
`return entry 16, hash 7b10..., commit 9d2c... | pack entry 9, hash 3f9a... | issued entry 11 by Codex-2 under set 0400 entry 8 | page from set 0400 entry 8`
The check runs the pack's `checks` at that exact commit (`src/cmd.rs:1029`).
- prima-check is not the claim holder (`src/cmd.rs:1010`).
- If Codex-2 ran `wf check`, it is refused: it drafted, packed and issued the pass (axiom 9).
```
18 prima-check worker  lockout {...}
19 prima-check checker check   {"pass":1,"verdict":"pass",...}
20 prima-check worker  release {...}
```
Then Prime only: `wf signoff`, `wf close`. Close is refused for anyone but Prime (new `must_be`).

### 4e. An out-of-set page is refused

Codex-2 tries a page not in its set (0426):
```
wf draft 90.50.10.0426 --file d.md --as Codex-2
refused: only the prime (prima) may do this, not Codex-2 (no live page-set on 90.50.10.0400 names Codex-2 and 90.50.10.0426)
```
Codex-2 tries a blank it was not given:
```
wf init-blank 90.50.10.0428 --title x --as Codex-2
refused: 90.50.10.0428 is not a blank in a live page-set for Codex-2
```
Prime tries to put a used address in the blanks:
```
wf assign-set 90.50.10.0400 Codex-2 --blanks 90.50.10.0426 ... --as prima
refused: 90.50.10.0426 already exists; list it under --pages or pick another blank
```
Address in another band:
```
wf assign-set 90.50.10.0400 Codex-2 --pages 90.50.10.0701 ... --as prima
refused: 90.50.10.0701 is not in band 90.50.10.04xx
```
After revoke:
```
wf assign-set 90.50.10.0400 Codex-2 --revoke --ref tNNNu --as prima
wf pack 90.50.10.0425 2 --as Codex-2
refused: the page-set for Codex-2 on 90.50.10.0400 was revoked at entry 9
```
Each refusal writes nothing ("refused, nothing written", `src/page.rs:275`).

### 4f. A retried issue (idempotent)

```
wf issue 90.50.10.0425 1 --as Codex-2
already issued at entry 11. nothing new to publish under pages/90.50.10.0425
```
Exit 0. No second entry.

After a failed push (entry 11 written, push failed once):
```
wf issue 90.50.10.0425 1 --as Codex-2
recorded at entry 11, not on packs yet. pushing again (never forced)...
published 90.50.10.0425.05.01 to packs (...)
```
Still no second entry.

## 5. What stays Prime-only

- `signoff` and `close`, on every page, in or out of a set.
- `publish-pack` by name. (`wf issue` is the delegated verb. D153 allows it inside a set.)
- `set-prime`, `withdraw`, the page-level `grant`, `halt`, `resume`, breaking a lock (`release --override`).
- Assigning or revoking a page set: Prime or the person.
- Writing faces 01, 02, 04 and 08.
- Rulings. Only Matthew approves a rule.
- The independent check. The sub-lead may never check what it drafted, packed or issued.

## 6. Risks and how revoke works

| Risk | What stops it | What does not |
|---|---|---|
| A sub-lead lets a bad pack out | The pack is sealed by `pack`. `issue` copies only that. Check, Prime signoff and close still decide. Prime may `withdraw` an unclaimed pass. | A bad pack stays in the log. |
| Names are self-declared (`--as`) | Nothing yet. D139: sign-in not secured. D142: keys later. | The grant guards honest actors and records the dishonest ones. wf also cannot stop a git push to `packs` by hand. |
| Two writers on the band door, or on one page | `git push` is never forced. A second writer is refused until it pulls. | A forked log cannot be merged. Axiom 1: halt and raise it. |
| Band door not in the folder | Delegate acts are refused (fail closed). | Prime can still act. |
| Old wf reads a log with `page-set` or `issue` | Nothing. It refuses the log. | Move the pin (needs Matthew's yes) before the first set. |
| Blank page has empty face 01 | Prime writes it, or the draft's done-when is printed. | Today the pack prints face 01's done-when (friction 2). |
| Sub-lead also builds | `claim` is refused for it. | A second name run by the same person. A people rule. |
| Many lock commands | None in this slice. Today each face write, draft and pack needs its own lockout and release (friction 4: 12 commands for one issue). | A smaller lock rule is a later pass. |

Revoke: see 3.6. One entry on the band door ends the set for every page in it.

## 7. Tests to add

`tests/page_sublead_set.rs`
- `prime_assigns_set_with_existing_and_blanks`
- `blank_count_is_written_as_exact_addresses`
- `set_refuses_other_band_used_blank_and_door_address`
- `stranger_cannot_assign_or_revoke`
- `revoke_ends_set_for_every_page_in_it`

`tests/page_sublead_blank.rs`
- `sublead_inits_listed_blank_only`
- `blank_init_records_from_set_door_entry_hash`
- `blank_init_prime_is_band_door_prime`
- `second_init_of_same_blank_refused`

`tests/page_sublead_powers.rs`
- `sublead_drafts_packs_issues_on_pages_in_set`
- `sublead_refused_outside_set`
- `sublead_refused_claim_signoff_close_publish_pack`
- `close_requires_prime`
- `issuer_may_not_check_its_own_pass`
- `return_file_is_always_in_pack_scope`
- `door_missing_refuses_delegate_act`

`tests/page_sublead_issue.rs`
- `issue_by_sublead_records_then_publishes` (bare git repo as `packs`)
- `issue_retry_writes_no_second_entry`
- `issue_push_failure_then_retry_finishes`
- `refused_issue_writes_nothing`

`tests/page_sublead_board.rs`
- `next_names_the_actor_before_and_after_issue`
- `board_row_shows_proof_entry_and_set`
- `reserved_blank_shows_under_band_door`
- `builder_prompt_matches_pack_branch_start_hash`
- `check_header_names_return_pack_issue_and_set`

Also keep green: `tests/page_pack_delegate.rs`, `tests/page_0424.rs`, `tests/wf.rs`.
Linux baseline: one known failure, `old_override_survives_succession_and_failed_build_does_not` (also fails before; not new).

## 8. Estimated pack size and order

About 500 lines of Rust and 600 lines of tests. Four passes, one open at a time, because they share `src/cmd.rs` and `src/page.rs`.

| Pass | Job | May touch | Size |
|---|---|---|---|
| **05.01 (first)** | Page set on the band door: `assign-set`, `page-set` kind, revoke. `init-blank` with `from_set`. | `src/page.rs`, `src/cmd.rs`, `src/lib.rs`, `tests/page_sublead_set.rs`, `tests/page_sublead_blank.rs` | ~160 Rust, ~200 test |
| 05.02 | Powers in the set: draft, 06 note, pack, return-file scope, claim refusal, checker rule, `close` Prime check | `src/cmd.rs`, `src/lib.rs`, `tests/page_sublead_powers.rs` | ~140 Rust, ~200 test |
| 05.03 | `issue` kind and command, retry rule | `src/page.rs`, `src/cmd.rs`, `src/lib.rs`, `tests/page_sublead_issue.rs` | ~110 Rust, ~150 test |
| 05.04 | Board row, reserved blank line, builder prompt, check header | `src/status.rs`, `src/board.rs`, `src/render.rs`, `src/cmd.rs`, `tests/page_sublead_board.rs` | ~110 Rust, ~100 test |

**First pass: 05.01, the page set and `init-blank`.** Why: it writes the grant D153 describes, and it changes no power. No one can do more after it than today. It proves the set, blanks and revoke before any power is widened.

Mapping to the frame: this slice's 05.01 covers the grant part of frame 05.02 (`assign`) and 05.03 (listed children only), done on the band door instead of a lead page. Its 05.02 covers frame 05.01 (`close` Prime) and the grant half of 05.04. Frame 05.05, 05.06 and 05.08 (lead return proof, child close, three levels) are untouched.

## 9. Decision: decided by D153

The question was: may a sub-lead that Matthew names in a recorded grant issue a sealed pack on one page?
D153 answers it for a granted **page set**: yes. The sub-lead may draft, pack and issue inside the set. The independent check, Prime signoff, close and `publish-pack` stay with Prime.

One smaller point is still open: **who writes face 01 on a blank page?**
- Proposed: Prime writes face 01 when it assigns the set, or before the sub-lead drafts. The sub-lead does not.
- Other: the pack prints the draft's own done-when when face 01 has none. That is a wf change (friction 2).
- Why it matters: a blank page has no face 01, so its pack prints no done-when today.

## 10. Conflicts flagged (not resolved here)

1. **`publish-pack` and issue for sub-leads.** D153 supersedes the Nov 29 "only Prime issues" part for granted page sets. It touches:
   - `docs/plan/SUB-LEADS.md:26-27` and `:73` (the "push to `packs`" line; the task named line 72);
   - `docs/spec/WF-SUBLEAD-PYRAMID.md` sections 3-4 (`publish-pack` stays parent / Prima only);
   - Dec 1 ruling C8 (`docs/design/DECISIONS-INDEX.md:237`);
   - D150 (`docs/design/DECISIONS-INDEX.md:208`);
   - frame pass 05.07.
   This design keeps `publish-pack` Prime-only by name. The delegated verb is `wf issue`. Those texts still need a strike or a note.
2. **Pyramid Q4** (Nov 28): "Yes, it closes its children, never its own page". D153: close stays with Prime. New conflict. D153 is later and is a Director ruling, so it wins unless Matthew says otherwise. Frame 05.06 (`child_close_by_parent_prime`) needs his look.
3. **Frame 05.03** sets the child `--prime` to the sub-lead. This slice copies Prime from the band door, so Prima stays Prime. Same conflict as item 2.
4. **`wf pack` in D150.** D150 lists `wf pack` as Prime-only. Live wf already lets a recorded delegate pack (`src/cmd.rs:392`). D153 also allows it in a set.
5. **Where the set lives.** Pyramid Q1 puts the `assign` link on the lead page and face 08. This slice puts it on the band door, because a blank has no log yet and a set can span pages. Not a contradiction. It is a different home for the same link.
6. **D139 / D142.** Names are not secured, so the grant is an honest-actor rule for now.

## 11. Not checked

- I did not build or run wf. Every cite is from reading the source at `1034432b` and logs on packs `2d270b2c`.
- Whether 0425 is free on every branch. It has no page on packs.
- Whether a band door always exists for a band. 0400 and 0700 exist.
- Lock rules for the band door write: `page-set` is not in the lock-checked list I read (`src/page.rs:386`). The build pass must confirm.
- Whether `wf intake` carries `issue` and `page-set` entries across folders.
- Whether every reader of `role` accepts `delegate`.
- Line counts and pass sizes are estimates.
