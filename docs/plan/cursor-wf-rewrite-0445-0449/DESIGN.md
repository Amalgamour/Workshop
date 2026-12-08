# DESIGN — the new wf (complete)

SCAFFOLDING. Not a wf page. Prima imports with wf if Matthew keeps it.

Plain words. Short lines.
Pin today (unchanged until Matthew yes): `1034432b` (D151).
This file is the whole design. You should not need the other pages to understand it.
Authority for building it later: D153 page-set, D156 sub-lead work loop, D157–D159 rulings.

---

## 1. What wf is

wf is the Workshop workflow tool on GitHub.
The log `pages/<page>/log.jsonl` is the only truth.
People and models never hand-edit page files; they run wf.
wf stays the authority until a later clerk takes claim/return (CD-D4).
This redesign does not move claim/return to a clerk.

One sentence: wf packs exact jobs, keeps one worker per page, records every hand-in, refuses what is out of grant, and never lets a model close its own work.

---

## 2. Roles and rights

| Role | May | May not |
|---|---|---|
| Director (Matthew) | grant rules, override abandoned locks via person path, approve pin moves | — |
| Person | init-page, grant paths, set-prime (with Prime), lock override | build as builder on own lead page when acting as lead |
| Prime (Lead/Prima) | draft, pack, issue, publish-pack, signoff, close, assign-set, withdraw, face writes | build the same pass it will close |
| Sub-lead (in a page-set) | init-blank, draft, pack, issue, publish-pack **for set pages only** (D156); write worker prompts; judge against goals/MVP | close, signoff, grant, set-prime, publish outside set, claim, check a pass it issued |
| Builder | claim, work in may-touch, return, lockout own session | check own pass; close; pack |
| Checker | check another view’s return | be the builder of that pass |
| Claude | design text only | Workshop code (t724u) |
| Compute (wf) | fill hashes, times, pins, refusals, board views | invent missing facts |

Close and signoff stay with Prime (D141, D156).
A sub-lead never closes.

**Sub-lead claim (settled by Prime, Matthew may override):** A sub-lead may NOT claim a pass in its own page set. It drafts, packs, issues, writes worker prompts and judges against goals and MVP; workers build. Builder is not judge (C30). **No exception inside the set.** Outside its set it is just any worker by normal assignment — no special rule.

---

## 3. States of a pass

Tails (CD-D36; `page.rs` today):

`draft` → `pack` → `open` → `return` → `review` → bare/`closed`

Also: `withdrawn` (final for that NN; next work is a new draft).

| Tail | Meaning | Next (new design) |
|---|---|---|
| draft | pack text drafted, not sealed | pack |
| pack, **not issued** | sealed, not handed out | **issue** (not claim) |
| pack, **issued** | handed out | claim |
| open | builder holds claim | return |
| return | waiting check | check |
| review | checked | signoff then close |
| withdrawn | abandoned packed pass | new draft |
| closed | done | nobody |

Today at pin `1034432b`, `status.rs:33` says claim at pack. That is wrong for the new design (see §9).

Failed check: tail stays `review`; the **claim name remains** after return (pin `page.rs` keeps it so check can refuse the builder — today and new). Fail does not reopen Working. Second fail elevates (`cmd.rs:1065–1066`). No Working reopen (D144 / C18).

---

## 4. Commands (today → new)

Pin cites are at `1034432b`. “New” is what the redesign requires.

### 4.1 Unchanged in role (kept)

| Command | Today (cite) | New |
|---|---|---|
| `init-page` | person only; `--as` must match `--person` (`cmd.rs:190–220`) | same; blanks use `init-blank` instead |
| `set-prime` | person or current prime (`cmd.rs:222–227`) | same; sub-lead may not |
| `grant` | person only (`cmd.rs:229–230`) | same |
| `set-pack-delegate` | person or prime; pack only (`pack_delegate.rs`) | kept; page-set is the wider grant |
| `halt` / `resume` | prime or person | same |
| `try-out` | read-only lock probe (`cmd.rs:618`) | same |
| `status` / `board` / `observe` / `verify` | read-only | board/next text updates (§9) |
| `intake` | HELP/comment say prime (`lib.rs:50`, `cmd.rs:876`); function takes **no actor** and dispatch does not check (`cmd.rs:879`, `lib.rs:151–152`) | harden later (C25); until then do not claim it is enforced Prime-only |
| `elevate` / `answer` | elevate items; answer elevations | same |
| `withdraw` | prime; pack; no claim (`cmd.rs:489–499`) | same; prefer for stale capacity |

### 4.2 Changed

| Command | Today | New behaviour | Who | Refuses |
|---|---|---|---|---|
| `draft` | Prime only (`cmd.rs:276`) | Prime **or** page-set sub-lead for pages in set | Prime / set sub-lead | outside set; non-Prime without set |
| `pack` | Prime or pack-delegate (`cmd.rs:392` `must_may_pack`) | same actors **plus** set sub-lead; done-when from **pack field** not face 01; return_file path auto-in-scope; default `templates: 5`; record wf pin SHA; optional `check-tier` / `pack-mistakes` | Prime / delegate / set sub-lead | out-of-grant paths (except return file); stale pins; empty jobs |
| `claim` | any; needs tail pack (`cmd.rs:470–482`) | needs matching **`issue`** entry; set sub-lead may **not** claim in its own page set (Prime settle) | non-sub-lead worker | not issued; withdrawn; already claimed; set sub-lead actor |
| `return` | claim holder; branch/file/commit (`cmd.rs:718+`); return file exempt via `ch.path != file` filter (`cmd.rs:742`) | same + why-first when templates 5 (`parse_return` `:697`); may record `pack-typo` (D157) | claim holder | wrong branch/file; outside may-touch |
| `check` | not claim holder (`cmd.rs:1010`; claim name still set after return) | also refuse issuing sub-lead; honor `check-tier` light vs full (D159); never zero; checker may raise light→full via `--raise-full` **only** when the pack names a separate `full-checks:` (or `checks-full:`) suite — raise runs that suite, **never** the light `smoke` | other view | builder (by claim name); issuing sub-lead; already passed check; raise without a named full suite |
| `signoff` | Prime (`cmd.rs:1072–1074`) | same | Prime | non-Prime; wrong tail |
| `close` | **no** Prime `must_be` (`cmd.rs:1130–1157`); role logged `"tool"` (`:1155`) | **must_be(prime)** (D141) | Prime | non-Prime; no signoff |
| `publish-pack` | HELP says prime; code refuses delegate only (`lib.rs:218–220`; `cmd.rs:857–873`) | Prime **or** set sub-lead for set pages (D156); strangers refused | Prime / set sub-lead | outside set; delegate-only stranger |
| `lockout` | faces 01/04/05; one holder (`cmd.rs:605–615`) | add `--session issue` (D158) | worker | second lockout |
| `release` | holder or override (`cmd.rs:638–658`) | add `--session issue` end | holder / Prime|person override | wrong holder |

### 4.3 New commands / kinds

| Command / kind | What it does | Who |
|---|---|---|
| `assign-set` / log `page-set` | On band door: list pages + blanks + blank_paths + branch_prefix + ref; revoke entry | Prime or person on door |
| `init-blank` | Create listed blank; `from_set` link; page Prime stays Prima; grant from set | set sub-lead or Prime |
| `issue` / log `issue` | Append issue entry (pack_hash, prompt hashes, branch, by, set). **Does not** publish | Prime or set sub-lead |
| `builder-prompt` | Read-only print from sealed pack | anyone with read |
| `override-decline` | Seat kind in `page.rs` KINDS; record override without rewriting decline | Prime or person |
| `unclaim` / log `unclaim` | Clear a stuck open claim with a why; does not rewrite history of the claim entry | **Prime only** (C35 / Q8 safe default) |

New kinds must be added to `page.rs` KINDS (`:203–204` today). Old binaries refuse unknown kinds — pin move needs Matthew yes after trial.

---

## 5. Pass loop (happy path)

1. Lock: `lockout … --session issue` (D158).
2. Face notes if needed (catch 64: note before step).
3. `draft` → `pack` (templates:5; done-when on pack; may-touch without forcing return file into grant).
4. `issue` (log only — appends `issue`; does **not** publish).
5. `publish-pack` (separate git act to `packs`; **no log kind**; Prime or set sub-lead).
6. `builder-prompt` (same turn as hand-off; read-only; **no log**).
7. `release --session issue` (or after hand-off per pack note).
8. Builder `claim` (only after issue).
9. Work; `return` (why-first; optional `pack-typo` notes per D157).
10. Checker `check` (other view ≠ builder and ≠ issuing sub-lead; tier from pack; never zero).
11. Prime `signoff` → `close` (role logged `prime`).

Withdraw anytime before claim while tail is pack (prefer withdraw before issue when reclaiming capacity).

Full command/log sequences for three real shapes: `WALKTHROUGH.md` (code / light docs / non-blocking typo).

---

## 6. Pack template (new)

Fields (PAGE-0448): page/pass, title, prime, predecessor, repo, start, branch, return file, may-touch, must not, axioms, outcome, overview, builder, checker, close, jobs, checks, done-when (**prints**), stop if, pins, sources, pack hash, wf pin used, issue, templates, **check-tier**, **pack-mistakes**, **smoke**.

Rules:
- Done-when comes from the pack field (not face 01 scrape). Today prints from face 01 (`cmd.rs:425` `done_when_lines`).
- Official return file may be listed in may-touch even when outside the page grant; pack treats that path as in-scope (F1). Today pack checks every may-touch path at `cmd.rs:405` (so listing return_file outside grant fails — the case to fix). Return-time exempt remains at `cmd.rs:742`.
- New packs use `templates: 5` (today default `"4"` at `cmd.rs:371–384`).
- Every pack names checker; close says Prime only.
- `check-tier: full` (default) or `light` + why (D159).
- `pack-mistakes:` tells builders the D157 question.
- No Prime packing recipe in builder overview (catch 39).
- Branch is the real builder branch (catch 43).
- No in-place re-pack (D157).

### What made old packs good (kept)
Dense overview with cites; picture outcome; testable wNN; narrow may-touch; real stop-if; honest `(set at pack)` holes; frame before jobs.
Plus: named checker, Prime closes, numbered done-when.

---

## 7. Return template (new)

Why-first order when templates 5: why → status → did → issues.
Statuses: done | partly-done | declined | need | blocked.
Decline allowed; do not mark done.
Pack review look-back required.
Unprompted / overflow last.

**D157 pack-typo** (per job or pack notes):
`pack-typo: wNN | blocking=yes/no | note: …`
- blocking=no → continue; note required.
- blocking=yes → that item not done; request new pass.
- No `wf re-pack`.

Checker reads pack-typo notes; may fail a waved blocking typo.

---

## 8. Check tiers (D159)

**Never zero check** (axiom 9).

**Small** (all must hold) for `check-tier: light`:
1. may-touch only under `docs/` **or** one named non-runtime file outside `docs/` (Q6 settled: allowed if not under `src/`, not under `tests/`, and not template-law; pack must say why), and
2. no `src/`, no `tests/`, no log-kind/grant/board/pin/template-law changes, and
3. pack names `check-tier: light` with a one-line why.

**Any `tests/` path in may-touch is full** (Prime settle on Q6/T22). One file under `tests/` is never a light check.

**Light check:** other view ≠ builder; read return + diff + done-when; run optional `smoke` (or `smoke: none` + why); write check entry with verdict.

**Full check (default):** suite named in pack `checks:` / `full-checks:`; OS-true; able to fail; H1 separates test ok vs acceptance.

Packer sets tier. Checker may **raise** light→full only if the pack named a separate full suite (`full-checks:`). Raise runs that suite. **Raise never falls back to `smoke`.** Nobody lowers mid-pass.

### Checks must not go green on zero tests

Every pack `checks:` command must **fail** if its named test is missing or runs **0** tests.
Pattern (Rust): wrap each named test as `bash -lc 'o=$(cargo test --test <file> <exact_name> -- --exact 2>&1); echo "$o"; echo "$o" | grep -qE "test result: ok\. [1-9][0-9]* passed"'` so the checker confirms at least `1 passed` and treats `0 passed` / `running 0 tests` as a fail (exit non-zero).
**Join multiple check commands with `&&`, never `;`.** A `;` join lets an early zero-run be ignored when a later command exits 0.
Do not use a prefix filter that silently matches older tests (`close_`, `v4_return`).
Never emit bare `cargo test` lines without the zero-test wrapper (C12 / pack generator / pack `0448-05.01`).
Docs smoke must fail if its file is absent; join docs smoke steps with `&&` too.

---

## 9. Lock (D158)

One lock covers the whole **issue sequence**.

Shape:
1. `wf lockout <page> --face 05 --reason "issue-sequence <NN>" --session issue --as <who>`
2. Same worker may face-write notes, `draft`, `pack`, `issue` without mid release.
3. `wf release <page> --session issue` ends it.
4. Foreign workers refused. **Locks do not expire today** (no idle timeout in lockout/release on pin `1034432b`). Q7 settled by Prime: none; do not invent a timeout (T13).
5. Catch 64: note before step still inside the session.
6. Abandoned open claim (T19): one open claim still blocks another (`page.rs` today). **Pin truth:** `halt` refuses while any pass is open (`cmd.rs:92–93`); `withdraw` refuses once a claim exists (`cmd.rs:494`). Those are **not** a rescue for a stuck claim. **New design:** Prime-only `unclaim` (C35) appends a logged why and clears the claim so another worker may claim; see §4.3. **Q8 is with Matthew** — do not issue pack `0447-05.09` until he rules.

---

## 10. Board and next steps

Columns follow D152 words when Codex-2 relabel lands: **claimed by**, **lock held by** (not bare `holder` — today `board.rs:510`).

Next text (new):
- draft → pack
- pack not issued → **issue**
- pack issued → claim
- open → return
- return → check
- review → signoff / close
- withdrawn → new draft

Until D152 merges, next-string edits stay in `status.rs` (avoid fighting `board.rs` labels).

Show issued vs packed-not-issued.
Show returns waiting check with evidence links when possible (Hemi H2).

---

## 11. Logs

Append-only. Publish is prefix-extension to `packs` (never forced) and writes **no log entry** (git only; same as today).
New kinds: `page-set`, `issue` (and seated `override-decline`).
Actor is the real name. Set sub-lead / delegate packs log role **`delegate`**, not fake `prime` (today pack always logs `"prime"` at `cmd.rs:465`).

`issue` does **not** run publish. Publish is a separate act (FC8 settled; D156 who-may).
`builder-prompt` is read-only and writes no log entry.

---

## 12. Page-set (D153 / D156)

Grant is a **page set** on the band door: existing pages + pre-auth blanks.
Inside set: draft, pack, issue, publish-pack for those pages.
Outside: refuse.
`init-blank` only for listed blanks; page Prime stays Prima.
Close / signoff stay Prime.
Pyramid Q4 (sub-lead closes children) yields to D156 (Prime closes).

Until page-set is in wf, D156 proxy: sub-lead runs Prime-only steps for its pages with note `proxy for Prime under D156 (under construction)`.

---

## 13. Typo handling (D157)

No in-place re-pack.
Builder finds mistake in sealed pack → “Does this stop work item N?”
- No → `pack-typo` note; continue.
- Yes → return that item; request new pass.
Withdraw still exists for abandoned packed passes.

---

## 14. Rollout and rollback

1. Build feature wf stacking the change passes (one order: see §16).
2. Trial on **throwaway** addresses only (do not `issue` on live Stage 1 pages until pin accepted). Prefer: do not publish `issue` / `page-set` kinds onto pages you still need to read with the old pin.
3. Prove old pin refuses new kinds; new binary reads old logs.
4. Land Codex-2 D152 relabel before pack `0447-05.10` edits `board.rs:27` Ready next (keeps D152 words `claimed by` / `lock held by`; only changes the Ready **next** from bare claim to issued/claim).
5. Matthew yes → move `workflow` pin.
6. Rollback:
 - If trial fails: **do not move** the pin. Leave `workflow` at `1034432b`.
 - If the pin already moved and breaks: Director may point `workflow` back to `1034432b`.
 - **Load limit:** the old binary at `1034432b` **cannot load** a page log that already contains unknown kinds such as `issue` or `page-set`. Pointing the pin back does not make those pages readable on the old tool.
 - **Safe procedure:** (a) keep live pages free of new kinds until the pin move is accepted; (b) if new kinds already landed, keep a new-binary checkout to read/freeze those pages, stop further `issue` entries, and only roll the pin after a fix pin or after those pages are closed/archived under the new binary; (c) never force-push packs; never rewrite history.

This design does **not** move the pin.

Builder checklist file for the docs pass: `ROLLOUT-CHECKLIST.md` (created by pack `0445-05.01`; smoke points at that file, not at DESIGN/REPORT).

---

## 15. Neighbours (out of scope)

| Work | Rule |
|---|---|
| Codex-2 0424.05.03 board relabel (D152) | Leave alone; assume labels |
| Codex-2 0427 punch clock (D148–D150) | Do not plan |
| v17 clerk / guardian | Later; wf stays authority |

---

## 16. Build order (summary)

**One serial order** (predecessors match; no second list):

1. `0447-05.01` → 2. `0447-05.02` → 3. `0448-05.01` → 4. `0447-05.03` → 5. `0448-05.02` → 6. `0447-05.04` → 7. `0447-05.05` → 8. `0447-05.06` → 9. `0448-05.03` → 10. `0448-05.04` → 11. `0447-05.07` → 12. `0447-05.08` → 13. `0447-05.09` (unclaim C35) → 14. `0447-05.10` (board Ready next after D152) → 15. `0445-05.01`

`0448-05.01` lands **before** `0447-05.03` (both touch render/cmd/templates). Details: `CHANGE-PLAN.md` (C01–C36; C19 dropped).

---

## 17. Questions

### Settled by Prime (safe defaults locked)

| # | Question | Settled answer |
|---|---|---|
| Q3 | Seat templates:5 for all new packs now? | **Yes.** New packs use templates 5; a draft that names 4 still packs as 4; legacy 4 returns still parse. |
| Q6 | May one file outside `docs/` be a light check? | **Yes** if it is not under `src/`, **not under `tests/`**, and not template-law, and the pack says why. **Any `tests/` change is full** (T22 settled). |
| Q7 | Idle timeout for issue-session? | **None.** Locks do not expire on pin `1034432b`. Do not invent a number. |

### Still with Matthew

| # | Question | Safe default until he rules |
|---|---|---|
| Q8 | Add Prime-only `unclaim` for stuck open claims? | **Yes (safe default).** Pin halt/withdraw cannot free an open claim (`cmd.rs:92–93`, `:494`). C35 / pack `0447-05.09` — **do not issue until Matthew rules.** |

All FC1–FC12 are settled (see PAGE-0449).
Sub-lead claim ban: settled by Prime (above); **no exception** inside the set; Matthew may override.

---

## 18. Cite index (pin 1034432b) — re-verified Loop 2

Every cite below was opened with `git show 1034432b:<file>` and the named line was read.

| Topic | Cite | What the line is |
|---|---|---|
| HELP / publish wording | `lib.rs:22–53`, publish at `:48` | HELP string ends at 53 (Args at 55); publish says prime |
| HELP close (no prime) | `lib.rs:36` | `close` HELP does not say prime |
| publish refuse delegate | `lib.rs:218–220` | dispatch refuse_if_delegate then publish_pack |
| must_be | `cmd.rs:69–71` | prime/person gate |
| init_page person | `cmd.rs:190–220` | `--as` must match `--person` |
| set_prime | `cmd.rs:222–227` | person or current prime |
| grant person | `cmd.rs:229–230` | must_be person |
| draft fn / Prime must_be | `cmd.rs:274` / `:276` | draft starts 274; must_be prime at 276 |
| pack_templates default 4 | `cmd.rs:371–384` | empty → `"4"`; 5 allowed if named |
| pack / must_may_pack | `cmd.rs:390` / `:392` | pack calls must_may_pack (not must_be) |
| pack may-touch vs grant | `cmd.rs:405` | every may-touch path must be inside grant |
| done_when from face 01 | `cmd.rs:425` | `done_when_lines(&f01.text)` |
| pack role always "prime" | `cmd.rs:465` | even when delegate packs |
| claim | `cmd.rs:470–482` | tail pack; first claim wins; no issue gate |
| withdraw | `cmd.rs:489–499` | prime; pack; no claim |
| lockout | `cmd.rs:605–615` | faces 01/04/05; one holder |
| try_out | `cmd.rs:618–636` | read only |
| release | `cmd.rs:638–658` | holder or override (**ends 658**) |
| why_first gate in parse_return | `cmd.rs:697` | `why_first = ver == "5"` |
| return / exempt filter | `cmd.rs:718–744` (filter `:742`) | `ch.path != file && !inside(...)` |
| publish_pack | `cmd.rs:857–873` | needs branch `packs` |
| intake | `cmd.rs:879` | prime fetch returns |
| check ≠ builder | `cmd.rs:1010` (recheck `:1058`) | builder may not check |
| second fail elevate | `cmd.rs:1065–1066` | elevate after ≥2 fails |
| signoff Prime | `cmd.rs:1072–1074` | must_be prime |
| close no Prime must_be | `cmd.rs:1130–1157` | role logged `"tool"` at `:1155` |
| override_decline unseated | `cmd.rs:1165–1174` | kind not in KINDS yet |
| KINDS (21, no issue/page-set) | `page.rs:203–204` | ends with pack-delegate |
| pass_next pack→claim | `status.rs:33` | no issue step |
| board holder word | `board.rs:510` | `holder {}` in book line |
| COLUMNS Ready→claim | `board.rs:27` | pack column next = claim |
| may_pack / must_may_pack / refuse | `pack_delegate.rs:12–40` | comment `:16–17` is **stale** (pack already uses must_may_pack) |

### Cite fixes (Loop 2)

| # | Was | Fix | Why |
|---|---|---|---|
| F1 | `release` `cmd.rs:638–670` | `638–658` | `:660+` is `ret_change_paths`, not release |
| F2 | cite index `lockout / release` `605–670` | split lockout `605–615`, release `638–658`, try_out `618–636` | one range hid three functions |
| F3 | return exempt `718–742` only | keep filter `:742`; range to `:744` for `need(...)`; add why_first `:697` | exempt was right; parse_return gate was missing |
| F4 | `pack_delegate.rs:14–40` | `12–40`; note stale comment `:16–17` | `:14` is only a closing `}`; comment still says pack calls `must_be` but `cmd.rs:392` already calls `must_may_pack` |
| F5 | draft cite only `:276` | also note fn starts `:274` | reader could miss draft entry |
| F6 | close cite through `:1163` | close body ends `:1157`; `:1160+` is override_decline docs | avoid mixing close with next fn |
| F7 | (none before) | add HELP close `lib.rs:36` | proves HELP also omits prime for close |
| F8 | (none before) | second-fail elevate `cmd.rs:1065–1066` | DESIGN §3 cites ~1066; pin it |

No wrong *behavior* claim was found. The bad ranges above were the only cite errors.

Model: Cursor (sub-prime)
